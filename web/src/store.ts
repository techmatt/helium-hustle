// The game in play: its state, record, clock and autosave, the latest engine view, and
// UI-only bookkeeping ("new" markers, the retirement summary, notices). Components read
// it through `useStore` and change it only through the functions here. No rules: every
// number shown comes from the engine's view, every change is an engine action.
//
// Sections (each under a `// ----` marker): the store and `useStore`; "new" markers; the
// story modal (what it tells is `story.ts`'s, pure); unread events (the right column's
// Events); the game (`refresh`, the one place a new view lands); `if` history and the text
// editor's parse; ticking and saves; the play log; actions, speed and retirement; the
// autopilot; record and replay check; tabs and `start` (load or new game).

import { useEffect, useState } from 'preact/hooks';
import baselineConfig from '../../configs/baseline.json?raw';
import { Clock, SPEEDS, offeredSpeed, type Speed } from './clock';
import {
  engine,
  type Action,
  type Advanced,
  type AutopilotStatus,
  type AutopilotTarget,
  type AutoplayLook,
  type AutoplayParams,
  type InstructionGroup,
  type LastRun,
  type LinesRun,
  type ParsedText,
  type ProjectDoneView,
  type RecordLine,
  type Scenario,
  type SideQuestView,
  type Stamped,
  type StoryView,
  type View,
} from './engine';
import { fillRate } from './format';
import type { Autopilot, Autoplayer, Recorder } from './wasm/hh_wasm.js';
import * as playlog from './playlog';
import { addCheckpoint, dropOldestCheckpoint, clearSave, loadSave, SAVE_KEY, storageGet, storageSet, writeSave, type Checkpoint, type Save } from './save';
import { clearTold, eventPages, newTold, projectKey, projectPages, runTag, replayPages, sideQuestPages, tellPages, type StoryPage } from './story';
/** wasm's `advance_run` takes a u32 tick count; larger catch-ups go in chunks. */
const MAX_CHUNK = 1_000_000;
/** What a tab that stood down (another tab plays the career) says when used. */
const ANOTHER_TAB = 'This game is playing in another tab. Reload this tab to play here.';
/** Autosave at most this often while ticking (and always on an action or leaving). */
const SAVE_EVERY_MS = 1000;
const CHEATS_KEY = 'hh.cheats';
/** Options' "Hide popups for events you've already seen" ('0': off; on by default). */
const HIDE_SEEN_POPUPS_KEY = 'hh-hide-seen-popups';

interface Game {
  state: string;
  seed: string;
  scenario: Scenario | null;
  actions: Stamped[];
  /** Its play log's id (and file name). */
  careerId: string;
}

/** A fingerprint line in the play log at least this often while playing. */
const CHECKPOINT_MS = 10_000;
let lastCheckpoint = 0;

/** A run's starting values, as the career view gives them. */
export interface SummaryBase {
  starting_credits: string;
  boredom_resilience: string;
  buy_power_mult: string;
}

export interface Store {
  view: View;
  speed: Speed;
  notice: string | null;
  /** The finished run's summary, shown until Continue (the clock is paused meanwhile). */
  summary: LastRun | null;
  /** The ended run's view, shown behind its summary until Continue (kept over a reload:
   * its state is saved with the summary). */
  backdrop: View | null;
  /** What the ended run started with (the summary's deltas; null: not known). */
  summaryBase: SummaryBase | null;
  /** Keys (`kind:id`) revealed during this run and not yet looked at. */
  fresh: Set<string>;
  /** The popup's pages still to read (a main-story transition, a side quest's completion,
   * a one-off event), the open one first (the clock is paused while any are left). */
  storyPages: StoryPage[];
  /** "Hide popups for events you've already seen" (Options' checkbox; per browser). */
  hideSeenPopups: boolean;
  cheatsEnabled: boolean;
  seed: string;
  scenario: Scenario | null;
  actionCount: number;
  configHash: string;
  /** The program lines run over the days since the last redraw (null after an action
   * or a load): above 10x one redraw covers several days. */
  lines: LinesRun | null;
  /** Bumped on every change, so components re-render. */
  version: number;
}

let game: Game;
/** The page's session is under way (start() logged its session_start). */
let sessionOpen = false;
/** Another tab took this career over: this page stops playing, saving and logging. */
let stoodDown = false;
let lastSave = 0;
let saveFailed = false;
let configHash = '';
/** The speed the story modal's last page resumes. */
let speedBeforeStory: Speed = 1;
/** The last speed other than pause. */
let resumeSpeed: Speed = 1;
let baselineRun = -1;
/** The ended run's last state, when the ticks or action just played retired it, for the
 * next refresh (the summary's backdrop). */
let endedState: string | null = null;
/** The state behind `store.backdrop` while the run summary is open, saved with it so a
 * reload keeps the ended run's last day on screen (120). */
let backdropState: string | null = null;
/** The lines run by the ticks just played, for the next refresh. */
let ranLines: LinesRun | null = null;
const baseline = new Set<string>();
const listeners = new Set<() => void>();
export const clock = new Clock(runTicks);

export const store: Store = {
  view: undefined as unknown as View,
  speed: 1,
  notice: null,
  summary: null,
  backdrop: null,
  summaryBase: null,
  fresh: new Set(),
  storyPages: [],
  hideSeenPopups: storageGet(HIDE_SEEN_POPUPS_KEY) !== '0',
  cheatsEnabled: storageGet(CHEATS_KEY) === '1',
  seed: '0',
  scenario: null,
  actionCount: 0,
  configHash: '',
  lines: null,
  version: 0,
};

/** Re-renders the caller whenever the store changes. */
export function useStore(): Store {
  const [, set] = useState(0);
  useEffect(() => {
    const f = () => set((n) => n + 1);
    listeners.add(f);
    return () => {
      listeners.delete(f);
    };
  }, []);
  return store;
}

function emit(): void {
  store.version++;
  for (const f of listeners) f();
}

// ---- "new" markers -------------------------------------------------------------

/** Every revealed thing a marker can sit on, as `kind:id`. */
function revealed(v: View): string[] {
  return [
    ...v.nav.filter((t) => t.visible).map((t) => `nav:${t.id}`),
    ...v.buildings.filter((b) => b.visible).map((b) => `building:${b.id}`),
    ...v.commands.filter((c) => c.visible).map((c) => `command:${c.id}`),
    ...v.research.filter((r) => r.visible).map((r) => `research:${r.id}`),
    ...v.projects.filter((p) => p.unlocked || p.completed).map((p) => `project:${p.id}`),
    ...v.resources.filter((r) => r.visible).map((r) => `resource:${r.id}`),
  ];
}

/** What was visible at run start (or page load) is the baseline; anything revealed
 * later this run is fresh until looked at. */
function track(v: View, reset: boolean): void {
  if (reset || v.run !== baselineRun) {
    baseline.clear();
    store.fresh.clear();
    baselineRun = v.run;
    for (const k of revealed(v)) baseline.add(k);
    return;
  }
  const now = new Set(revealed(v));
  for (const k of now) {
    if (!baseline.has(k)) {
      baseline.add(k);
      store.fresh.add(k);
    }
  }
  // Hidden again before it was looked at (a research card whose condition lapsed): its
  // marker goes, and a later reveal counts as new again.
  for (const k of store.fresh) {
    if (!now.has(k)) {
      store.fresh.delete(k);
      baseline.delete(k);
    }
  }
}

// ---- the story modal -----------------------------------------------------------------

/** What this page session has told (`story.ts`). */
const told = newTold();

/** Tells the story (`story.ts` `tellPages`): queues the pages of a main-story transition,
 * a completed side quest or a one-off event fired. Either way an event lands in the right
 * column's Events list (`eventItems`). */
function tell(v: View, mode: 'load' | 'intro' | 'play'): void {
  const pages = tellPages(v, mode, told, { pilot: !!pilot, hideSeen: store.hideSeenPopups, fill: fillRate });
  if (pages.length > 0) openStory(pages);
}

/** Queues modal pages, pausing the clock (the run summary, if open, already holds it). */
function openStory(pages: StoryPage[]): void {
  const first = store.storyPages.length === 0 && !store.summary;
  // The modal comes up under a pointer that was aiming at something else: a click just
  // after (a card's double-click, a quick next click) must not read its first page away.
  if (first) movedAt = performance.now();
  // Queued before the clock stops: setSpeed's settling wake then finds the gate shut
  // (runTicks plays nothing while pages wait), so no day passes the transition unseen.
  store.storyPages.push(...pages);
  if (first) speedBeforeStory = holdClock();
}

/** Stops the clock for a modal (a story chain, the run summary) and returns the speed it
 * had. Call it once the modal's gate is set: setSpeed's settling wake then plays nothing. */
function holdClock(): Speed {
  const was = clock.speed;
  clock.setSpeed(0);
  store.speed = 0;
  return was;
}

/** Story's finished-beat click: that quest's modals again (its intro, then its
 * completion), the clock stopped as for a transition. Nothing while another modal or the
 * autopilot holds the screen. */
export function replayStory(q: StoryView): void {
  showPages(replayPages(q));
}

/** Opens `pages` as a popup on the player's click, the clock stopped as for a transition.
 * Nothing while another modal or the autopilot holds the screen. */
function showPages(pages: StoryPage[]): void {
  if (stoodDown || store.summary || store.storyPages.length > 0 || pilotBusy() || pages.length === 0) return;
  movedAt = performance.now();
  openStory(pages);
  emit();
}

/** An Events entry's click: that one-off event's popup again. */
export function replayEvent(e: StoryView): void {
  showPages(eventPages(e, fillRate));
}

/** An Events project line's click: that completion's popup again. */
export function replayProject(p: ProjectDoneView): void {
  showPages(projectPages(p));
}

/** An open side quest's click (the right column): its intro popup, its story with its
 * goal (its reward shows on its completion). */
export function showSideQuest(q: SideQuestView): void {
  showPages(sideQuestPages(q));
}

/** Options' "Hide popups for events you've already seen" (remembered per browser). */
export function setHideSeenPopups(on: boolean): void {
  store.hideSeenPopups = on;
  storageSet(HIDE_SEEN_POPUPS_KEY, on ? '1' : '0');
  emit();
}

/** The story modal's button: the next page, or after the last, play on at the speed
 * before it. */
export function nextStoryPage(): void {
  if (stoodDown) return;
  movedAt = performance.now();
  const p = store.storyPages.shift();
  if (p && store.storyPages.length === 0) {
    playlog.log('story_read', { id: p.quest });
    setSpeed(speedBeforeStory);
    return;
  }
  emit();
}

// ---- unread events -------------------------------------------------------------------

/** The right column's sections that count unread items. */
export type EventSection = 'events' | 'activity';

/** This run's one-off events the Events list shows (a superseded boredom event drops
 * out), oldest first. */
export function listedEvents(v: View): StoryView[] {
  return v.event_texts.filter((e) => !e.superseded);
}

/** One Events line: a one-off event or a project completion, with its stable key. */
export type EventLine = { key: string; day: number } & ({ event: StoryView } | { project: ProjectDoneView });

/** The Events list's lines, oldest first by day: this run's listed events and its project
 * completions (a day's events before its projects). */
export function eventLines(v: View): EventLine[] {
  const lines: EventLine[] = [
    ...listedEvents(v).map((e) => ({ key: `${runTag(v)}:${e.id}`, day: e.day ?? 0, event: e })),
    ...v.project_done.map((p) => ({ key: projectKey(v, p), day: p.day, project: p })),
  ];
  // Stable: each kind keeps its own order within a day.
  return lines.sort((a, b) => a.day - b.day);
}

/** Each section's items now, as keys stable while the item stays listed: this run's
 * listed events, this run's activity feed (a repeated line numbered by its occurrence). */
export function eventItems(v: View): Record<EventSection, string[]> {
  const n = new Map<string, number>();
  return {
    events: eventLines(v).map((l) => l.key),
    activity: v.activity.map((a) => {
      const base = `${runTag(v)}:${a.day}:${a.kind}:${a.id}`;
      const i = n.get(base) ?? 0;
      n.set(base, i + 1);
      return `${base}:${i}`;
    }),
  };
}

/** Events items already read (UI only, like the "new" markers): what is listed when the
 * page loads counts as read; anything later is unread until its section has been open
 * and on screen for a moment (`markRead`). */
const readItems = new Set<string>();

function baselineRead(v: View): void {
  readItems.clear();
  for (const keys of Object.values(eventItems(v))) for (const k of keys) readItems.add(k);
}

export function unreadIn(v: View, section: EventSection): string[] {
  return eventItems(v)[section].filter((k) => !readItems.has(k));
}

/** Marks `keys` (a section's unread items when it was seen) read. */
export function markRead(keys: string[]): void {
  let changed = false;
  for (const k of keys) {
    if (!readItems.has(k)) {
      readItems.add(k);
      changed = true;
    }
  }
  // A long career's feed keys pile up: keep only what is still listed.
  if (readItems.size > 2000) {
    const now = new Set(Object.values(eventItems(store.view)).flat());
    for (const k of readItems) if (!now.has(k)) readItems.delete(k);
  }
  if (changed) emit();
}

/** When the screen last moved under the pointer by the player's own click (a story text
 * dismissed, a story page turned, the run summary closed) or a story modal opened: what
 * slides under the cursor is not what they clicked, so a building card and the story
 * modal's button ignore clicks for a moment after (`justMoved`). */
let movedAt = -Infinity;
const MOVED_MS = 500;
export function justMoved(): boolean {
  return performance.now() - movedAt < MOVED_MS;
}

/** The player opened a panel or a program tab (the play log keeps where attention went). */
export function noteOpened(kind: 'panel' | 'program_tab', id: string | number): void {
  lastLookAt = Date.now();
  playlog.log(kind, kind === 'panel' ? { panel: id } : { program: id });
}

/** Human pacing (147), on each `action` line the player made: real minutes since their
 * previous action (`gap_min`) and since they last opened a panel or tab (`look_min`), to
 * the hundredth; null for the page's first. */
let lastActAt: number | null = null;
let lastLookAt: number | null = null;
function pacing(): { gap_min: number | null; look_min: number | null } {
  const now = Date.now();
  const mins = (t: number | null) => (t === null ? null : Math.round((now - t) / 600) / 100);
  const p = { gap_min: mins(lastActAt), look_min: mins(lastLookAt) };
  lastActAt = now;
  return p;
}

export function seen(key: string): void {
  if (store.fresh.delete(key)) emit();
}

/** The nav tile each kind of item lives under. */
const PANEL_OF: Record<string, string> = {
  building: 'buildings',
  command: 'commands',
  research: 'research',
  project: 'projects',
};

/** The nav tile has news: it was revealed, or something fresh sits in its panel. */
export function navHasNews(id: string): boolean {
  for (const k of store.fresh) {
    const [kind] = k.split(':');
    if (k === `nav:${id}` || PANEL_OF[kind] === id) return true;
  }
  return false;
}

// ---- the game ------------------------------------------------------------------

/** Bumped each time the game in play is replaced (a new game, a save loaded): display
 * memory kept per run (the Buildings rows' packing) starts again. */
export let gameEpoch = 0;

function refresh(reset = false, story: 'load' | 'intro' | 'play' = reset ? 'load' : 'play'): void {
  const before = store.view?.run;
  const v = engine.view(game.state);
  store.view = v;
  // Only the redraw after ticks has lines run; after an action or a load the queues may differ.
  store.lines = ranLines;
  if (ranLines) noteIfTrue(v, ranLines);
  ranLines = null;
  store.seed = game.seed;
  store.scenario = game.scenario;
  store.actionCount = game.actions.length;
  let justEnded: View | null = null;
  if (before !== undefined && v.run > before && v.last_run && !reset) {
    // A run just ended: show its summary with the clock stopped; Continue plays the new
    // run at 1x, whatever speed was set before (Matt, 117).
    store.summary = v.last_run;
    backdropState = endedState;
    store.backdrop = endedState ? engine.view(endedState) : null;
    justEnded = store.backdrop;
    const c = store.backdrop?.career;
    store.summaryBase = c
      ? { starting_credits: c.starting_credits, boredom_resilience: c.boredom_resilience, buy_power_mult: c.buy_power_mult }
      : null;
    holdClock();
    resumeSpeed = 1;
    playlog.log('retirement', { ended: v.last_run.run, forced: v.last_run.forced, days: v.last_run.days });
    checkpoint();
    save();
  }
  // The ended run's last day first: an event that fired in the wake that retired the run
  // is in its view, not the new run's, and still pops up (behind the summary).
  const ended = justEnded;
  endedState = null;
  track(v, reset);
  if (reset) baselineRead(v);
  if (ended) tell(ended, story);
  tell(v, story);
  emit();
}

// ---- `if` history (the text editor's "fired k/10") --------------------------------------

/** Per program: the days each `if` line was true, as bits (bit 0: the last day played),
 * over the `observed` days played since its lines last changed (`key`). Display only, not
 * saved: a reload starts it again. */
interface IfHistory {
  key: string;
  bits: number[];
  observed: number;
}
const ifHistory: IfHistory[] = [];

/** Folds a span's `if_true` bits into each program's history; a program whose lines
 * changed starts over. */
function noteIfTrue(v: View, ran: LinesRun): void {
  const days = ran.days;
  if (!ran.if_true || days <= 0) return;
  v.programs.forEach((p, i) => {
    const key = JSON.stringify(p.entries);
    let h = ifHistory[i];
    if (!h || h.key !== key) h = ifHistory[i] = { key, bits: [], observed: 0 };
    const now = ran.if_true[i] ?? [];
    h.bits = p.entries.map((_, j) => {
      const span = (now[j] ?? 0) >>> 0;
      // A shift by 32 or more is a shift by its low 5 bits in JS: the old bits are all out.
      return days >= 32 ? span : (((h.bits[j] ?? 0) << days) | span) >>> 0;
    });
    h.observed = Math.min(h.observed + days, 1_000_000);
  });
}

/** How many of a line's last `min(10, observed)` days its `if` was true (null: none
 * observed since the program's lines last changed). */
export function ifFired(program: number, line: number): { fired: number; of: number } | null {
  const h = ifHistory[program];
  const p = store.view.programs[program];
  if (!h || !p || h.observed === 0 || h.key !== JSON.stringify(p.entries)) return null;
  const of = Math.min(10, h.observed);
  let bits = (h.bits[line] ?? 0) & ((1 << of) - 1);
  let fired = 0;
  while (bits) {
    fired += bits & 1;
    bits >>>= 1;
  }
  return { fired, of };
}

/** The engine's parse of a text-editor draft, against the game in play (what is
 * unlocked this run). Throws the engine's error. */
export function parseProgramText(text: string): ParsedText {
  return engine.parseProgramText(game.state, text);
}

/** The text editor's instruction panel against the game in play. */
export function programInstructions(text: string, cursor: number): InstructionGroup[] {
  return engine.programInstructions(game.state, text, cursor);
}

// ---- ticking and saves ----------------------------------------------------------------

/** Plays `ticks` days, stopping after a forced retirement, and (the clock's wakes, not a
 * jump: `toQuest`) after a quest change, so its story modal holds the clock on the day it
 * came; the wake's other days are not played. */
function runTicks(ticks: number, toQuest = true): void {
  if (store.summary || store.storyPages.length > 0) return;
  const run = store.view.run;
  let lines: LinesRun | null = null;
  while (ticks > 0) {
    // The autoplayer's look falls due before the next tick: it acts, then the days go on
    // (a retirement it chose stops them: the summary holds the clock).
    // In a jump (not `toQuest`), only a retirement it chose stops the days: a popup its
    // actions opened shows after, as a jump's quest changes do (165: the jump stopped at the
    // first one, short of its days, unsaid).
    if (live && live.left <= 0 && autoplayLook() && (toQuest || head().career.run_number !== run)) {
      // What its actions opened (a popup, the run summary) shows on the day it came, and
      // holds the clock as a click's would.
      ranLines = lines;
      lines = null;
      refresh();
      if (head().career.run_number !== run || store.summary || store.storyPages.length > 0) {
        save();
        return;
      }
    }
    const n = Math.min(ticks, MAX_CHUNK, live ? live.left : MAX_CHUNK);
    const pre = game.state;
    const r = advance(pre, n);
    game.state = r.state;
    if (r.record) logRecord(r.record);
    if (live) live.left -= r.ran;
    // A forced retirement wakes the autoplayer at the new run's first look.
    if (live && r.stopped && head().career.run_number !== run) live.left = 0;
    lines = r.lines; // the last chunk's (a later one supersedes)
    ticks -= r.ran;
    // The run ended on this chunk's last tick (nothing changed before it, or the chunk
    // would have stopped there): its last day's state, again, for the summary's backdrop.
    if (r.stopped && head().career.run_number !== run) endedState = r.ran > 1 ? engine.advanceRun(pre, r.ran - 1).state : pre;
    if (r.stopped && (toQuest || head().career.run_number !== run)) break;
  }
  if (performance.now() - lastSave > SAVE_EVERY_MS) save();
  ranLines = lines;
  refresh();
}

function save(): void {
  if (stoodDown) return;
  lastSave = performance.now();
  if (lastSave - lastCheckpoint > CHECKPOINT_MS) checkpoint();
  const s = currentSave();
  let failed = writeSave(s);
  // Storage full: the autosave matters more than the oldest checkpoints.
  while (failed && dropOldestCheckpoint()) failed = writeSave(s);
  // Said until a save lands again (an action's success clears the notice line, so a save
  // that fails again says it again): the game is no longer being kept.
  if (failed && (!saveFailed || store.notice === null)) store.notice = `Autosave failed (${failed}): progress since is not kept in this browser.`;
  saveFailed = failed !== null;
}

/** The game in hand as a save (the autosave's, and a checkpoint's). */
function currentSave(): Save {
  return {
    careerId: game.careerId,
    revision: engine.rulesRevision(),
    configHash,
    state: game.state,
    seed: game.seed,
    scenario: game.scenario,
    actions: game.actions,
    // An open story modal is saved with the speed its last page resumes (the clock is
    // held meanwhile), so a reload mid-chain shows its unread pages again.
    speed: clock.speed,
    summary: store.summary,
    summaryBase: store.summaryBase,
    backdrop: (store.summary && backdropState) || null,
    resumeSpeed,
    storyPages: store.storyPages,
    seenPopups: [...told.seenPopups],
    speedBeforeStory,
    record: recorder?.to_json() ?? null,
    page: playlog.pageId,
  };
}

export function setNotice(text: string | null): void {
  store.notice = text;
  emit();
}

// ---- the play log ---------------------------------------------------------------------

/** The few fields of the game state the page reads itself (where the state stands, its
 * config). Cheaper than a view, which the engine builds by playing a day on a copy. */
interface StateHead {
  tick: number;
  config: unknown;
  career: { run_number: number };
  run: { day: number };
}

function head(): StateHead {
  return JSON.parse(game.state) as StateHead;
}

/** Logs the state's fingerprint at this tick (what `hh-sim playlog` checks its replay
 * against). */
function checkpoint(kind = 'checkpoint'): void {
  lastCheckpoint = performance.now();
  // Where the state itself stands (the view may lag a wake's ticks behind).
  const g = head();
  playlog.log(kind, { tick: g.tick, run: g.career.run_number, day: g.run.day, fingerprint: engine.fingerprint(game.state) });
}

/** The play record's recorder for the career in play (`engine.recorder`): every state the
 * page reaches goes through it, and its lines go to the log. */
let recorder: Recorder | null = null;

/** Logs play record lines (their own `tick`, `run` and `day`). */
function logRecord(lines: RecordLine[]): void {
  for (const l of lines) playlog.log(l.kind, l);
}

/** The recorder for the game in hand: `saved`, resumed, or a new record (`resumed`: the
 * career began before it). A recorder the engine can't read starts a new record. */
function startRecorder(saved: string | null, resumed: boolean): void {
  recorder?.free();
  recorder = null;
  try {
    if (saved) {
      recorder = engine.restoreRecorder(saved);
      return;
    }
  } catch (e) {
    console.warn(`play record: the saved recorder is unreadable (${e}); a new record starts`);
    resumed = true;
  }
  try {
    recorder = engine.recorder(game.state, resumed);
    logRecord(JSON.parse(recorder.take_start()) as RecordLine[]);
  } catch (e) {
    // Observation only: a recorder that fails costs the record, never the game.
    console.warn(`play record: off (${e})`);
    recorder = null;
  }
}

/** Turns the recorder off after it threw (the record ends there). After a panic wasm
 * may still count it borrowed, so `free` can throw too: it is dropped either way. */
function dropRecorder(e: unknown): void {
  console.warn(`play record: off (${e})`);
  try {
    recorder?.free();
  } catch {}
  recorder = null;
}

/** `advance_run`, through the recorder when there is one. A recorder that throws is
 * turned off (the record ends there) and the days play on without it. */
function advance(state: string, n: number): Advanced {
  if (recorder) {
    try {
      return JSON.parse(recorder.advance_run(state, n)) as Advanced;
    } catch (e) {
      dropRecorder(e);
    }
  }
  return engine.advanceRun(state, n);
}

/** Records the state in hand (after actions). */
function observe(): void {
  if (!recorder) return;
  try {
    logRecord(JSON.parse(recorder.observe(game.state)) as RecordLine[]);
  } catch (e) {
    console.warn(`play record: ${e}`);
  }
}

/** Starts a play log for the game in hand; `prior` are its actions taken before. */
function openLog(prior: Stamped[], humanFrom?: number): string {
  const id = playlog.newCareerId(game.seed);
  playlog.open(id, {
    ...(humanFrom !== undefined ? { human_from_tick: humanFrom } : {}),
    career: id,
    rules_revision: engine.rulesRevision(),
    config_hash: configHash,
    engine: engine.version(),
    config: head().config,
    seed: game.seed,
    scenario: game.scenario,
    prior_actions: prior,
  });
  return id;
}

// ---- actions, speed and retirement -----------------------------------------------------

/** A new career (`why`: what started it). The career before, if any, closes its log. */
export function newGame(seed: string, scenario: Scenario | null, why = 'new game'): void {
  if (stoodDown) throw new Error(ANOTHER_TAB);
  // The new state first: a seed or scenario the engine refuses throws here, and the
  // career in play goes on untouched (its log not closed).
  const state = engine.newGame(baselineConfig, seed, scenario?.name ?? '');
  // The engine's own reading of the seed ("+5", " 5" -> "5"): the career id (a file
  // name) and the record carry that.
  seed = String((JSON.parse(state) as { seed: number | string }).seed ?? seed);
  abortAutopilot();
  stopAutoplay(false);
  if (game) {
    checkpoint();
    playlog.log('career_end', { reason: why });
  }
  game = { state, seed, scenario, actions: [], careerId: '' };
  gameEpoch++;
  // The `if` history was the old game's.
  ifHistory.length = 0;
  store.view = undefined as unknown as View;
  game.careerId = openLog([]);
  playlog.log('new_game', { why, seed, scenario: scenario?.name ?? null });
  startRecorder(null, false);
  // A career begun mid-visit starts its own session (a page load logs its own).
  if (sessionOpen) playlog.log('session_start', { how: 'new', width: window.innerWidth, height: window.innerHeight, agent: navigator.userAgent });
  store.summary = null;
  store.backdrop = null;
  backdropState = null;
  store.summaryBase = null;
  store.storyPages = [];
  clearTold(told);
  save();
  refresh(true, 'intro');
  // 50x and 200x wait for Accelerated Scheduling: a new game (a debug scenario has no
  // intro to hold the clock) started at one without it plays at 10x (165: it ran on at
  // 200x with no speed button lit).
  const fast = store.view?.fast_speeds ?? false;
  resumeSpeed = offeredSpeed(resumeSpeed, fast);
  const sp = offeredSpeed(store.speed, fast);
  if (store.storyPages.length === 0 && sp !== store.speed) {
    clock.setSpeed(sp);
    playlog.log('speed', { from: store.speed, speed: sp });
    store.speed = sp;
    save();
    emit();
  }
}

/** A fresh career on a random seed. */
export function newCareer(): void {
  if (stoodDown) {
    setNotice(ANOTHER_TAB);
    return;
  }
  const words = crypto.getRandomValues(new Uint32Array(2));
  const seed = ((BigInt(words[0]) << 32n) | BigInt(words[1])).toString();
  newGame(seed, null, 'new career');
  setNotice(null);
}

/** Applies an engine action between ticks; returns whether it applied. */
export function act(action: Action): boolean {
  if (stoodDown) {
    setNotice(ANOTHER_TAB);
    return false;
  }
  // The run summary covers the screen: a key on a card still focused behind it must not
  // play into the new run unseen. So does the story modal.
  if (store.summary || store.storyPages.length > 0 || pilotBusy()) {
    // A debug button pressed under one used to do nothing, silently (124): say why.
    if (action.type === 'cheat' && !pilot) setNotice(`Cheat refused: close the ${store.summary ? 'run summary' : 'popup'} first.`);
    return false;
  }
  const run = store.view.run;
  clock.wake(); // settle the ticks owed so the action lands between the right ticks
  if (store.view.run !== run) {
    // Those ticks ended the run: the click was meant for the run that is gone.
    playlog.log('refused', { action, reason: 'the run ended first' });
    setNotice('The run ended just before that: nothing was done.');
    return false;
  }
  const ok = applyNow(action, run, null);
  if (ok) store.notice = null;
  save();
  refresh();
  return ok;
}

/** Applies an action to the game in hand and logs it (`by`: `autoplayer` for the
 * autoplayer's moves, null for the player's); the one path every action takes. `run`:
 * the run before it. No save or redraw. */
function applyNow(action: Action, run: number, by: 'autoplayer' | null): boolean {
  const before = game.state;
  try {
    game.state = engine.apply(game.state, action);
    // A retirement: the run's last state backs its summary.
    if (head().career.run_number !== run) endedState = before;
    const tick = head().tick;
    game.actions.push({ tick, action });
    playlog.log('action', by ? { tick, action, by } : { tick, action, ...pacing() });
    observe();
    return true;
  } catch (e) {
    playlog.log('rejected', by ? { action, error: String(e), by } : { action, error: String(e) });
    store.notice = String(e);
    return false;
  }
}

/** Applies actions in order, stopping at the first that fails. */
export function actAll(actions: Action[]): void {
  for (const a of actions) if (!act(a)) break;
}

export function setSpeed(want: Speed): void {
  // 50x and 200x wait for Accelerated Scheduling (the view's `fast_speeds`).
  const s = offeredSpeed(want, store.view?.fast_speeds ?? false);
  // Settle the ticks owed at the old speed first: they may end the run, and then the
  // summary holds the clock stopped.
  if (stoodDown) return;
  if (s !== 0 && pilotBusy()) return;
  clock.wake();
  // The summary and the story modal hold the clock stopped until closed.
  if (store.summary || store.storyPages.length > 0) return;
  clock.setSpeed(s);
  // `speed` on a line is the speed from then on.
  if (s !== store.speed) playlog.log('speed', { from: store.speed, speed: s });
  store.speed = s;
  if (s !== 0) resumeSpeed = s;
  save();
  emit();
}

/** Pauses, or resumes at the last speed played (the space key). */
export function togglePause(): void {
  setSpeed(store.speed === 0 ? resumeSpeed : 0);
}

/** Closes the retirement summary and plays the new run at 1x, whatever speed was set before
 * (Matt, 117). */
export function continueAfterRetirement(): void {
  if (stoodDown) return;
  movedAt = performance.now();
  store.summary = null;
  store.backdrop = null;
  backdropState = null;
  store.summaryBase = null;
  playlog.log('continue');
  // A story chain that came with the retirement shows next, the clock still stopped; its
  // last page plays on at 1x.
  if (store.storyPages.length > 0) {
    speedBeforeStory = 1;
    emit();
    return;
  }
  setSpeed(1);
}

export function setCheatsEnabled(on: boolean): void {
  // Its toolbar goes with the cheats: so does the autoplayer (Off, as its button would).
  if (!on) setAutoplay(false);
  playlog.log('debug', { what: 'cheats', on });
  store.cheatsEnabled = on;
  storageSet(CHEATS_KEY, on ? '1' : '0');
  emit();
}

/** Jumps ahead: a marked cheat action, then the days played as usual (stopping at a
 * retirement, not at a quest change: its modal shows after), so replay stays exact. */
export function jumpAhead(days: number): void {
  // A waiting popup or run summary holds the clock: the jump would play no days (and still
  // be marked in the record), so it refuses and says why (115). The clock's due wall time
  // settles first, as it may open one.
  const held = () => {
    if (!store.summary && store.storyPages.length === 0) return false;
    setNotice(`Jump ahead refused: close the ${store.summary ? 'run summary' : 'popup'} first.`);
    return true;
  };
  if (held()) return;
  clock.wake();
  if (held()) return;
  if (!act({ type: 'cheat', cheat: { kind: 'jump_ahead', days } })) return;
  runTicks(days, false);
  // The wall time the jump took to compute is no play time.
  clock.forgetTimeAway();
  // Pins the jump in the play log: its days took no real time.
  checkpoint('jump_end');
  save();
}

// ---- the autopilot --------------------------------------------------------------------

/** A running autopilot (debug accelerator), if any. */
let pilot: { ap: Autopilot; stop: boolean } | null = null;
/** Ticks the autopilot plays between redraws. */
const PILOT_CHUNK = 2000;

/** The autopilot's progress line (null while none ran this visit). */
export const pilotStatus: { text: string | null; running: boolean } = { text: null, running: false };

/** An autopilot chunk, the recorder following its days and looks. */
function pilotStep(ap: Autopilot): AutopilotStatus {
  if (recorder) {
    try {
      const r = JSON.parse(ap.step_recorded(PILOT_CHUNK, recorder)) as { status: AutopilotStatus; record: RecordLine[] };
      logRecord(r.record);
      return r.status;
    } catch (e) {
      dropRecorder(e);
    }
  }
  return JSON.parse(ap.step(PILOT_CHUNK)) as AutopilotStatus;
}

/** Hands the game to a sim player (the debug autopilot, docs/simulator.md *Accelerators*):
 * it plays on, honestly and with the boost when given, until `target` is reached, the
 * budget is spent or Stop. Its actions (the boost and autopilot cheats first) join the
 * record and the play log as any others, so replay stays exact; the jump's days take no
 * play time in the log (`jump_end` closes them, as for jump ahead). */
export function runAutopilot(target: AutopilotTarget, agent: string, boost: string, budget: number): void {
  if (pilot || stoodDown || store.summary || store.storyPages.length > 0) return;
  if (live) return setNotice('The autoplayer is on: switch it off first.');
  setSpeed(0);
  const career = game.careerId;
  const met = pilotMet(career);
  let ap: Autopilot;
  try {
    ap = engine.autopilot(game.state, target, agent, boost, budget, met);
  } catch (e) {
    setNotice(`Autopilot: ${e}`);
    return;
  }
  const mine = { ap, stop: false };
  pilot = mine;
  pilotStatus.running = true;
  playlog.log('debug', { what: 'autopilot', target, agent, boost, budget });
  const startedAt = performance.now();
  const take = () => {
    const acts = JSON.parse(ap.take_actions()) as Stamped[];
    for (const a of acts) {
      game.actions.push(a);
      playlog.log('action', { tick: a.tick, action: a.action });
    }
    game.state = ap.state();
  };
  const finish = (text: string) => {
    pilot = null;
    pilotStatus.running = false;
    pilotStatus.text = text;
    freePilot(ap);
    clock.forgetTimeAway();
    checkpoint('jump_end');
    save();
    refresh(true);
  };
  const chunk = () => {
    // Aborted (a new game, another tab): the career it played is gone; nothing is taken.
    if (pilot !== mine) return;
    let st: AutopilotStatus;
    try {
      st = pilotStep(ap);
      take();
    } catch (e) {
      finish(`Autopilot failed: ${e}`);
      return;
    }
    for (const h of st.hits) if (!met.includes(h.id)) met.push(h.id);
    storageSet(PILOT_MET_KEY, JSON.stringify({ career, met }));
    const secs = ((performance.now() - startedAt) / 1000).toFixed(1);
    const last = st.hits.length ? st.hits[st.hits.length - 1].name : 'nothing yet';
    const text =
      `${st.reached ? 'Reached' : st.gave_up ? 'Gave up' : mine.stop ? 'Stopped' : 'Playing'}: ` +
      `${st.ticks_played} days in ${secs} s, run ${st.run}; ${st.hits.length} steps met (last: ${last}); ` +
      `${st.left.length} left${st.left.length && st.left.length <= 4 ? ` (${st.left.join('; ')})` : ''}`;
    if (st.reached || st.gave_up || mine.stop) return finish(text);
    pilotStatus.text = text;
    // Each chunk saved: the save, the play log and `hh.pilotMet` stay in step if the
    // page dies or another tab takes the career mid-run.
    save();
    refresh(true);
    window.setTimeout(chunk, 0);
  };
  window.setTimeout(chunk, 0);
}

export function stopAutopilot(): void {
  if (pilot) pilot.stop = true;
}

/** Drops a running autopilot without taking its game (the career it played is gone). */
function abortAutopilot(): void {
  if (!pilot) return;
  const ap = pilot.ap;
  pilot = null;
  pilotStatus.running = false;
  pilotStatus.text = 'Autopilot dropped: the career changed.';
  freePilot(ap);
}

/** Frees the wasm object; after a panic mid-step it may still count as borrowed and
 * refuse (its memory is then lost, a debug run's worth). */
function freePilot(ap: Autopilot): void {
  try {
    ap.free();
  } catch {
    // ignored: see above
  }
}

/** The steps the autopilot has met in this career (`hh.pilotMet`): a milestone met in an
 * earlier run (a run's building count, a credit rate) stays met for the next *Next
 * milestone*. */
const PILOT_MET_KEY = 'hh.pilotMet';
function pilotMet(career: string): string[] {
  try {
    const v = JSON.parse(storageGet(PILOT_MET_KEY) ?? 'null') as { career?: string; met?: string[] } | null;
    return v?.career === career && Array.isArray(v.met) ? v.met : [];
  } catch {
    return [];
  }
}

/** While the autopilot plays, the game is its: a hand action, a speed or a jump would
 * land on a state the next chunk replaces. */
function pilotBusy(): boolean {
  if (!pilot) return false;
  setNotice('The autopilot is playing: Stop it first.');
  return true;
}

// ---- the live autoplayer --------------------------------------------------------------
// A sim player handed the live game (Matt, 2026-11-28; 158): it plays at the page's speed,
// looking when its last look said, through the action path every action takes (`applyNow`,
// tagged `by: autoplayer` in the play log). No stop conditions: it waits while a modal
// holds the clock, and Off hands the game back, saving a named checkpoint. It comes back
// Off after a reload (its player's memory is not saved); its choices are kept.

const AUTOPLAY_KEY = 'hh.autoplay';

function loadAutoplayParams(): AutoplayParams {
  try {
    const v = JSON.parse(storageGet(AUTOPLAY_KEY) ?? 'null') as Partial<AutoplayParams> | null;
    return { player: v?.player ?? 'skilled', ideology: v?.ideology ?? 'none' };
  } catch {
    return { player: 'skilled', ideology: 'none' };
  }
}

/** The toolbar's state: on or off, its choices, the agent spec playing. */
export const autoplay: { on: boolean; params: AutoplayParams; spec: string } = { on: false, params: loadAutoplayParams(), spec: '' };
/** The autoplayer at the game, and the ticks to its next look (0 or less: due). */
let live: { ap: Autoplayer; left: number } | null = null;

/** One look: the autoplayer's actions applied in order (one it can't make here is logged
 * as rejected and the rest still go), then its next look is set. */
function autoplayLook(): boolean {
  if (!live) return false;
  let look: AutoplayLook;
  try {
    look = JSON.parse(live.ap.look(game.state)) as AutoplayLook;
  } catch (e) {
    stopAutoplay(false);
    setNotice(`Autoplayer failed and is off: ${e}`);
    return false;
  }
  live.left = look.next;
  // The plan it plays can change at a look (an axis plan once the medium start's projects are done).
  autoplay.spec = live.ap.spec();
  if (look.actions.length === 0) return false;
  let run = head().career.run_number;
  for (const a of look.actions) {
    applyNow(a, run, 'autoplayer');
    run = head().career.run_number;
  }
  return true;
}

export function setAutoplay(on: boolean): void {
  if (on === autoplay.on || stoodDown) return;
  if (!on) return stopAutoplay(true);
  if (pilot) return setNotice('The autopilot is playing: Stop it first.');
  try {
    live = { ap: engine.autoplayer(game.state, autoplay.params), left: 0 };
  } catch (e) {
    return setNotice(`Autoplayer: ${e}`);
  }
  autoplay.on = true;
  autoplay.spec = live.ap.spec();
  playlog.log('autoplay', { on: true, ...autoplay.params, spec: autoplay.spec });
  emit();
}

export function setAutoplayParam(id: keyof AutoplayParams, value: string): void {
  const params = { ...autoplay.params, [id]: value };
  if (live) {
    try {
      live.ap.set(params.player, params.ideology);
    } catch (e) {
      // Refused: the old choice plays on, and the toolbar shows it.
      setNotice(`Autoplayer: ${e}`);
      return;
    }
    live.left = 0;
    autoplay.spec = live.ap.spec();
    playlog.log('autoplay', { on: true, ...params, spec: autoplay.spec });
  }
  autoplay.params = params;
  storageSet(AUTOPLAY_KEY, JSON.stringify(params));
  emit();
}

/** Off: the game is the player's again. `keep`: save a named checkpoint of where the
 * autoplayer left it (not when the career it played is gone). */
function stopAutoplay(keep: boolean): void {
  if (!live) return;
  // The days owed are still the autoplayer's.
  if (keep) clock.wake();
  if (!live) return;
  const ap = live.ap;
  live = null;
  autoplay.on = false;
  autoplay.spec = '';
  try {
    ap.free();
  } catch {}
  if (!keep) {
    playlog.log('autoplay', { on: false });
    emit();
    return;
  }
  const g = head();
  const name = `autoplay off · Run ${g.career.run_number} day ${g.run.day}`;
  // No recorder: a loaded checkpoint starts a new record (and log).
  const failed = addCheckpoint({ name, at: Date.now(), save: { ...currentSave(), record: null, humanFrom: g.tick } });
  playlog.log('autoplay', { on: false, checkpoint: name });
  setNotice(failed ? `Autoplayer off; the checkpoint could not be kept (${failed}).` : `Autoplayer off: saved checkpoint "${name}".`);
}

/** A checkpoint this build can load: its rules revision and config are this build's. */
export function checkpointLoads(c: Checkpoint): boolean {
  return c.save.revision === engine.rulesRevision() && c.save.configHash === configHash;
}

/** Loads a named checkpoint: the career in play closes its log, and the checkpoint's game
 * plays on under a new log (its actions so far as the header's prior actions, the human's
 * play read from where the autoplayer handed it back). The page reloads to it. */
export function loadCheckpoint(c: Checkpoint): void {
  if (stoodDown) return setNotice(ANOTHER_TAB);
  if (!checkpointLoads(c)) {
    return setNotice(`Checkpoint "${c.name}" is from another rules revision or config: it can't load.`);
  }
  stopAutoplay(false);
  abortAutopilot();
  clock.wake();
  checkpoint();
  // No career id: the load opens a new log for it; paused, as a load after a jump. Storage
  // full: the oldest checkpoints go first, as for the autosave (the one loading is in hand).
  const loaded: Save = { ...c.save, careerId: undefined, record: null, speed: 0, page: playlog.pageId };
  let failed = writeSave(loaded);
  while (failed && dropOldestCheckpoint()) failed = writeSave(loaded);
  // The career in play goes on (165: its log was closed before a failed write).
  if (failed) return setNotice(`Checkpoint load failed (${failed}).`);
  playlog.log('career_end', { reason: `checkpoint loaded: ${c.name}` });
  playlog.log('session_end', { reason: 'checkpoint loaded' });
  // This page writes nothing more over it.
  stoodDown = true;
  clock.stop();
  playlog.flushOnLeave();
  playlog.close();
  window.location.reload();
}

// ---- record and replay check ----------------------------------------------------------

export function record() {
  return {
    format: 'hh-record/1',
    rules_revision: engine.rulesRevision(),
    // The config the game plays under, as embedded in its state (not today's file,
    // whose name may differ under the same hash).
    config: head().config,
    seed: game.seed,
    scenario: game.scenario,
    actions: game.actions,
    ticks: head().tick,
    fingerprint: engine.fingerprint(game.state),
  };
}

export function checkReplay(): void {
  try {
    const r = engine.replay(record());
    const ok = r.fingerprint === engine.fingerprint(game.state) && r.warnings.length === 0;
    playlog.log('debug', { what: 'replay_check', ok });
    setNotice(ok ? `Replay ok: ${r.fingerprint}` : `Replay MISMATCH: ${r.fingerprint} ${r.warnings.join('; ')}`);
  } catch (e) {
    setNotice(`Replay failed: ${e}`);
  }
}

export function fingerprint(): string {
  return engine.fingerprint(game.state);
}

// ---- tabs and start --------------------------------------------------------------------

/** Another tab claimed the career: stop at once, without playing the ticks owed (the
 * other tab goes on from the save it loaded) or writing anything more but a session end. */
function standDown(): void {
  if (stoodDown) return;
  stoodDown = true;
  abortAutopilot();
  stopAutoplay(false);
  clock.stop();
  clock.speed = 0;
  store.speed = 0;
  playlog.log('session_end', { reason: 'another tab took over' });
  playlog.close();
  setNotice('This game is now playing in another tab. Reload this tab to play here instead.');
}

/** The page that wrote the save now, if it says. */
function readSavePage(): string | undefined {
  try {
    return (JSON.parse(storageGet(SAVE_KEY) ?? 'null') as { page?: string } | null)?.page;
  } catch {
    return undefined;
  }
}

/** Loads the save (or starts a new game) and starts the clock. */
export function start(): void {
  configHash = engine.resolveConfig(baselineConfig).hash;
  store.configHash = configHash;
  void playlog.start();
  playlog.locate(() => ({
    tick: store.view?.tick ?? 0,
    run: store.view?.run ?? 0,
    day: store.view?.day ?? 0,
    speed: store.speed,
  }));
  const loaded = loadSave(engine.rulesRevision(), configHash);
  let how = 'new';
  if (loaded && 'save' in loaded) {
    try {
      const s = loaded.save;
      const fast = engine.view(s.state).fast_speeds; // throws if the engine can't read it
      game ={ state: s.state, seed: s.seed, scenario: s.scenario, actions: s.actions, careerId: s.careerId ?? '' };
      // A save from before play logs: its log starts now, carrying the actions so far.
      const fresh = !game.careerId;
      if (fresh) game.careerId = openLog(game.actions, s.humanFrom);
      else playlog.open(game.careerId, null);
      // A save from before play records (or a new log) starts its record now, mid-career.
      startRecorder(fresh ? null : (s.record ?? null), true);
      how = 'save';
      // A speed no longer offered (an older save's 2000x or 10000x debug speed) reloads as 1x;
      // 50x or 200x without Accelerated Scheduling as 10x.
      const normal = (x: number): x is Speed => (SPEEDS as readonly number[]).includes(x);
      const offered = (x: Speed) => offeredSpeed(x, fast);
      const speed = offered(normal(s.speed) ? s.speed : 1);
      clock.speed = speed;
      store.speed = speed;
      if (s.resumeSpeed && normal(s.resumeSpeed)) resumeSpeed = offered(s.resumeSpeed);
      // A story chain left mid-read shows its unread pages again, the clock held; its
      // last page resumes the speed saved with it.
      if (Array.isArray(s.storyPages) && s.storyPages.length > 0) {
        store.storyPages = s.storyPages;
        speedBeforeStory = s.speedBeforeStory !== undefined && normal(s.speedBeforeStory) ? offered(s.speedBeforeStory) : 1;
        clock.speed = 0;
        store.speed = 0;
      }
      // The events whose popup this career has shown.
      told.seenPopups.clear();
      if (Array.isArray(s.seenPopups)) for (const id of s.seenPopups) if (typeof id === 'string') told.seenPopups.add(id);
      refresh(true);
      // A run summary left open is still open.
      store.summary = s.summary ?? null;
      store.summaryBase = (store.summary && s.summaryBase) || null;
      // Behind it, the ended run's last day, as before the reload (120).
      backdropState = (store.summary && s.backdrop) || null;
      try {
        store.backdrop = backdropState ? engine.view(backdropState) : null;
        // What it lists was read before the reload, as the new run's is (`baselineRead`).
        if (store.backdrop) for (const keys of Object.values(eventItems(store.backdrop))) for (const k of keys) readItems.add(k);
      } catch {
        // An unreadable backdrop costs only the backdrop: the new run shows behind.
        backdropState = null;
        store.backdrop = null;
      }
    } catch (e) {
      clearSave();
      // `offline`: written at a later visit, so it has no place in the career's time.
      if (loaded.save.careerId) playlog.log('career_end', { reason: `save unreadable: ${e}`, offline: true }, loaded.save.careerId);
      newGame('0', null, 'save unreadable');
      setNotice(`The saved game could not be loaded (${e}), so a new game started.`);
      how = 'save unreadable';
    }
  } else {
    // A discarded save's career keeps its log, closed.
    if (loaded?.careerId) playlog.log('career_end', { reason: loaded.discarded, offline: true }, loaded.careerId);
    newGame('0', null, loaded ? 'save discarded' : 'first visit');
    if (loaded) setNotice(loaded.discarded);
    if (loaded) how = 'save discarded';
  }
  playlog.log('session_start', {
    how,
    width: window.innerWidth,
    height: window.innerHeight,
    agent: navigator.userAgent,
  });
  checkpoint();
  sessionOpen = true;
  // Claims the career: a tab already playing it stands down (below, in that tab).
  save();
  clock.start();
  // One page plays a career at a time: when another tab of this game saves (`storage`
  // fires only in the other pages), this one stands down rather than overwrite it.
  window.addEventListener('storage', (e) => {
    if (e.key === SAVE_KEY) standDown();
  });
  // Leaving the page pauses the game (no offline progress): save what was played.
  window.addEventListener('pagehide', () => {
    if (stoodDown) return;
    clock.wake();
    checkpoint();
    // The days to here were the autoplayer's: the log hands the game back now (it comes
    // back Off).
    if (live) stopAutoplay(false);
    playlog.log('session_end');
    save();
    playlog.flushOnLeave();
  });
  // A page restored from the back/forward cache resumes where it left off.
  window.addEventListener('pageshow', (e) => {
    if (e.persisted && !stoodDown) {
      // A cached page hears no storage events: another tab may have claimed the career.
      if (readSavePage() !== playlog.pageId) {
        standDown();
        return;
      }
      clock.forgetTimeAway();
      playlog.log('session_start', { how: 'restored' });
    }
  });
  document.addEventListener('visibilitychange', () => {
    if (stoodDown) return;
    if (document.visibilityState === 'hidden') {
      checkpoint();
      playlog.log('hidden');
      save();
      void playlog.flush(true);
    } else playlog.log('visible');
  });
}
