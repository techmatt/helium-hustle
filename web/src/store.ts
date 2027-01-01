// The game in play: its state, record, clock and autosave, the latest engine view, and
// UI-only bookkeeping ("new" markers, the retirement summary, notices). Components read
// it through `useStore` and change it only through the functions here. No rules: every
// number shown comes from the engine's view, every change is an engine action.
//
// Sections (each under a `// ----` marker): the store and `useStore`; click through (the
// autoplayer's modals); "new" markers; the
// story modal (what it tells is `story.ts`'s, pure); settings; the game (`refresh`, the one
// place a new view lands, and the libraries laid over a loaded game); the startup mark;
// checkpoints (when the game takes one); the text editor's parse; ticking and saves; breaks (a `breakpoint`
// line, a failed `load`); the play log (its recorder and `openLog` are `record.ts`'s);
// actions, speed and retirement; named checkpoints; the game record and replay check; the
// Menu's checkpoints and files; the slots and the splash screen; tabs and `start` (what a page opens on). The autopilot and the live autoplayer
// are `autoplay.ts`'s (handed the store's internals by `initAutoplay`; re-exported here); what is
// unread is `events.ts`'s, and the editor's `if` history `ifHistory.ts`'s.

import { useEffect, useState } from 'preact/hooks';
import baselineConfig from '../../configs/baseline.json?raw';
import { trackKeys } from './freshKeys';
import { Clock, isSpeed, offeredSpeed, type Speed } from './clock';
import {
  engine,
  type Action,
  type Completion,
  type InstructionGroup,
  type LastRun,
  type LinesRun,
  type Loadout,
  type EndSummary,
  type Entry,
  type LineFix,
  type LineHover,
  type ParsedText,
  type ProjectDoneView,
  type Scenario,
  type SceneView,
  type SideQuestView,
  type Stamped,
  type StartRow,
  type StoryView,
  type SwarmView,
  type View,
  type WaveFight,
} from './engine';
import { baselineRead, readNow } from './events';
import { clearIfHistory, noteIfTrue } from './ifHistory';
import { calendarDateText, dateText } from './format';
import {
  PILOT_PLAYING,
  abortAutopilot,
  autoplayLeft,
  autoplayLive,
  autoplayLook,
  autoplayRan,
  clickingThrough,
  gameAtQuest,
  initAutoplay,
  pilotBusy,
  pilotRunning,
  setAutoplay,
  stopAutoplay,
} from './autoplay';
import * as libraryFolder from './libraryFolder';
import * as playlog from './playlog';
import { advance, logRecord, observe, openLog, recorderJson, startRecorder, type LogGame } from './record';
import { noteReload } from './reloadLog';
import {
  activeSlot,
  asideWhere,
  downloadText,
  dropOldestCheckpoint,
  gameActionsInUse,
  isMode,
  isSlotKey,
  lastSlot,
  loadSave,
  peekSlot,
  replaceSlots,
  setActiveSlot,
  tabSlot,
  setAside,
  slotEmpty,
  spareKeys,
  storageGet,
  storageKeys,
  storageRemove,
  storageSet,
  useGameActions,
  writeLoadedSave,
  writeSave,
  type Checkpoint,
  type CheckpointRef,
  type Mode,
  type Save,
} from './save';
import { gameActions, isPaged } from './gameActions';
import { memoryDb, openIndexedDb, type SaveDb } from './savedb';
import {
  BREAK_ON_LOAD_KEY,
  CHEATS_KEY,
  CLAIM_KEY,
  HIDE_SEEN_POPUPS_KEY,
  LIBRARY_KEY,
  NOT_SETTINGS,
  OPENING_KEY,
  SKIP_SPLASH_KEY,
  SLOTS,
  SPEED_AFTER_RETIREMENT_KEY,
  STARTUP_KEY,
  STORAGE_PREFIX,
  TALENTS_KEY,
  UNCLEARED_KEY,
  refusedKey,
  slotKey,
  type Slot,
} from './storageKeys';
import { linesKey } from './ui/programEdit';
import { markAfterChange, markAfterImport, markText, newRunSpeedOf, readAfterRetirement, readMark, type AfterRetirement } from './startupMark';
import {
  AUTOSAVE_MS,
  LIBRARIES_FORMAT,
  autosave,
  capture,
  clashes,
  clearSlot,
  dateStamp,
  dropActions,
  initSaves,
  leaveTo,
  markOf,
  mergeByName,
  rowId,
  savesView,
  storeIdle,
  type LibrariesFile,
  type StartRow as StartRowOf,
} from './saves';
import { checkpointsRead, fetchCheckpoint, loadIndex, savedCheckpoints, type SavedCheckpoint } from './checkpoints';
import { anyScenePages, beatPages, clearTold, eventPages, newTold, projectPages, replayPages, sideQuestPages, summaryUp, tellPages, type StoryPage } from './story';
import { panelText } from './panelText.ts';
import { saidText } from './said';
/** wasm's `advance_run` takes a u32 tick count; larger catch-ups go in chunks. */
const MAX_CHUNK = 1_000_000;
/** What a tab that stood down (another tab plays the career) says when used. */
const ANOTHER_TAB = () => panelText('notice.another_tab');
/** Autosave at most this often while ticking (and always on an action or leaving). */
const SAVE_EVERY_MS = 1000;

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
/** The saved debug checkpoint the game in hand was started from, if any (kept in its save). */
let startedFrom: CheckpointRef | null = null;
/** (399) The checkpoint the game in play was loaded from, while it is unchanged (save.ts `origin`). */
let origin: { id: string; at: number; mark: string } | null = null;

/** A run's starting values, as the career view gives them. */
export interface SummaryBase {
  starting_credits: string;
  boredom_resistance: string;
}

/** A fall (216) on screen: the battle at the arrival, then the fall's story pages, then the
 * timeline summary, then the quest it opens (609: `StoryPage.afterSummary`); the clock is held
 * throughout. `summary` is the engine's
 * `saga.last_end` (the save keeps only the phase); the screen behind it is the fallen timeline's last day
 * (`backdrop`, set where `refresh` detects a fall). */
export interface Fall {
  phase: 'battle' | 'story' | 'summary';
  summary: EndSummary;
}

/** (416) A break on a program line (`Store.programBreak`): a failed `load` line (its `reason`),
 * (441) one its tab's unsaved edits held back (`held`, its `reason`) or a `breakpoint` line
 * (`reason` null). */
export interface ProgramBreak {
  id: number;
  program: number;
  line: number;
  reason: string | null;
  held: boolean;
  entries: string;
  /** Its "Paused: …" notice, taken down when play resumes. */
  notice: string;
  /** App has opened Programs on it. */
  opened: boolean;
}

/** What the page shows: nothing yet (`boot`: it goes straight into a game, once loaded), the
 * splash screen, or the game. */
export type Screen = 'boot' | 'splash' | 'game';

export interface Store {
  /** (632) No day passes before `game`. */
  screen: Screen;
  /** A game is in hand (`view` holds one): the slot in play's. False while it loads behind the splash
   * screen, and where the slot has none. */
  loaded: boolean;
  /** `start` is done: `loaded` is the answer. */
  started: boolean;
  /** (632) The slot in play's mode. */
  mode: Mode;
  /** Settings' and the splash screen's "Skip splash screen" (per browser; off by default). */
  skipSplash: boolean;
  view: View;
  /** The game's speed: under an arrival wave's battle the clock may run slower (`clockSpeed`). */
  speed: Speed;
  /** (612) The speed an arrival wave's battle is shown at: one of `BATTLE_SPEEDS`, 1 as each starts. */
  battleSpeed: BattleSpeed;
  notice: string | null;
  /** The finished run's summary, shown until Continue (the clock is paused meanwhile). */
  summary: LastRun | null;
  /** A fall being shown (216): its battle, its story, then its timeline summary. */
  fall: Fall | null;
  /** An arrival wave Earth's fleet beat (232) being replayed. It holds no clock (338: the
   * game plays on beneath it at its own speed; its Continue, a newer wave or the run's end closes it). */
  wave: WaveFight | null;
  /** The swarm view as `wave` came (341): its battle summary's built-the-fleet lines read
   * this, not the live view, which runs on under the wave (338). Not saved: after a reload
   * they read the live view. */
  waveBehind: SwarmView | null;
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
  /** "Hide popups for events you've already seen" (Settings' checkbox; per browser). */
  hideSeenPopups: boolean;
  /** (416) Settings' "Break on load failure" (per browser; on by default). */
  breakOnLoad: boolean;
  /** (435) Settings' "Speed after retirement" (per browser; `pause` by default). */
  afterRetirement: AfterRetirement;
  /** (435) The startup program's slot as the page keeps it beside its library copy
   * (startupMark.ts): the game's own mark once Metaprogramming is researched, and while it does not the
   * mark waiting for it (the Library's row still shows it). */
  startupMark: number | null;
  /** (416) The line the game last broke on (a failed `load`, a `breakpoint`): Programs opens on
   * its tab (`id` new: App opens it once, after a space battle if one holds the screen) and,
   * while paused and the tab holds `entries` (the `linesKey` of its lines as the break found them),
   * frames it as the current line, a load's `reason` beside it. Cleared when the game plays
   * on once Programs has opened on it. */
  programBreak: ProgramBreak | null;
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
/** When the Menu's last rolling autosave was asked for (`save`). */
let lastAutosave = performance.now();
let saveFailed = false;
let configHash = '';
/** The speed the story modal's last page resumes. */
let speedBeforeStory: Speed = 1;
/** The speed last set while nothing held the clock, pause included (Click through resumes it). */
let speedBeforeHold: Speed = 1;
/** (475) A popup's Pause was pressed: once nothing holds the clock the game stays paused,
 * whichever button closes the last screen (`playOn`). */
let stayPaused = false;
/** Click through's next press, pending, and the screens held when it was set. */
let clickTimer: number | null = null;
let clickKey = '';
/** The last speed other than pause. */
let resumeSpeed: Speed = 1;
let baselineRun = '';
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
export const clock = new Clock(playDays);

export { autoplay, clickingThrough, pilotStatus, runAutopilot, setAutoplay, setAutoplayClickThrough, setAutoplayParam, stopAutopilot } from './autoplay';
initAutoplay({
  game: () => game,
  head,
  applyNow,
  save,
  refresh: (reset, playedPast) => refresh(reset, undefined, playedPast),
  checkpoint,
  currentSave,
  emit,
  stoodDown: () => stoodDown,
  held: () => held(),
  setNotice,
  setSpeed,
  questNow: () => engine.view(game.state).quest?.id ?? null,
  clock,
});

export const store: Store = {
  screen: 'boot',
  loaded: false,
  started: false,
  mode: 'programmer',
  skipSplash: storageGet(SKIP_SPLASH_KEY) === '1',
  view: undefined as unknown as View,
  speed: 1,
  battleSpeed: 1,
  notice: null,
  summary: null,
  fall: null,
  wave: null,
  waveBehind: null,
  backdrop: null,
  summaryBase: null,
  fresh: new Set(),
  storyPages: [],
  hideSeenPopups: storageGet(HIDE_SEEN_POPUPS_KEY) !== '0',
  breakOnLoad: storageGet(BREAK_ON_LOAD_KEY) !== '0',
  afterRetirement: readAfterRetirement(storageGet(SPEED_AFTER_RETIREMENT_KEY)),
  startupMark: null,
  programBreak: null,
  // On unless switched off (Matt, 289: on by default for now).
  cheatsEnabled: storageGet(CHEATS_KEY) !== '0',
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
  const drawn = store.version;
  useEffect(() => {
    const f = () => set((n) => n + 1);
    listeners.add(f);
    // 632: an effect runs a frame or more after the draw: a page with no game to load could be
    // through its whole start by then, and showed "Loading…" for good.
    if (store.version !== drawn) f();
    return () => {
      listeners.delete(f);
    };
  }, []);
  return store;
}

function emit(): void {
  store.version++;
  for (const f of listeners) f();
  scheduleClickThrough();
}

// ---- click through ---------------------------------------------------------------------
// The autoplayer's Click through (Matt, 219, message 6911): while it is on, each screen that
// holds the clock is pressed on after a moment, as its button would be, so timelines loop
// unattended: a run summary's Continue, a popup's or scene's pages, and a fall's timeline
// summary (its battle presses its own Continue once the battle is over: App's
// `ArrivalBattle`). Once nothing holds the clock, play resumes at the speed set before the
// screen (435: as a Continue by hand does while the autoplayer is on, `newRunSpeed`).

/** How long each screen stays up before it is pressed on. */
const CLICK_MS = 700;

/** What holds the clock now: a press by hand changes it, and the next press waits its
 * full moment again. */
function heldKey(): string {
  return `${store.summary ? store.summary.run : ''}:${store.storyPages.length}:${store.fall?.phase ?? ''}:${store.wave?.wave ?? ''}`;
}

function scheduleClickThrough(): void {
  const on = !stoodDown && clickingThrough() && held();
  if (on && clickTimer !== null && heldKey() === clickKey) return;
  if (clickTimer !== null) window.clearTimeout(clickTimer);
  clickTimer = null;
  if (!on) return;
  clickKey = heldKey();
  clickTimer = window.setTimeout(clickThrough, CLICK_MS);
}

function clickThrough(): void {
  clickTimer = null;
  if (stoodDown || !clickingThrough() || !held()) return;
  // A Continue's own setSpeed records its speed: the speed to resume is read first.
  const resume = speedBeforeHold;
  // 475: Pause pressed on an earlier screen stands.
  const paused = stayPaused;
  if (store.summary) continueAfterRetirement();
  else if (store.fall?.phase === 'battle') return;
  else if (summaryUp(store)) continueAfterFall();
  else if (store.storyPages.length > 0) nextStoryPage();
  if (!held() && !paused) setSpeed(resume);
}

// ---- "new" markers -------------------------------------------------------------

/** What was visible at run start (or page load) is the baseline; anything revealed
 * later this run is fresh until looked at (`freshKeys.ts`). */
function track(v: View, reset: boolean): void {
  baselineRun = trackKeys(v, reset, baselineRun, baseline, store.fresh);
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

// ---- the story modal -----------------------------------------------------------------

/** What this page session has told (`story.ts`). */
const told = newTold();

/** Tells the story (`story.ts` `tellPages`): queues the pages of a main-story transition,
 * a completed side quest or a one-off event fired. Either way an event lands in the right
 * column's Events list (`eventItems`). `ending`: a timeline has just ended. */
function tell(v: View, mode: 'load' | 'intro' | 'play', ending = false): void {
  const scenesBefore = told.scenes.size;
  const pages = tellPages(v, mode, told, { pilot: pilotRunning(), hideSeen: store.hideSeenPopups, scenes: allScenes(), ending });
  if (pages.length > 0) openStory(pages);
  // A big beat's occasion came in play (a fall, its year): kept at once, since a reload
  // counts falls afresh from the save and would never play it (215).
  if (mode === 'play' && told.scenes.size !== scenesBefore) save();
}

/** Queues modal pages, pausing the clock (the run summary, if open, already holds it). */
function openStory(pages: StoryPage[]): void {
  const first = store.storyPages.length === 0 && !store.summary && !store.fall;
  // The modal comes up under a pointer that was aiming at something else: a click just
  // after (a card's double-click, a quick next click) must not read its first page away.
  if (first) movedAt = performance.now();
  // Queued before the clock stops: setSpeed's settling wake then finds the gate shut
  // (runTicks plays nothing while pages wait), so no day passes the transition unseen.
  store.storyPages.push(...pages);
  // The ended run's last day and the new timeline are told apart: what waits for the timeline
  // summary goes after both (609).
  const waits = (p: StoryPage) => !!p.afterSummary;
  store.storyPages = [...store.storyPages.filter((p) => !waits(p)), ...store.storyPages.filter(waits)];
  if (first) speedBeforeStory = holdClock();
}

/** Stops the clock for a modal (a story chain, the run summary) and returns the speed it
 * had. Call it once the modal's gate is set: setSpeed's settling wake then plays nothing. */
function holdClock(): Speed {
  const was = store.speed;
  clock.setSpeed(0);
  store.speed = 0;
  return was;
}

/** The scenes (content): act scenes and big beats, read once. */
let scenes: SceneView[] | null = null;
export function allScenes(): SceneView[] {
  scenes ??= engine.scenes();
  return scenes;
}

/** The scene opening `act` (its band in Story plays it), if content has one. */
export function sceneForAct(act: number): SceneView | undefined {
  return allScenes().find((s) => s.act === act);
}

/** An act band's or a Scenes line's click in Story: that scene again (an act scene's
 * slides and its objective modal; a beat's slides or its modal), the clock stopped as for
 * a transition. */
export function replayScene(id: string): void {
  const s = allScenes().find((x) => x.id === id);
  if (!s) return;
  showPages(anyScenePages(s));
  // A replay ends where it was played from, not where the scene leads in play (227:
  // First Contact's replay from Story opened Space).
  if (store.storyPages.length > 0) replaying = true;
}

/** The pages showing are a replay from Story's Scenes: their end does nothing more. */
let replaying = false;

/** What a story chain's end leads to (`afterStory`), unless the chain was a replay. */
function storyEnded(id: string): void {
  if (replaying) replaying = false;
  else afterStory(id);
}

/** The big beats this career has played (Story's Scenes, 215), in content order. */
export function playedBeats(): SceneView[] {
  return allScenes().filter((s) => s.trigger && told.scenes.has(s.id));
}

/** Cheats' "Play scene" (215): a big beat played now, whatever its trigger; it counts as
 * played, so it shows in Story's Scenes. A display cheat: no engine action, nothing in the
 * replay, the game not marked cheated. */
export function playBeat(id: string): void {
  const s = allScenes().find((x) => x.id === id && x.trigger);
  if (!s || stoodDown || held() || pilotBusy()) return;
  told.scenes.add(s.id);
  playlog.log('debug', { what: 'play_scene', id });
  showPages(beatPages(s));
  save();
}

/** Esc on a scene's slide: skips its slides to its objective modal. */
export function skipScene(): void {
  if (stoodDown) return;
  const first = store.storyPages[0];
  if (first?.kind !== 'slide') return;
  movedAt = performance.now();
  while (store.storyPages[0]?.kind === 'slide' && store.storyPages[0].quest === first.quest) store.storyPages.shift();
  playlog.log('scene_skipped', { id: first.quest });
  if (pagesDone()) {
    storyDone();
    storyEnded(first.quest);
    return;
  }
  emit();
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
  if (stoodDown || held() || pilotBusy() || pages.length === 0) return;
  movedAt = performance.now();
  openStory(pages);
  emit();
}

/** An Events or Activity section seen (`events.ts`): marks `keys` read. */
export function markRead(keys: string[]): void {
  if (readNow(store.view, keys)) emit();
}

/** An Events entry's click: that one-off event's popup again. */
export function replayEvent(e: StoryView): void {
  showPages(eventPages(e));
}

/** An Events project line's click: that completion's popup again. */
export function replayProject(p: ProjectDoneView): void {
  showPages(projectPages(p));
}

/** An open side quest's click (the right column): its intro popup, its story with its
 * goal (its reward shows in the cell's hover and on its completion). */
export function showSideQuest(q: SideQuestView): void {
  showPages(sideQuestPages(q));
}

/** (475, Matt) Whether a popup's button would, once every screen due is closed, play the game
 * on: only then does the popup offer Pause beside it. */
export function pauseOffered(): boolean {
  if (stayPaused || !held()) return false;
  // A summary's or a fall's last button starts a new run.
  return (store.summary || store.fall ? newRunSpeed() : speedBeforeStory) !== 0;
}

/** The last screen holding the clock closed: play on at `sp`, or stay paused if Pause was
 * pressed on it or one before it (475). `resumeSpeed` is left alone, so playing on by hand
 * goes back to the speed held before the popup. */
function playOn(sp: Speed): void {
  const paused = stayPaused;
  stayPaused = false;
  setSpeed(paused ? 0 : sp);
}

/** The story modal's button: the next page, or after the last, play on at the speed
 * before it. `pause` (475): its Pause, the same but the game stays paused. */
export function nextStoryPage(pause = false): void {
  if (stoodDown) return;
  if (pause) stayPaused = true;
  movedAt = performance.now();
  const p = store.storyPages.shift();
  if (p && pagesDone(p)) {
    playlog.log('story_read', { id: p.quest });
    storyDone();
    storyEnded(p.follows ?? p.quest);
    return;
  }
  // Kept at once: a reload under the next popup still ends paused.
  if (pause) save();
  emit();
}

/** What App does when a story chain ends on a quest's or scene's page (its id): First
 * Contact's slides open the Space screen (225). App registers it. */
let afterStory: (id: string) => void = () => {};

export function setAfterStory(f: (id: string) => void): void {
  afterStory = f;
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

// ---- settings (per browser) -----------------------------------------------------------

/** Settings' "Hide popups for events you've already seen" (remembered per browser). */
export function setHideSeenPopups(on: boolean): void {
  store.hideSeenPopups = on;
  storageSet(HIDE_SEEN_POPUPS_KEY, on ? '1' : '0');
  emit();
}

/** (416) Settings' "Break on load failure" (remembered per browser). */
export function setBreakOnLoad(on: boolean): void {
  store.breakOnLoad = on;
  storageSet(BREAK_ON_LOAD_KEY, on ? '1' : '0');
  emit();
}

/** (435) Settings' "Speed after retirement" (remembered per browser). */
export function setAfterRetirement(choice: AfterRetirement): void {
  store.afterRetirement = choice;
  storageSet(SPEED_AFTER_RETIREMENT_KEY, String(choice));
  emit();
}

/** (435) The speed a new run starts at (a retirement, a fall or a won timeline, Act 1's
 * end): Settings' "Speed after retirement". The live autoplayer keeps the speed it had. */
function newRunSpeed(): Speed {
  const v = store.view;
  return newRunSpeedOf(autoplayLive() ? 'keep' : store.afterRetirement, speedBeforeHold, v.game_speeds, (s) => offeredSpeed(v, s));
}

export function setCheatsEnabled(on: boolean): void {
  // Its toolbar goes with the cheats: so does the autoplayer (Off, as its button would).
  if (!on) setAutoplay(false);
  playlog.log('debug', { what: 'cheats', on });
  store.cheatsEnabled = on;
  storageSet(CHEATS_KEY, on ? '1' : '0');
  emit();
}

// ---- the game ------------------------------------------------------------------

/** Bumped each time the game in play is replaced (a new game, a save loaded): display
 * memory kept per run (the Buildings rows' packing) starts again. */
export let gameEpoch = 0;

/** One library kept in browser storage (`key`, its text `stored`) laid over the game's own by one
 * action, logged and replayed as any. Refused, or unreadable (another build's lines, say): the game's
 * own stands, and the stored one is kept aside, never lost. */
function layStored(v: View, key: string, stored: string, action: (parsed: any) => Action): { v: View; refused: boolean } {
  const notice = store.notice;
  let ok = false;
  try {
    ok = applyNow(action(JSON.parse(stored)), v.run, null);
  } catch {
    // Unreadable storage: as a refusal.
  }
  if (!ok) {
    store.notice = notice;
    storageSet(refusedKey(key), stored);
    return { v, refused: true };
  }
  const laid = engine.view(game.state);
  save();
  return { v: laid, refused: false };
}

/** 344 (Matt, Dec 12; for now, a debugging special case): the program library lives in
 * browser storage too and carries across games. A game just started or loaded (`reset`) takes the
 * stored library; every later change to the game's library is copied back to storage. 360: the
 * Talents library likewise. Returns the view after it. */
function layLibraries(v: View, reset: boolean): View {
  const stored = storageGet(LIBRARY_KEY);
  let refused = false;
  // 446: the game's own startup program, followed by name where the stored library is laid
  // over it (its slot may hold another program there).
  const marked = v.startup === null ? undefined : v.library[v.startup]?.name;
  if (reset && stored !== null && stored !== JSON.stringify(v.library)) {
    ({ v, refused } = layStored(v, LIBRARY_KEY, stored, (library) => ({ type: 'import_library', library })));
  }
  // 435: the startup mark is the library's, kept beside it: read against the stored
  // library, before the copy below replaces it.
  const own = marked === undefined ? -1 : v.library.findIndex((l) => l.name === marked);
  v = keepStartupMark(v, reset, refused ? null : stored, refused, own < 0 ? null : own);
  // 476: a "New game from…" start opens with the marked program in Program A.
  if (startupDue) {
    startupDue = false;
    if (store.startupMark !== null && applyNow({ type: 'load_loadout', loadout: store.startupMark, program: 0 }, v.run, 'load')) {
      v = engine.view(game.state);
      save();
    }
  }
  const after = JSON.stringify(v.library);
  if (after !== stored) storageSet(LIBRARY_KEY, after);
  const storedTalents = storageGet(TALENTS_KEY);
  if (reset && storedTalents !== null && storedTalents !== JSON.stringify(v.talents)) {
    ({ v } = layStored(v, TALENTS_KEY, storedTalents, (talents) => ({ type: 'import_talents', talents })));
  }
  const talentsNow = JSON.stringify(v.talents);
  if (talentsNow !== storedTalents) storageSet(TALENTS_KEY, talentsNow);
  // 621: and to their files on disk.
  libraryFolder.sync('programs', after, v.library, (l) => engine.programText(l.entries));
  libraryFolder.sync('talents', talentsNow, v.talents, talentFile);
  return v;
}

/** (621) One talent setup as an Export libraries file, a line a field. */
function talentFile(t: View['talents'][number]): string {
  const file: LibrariesFile = { format: LIBRARIES_FORMAT, rules_revision: engine.rulesRevision(), programs: [], talents: [t] };
  return `${JSON.stringify(file, null, 2)}\n`;
}

/** (621) Tells the folder on disk of a saved program or talent setup about to be renamed or deleted:
 * what to call once it is. Every other change it reads off the library itself. */
function folderNote(a: Action): (() => void) | null {
  const program = a.type === 'rename_loadout' || a.type === 'delete_loadout' ? store.view.library[Number(a.loadout)] : undefined;
  if (program) {
    const was = { name: program.name, text: engine.programText(program.entries) };
    return () => libraryFolder.note('programs', a.type === 'delete_loadout' ? 'delete' : 'rename', Number(a.loadout), was);
  }
  const setup = a.type === 'rename_talents' || a.type === 'delete_talents' ? store.view.talents[Number(a.setup)] : undefined;
  if (setup) {
    const was = { name: setup.name, text: talentFile(setup) };
    return () => libraryFolder.note('talents', a.type === 'delete_talents' ? 'delete' : 'rename', Number(a.setup), was);
  }
  return null;
}

/** `playedPast`: the autopilot stopped here, days after what its last steps opened. */
function refresh(reset = false, story: 'load' | 'intro' | 'play' = reset ? 'load' : 'play', playedPast = false): void {
  const before = store.view?.run;
  const endedBefore = store.view?.saga.ended;
  const lastRunBefore = store.view ? JSON.stringify(store.view.last_run ?? null) : undefined;
  const wavesBefore = store.view ? (store.view.swarm?.battle.fights.length ?? 0) : undefined;
  const flightsBefore = store.view ? (store.view.swarm?.waves ?? 0) : undefined;
  // 416: a game loaded or begun breaks afresh.
  if (reset) {
    broken.clear();
    heldBroken.clear();
    store.programBreak = null;
  }
  let v = engine.view(game.state);
  if (!stoodDown && !pilotRunning()) v = layLibraries(v, reset);
  store.view = v;
  forgetHeld(v);
  // Only the redraw after ticks has lines run; after an action or a load the queues may differ.
  store.lines = ranLines;
  if (ranLines) noteIfTrue(v, ranLines);
  ranLines = null;
  store.seed = game.seed;
  store.scenario = game.scenario;
  store.actionCount = game.actions.length;
  let justEnded: View | null = null;
  let act1End = false;
  // A run retired on the tick a fall came (a forced retirement whose gap stopped on the
  // arrival's eve, 227): the new timeline starts at run 1, but the engine keeps the run's
  // record through the fall, so its summary shows first, the fall after its Continue (234).
  const fellRetired =
    endedBefore !== undefined && v.saga.ended > endedBefore && lastRunBefore !== undefined && JSON.stringify(v.last_run ?? null) !== lastRunBefore;
  if (before !== undefined && v.run > before && v.last_run?.act1_end && !reset) {
    // Act 1's end (288): the Telescope's completion retired the run. The act scene tells it
    // (its retirement slide), so no run summary: the ended run's last day is told first
    // (the Telescope's payoff), then the scene; its pages hold the clock (`openStory`).
    // Behind them the screen keeps the ended run's last day, as a run summary does (297:
    // the wiped base of 2120, Run 2 showed); `storyDone` lets the new run show.
    backdropState = endedState;
    store.backdrop = endedState ? engine.view(endedState) : null;
    justEnded = store.backdrop;
    act1End = true;
    playlog.log('retirement', { ended: v.last_run.run, forced: v.last_run.forced, days: v.last_run.days, act1_end: true });
    checkpoint();
    save();
  } else if (before !== undefined && (v.run > before || fellRetired) && v.last_run && !reset) {
    // A run just ended: show its summary with the clock stopped; Continue starts the new
    // run at Settings' "Speed after retirement" (435; 1x before, Matt, 117).
    store.summary = v.last_run;
    // A beaten wave still open as the run ended closes with it (341: the clock runs under a
    // wave since 338, and after the summary's Continue the old wave replayed from its start).
    store.wave = null;
    store.waveBehind = null;
    // It comes up under a pointer aiming at something else: its Continue ignores a click
    // for a moment (227).
    movedAt = performance.now();
    backdropState = endedState;
    store.backdrop = endedState ? engine.view(endedState) : null;
    justEnded = store.backdrop;
    const c = store.backdrop?.career;
    store.summaryBase = c
      ? { starting_credits: c.starting_credits, boredom_resistance: c.boredom_resistance }
      : null;
    holdClock();
    playlog.log('retirement', { ended: v.last_run.run, forced: v.last_run.forced, days: v.last_run.days });
    checkpoint();
    save();
  }
  if (endedBefore !== undefined && v.saga.ended > endedBefore && v.saga.last_end && !reset && !pilotRunning()) {
    // A fall (216): the battle at the arrival takes over, then the fall's story, then the
    // timeline summary; the clock is held throughout and Continue starts the new timeline's
    // first run at Settings' "Speed after retirement" (435).
    store.fall = { phase: v.saga.last_end.end.battles.length > 0 ? 'battle' : 'summary', summary: v.saga.last_end };
    store.battleSpeed = 1;
    store.wave = null;
    // Behind its battle and story the screen keeps the fallen timeline's last day, as a run
    // summary keeps its run's (252: the new timeline's first day showed under the fight).
    // A run retired on the fall's tick has set it already.
    if (!store.backdrop && endedState) {
      backdropState = endedState;
      store.backdrop = engine.view(endedState);
    }
    movedAt = performance.now();
    holdClock();
    playlog.log('fall', { timeline: v.saga.last_end.end.number, year: v.saga.last_end.end.year, outcome: v.saga.last_end.end.outcome });
    save();
  }
  const fights = v.swarm?.battle.fights ?? [];
  if (wavesBefore !== undefined && v.saga.ended === endedBefore && fights.length > wavesBefore && !reset && !pilotRunning()) {
    // An arrival wave beaten (232): its battle takes over the Space screen while the
    // calendar plays on (338); a wave still showing gives way to the new one.
    store.wave = fights[fights.length - 1];
    store.battleSpeed = 1;
    store.waveBehind = v.swarm ?? null;
    movedAt = performance.now();
    playlog.log('arrival_wave', { wave: store.wave.wave, outcome: store.wave.outcome });
    save();
  }
  // The ended run's last day first: an event that fired in the wake that retired the run
  // is in its view, not the new run's, and still pops up (behind the summary).
  const ended = justEnded;
  endedState = null;
  track(v, reset);
  if (reset) baselineRead(v);
  const ending = endedBefore !== undefined && v.saga.ended > endedBefore && !reset;
  if (ended) tell(ended, story, ending);
  tell(v, story, ending);
  if (act1End && store.storyPages.length === 0) {
    // No page queued (the autopilot tells none): nothing for the ended run to stand behind,
    // and `storyDone`, which would clear it, never comes.
    backdropState = null;
    store.backdrop = null;
  }
  // 355 (Matt): the game drops to 1x at the career's first scouts (timeline 1's first
  // flight, after First Contact's slides), so the moment plays at a readable speed. Later
  // flights leave the speed alone; the player can speed up again at once. Under each
  // timeline's first wave the clock runs at 1x too, until its battle is left (`clockSpeed`).
  const firstFlight = flightsBefore === 0 && (v.swarm?.waves ?? 0) > 0 && v.saga.timeline?.number === 1;
  if (firstFlight && !reset && !pilotRunning() && !clickingThrough()) slowToOne();
  // Put, not `setSpeed`: that would play days owed in the middle of this refresh.
  putSpeed(store.speed);
  if (act1End && !pilotRunning()) {
    // A new run starts at Settings' "Speed after retirement" (435; 1x before, Matt, 117),
    // Act 1's end too (292: the scene's last page played Act 2's first run on at Act 1's
    // speed).
    const sp = newRunSpeed();
    if (store.storyPages.length > 0) speedBeforeStory = sp;
    else setSpeed(sp);
  }
  // 632: a new run's first day, a new timeline's, and a main quest's opening are checkpoints.
  // After the story is told, so what it showed is seen. Told from the run last seen in this
  // game, not from the view before: the autopilot's redraws are resets too.
  const run = `${timelineOf(v)}:${v.run}`;
  const quest = v.quest?.id ?? null;
  if (seenRun !== null && !stoodDown) {
    if (run !== seenRun) captureRun(v);
    // The autopilot's redraws come days after a quest opened.
    if (quest !== seenQuest && !playedPast && !pilotRunning()) captureQuest(v);
  }
  seenRun = run;
  seenQuest = quest;
  emit();
}

// ---- the startup mark (435) ----------------------------------------------------------------
// The startup program is the Program library's, not a save's (Matt, Dec 21): the one chosen
// last stays the startup program across every load. The engine still holds the mark in the
// career's state (`Career.startup`: a run's start reads it there); the page keeps the slot
// beside its library copy (`STARTUP_KEY`) and, as it lays the library over a game just
// loaded, puts the mark back with one `set_startup`. A game with no Metaprogramming takes none
// (the engine refuses it): the mark waits, moved with the library by the page
// (startupMark.ts `markAfterChange`), and is put back once it is researched. In a game with
// Metaprogramming every change to its mark is copied to storage at once, as the library's are.

/** The game in hand has not been given the stored mark yet (a game just loaded, or one
 * with no Metaprogramming so far). */
let markOwed = false;

/** `refresh`'s step for the mark. `library`: the stored library the stored mark was kept
 * with (null: none, or this game refused it, `refused`); `own`: where the game's own marked
 * program is in the library now (446). Returns the view, read again if the mark was put back. */
function keepStartupMark(v: View, reset: boolean, library: string | null, refused: boolean, own: number | null): View {
  if (reset) markOwed = true;
  if (refused) {
    // The mark kept with the refused library goes aside with it, never lost.
    const old = storageGet(STARTUP_KEY);
    if (old !== null) storageSet(refusedKey(STARTUP_KEY), old);
  }
  const text = refused ? null : storageGet(STARTUP_KEY);
  let mark: number | null;
  if (text === null) {
    // Never stored (a first visit since 435), or a stored library this game refused: the
    // game's own mark is the player's. A game with no Metaprogramming has none to take, and
    // none is stored: the next game that has one gives it.
    mark = reset ? own : v.startup;
    markOwed = !v.meta_open;
    if (!v.meta_open) {
      if (refused) storageRemove(STARTUP_KEY);
      store.startupMark = null;
      return v;
    }
    if (v.startup !== mark && applyNow({ type: 'set_startup', loadout: mark }, v.run, 'load')) {
      v = engine.view(game.state);
      save();
    }
  } else {
    let was: unknown[] = v.library;
    try {
      const x: unknown = library === null ? null : JSON.parse(library);
      if (Array.isArray(x)) was = x;
    } catch {
      // Unreadable: as the game's library.
    }
    mark = readMark(text, was.length) ?? null;
    if (!v.meta_open) {
      // Waiting for Metaprogramming: the mark moves with the library, as the engine's would.
      if (library !== null && JSON.stringify(v.library) !== library) mark = markAfterChange(was, v.library, mark);
      else if (mark !== null && mark >= v.library.length) mark = null;
      markOwed = true;
    } else if (markOwed) {
      if (mark !== null && mark >= v.library.length) mark = null;
      if (v.startup !== mark) {
        const notice = store.notice;
        if (applyNow({ type: 'set_startup', loadout: mark }, v.run, 'load')) {
          v = engine.view(game.state);
          save();
        } else {
          // Refused: the game's own mark stands.
          store.notice = notice;
          mark = v.startup;
        }
      }
      markOwed = false;
    } else mark = v.startup;
  }
  if (markText(mark) !== text) storageSet(STARTUP_KEY, markText(mark));
  store.startupMark = mark;
  return v;
}

/** (476, Matt, Dec 23) The game just put in hand is a "New game from…" start (`Save.loadStartup`):
 * `refresh` loads the marked program into Program A before its first day, as the Library's
 * Load does, with Metaprogramming or without. Every other load keeps the Program A it holds. */
let startupDue = false;

/** (435) Unmarks the startup program while it waits for Metaprogramming (the Library's row): with
 * it the row sends `set_startup` instead. */
export function unmarkWaitingStartup(): void {
  if (stoodDown || store.view.meta_open) return;
  storageSet(STARTUP_KEY, markText(null));
  store.startupMark = null;
  emit();
}

// ---- checkpoints (632) --------------------------------------------------------------------
// The game makes a checkpoint of each run's first day and of the moment each main quest opens
// (saves.ts `capture` keeps them and rolls the old runs off), beside the rolling autosaves
// (`save`). `refresh` sees both; a new game's first day is both.

/** The run (`timeline:run`) and main quest of the game in hand as `refresh` last saw them
 * (`seenRun` null: a game just put in hand). */
let seenRun: string | null = null;
let seenQuest: string | null = null;

/** Which timeline a view is in: its number, 0 through Act 1 (Act 2 opens timeline 1). */
export function timelineOf(v: Pick<View, 'saga'>): number {
  return v.saga.timeline?.number ?? 0;
}

function runRow(v: View): StartRowOf {
  const timeline = timelineOf(v);
  // Act 1 is one run (288), so timeline 1 starts at the career's second.
  return { kind: 'run', timeline, run: v.run, first: v.run === (timeline === 1 ? 2 : 1) };
}

/** The game stands on a run's first day. Not once played past it (the autopilot, before a
 * redraw): that run has none. */
function captureRun(v: View): void {
  if (v.day === 0) capture(runRow(v), timelineOf(v));
}

function captureQuest(v: View): void {
  if (v.quest) capture({ kind: 'quest', quest: v.quest.id, name: v.quest.title }, timelineOf(v));
}

/** A "New game from…" start just loaded stands where a run and a quest begin, which no play here
 * reached: their checkpoints, unless the slot holds them. */
function captureStart(v: View): void {
  const held = (r: StartRowOf) => savesView.list.some((m) => m.id === rowId(activeSlot(), r));
  if (!held(runRow(v))) captureRun(v);
  if (v.quest && !held({ kind: 'quest', quest: v.quest.id, name: '' })) captureQuest(v);
}

/** Where a game stands, as a checkpoint's row reads: timeline, full date and run. */
function whenText(v: View): string {
  const t = v.saga.timeline;
  if (!v.saga.revealed || !t) return `${dateText(v.day, v.days_per_year)} · Run ${v.run}`;
  return `Timeline ${t.number} · ${calendarDateText(t.day, v.saga.start_year, v.saga.days_per_year)} · Run ${v.run}`;
}

// ---- the text editor's parse ----------------------------------------------------------

/** (524) No program tab: a line read alone, by the game's own variables. */
export const NO_TAB = 0xffffffff;

/** The engine's parse of a text-editor draft of program `program`, against the game in play
 * (what is unlocked this run). Throws the engine's error. */
export function parseProgramText(text: string, program: number): ParsedText {
  return engine.parseProgramText(game.state, text, program);
}

/** The text editor's instruction panel against the game in play. */
export function programInstructions(text: string, cursor: number, program: number): InstructionGroup[] {
  return engine.programInstructions(game.state, text, cursor, program);
}

/** (461) The Text mode's gray completion against the game in play. */
export function programComplete(text: string, line: number, program: number): Completion | null {
  return engine.programComplete(game.state, text, line, program);
}

/** (615) A Text draft's click-to-fixes, against the game in play. */
export function programFixes(text: string, program: number): LineFix[] {
  return engine.programFixes(game.state, text, program);
}

/** (620) Plays the days owed now, for what is read off the game just before an `act`: none pass between. */
export function settleClock(): void {
  if (!stoodDown && !held() && !pilotBusy()) clock.wake();
}

/** (620) A Text draft's text after `rename`, asked before it is applied: null where it changes nothing. */
export function renamedDraft(rename: Action, text: string): string | null {
  return engine.renamedDraft(game.state, rename, text);
}

/** (512) The hovers on one line of a Text draft, against the game in play. */
export function draftLineHovers(text: string, line: number, program: number): LineHover[] {
  return engine.draftLineHovers(game.state, text, line, program);
}

/** (512) The hovers on one line of a program as it stands. */
export function programLineHovers(program: number, line: number): LineHover[] {
  return engine.programLineHovers(game.state, program, line);
}

// ---- ticking and saves ----------------------------------------------------------------

/** The clock's days (`runTicks`). */
function playDays(ticks: number): void {
  playSafely(() => runTicks(ticks));
}

/** Plays days by `run`. When a bug stops the engine (612: a battle that never ends; the
 * view of the day before plays it too), the game goes back to the last day shown, paused, and
 * says why: false. */
function playSafely(run: () => void): boolean {
  const shown = game.state;
  const acted = game.actions.length;
  // One already caught elsewhere (the recorder's) is not this run's.
  engine.lastPanic();
  try {
    run();
    return true;
  } catch (e) {
    const why = engine.lastPanic();
    if (!why) throw e;
    console.error(why, e);
    game.state = shown;
    // The autoplayer's actions on the days taken back.
    game.actions.length = acted;
    putSpeed(0);
    store.notice = panelText('notice.engine_stopped', { why: why.slice(0, 200) });
    save();
    emit();
    return false;
  }
}

/** Plays `ticks` days, stopping after a forced retirement, and (the clock's wakes, not a
 * jump: `toQuest`) after a quest change, so its story modal holds the clock on the day it
 * came; the wake's other days are not played. */
function runTicks(ticks: number, toQuest = true): void {
  if (held()) return;
  const run = store.view.run;
  // A fall (216) starts a new timeline at run 1: it stops a jump as a retirement does.
  const ended = store.view.saga.ended;
  const fell = () => (head().saga?.ended ?? 0) !== ended;
  // An arrival wave fought (232) stops it too: its battle takes over on its day.
  const fights = () => head().saga?.timeline?.battle?.fights?.length ?? 0;
  const fought = fights();
  const waved = () => fights() !== fought;
  let lines: LinesRun | null = null;
  // 359: the speed a `set speed` line asked for (0: pause), taken once the days stop.
  let asked: number | undefined;
  // 416: a `breakpoint` line, and a failed or (441) held back `load` line (Settings' switch), break
  // the game: the clock's wakes only, never a jump or the autopilot (the autoplayer's play still breaks).
  const watching = toQuest && !stoodDown;
  let broke: { at: [number, number]; reason: string | null; held?: boolean; gone?: boolean } | null = null;
  while (ticks > 0) {
    // The autoplayer's look falls due before the next tick: it acts, then the days go on
    // (a retirement it chose stops them: the summary holds the clock).
    // In a jump (not `toQuest`), only a retirement it chose stops the days: a popup its
    // actions opened shows after, as a jump's quest changes do (165: the jump stopped at the
    // first one, short of its days, unsaid).
    const due = autoplayLeft();
    if (due !== null && due <= 0 && autoplayLook() && (toQuest || head().career.run_number !== run)) {
      // What its actions opened (a popup, the run summary) shows on the day it came, and
      // holds the clock as a click's would.
      ranLines = lines;
      lines = null;
      refresh();
      if (head().career.run_number !== run || held()) {
        save();
        return;
      }
    }
    const n = Math.min(ticks, MAX_CHUNK, autoplayLeft() ?? MAX_CHUNK);
    const pre = game.state;
    const r = advance(pre, n, watching && !pilotRunning() ? breakWatch() : '');
    game.state = r.state;
    if (r.record) logRecord(r.record);
    // A forced retirement wakes the autoplayer at the new run's first look.
    if (autoplayLive()) autoplayRan(r.ran, r.stopped && head().career.run_number !== run);
    lines = r.lines; // the last chunk's (a later one supersedes)
    ticks -= r.ran;
    // The run ended on this chunk's last tick (nothing changed before it, or the chunk
    // would have stopped there): its last day's state, again, for the summary's backdrop.
    // A fall restarts at run 1: run 1 retired into it changes no run number (234).
    if (r.stopped && (head().career.run_number !== run || fell())) endedState = r.ran > 1 ? engine.advanceRun(pre, r.ran - 1).state : pre;
    // 359: the speed a `set speed` line asked for that day, unless it is the one playing. A jump
    // and the autopilot play on past it, and a run that ended that day takes its own speed.
    // 446: read before the day's other stops, a break or a story page: it is the speed played
    // on at once they end.
    if (r.speed !== undefined && r.speed !== store.speed && toQuest && !pilotRunning() && head().career.run_number === run && !fell()) asked = r.speed;
    // 446: a tab loaded over after its line ran: the days still stop, with no line to frame.
    const gone = (program: number) => r.replaced?.includes(program) ?? false;
    // 416: a failed `load` line not broken on yet, or a `breakpoint` passed: the days stop on its
    // day, paused (on a day that also stops them for a quest or a wave too). A load failure
    // wins a day with both, then a held back load: they break once, a `breakpoint` every time.
    const failed = r.load_failed;
    if (failed) {
      broke = { at: [failed.program, failed.line], reason: saidText([failed.why]), gone: gone(failed.program) };
      if (!broke.gone) noteBroken(r.state, broke.at);
      break;
    }
    const heldBack = r.load_held;
    if (heldBack) {
      broke = { at: [heldBack.program, heldBack.line], reason: saidText([heldBack.why]), held: true, gone: gone(heldBack.program) };
      if (!broke.gone) noteBroken(r.state, broke.at, heldBack.tab);
      break;
    }
    if (r.break_at) {
      broke = { at: r.break_at, reason: null, gone: gone(r.break_at[0]) };
      break;
    }
    // A big beat's moment (any scene trigger's, 234) stops a jump too: its
    // slides show on its day, the jump's other days not played.
    if (r.stopped && (toQuest || head().career.run_number !== run || fell() || waved() || r.beat)) break;
    // 359: a `set speed` line ran: the days stop on its day (a pause is a breakpoint),
    // the rest of this wake's, owed at the old speed, not played.
    // The speed already playing: nothing to take, the days go on.
    if (asked !== undefined) break;
  }
  if (performance.now() - lastSave > SAVE_EVERY_MS) save();
  ranLines = lines;
  // Before the refresh: a story drop to 1x on the same day (355) still wins.
  if (asked !== undefined && !broke) programSpeed(asked);
  // 446: under a break's pause, it is the speed the player resumes at.
  else if (asked && isSpeed(store.view, asked)) resumeSpeed = asked;
  refresh();
  if (broke) breakAt(broke.at, broke.reason, broke.held, broke.gone);
}

// ---- 416: breaks: a `breakpoint` line, a failed or held back `load` line ----------------------

/** The `load` lines broken on (`program:line`), each with the run and its tab's lines then:
 * it breaks again only once its tab's lines or the run differ (or a game loads). */
const broken = new Map<string, string>();
/** (441) The same for the `load` lines broken on because unsaved edits held them back, with the
 * tab those edits are in: once it has none (`forgetHeld`), the line may break again. */
const heldBroken = new Map<string, { was: string; tab: number }>();
let breaks = 0;

/** A run and its tab `program`'s lines, as `broken` keeps them: the run number and falls,
 * then the lines' `linesKey` (blank lines aside). */
function brokenKey(run: number, ended: number, entries: Entry[] | undefined): string {
  return `${run}:${ended}|${linesKey(entries ?? [])}`;
}

type ProgramsHead = StateHead & { run: { programs: { entries: Entry[] }[] } };

/** `heldBy`: the tab whose unsaved edits held the load back (none: it failed). */
function noteBroken(state: string, [program, line]: [number, number], heldBy?: number): void {
  const g = JSON.parse(state) as ProgramsHead;
  const was = brokenKey(g.career.run_number, g.saga?.ended ?? 0, g.run.programs[program]?.entries);
  if (heldBy === undefined) broken.set(`${program}:${line}`, was);
  else heldBroken.set(`${program}:${line}`, { was, tab: heldBy });
}

/** (441) Forgets the held back lines whose tab has no unsaved edits now. At every new view, an
 * action's too: edits saved and new ones made in one pause break again. */
function forgetHeld(v: View): void {
  for (const [k, { tab }] of [...heldBroken]) {
    if (!v.programs[tab]?.unsaved) heldBroken.delete(k);
  }
}

/** `advance_run`'s watch: every `breakpoint` line, and with Settings' switch on the failed and the
 * held back `load` lines but those broken on that still stand as they were (a changed tab or
 * a new run forgets its line). */
function breakWatch(): string {
  if (!store.breakOnLoad) return JSON.stringify({ loads: null, held: [] });
  return JSON.stringify({ loads: stillBroken(broken, (was) => was), held: stillBroken(heldBroken, (x) => x.was) });
}

/** The lines broken on that still stand, read off the view (the wake's start: a tab a `load`
 * changes mid-wake is caught at the next one), so no wake parses the whole state. */
function stillBroken<T>(lines: Map<string, T>, wasOf: (x: T) => string): [number, number][] {
  if (lines.size === 0) return [];
  const v = store.view;
  const still: [number, number][] = [];
  for (const [k, x] of [...lines]) {
    const [program, line] = k.split(':').map(Number);
    if (brokenKey(v.run, v.saga.ended, v.programs[program]?.entries) === wasOf(x)) still.push([program, line]);
    else lines.delete(k);
  }
  return still;
}

/** (638) A rename (620) is no edit to the lines that load what was renamed, but it does rewrite them: call
 * this just before one, and what it returns once it is taken. The lines broken on stay so, and a
 * standing break keeps its row framed. */
export function carryBreaks(): () => void {
  // Only those that stand now: one whose tab was edited since is forgotten, as at a wake's start.
  stillBroken(broken, (was) => was);
  stillBroken(heldBroken, (x) => x.was);
  const b = store.programBreak;
  const stands = b !== null && breakLine(store, b.program) !== null;
  return () => {
    const v = store.view;
    const now = (k: string) => brokenKey(v.run, v.saga.ended, v.programs[Number(k.split(':')[0])]?.entries);
    for (const k of [...broken.keys()]) broken.set(k, now(k));
    for (const [k, x] of heldBroken) x.was = now(k);
    if (b !== null && stands && store.programBreak === b) b.entries = linesKey(v.programs[b.program]?.entries ?? []);
    emit();
  };
}

/** Breaks on line `line` of tab `program`: a `breakpoint` passed (`reason` null), or a `load`
 * line just failed, or (`heldBack`) was held back by unsaved edits (why). Pauses (as the space key does, but no player speed change: a Text
 * draft is not applied, and the hands-free marker never hears of it) and asks App to open
 * Programs on it, with the notice. A modal the day opened keeps the game paused when it
 * closes. `gone` (446): the tab was loaded over since, so no row is framed. */
function breakAt([program, line]: [number, number], reason: string | null, heldBack = false, gone = false): void {
  // The wake in progress has run its days: none more are owed at the old speed.
  clock.forgetTimeAway();
  setSpeed(0);
  if (held()) {
    speedBeforeStory = 0;
    // 435: not under a run or timeline summary: the run ended that day, its break is
    // dropped at Continue (`dropBreak`), and "Keep previous" is the speed played before.
    if (!store.summary && !store.fall) speedBeforeHold = 0;
  }
  const p = store.view.programs[program];
  const why = { reason: (reason ?? '').replace(/\.$/, '') };
  const notice = reason === null ? panelText('notice.paused_breakpoint') : heldBack ? panelText('notice.paused_load_skipped', why) : panelText('notice.paused_load_failed', why);
  store.programBreak = { id: ++breaks, program, line, reason, held: heldBack, entries: gone ? '' : linesKey(p?.entries ?? []), notice, opened: false };
  playlog.log('program_break', { program, line, reason, ...(heldBack ? { held: true } : {}) });
  setNotice(notice);
  emit();
}

/** (416) The break's line in tab `program` as the view now holds it: the row Programs frames,
 * or null (no break, another tab, playing on, or its lines changed since). */
export function breakLine(s: Store, program: number): { line: number; reason: string | null; held: boolean } | null {
  const b = s.programBreak;
  if (!b || b.program !== program || s.speed !== 0) return null;
  const p = s.view.programs[program];
  if (!p || linesKey(p.entries) !== b.entries) return null;
  return { line: b.line, reason: b.reason, held: b.held };
}

/** (441) Runs `f`, keeping a standing break's "Paused: …" notice over it: a break may move
 * Programs off a tab with a Text draft, whose lines are then applied by actions, and an
 * accepted action clears the notice line. What `f` itself says (a draft not saved) follows it. */
export function keepBreakNotice(f: () => void): void {
  const b = store.programBreak;
  if (b === null || store.notice !== b.notice) return f();
  // Taken down meanwhile, so a refusal in `f` never reads it as its own reason.
  store.notice = null;
  f();
  if (store.programBreak !== b) return;
  if (store.notice !== null) b.notice += ` ${store.notice}`;
  setNotice(b.notice);
}

/** (359) A program's `set speed` line: the clock takes its speed from the day it ran
 * (0 pauses; the player resumes by hand). The engine offers only speeds the player has. */
function programSpeed(s: number): void {
  if (!isSpeed(store.view, s)) return;
  // The wake in progress has run its days: none more are owed at the old speed.
  clock.forgetTimeAway();
  // 570: the engine ran the line, so its speed is open, though the view, from before this wake,
  // may not say so yet: its research can land in the same wake.
  playAt(s);
}

/** (632) When the game in hand was last played: now, from when the player enters it. */
let playedAt: number | undefined;
/** (632) `Save.actionsFrom` of the game in hand. */
let actionsFrom: number | undefined;

function save(): void {
  if (stoodDown || !store.loaded) return;
  lastSave = performance.now();
  if (lastSave - lastCheckpoint > CHECKPOINT_MS) checkpoint();
  if (sessionOpen) playedAt = Date.now();
  const s = currentSave();
  let failed = writeSave(s);
  // Storage full: the autosave matters more than the oldest checkpoints.
  while (failed && dropOldestCheckpoint()) failed = writeSave(s);
  // Said until a save lands again (an action's success clears the notice line, so a save
  // that fails again says it again): the game is no longer being kept.
  if (failed && (!saveFailed || store.notice === null)) store.notice = panelText('notice.autosave_failed', { why: failed });
  saveFailed = failed !== null;
  // 396: the rolling autosaves, one every while the game is played (never while the
  // autopilot plays a career to a quest: its game is not the player's yet).
  if (sessionOpen && lastSave - lastAutosave > AUTOSAVE_MS && !pilotRunning()) {
    lastAutosave = lastSave;
    void autosave();
  }
}

/** The game in hand as a save (the autosave's, and a checkpoint's). */
function currentSave(): Save {
  return {
    careerId: game.careerId,
    mode: store.mode,
    playedAt,
    revision: engine.rulesRevision(),
    configHash,
    state: game.state,
    seed: game.seed,
    scenario: game.scenario,
    actions: game.actions,
    ...(actionsFrom === undefined ? {} : { actionsFrom }),
    // An open story modal is saved with the speed its last page resumes (the clock is
    // held meanwhile), so a reload mid-chain shows its unread pages again.
    speed: store.speed,
    summary: store.summary,
    fall: store.fall && { phase: store.fall.phase },
    wave: store.wave,
    // 617: a paused battle comes back paused, the calendar under it too.
    ...(store.battleSpeed === 0 ? { battlePaused: true } : {}),
    summaryBase: store.summaryBase,
    backdrop: (held() && backdropState) || null,
    resumeSpeed,
    storyPages: store.storyPages,
    seenPopups: [...told.seenPopups],
    seenScenes: [...told.scenes],
    speedBeforeStory,
    speedBeforeHold,
    ...(stayPaused ? { stayPaused } : {}),
    record: recorderJson(),
    page: playlog.pageId,
    ...(startedFrom ? { checkpoint: startedFrom } : {}),
    ...(origin ? { origin } : {}),
  };
}

export function setNotice(text: string | null): void {
  // 398: the same notice again changes nothing, so a refusal repeated in an effect (a
  // stood-down tab's Text draft flag) never re-renders the page in a loop.
  if (store.notice === text) return;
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
  /** Absent before the swarm's reveal. */
  saga?: { ended?: number; timeline?: { battle?: { fights?: unknown[] } } | null };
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

// The play record's recorder and `openLog` are `record.ts`'s.

/** What the play log's header carries about the game in hand (`openLog`). */
function logGame(): LogGame {
  return { seed: game.seed, scenario: game.scenario, config: head().config, configHash, actionsFrom };
}

/** A `session_start` line's fields (`how`: what the session began with). */
function sessionFields(how: string): { how: string; width: number; height: number; agent: string } {
  return { how, width: window.innerWidth, height: window.innerHeight, agent: navigator.userAgent };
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

// ---- actions, speed and retirement -----------------------------------------------------

/** A new career (`why`: what started it). The career before, if any, closes its log. */
export function newGame(seed: string, scenario: Scenario | null, why = 'new game'): void {
  if (stoodDown) throw new Error(ANOTHER_TAB());
  // The new state first: a seed or scenario the engine refuses throws here, and the
  // career in play goes on untouched (its log not closed).
  const state = engine.newGame(baselineConfig, seed, scenario?.name ?? '');
  // The engine's own reading of the seed ("+5", " 5" -> "5"): the career id (a file
  // name) and the record carry that.
  seed = String((JSON.parse(state) as { seed: number | string }).seed ?? seed);
  checkpointPick++; // a saved start still loading would replace this game (478)
  abortAutopilot();
  stopAutoplay(false);
  if (game) {
    checkpoint();
    playlog.log('career_end', { reason: why });
    // 396: the game a new one replaces stays in the slot's autosaves.
    if (sessionOpen && !stoodDown) void autosave();
  }
  game = { state, seed, scenario, actions: [], careerId: '' };
  seenRun = null;
  startedFrom = null;
  origin = null;
  actionsFrom = undefined;
  gameEpoch++;
  // The `if` history was the old game's.
  clearIfHistory();
  store.view = undefined as unknown as View;
  game.careerId = openLog(logGame(), []);
  playlog.log('new_game', { why, seed, scenario: scenario?.name ?? null });
  startRecorder(game.state, null, false);
  // A career begun mid-visit starts its own session (a page load logs its own).
  if (sessionOpen) playlog.log('session_start', sessionFields('new'));
  clearSummary();
  store.storyPages = [];
  stayPaused = false;
  replaying = false;
  // The old game's fall (its battle, story or summary) goes with it (216's review), and a
  // wave's replay.
  store.fall = null;
  store.wave = null;
  putSpeed(store.speed);
  clearTold(told);
  store.loaded = true;
  save();
  refresh(true, 'intro');
  // 632: a new game's first day is its run's and its first quest's checkpoint.
  captureRun(store.view);
  captureQuest(store.view);
  // 50x and 200x each wait for a research: a new game (a debug scenario has no intro to hold
  // the clock) started at one not open plays at the fastest that is (165: it ran on at 200x
  // with no speed button lit).
  resumeSpeed = offeredSpeed(store.view, resumeSpeed);
  const sp = offeredSpeed(store.view, store.speed);
  if (store.storyPages.length === 0 && sp !== store.speed) {
    clock.setSpeed(sp);
    playlog.log('speed', { from: store.speed, speed: sp });
    store.speed = sp;
    save();
    emit();
  }
}

/** The debug "Set current quest" (Cheats on; Matt, 173): a fresh career, played on until
 * `quest` is its active main quest (`gameAtQuest`: the skilled player, then forced
 * completions past where it stalls), with a progress line while it plays. What it played
 * past pops nothing up; every act scene up to the quest's act counts as seen, so their
 * bands in Story replay them. The game is left paused. */
export function setCurrentQuest(quest: string): void {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  if (pilotRunning()) return setNotice(PILOT_PLAYING);
  // A saved checkpoint for the quest (193) loads instead: no play in the page.
  if (!checkpointsRead()) return setNotice('Set current quest: the saved checkpoints are still being read; pick again.');
  const saved = savedCheckpoints().find((c) => !c.named && c.quest === quest);
  if (saved) return loadSavedCheckpoint(saved);
  checkpointPick++; // a checkpoint still loading from an earlier pick stands down
  const title = engine.autopilotInfo().chain.find((q) => q.id === quest)?.name ?? quest;
  newCareer();
  // The new game's own scene and intro: not for a game set at a quest.
  store.storyPages = [];
  setNotice(`Set current quest: the skilled player is playing a new career to ${title}…`);
  playlog.log('debug', { what: 'set_current_quest', quest });
  gameAtQuest(quest, title, (r) => {
    if (typeof r === 'string') return setNotice(`Set current quest: not at ${title} (${r}); the game is as it was left.`);
    const act = store.view.quest?.act ?? 1;
    for (const s of allScenes()) if (s.act != null && s.act <= act) told.scenes.add(s.id);
    save();
    const days = `${r.played.toLocaleString()} days`;
    setNotice(
      r.forced.length === 0
        ? `Set current quest: at ${title}, played by the skilled player (${days}).`
        : `Set current quest: at ${title}. The skilled player played ${days} and got no further than ` +
            `${r.forced[0]}; forced complete: ${r.forced.join(', ')}.`,
    );
  });
}

/** A fresh career on a random seed. */
export function newCareer(): void {
  if (stoodDown) {
    setNotice(ANOTHER_TAB());
    return;
  }
  newGame(randomSeed(), null, 'new career');
  // A new career plays at 1x (Matt, Dec 14): its intro resumes at 1x, not the old career's speed.
  speedBeforeStory = 1;
  speedBeforeHold = 1;
  resumeSpeed = 1;
  if (store.speed > 1) {
    clock.setSpeed(1);
    playlog.log('speed', { from: store.speed, speed: 1 });
    store.speed = 1;
    emit();
  }
  // Saved either way: a reload during the intro resumes it at 1x too.
  save();
  setNotice(null);
}

/** A random game seed (the engine's u64, as text). */
function randomSeed(): string {
  const words = crypto.getRandomValues(new Uint32Array(2));
  return ((BigInt(words[0]) << 32n) | BigInt(words[1])).toString();
}

/** A slot's new game's seed (297): random; a script names its own
 * with `?seed=N` in the page's address. */
function firstSeed(): string {
  const named = new URLSearchParams(location.search).get('seed');
  return named !== null && /^\d{1,19}$/.test(named) && BigInt(named) < 2n ** 64n ? named : randomSeed();
}

/** The actions that edit the Cortex build (376: made while paused, a draft). */
const CORTEX_EDITS = new Set(['cortex_add', 'cortex_remove', 'cortex_learn', 'cortex_unlearn', 'cortex_respec', 'load_talents']);

/** Applies an engine action between ticks; returns whether it applied. */
export function act(action: Action): boolean {
  if (stoodDown) {
    setNotice(ANOTHER_TAB());
    return false;
  }
  // The run summary covers the screen: a key on a card still focused behind it must not
  // play into the new run unseen. So does the story modal.
  if (held() || pilotBusy()) {
    // A debug button pressed under one used to do nothing, silently (124): say why.
    if (action.type === 'cheat' && !pilotRunning())
      setNotice(`Cheat refused: close the ${heldBy() ?? 'popup'} first.`);
    return false;
  }
  const run = store.view.run;
  const breakBefore = store.programBreak;
  clock.wake(); // settle the ticks owed so the action lands between the right ticks
  if (store.view.run !== run) {
    // Those ticks ended the run: the click was meant for the run that is gone.
    playlog.log('refused', { action, reason: 'the run ended first' });
    setNotice(panelText('notice.run_ended'));
    return false;
  }
  // 376: a Cortex edit while the player has paused is a draft: the engine opens one first,
  // and the next day played (Resume) commits it.
  if (CORTEX_EDITS.has(action.type) && playerPaused() && store.view.cortex && !store.view.cortex.draft)
    applyNow({ type: 'cortex_draft' }, run, null);
  const tellFolder = folderNote(action);
  const ok = applyNow(action, run, null);
  if (ok) tellFolder?.();
  // 441: a break those ticks just raised keeps its "Paused: …" notice.
  if (ok) store.notice = store.programBreak && store.programBreak !== breakBefore ? store.programBreak.notice : null;
  save();
  refresh();
  return ok;
}

/** Applies an action to the game in hand and logs it (`by`: `autoplayer` for the
 * autoplayer's moves, `load` for the page's own bookkeeping at a load (398), null for the
 * player's, whose lines alone carry pacing); the one path every action takes. `run`: the
 * run before it. No save or redraw. */
function applyNow(action: Action, run: number, by: 'autoplayer' | 'load' | null): boolean {
  const before = game.state;
  try {
    game.state = engine.apply(game.state, action);
    // A retirement: the run's last state backs its summary; one by hand also wakes the
    // autoplayer at the new run's first look, as a forced one does (204: casual sat out up
    // to 110 days of the new run).
    if (head().career.run_number !== run) {
      endedState = before;
      if (by === null) autoplayRan(0, true);
    }
    const tick = head().tick;
    game.actions.push({ tick, action });
    playlog.log('action', by ? { tick, action, by } : { tick, action, ...pacing() });
    observe(game.state);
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

/** The calendar day the date lines show (null before the reveal). Behind a fall the screen
 * keeps the fallen timeline's last state, the tick before the arrival: it is dated by the
 * day the timeline ended (329; 322 read "2199, day 365" under "2200: the swarm arrives"). */
export function shownCalendarDay(s: Store): number | null {
  const t = s.view.saga.timeline;
  if (!t) return null;
  return s.fall && s.backdrop && s.view === s.backdrop ? s.fall.summary.end.days : t.day;
}

export function setSpeed(want: Speed): void {
  // 50x and 200x each wait for a research (the view's `speed_max`).
  playAt(offeredSpeed(store.view, want));
}

/** `setSpeed` at a speed known to be open. */
function playAt(s: Speed): void {
  if (stoodDown) return;
  if (s !== 0 && pilotBusy()) return;
  // Settle the ticks owed at the old speed first: they may end the run, and then the
  // summary holds the clock stopped.
  const breakBefore = store.programBreak;
  clock.wake();
  // The summary, the story modal and a fall hold the clock stopped until closed.
  if (held()) return;
  // 425: those ticks passed a `breakpoint` or failed a load: it paused the game just now
  // (`breakAt`), and that pause stands over the speed asked for.
  if (store.programBreak && store.programBreak !== breakBefore) return;
  clock.setSpeed(clockSpeed(s));
  // `speed` on a line is the speed from then on.
  if (s !== store.speed) playlog.log('speed', { from: store.speed, speed: s });
  store.speed = s;
  if (s !== 0) resumeSpeed = s;
  // 416: playing on ends a break. 425: its "Paused: …" notice goes with it, and one still
  // waiting on a space battle is dropped (Programs never opens on it mid-play, days on).
  if (s !== 0) dropBreak();
  speedBeforeHold = s;
  save();
  emit();
}

/** Down to 1x, never up (355): a pause stays paused and resumes at 1x; under a modal, the
 * speed it resumes comes down instead. */
function slowToOne(): void {
  const lower = () => {
    if (speedBeforeStory > 1) speedBeforeStory = 1;
    if (speedBeforeHold > 1) speedBeforeHold = 1;
    if (resumeSpeed > 1) resumeSpeed = 1;
  };
  lower();
  if (!held() && store.speed > 1) setSpeed(1);
  // setSpeed first settles the ticks owed at the old speed: a day it plays may open pages,
  // which hold the clock and keep the old speed to resume (setSpeed then sets nothing).
  lower();
}

/** An arrival wave being fought now (232; 250: on the Space screen): the wave beaten and
 * replayed, or a timeline's last wave before its fall or win. */
export function battleNow(s: Store): boolean {
  return !s.summary && (!!s.wave || (s.fall?.phase === 'battle' && s.fall.summary.end.battles.length > 0));
}

/** (612, Matt) The speeds a battle plays at, in the speed bar's order: they change only how the
 * fight is shown, since the engine already holds its result. */
export const BATTLE_SPEEDS = [0, 1, 3] as const;
export type BattleSpeed = (typeof BATTLE_SPEEDS)[number];

/** The speed the clock runs at for a game speed of `s` (612). The calendar plays on under a beaten
 * wave's battle (338), but stands still while the battle is paused, and goes at 1x at most under a
 * timeline's first wave (355), but for the autoplayer's Click through. The game's own speed is
 * kept, for when the battle is left. */
function clockSpeed(s: Speed): Speed {
  if (!store.wave || !battleNow(store)) return s;
  if (store.battleSpeed === 0) return 0;
  return store.wave.wave === 1 && !clickingThrough() ? Math.min(1, s) : s;
}

/** Puts the game at speed `s` without playing the days owed, which `setSpeed` settles first. */
function putSpeed(s: Speed): void {
  store.speed = s;
  clock.speed = clockSpeed(s);
}

/** The clock at the speed it should have now (`clockSpeed`), the days owed at the old one played
 * first: they may pause or hold the game, or bring the next wave. */
function syncClock(): void {
  clock.wake();
  const s = clockSpeed(store.speed);
  if (clock.speed !== s) clock.setSpeed(s);
}

/** Before a battle's Pause: what its Space key goes back to. */
let battleResume: BattleSpeed = 1;

export function setBattleSpeed(s: BattleSpeed): void {
  // A story page over the wave holds it, as it holds the game.
  if (stoodDown || (store.storyPages.length > 0 && !store.fall)) return;
  if (s === 0 && store.battleSpeed !== 0) battleResume = store.battleSpeed;
  store.battleSpeed = s;
  syncClock();
  save();
  emit();
}

export function toggleBattlePause(): void {
  setBattleSpeed(store.battleSpeed === 0 ? battleResume : 0);
}

/** The player paused the game (357): speed 0 with nothing holding the clock (a modal, a
 * fall). The Space screen's animations stand still then. */
export function playerPaused(): boolean {
  return store.speed === 0 && !held();
}

/** (391) Called before every game-speed change the player makes (a speed button or key, a
 * pause or resume), never for a program's `set speed` or the game's own: the Text
 * editor applies its draft then. */
const playerSpeedHooks = new Set<() => void>();

export function onPlayerSpeed(f: () => void): () => void {
  playerSpeedHooks.add(f);
  return () => playerSpeedHooks.delete(f);
}

/** The player picked speed `want` (a speed button or key). */
export function playerSetSpeed(want: Speed): void {
  const breakBefore = store.programBreak;
  for (const f of [...playerSpeedHooks]) f();
  // 446: applying the draft settled the owed days, and one of them broke: its pause stands
  // over the speed asked for, as in `setSpeed`.
  if (store.programBreak && store.programBreak !== breakBefore) return;
  setSpeed(want);
}

/** The player paused or resumed (the space key, a Pause button). The speed asked for is read
 * before the hooks (446): the days they settle may change the speed playing. */
export function playerTogglePause(): void {
  playerSetSpeed(store.speed === 0 ? resumeSpeed : 0);
}

/** No run summary open, nor its backdrop. */
function clearSummary(): void {
  store.summary = null;
  store.backdrop = null;
  backdropState = null;
  store.summaryBase = null;
}

/** What holds the clock, as a refusal names it: a run summary, fall or story page open (an
 * arrival wave's battle doesn't, 338); null when nothing does. */
function heldBy(): string | null {
  if (store.summary) return 'run summary';
  if (store.fall) return 'fall';
  if (store.storyPages.length > 0) return 'popup';
  return null;
}

/** Something holds the clock (`heldBy`). */
export function held(): boolean {
  return heldBy() !== null;
}

/** No page left to read now: none at all, or, in a fall, only those that wait for its timeline
 * summary (609). `read`: the page just read. */
function pagesDone(read?: StoryPage): boolean {
  if (store.storyPages.length === 0) return true;
  return !!store.fall && !!store.storyPages[0].afterSummary && !read?.afterSummary;
}

/** The last story page was read: a fall goes on to its timeline summary; otherwise play on
 * at the speed before the story. */
function storyDone(): void {
  if (store.fall) {
    if (store.fall.phase === 'story') store.fall = { ...store.fall, phase: 'summary' };
    save();
    emit();
    return;
  }
  // Act 1's end (297): the ended run's last day stood behind its pages; the new run shows.
  if (!store.summary) {
    store.backdrop = null;
    backdropState = null;
  }
  playOn(speedBeforeStory);
}

/** The battle at the arrival is over (its Continue): the fall's story pages next, then the
 * timeline summary. */
export function arrivalBattleDone(): void {
  if (stoodDown || !store.fall || store.fall.phase !== 'battle') return;
  movedAt = performance.now();
  store.fall = { ...store.fall, phase: pagesDone() ? 'summary' : 'story' };
  playlog.log('arrival_battle_done');
  save();
  emit();
}

/** An arrival wave's battle is closed (its Continue, 232): the Space screen goes back to the
 * calendar, which never stopped (338); story pages the same day queued behind it show. */
export function waveBattleDone(): void {
  if (stoodDown || !store.wave) return;
  movedAt = performance.now();
  store.wave = null;
  syncClock();
  playlog.log('arrival_wave_done');
  emit();
}

/** Closes the timeline summary: the new timeline's first run starts at Settings' "Speed
 * after retirement" (435: `newRunSpeed`), or paused by its Pause (`pause`, 475). The quest the fall
 * opened is told first (609), the clock still held. */
export function continueAfterFall(pause = false): void {
  if (stoodDown || !store.fall) return;
  if (pause) stayPaused = true;
  movedAt = performance.now();
  store.fall = null;
  store.backdrop = null;
  backdropState = null;
  playlog.log('continue_after_fall');
  dropBreak();
  const sp = newRunSpeed();
  if (held()) {
    speedBeforeStory = sp;
    save();
    emit();
    return;
  }
  playOn(sp);
}

/** Drops a standing break and its notice: when play goes on (`setSpeed`), and (435) with the
 * run that ended: the new run may start paused, and its tab (the same lines, 549) would
 * frame the old break's line. */
function dropBreak(): void {
  if (!store.programBreak) return;
  if (store.notice === store.programBreak.notice) store.notice = null;
  store.programBreak = null;
}

/** Closes the retirement summary: the new run starts at Settings' "Speed after retirement"
 * (435: paused by default, on its first day, the programs at their tops and no line run;
 * `newRunSpeed`. 1x before: Matt, 117), or paused by its Pause (`pause`, 475). */
export function continueAfterRetirement(pause = false): void {
  if (stoodDown) return;
  if (pause) stayPaused = true;
  movedAt = performance.now();
  // A run retired on the fall's tick: the fall comes next, over the same last day (252).
  const backdrop = store.fall ? [store.backdrop, backdropState] as const : null;
  clearSummary();
  if (backdrop) [store.backdrop, backdropState] = backdrop;
  playlog.log('continue');
  dropBreak();
  // A story chain that came with the retirement shows next, the clock still stopped; its
  // last page starts the new run at that speed. A fall's screens likewise.
  const sp = newRunSpeed();
  if (held()) {
    speedBeforeStory = sp;
    if (pause) save();
    emit();
    return;
  }
  playOn(sp);
}

/** `nextStart`'s last answer: the run it was for, the state it read and when. */
let starts: { run: string; state: string; at: number; rows: StartRow[] } | null = null;

/** (489) What the next run starts with if the run in `v` (the live view, or the ended run's
 * behind its summary) retired now: the Retirement panel. The engine plays a whole retirement for
 * it, which costs more than a view, so while the clock runs it is asked at most once a second. */
export function nextStart(v: View): StartRow[] {
  const ended = v === store.backdrop && backdropState !== null;
  const state = ended ? backdropState! : game.state;
  const run = `${ended}:${v.saga.ended}:${v.run}`;
  const now = performance.now();
  if (starts?.run === run && (starts.state === state || (store.speed > 0 && now - starts.at < 1000))) return starts.rows;
  starts = { run, state, at: now, rows: engine.nextStart(state) };
  return starts.rows;
}

/** Jumps ahead: a marked cheat action, then the days played as usual (stopping at a
 * retirement, not at a quest change: its modal shows after), so replay stays exact. */
export function jumpAhead(days: number): void {
  // A waiting popup, run summary or fall holds the clock: the jump would play no days (and
  // still be marked in the record), so it refuses and says why (115). The clock's due wall
  // time settles first, as it may open one.
  const refused = () => {
    const why = heldBy();
    if (why) setNotice(`Jump ahead refused: close the ${why} first.`);
    return why !== null;
  };
  if (refused()) return;
  clock.wake();
  if (refused()) return;
  if (!act({ type: 'cheat', cheat: { kind: 'jump_ahead', days } })) return;
  if (!playSafely(() => runTicks(days, false))) return;
  // The wall time the jump took to compute is no play time.
  clock.forgetTimeAway();
  // Pins the jump in the play log: its days took no real time.
  checkpoint('jump_end');
  save();
}

// ---- named checkpoints --------------------------------------------------------------

/** A checkpoint this build can load: its rules revision and config are this build's. */
export function checkpointLoads(c: Checkpoint): boolean {
  return c.save.revision === engine.rulesRevision() && c.save.configHash === configHash;
}

/** Loads a named checkpoint: the career in play closes its log, and the checkpoint's game
 * plays on under a new log (its actions so far as the header's prior actions, the human's
 * play read from where the autoplayer handed it back). The page reloads to it. */
export function loadCheckpoint(c: Checkpoint): void {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  if (!checkpointLoads(c)) {
    return setNotice(`Checkpoint "${c.name}" is from another rules revision or config: it can't load.`);
  }
  // The autopilot gives way to a checkpoint's load.
  stopAutoplay(false);
  abortAutopilot();
  void leaveTo(c.save, `checkpoint "${c.name}"`);
}

/** A saved debug checkpoint is stale: made on another rules revision or config. */
function checkpointStale(c: { rules_revision: number; config_hash: string }): boolean {
  return c.rules_revision !== engine.rulesRevision() || c.config_hash !== configHash;
}

/** Why a saved checkpoint is stale, in brackets after its name: its revision, or (same
 * revision) its config (204: "stale: rules 63" on 63); empty when it isn't. */
export function staleText(c: { rules_revision: number; config_hash: string }): string {
  if (!checkpointStale(c)) return '';
  return c.rules_revision !== engine.rulesRevision() ? ` (stale: rules ${c.rules_revision})` : ' (stale: another config)';
}

/** The latest saved-checkpoint pick (`loadSavedCheckpoint`). */
let checkpointPick = 0;

/** Loads a saved debug checkpoint (src/checkpoints.ts; Matt, 193): the career in play
 * closes its log and the checkpoint's game plays on under a new one, whose header names
 * the checkpoint and carries its actions, so the log replays from the seed. A stale one
 * (another rules revision or config) loads if the engine reads its state, as this build's
 * save; its log then does not replay. Every scene of its quest's act counts as seen. */
export function loadSavedCheckpoint(c: SavedCheckpoint): void {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  if (pilotRunning()) return setNotice(PILOT_PLAYING);
  setNotice(`Loading checkpoint "${c.name}"…`);
  // The last pick wins (204: two picks in a row loaded whichever file came first).
  const mine = ++checkpointPick;
  fetchCheckpoint(c.id).then(
    (f) => {
      if (stoodDown || mine !== checkpointPick) return;
      let act = 1;
      try {
        act = engine.view(f.state).quest?.act ?? 1; // throws if the engine can't read it
      } catch (e) {
        return setNotice(`Checkpoint "${c.name}" (rules revision ${f.rules_revision}) does not load on this build: ${e}. Regenerate: hh-sim checkpoints make.`);
      }
      void leaveTo(
        {
            revision: engine.rulesRevision(),
            configHash,
            // A stale one onto this build's config, as an older save's load does.
            state: checkpointStale(f) ? engine.rebaseConfig(f.state, baselineConfig) : f.state,
            seed: f.seed,
            scenario: null,
            actions: f.actions,
            speed: 0,
            seenScenes: allScenes().filter((s) => s.act != null && s.act <= act).map((s) => s.id),
            record: null,
            humanFrom: f.tick,
            checkpoint: { id: f.id, name: f.name, rules_revision: f.rules_revision, config_hash: f.config_hash, tick: f.tick },
            // 476: Matt's two starts; not Set current quest's checkpoints, nor a developer's.
            ...(c.named && !c.dev ? { loadStartup: true as const } : {}),
        },
        `checkpoint "${f.name}"`,
      );
    },
    (e) => setNotice(`Checkpoint "${c.name}" could not be read (${e}).`),
  );
}

/** Writes `loaded` as the save and reloads the page to it (the career in play, already
 * settled and checkpointed, closes its log); false, and the reason said, if storage would
 * not take it. Every load goes through saves.ts `leaveTo`, which calls this last and waits. */
async function reloadTo(loaded: Save, name: string): Promise<boolean> {
  // No career id: the load opens a new log for it; paused, as a load after a jump. Storage
  // full: the oldest checkpoints go first, as for the autosave (the one loading is in hand).
  // 398: its actions go to IndexedDB first, so a long game's save fits.
  loaded = { ...loaded, page: playlog.pageId, mode: store.mode, playedAt: Date.now() };
  const failed = await writeLoadedSave(loaded, dropOldestCheckpoint, () => !stoodDown);
  // The career in play goes on (165: its log was closed before a failed write).
  if (failed) {
    setNotice(panelText('notice.store_failed', { what: `Loading ${name}`, why: failed }));
    return false;
  }
  playlog.log('career_end', { reason: `loaded: ${name}` });
  playlog.log('session_end', { reason: 'loaded' });
  leavePage(`loaded ${name}`);
  return true;
}

/** This page writes nothing more over the save, closes its log and reloads; `why` is for the
 * dev server's reload log. */
function leavePage(why: string): void {
  stoodDown = true;
  clock.stop();
  playlog.flushOnLeave();
  playlog.close();
  noteReload(`the page itself: ${why}`);
  window.location.reload();
}

// ---- the game record (hh-record/1) and replay check ---------------------------------

function gameRecord() {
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
  // 632: loaded from a checkpoint, with none of the actions before it.
  if (actionsFrom !== undefined) return setNotice(`No replay check: this game's action list starts at day ${actionsFrom}, where a checkpoint was loaded.`);
  try {
    const r = engine.replay(gameRecord());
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

// ---- the Menu's checkpoints and files (396, 632) -----------------------------------------------------
// saves.ts holds the checkpoints; here is what it needs of the game in play (`savesHost`), and the
// libraries' files. The libraries are the player's, not a save's (Matt, Dec 18): the engine
// holds them in the career's state, where a program's `load` line reads them, and the copy
// in browser storage (`LIBRARY_KEY`, `TALENTS_KEY`) is laid over every game as it loads
// (`refresh`), so no load, new game or slot changes them.

/** Why this build's engine can't read `save` (another revision's, tried as it is on this
 * build's config, 290), or null. No conversion: one that doesn't read can't be loaded. */
function saveUnreadable(save: Pick<Save, 'revision' | 'configHash' | 'state'>): string | null {
  try {
    const older = save.revision !== engine.rulesRevision() || save.configHash !== configHash;
    engine.view(older ? engine.rebaseConfig(save.state, baselineConfig) : save.state);
    return null;
  } catch (e) {
    return `rules revision ${save.revision}: ${e}`;
  }
}

const savesHost = {
  slot: activeSlot,
  snapshot: (settle: boolean): Save => {
    if (settle && !stoodDown) clock.wake();
    return currentSave();
  },
  fingerprint: (state: string): string => engine.fingerprint(state),
  when: (state: string): string => whenText(engine.view(state)),
  blocked: (): string | null => (stoodDown ? ANOTHER_TAB() : pilotRunning() ? PILOT_PLAYING : null),
  unreadable: saveUnreadable,
  settle: (): void => {
    // The splash screen's Wipe everything, with no game in hand.
    if (!store.loaded) return;
    stopAutoplay(false);
    abortAutopilot();
    clock.wake();
    checkpoint();
    save();
    clock.stop();
  },
  resume: (): void => {
    if (store.screen === 'game' && !stoodDown) clock.start();
  },
  leave: reloadTo,
  otherGames: async (): Promise<{ slot: Slot; save: Save }[]> => {
    const out: { slot: Slot; save: Save }[] = [];
    for (const slot of SLOTS) {
      const s = slot === activeSlot() ? null : peekSlot(slot);
      const read = gameActionsInUse();
      if (!s || !read) continue;
      const { actionsKey: _k, actionsStored: _s, actionsTail: _t, ...rest } = s as typeof s & { actionsKey?: string; actionsStored?: number; actionsTail?: Stamped[] };
      out.push({ slot, save: { ...(rest as Save), actions: await read.read(s) } });
    }
    return out;
  },
  replaceGames: (games: { slot: Slot; save: Save }[], then: () => Promise<void>): Promise<string | null> => replaceSlots(games, () => !stoodDown, then),
  reload: (why: string, slot: Slot): void => {
    playlog.log('career_end', { reason: why });
    playlog.log('session_end', { reason: why });
    setActiveSlot(slot);
    leavePage(why);
  },
  // 435: with the startup mark (absent while none was ever stored).
  libraries: () => {
    const mark = readMark(storageGet(STARTUP_KEY), store.view.library.length);
    return { programs: store.view.library, talents: store.view.talents, ...(mark === undefined ? {} : { startup: mark }) };
  },
  settings: (): Record<string, string> => {
    const out: Record<string, string> = {};
    for (const k of storageKeys()) {
      const v = NOT_SETTINGS.has(k) ? null : storageGet(k);
      if (v !== null) out[k] = v;
    }
    return out;
  },
  restore: (settings: Record<string, string>, libraries: { programs: unknown[]; talents: unknown[]; startup?: number | null }): void => {
    for (const k of storageKeys()) if (!NOT_SETTINGS.has(k)) storageRemove(k);
    for (const [k, v] of Object.entries(settings)) if (k.startsWith(STORAGE_PREFIX) && !NOT_SETTINGS.has(k)) storageSet(k, v);
    storageSet(LIBRARY_KEY, JSON.stringify(libraries.programs));
    storageSet(TALENTS_KEY, JSON.stringify(libraries.talents));
    // 435: the backup's startup mark; with none ever stored, the game the page reloads to
    // gives its own.
    if (libraries.startup === undefined) storageRemove(STARTUP_KEY);
    else storageSet(STARTUP_KEY, markText(libraries.startup));
  },
  wipe: (): void => {
    playlog.log('career_end', { reason: 'wiped' });
    playlog.log('session_end', { reason: 'wiped' });
    // This page writes nothing more: the reload finds a first visit.
    stoodDown = true;
    for (const k of storageKeys()) storageRemove(k);
    leavePage('everything wiped');
  },
  revision: (): number => engine.rulesRevision(),
  configHash: (): string => configHash,
  notice: setNotice,
  emit,
  download: downloadText,
};

/** Export libraries: every saved program and talent setup in one file (programs name
 * talent setups and each other, so they travel together). */
export function exportLibraries(): void {
  // 435: the startup mark travels with the file, as its program's name.
  const mark = store.view.meta_open ? store.view.startup : store.startupMark;
  const marked = mark === null ? undefined : store.view.library[mark]?.name;
  const file: LibrariesFile = {
    format: LIBRARIES_FORMAT,
    rules_revision: engine.rulesRevision(),
    programs: store.view.library,
    talents: store.view.talents,
    ...(marked === undefined ? {} : { startup: marked }),
  };
  downloadText(JSON.stringify(file), `helium-hustle-libraries-${dateStamp()}.json`);
}

/** The names a libraries file shares with the libraries (Import asks once for the lot). */
export function libraryClashes(f: LibrariesFile): { programs: string[]; talents: string[] } {
  return { programs: clashes(store.view.library, f.programs), talents: clashes(store.view.talents, f.talents) };
}

/** Whether the engine takes `action` on the game in hand (tried on a copy, nothing kept). */
function engineTakes(action: Action): boolean {
  try {
    engine.apply(game.state, action);
    return true;
  } catch {
    return false;
  }
}

/** Import libraries: the file's programs and talent setups merged into the libraries by
 * name. The engine keeps a line it can't read as an `unparsed` one (hh-core `state::stored`). A new name is added; a name already held is replaced (`overwrite`) or left. Says
 * what it did in the notice line. */
export function importLibraries(f: LibrariesFile, overwrite: boolean): void {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  const why = heldBy();
  if (why || pilotBusy()) return setNotice(panelText('notice.libraries_close', { why: why ?? 'autopilot' }));
  const readPrograms = (f.programs as Loadout[]).filter((p) => engineTakes({ type: 'import_library', library: [p] }));
  const talents = f.talents.filter((t) => engineTakes({ type: 'import_talents', talents: [t] } as Action));
  const before = store.view;
  const held = libraryClashes({ ...f, programs: readPrograms, talents });
  const refused = f.programs.length - readPrograms.length + (f.talents.length - talents.length);
  // Talent setups first: a program's `load talents` line names one.
  const merged = mergeByName(before.library, readPrograms, overwrite);
  const ok =
    act({ type: 'import_talents', talents: mergeByName(before.talents, talents, overwrite) } as Action) &&
    act({ type: 'import_library', library: merged });
  if (!ok) return;
  // 435: the file's startup mark moves the mark only onto a program this import added or
  // wrote over; otherwise the mark stays where it is.
  const mark = markAfterImport(f.startup, readPrograms, held.programs, overwrite, merged);
  if (mark !== undefined && mark !== store.startupMark) {
    if (store.view.meta_open) act({ type: 'set_startup', loadout: mark });
    else {
      storageSet(STARTUP_KEY, markText(mark));
      store.startupMark = mark;
    }
  }
  const clashed = held.programs.length + held.talents.length;
  const added = new Set(readPrograms.map((p) => p.name)).size + new Set(talents.map((t) => t.name)).size - clashed;
  setNotice(
    panelText('notice.libraries_added', { count: added, entries: added === 1 ? 'entry' : 'entries' }) +
      (clashed === 0 ? '' : overwrite ? panelText('notice.libraries_overwritten', { count: clashed }) : panelText('notice.libraries_skipped', { count: clashed })) +
      (refused > 0 ? panelText('notice.libraries_left_out', { refused }) : '') +
      '.',
  );
}

// ---- the slots and the splash screen (632) -------------------------------------------------
// A visit opens on the splash screen (ui/Splash.tsx), the slot last played loaded behind it, its
// clock not started. A reload of the page goes straight back into the game: the player's refresh,
// and every one the page asks for itself (a load, a slot switched to). A page plays one slot, so
// every way to another slot is a reload.

/** What the page opens on after a reload it asks for itself (`OPENING_KEY`). */
type Opening = { screen: 'title' } | { newGame: Slot; mode: Mode };

function openNext(o: Opening): boolean {
  try {
    sessionStorage.setItem(OPENING_KEY, JSON.stringify(o));
    return true;
  } catch {
    return false;
  }
}

/** The opening asked for, read once. */
function takeOpening(): Opening | null {
  try {
    const raw = sessionStorage.getItem(OPENING_KEY);
    sessionStorage.removeItem(OPENING_KEY);
    const o = JSON.parse(raw ?? 'null') as (Partial<Record<'screen', string>> & { newGame?: Slot; mode?: unknown }) | null;
    if (o?.screen === 'title') return { screen: 'title' };
    if (o && o.newGame !== undefined && SLOTS.includes(o.newGame) && isMode(o.mode)) return { newGame: o.newGame, mode: o.mode };
  } catch {
    // No session storage: a plain visit.
  }
  return null;
}

/** The page was reloaded, by the player or by itself; a visit, a link and a restored tab are not. */
function reloaded(): boolean {
  const nav = performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming | undefined;
  return nav?.type === 'reload';
}

/** A browser script's page (web/scripts/cdp.mjs `launch`): never the splash screen, and a new game
 * where there is none. */
const scripted = (): boolean => (window as unknown as { hhStraight?: boolean }).hhStraight === true;

export function setSkipSplash(on: boolean): void {
  store.skipSplash = on;
  storageSet(SKIP_SPLASH_KEY, on ? '1' : '0');
  emit();
}

/** A slot as the splash screen shows it. */
export interface SlotView {
  slot: Slot;
  /** It holds no game: New game. */
  empty: boolean;
  mode: Mode;
  /** Where its game stands ("Timeline 2, 2164 · Run 5"); null: this build can't read it. */
  progress: string | null;
  playedAt: number | null;
}

/** Each slot's line, kept while what it was read from stands (a view plays a day on a copy). */
const progressOf = new Map<Slot, { state: string; text: string | null }>();

export function slotsView(): SlotView[] {
  return SLOTS.map((slot) => {
    const s = peekSlot(slot);
    if (!s) return { slot, empty: slotEmpty(slot), mode: 'programmer', progress: null, playedAt: null };
    let line = progressOf.get(slot);
    if (line?.state !== s.state) {
      line = { state: s.state, text: null };
      try {
        const older = s.revision !== engine.rulesRevision() || s.configHash !== configHash;
        line.text = progressText(engine.view(older ? engine.rebaseConfig(s.state, baselineConfig) : s.state));
      } catch {
        // Another build's: the row says so.
      }
      progressOf.set(slot, line);
    }
    return { slot, empty: false, mode: isMode(s.mode) ? s.mode : 'programmer', progress: line.text, playedAt: s.playedAt ?? null };
  });
}

/** Where a game stands, by the year: "Timeline 2, 2164 · Run 5", or in Act 1 "Year 2 · Run 1". */
function progressText(v: View): string {
  const t = v.saga.timeline;
  const date = v.saga.revealed && t ? calendarDateText(t.day, v.saga.start_year, v.saga.days_per_year) : dateText(v.day, v.days_per_year);
  const year = date.split(',')[0];
  return `${v.saga.revealed && t ? `Timeline ${t.number}, ` : ''}${year} · Run ${v.run}`;
}

/** The player is in the game: its session and its clock start. */
export function enterGame(): void {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  if (!store.loaded || store.screen === 'game') return;
  store.screen = 'game';
  playlog.log('session_start', sessionFields(sessionHow));
  checkpoint();
  sessionOpen = true;
  lastAutosave = performance.now();
  save();
  clock.start();
  emit();
}

/** What `start` began the session with (`session_start`'s `how`). */
let sessionHow = 'new';

/** Plays a slot's game: the one loaded behind the splash screen at once, another by a reload. */
export function playSlot(slot: Slot): void {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  if (slot === activeSlot() && store.loaded) return enterGame();
  setActiveSlot(slot);
  leavePage('another slot');
}

/** A new game in an empty slot (the mode view's Start). With another slot's game in hand the page
 * reloads to it: this page's belongs to that slot. */
export function startNewGame(slot: Slot, mode: Mode): void {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  if (!slotEmpty(slot)) return;
  if (!store.loaded) return begin(slot, mode, 'new');
  if (!openNext({ newGame: slot, mode })) return setNotice(panelText('splash.no_storage'));
  leavePage('a new game');
}

/** Begins a career in an empty slot, and enters it. */
function begin(slot: Slot, mode: Mode, how: string): void {
  setActiveSlot(slot);
  store.mode = mode;
  playedAt = undefined;
  // What an unreadable game set aside left behind; not what the player kept.
  void clearSlot(slot, true).catch((e) => console.warn('old checkpoints not cleared', e));
  sessionHow = how;
  newGame(firstSeed(), null, how === 'new' ? 'new game' : how);
  enterGame();
}

/** The Menu's Title screen: the game is saved, and the page reloads to the splash screen. */
export async function toTitle(): Promise<void> {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  if (pilotRunning()) return setNotice(PILOT_PLAYING);
  savesHost.settle();
  // A checkpoint just made may still be on its way to the store.
  await storeIdle();
  // Storage would not take the game (the notice says so): leaving would lose what was played.
  if (saveFailed || !openNext({ screen: 'title' })) {
    if (!saveFailed) setNotice(panelText('splash.no_storage'));
    return savesHost.resume();
  }
  playlog.log('session_end', { reason: 'title screen' });
  leavePage('title screen');
}

/** The slots deleted while their checkpoints could not be reached. */
const uncleared = (): Slot[] => SLOTS.filter((x) => (storageGet(UNCLEARED_KEY) ?? '').split(' ').includes(String(x)));

/** Deletes a slot's game and its checkpoints (the player has confirmed). The one loaded behind the
 * splash screen goes from this page too, by a reload to it. */
export async function deleteSlot(slot: Slot): Promise<void> {
  if (stoodDown) return setNotice(ANOTHER_TAB());
  const s = peekSlot(slot);
  try {
    await clearSlot(slot, false);
    // IndexedDB did not open on this visit: its rows go once it does (`start`).
    if (!savesView.durable) storageSet(UNCLEARED_KEY, [...new Set([...uncleared(), slot])].join(' '));
  } catch (e) {
    return setNotice(panelText('notice.store_failed', { what: panelText('saves.what_delete'), why: String(e) }));
  }
  if (stoodDown) return setNotice(ANOTHER_TAB());
  const mine = slot === activeSlot();
  // This page writes its game nowhere again.
  if (mine) {
    stoodDown = true;
    gameActionsInUse()?.stop();
  }
  storageRemove(slotKey(slot));
  if (s && isPaged(s)) await dropActions(s.actionsKey).catch((e) => console.warn('actions not dropped', e));
  if (!mine) return emit();
  if (s?.careerId) playlog.log('career_end', { reason: 'slot deleted' }, s.careerId);
  openNext({ screen: 'title' });
  leavePage('slot deleted');
}

// ---- tabs and start --------------------------------------------------------------------

/** Another tab claimed the career: stop at once, without playing the ticks owed (the
 * other tab goes on from the save it loaded) or writing anything more but a session end. */
function standDown(): void {
  if (stoodDown) return;
  stoodDown = true;
  // 398: nor to the action store (the other tab writes and tidies it now).
  gameActionsInUse()?.stop();
  abortAutopilot();
  stopAutoplay(false);
  clock.stop();
  putSpeed(0);
  libraryFolder.stop();
  playlog.log('session_end', { reason: 'another tab took over' });
  playlog.close();
  setNotice(panelText('notice.tab_lost'));
}

/** (399) A claim as `hh.claim` holds it: the page and when it opened the game. */
function readClaim(raw: string | null): { page: string; at: number } | null {
  const [page, at] = (raw ?? '').split(' ');
  return page && Number.isFinite(Number(at)) ? { page, at: Number(at) } : null;
}

/** The page that wrote the save now, if it says. */
function readSavePage(): string | undefined {
  try {
    return (JSON.parse(storageGet(slotKey(activeSlot())) ?? 'null') as { page?: string } | null)?.page;
  } catch {
    return undefined;
  }
}

/** Loads the slot last played, then goes into its game or waits on the splash screen
 * (`enterGame`), or begins the new game asked for. Async since 398: the save's action list is
 * read back from IndexedDB before anything plays. */
export async function start(): Promise<void> {
  // 399: claims the game before reading its save. Reading it waits on IndexedDB (398), and
  // the tab playing it would go on saving meanwhile, play this page's claim then wrote
  // over; told now, it stands down at once and its last save is the one read here. A
  // third tab's claim while this one loads makes this one stand down once loaded.
  // Two pages opening at once: the newer claim wins (ties by page id), so one plays.
  let claimedElsewhere = false;
  const claim = { page: playlog.pageId, at: Date.now() };
  const early = (e: StorageEvent) => {
    const other = e.key === CLAIM_KEY ? readClaim(e.newValue) : null;
    if (other && (other.at > claim.at || (other.at === claim.at && other.page > claim.page))) claimedElsewhere = true;
  };
  window.addEventListener('storage', early);
  configHash = engine.resolveConfig(baselineConfig).hash;
  store.configHash = configHash;
  // 632: the slot, and whether the player waits on the splash screen while it loads.
  const opening = takeOpening();
  const fresh = opening && 'newGame' in opening && slotEmpty(opening.newGame) ? opening : null;
  // 638: a refresh stays in this tab's own slot, whichever another tab has played since.
  setActiveSlot(fresh ? fresh.newGame : ((reloaded() ? tabSlot() : null) ?? lastSlot()));
  const straight = fresh !== null || scripted() || (!opening && (store.skipSplash || reloaded()) && !slotEmpty(activeSlot()));
  if (!straight) {
    store.screen = 'splash';
    emit();
  }
  void playlog.start();
  void libraryFolder.start(setNotice, emit);
  playlog.locate(() => ({
    tick: store.view?.tick ?? 0,
    run: store.view?.run ?? 0,
    day: store.view?.day ?? 0,
    speed: store.speed,
  }));
  // 398: one IndexedDB connection, for the game in play's actions and the Menu's saves.
  const db: SaveDb = await openIndexedDb().catch((e) => {
    console.warn('no save store', e);
    return memoryDb();
  });
  // 399: claimed once the store is open: a page that can't open it may not load a paged
  // save (it holds it, playing nothing), so it leaves the tab playing alone.
  if (db.durable) storageSet(CLAIM_KEY, `${claim.page} ${claim.at}`);
  // The other slots' stored actions are never swept, nor a set-aside save's (its export reads them).
  useGameActions(gameActions(db, spareKeys));
  // Before the game: what it opens with may be a checkpoint.
  await initSaves(savesHost, async () => db);
  if (db.durable && uncleared().length > 0) {
    try {
      for (const slot of uncleared()) await clearSlot(slot, false);
      storageRemove(UNCLEARED_KEY);
    } catch (e) {
      console.warn('a deleted slot not cleared', e);
    }
  }
  const loaded = await loadSave(engine.rulesRevision(), configHash);
  if (loaded && 'save' in loaded) {
    try {
      const s = loaded.save;
      // 290: an older save is tried as it is, on this build's config (throws if it can't).
      const rebased = loaded.older ? { from: loaded.older, revision: engine.rulesRevision(), config_hash: configHash } : null;
      if (loaded.older) {
        s.state = engine.rebaseConfig(s.state, baselineConfig);
        s.revision = engine.rulesRevision();
        s.configHash = configHash;
      }
      const loadedView = engine.view(s.state); // throws if the engine can't read it
      game = { state: s.state, seed: s.seed, scenario: s.scenario, actions: s.actions, careerId: s.careerId ?? '' };
      // A game with no log yet (a Menu load, a checkpoint): it starts now, carrying the actions so far.
      store.loaded = true;
      store.mode = isMode(s.mode) ? s.mode : 'programmer';
      playedAt = s.playedAt;
      actionsFrom = s.actionsFrom;
      const fresh = !game.careerId;
      if (fresh) game.careerId = openLog(logGame(), game.actions, s.humanFrom, s.checkpoint);
      startedFrom = s.checkpoint ?? null;
      origin = s.origin ?? null;
      // The checkpoint itself just loaded (not a later autoplayer checkpoint of its game).
      const started = fresh && !!s.checkpoint && s.humanFrom === s.checkpoint.tick;
      if (started && s.checkpoint) {
        const made = s.checkpoint.rules_revision;
        setNotice(
          `Checkpoint "${s.checkpoint.name}" loaded, paused.` +
            (!checkpointStale(s.checkpoint)
              ? ''
              : made !== engine.rulesRevision()
                ? ` It is stale (made on rules revision ${made}; this is ${engine.rulesRevision()}): regenerate with hh-sim checkpoints make.`
                : ' It is stale (made on another config): regenerate with hh-sim checkpoints make.'),
        );
      }
      else playlog.open(game.careerId, null);
      // 290: from here on the career plays on newer rules or config than its log's header
      // names, so its actions past this line don't replay on the header's.
      if (rebased && !fresh) playlog.log('rebased', rebased);
      // A new log (or a save with no record) starts its record now, mid-career.
      startRecorder(game.state, fresh ? null : (s.record ?? null), true);
      sessionHow = 'save';
      // A speed the game does not offer reloads as 1x;
      // one not open (50x and 200x each wait for a research) as the fastest that is.
      const normal = (x: unknown): x is Speed => isSpeed(loadedView, x);
      const offered = (x: Speed) => offeredSpeed(loadedView, x);
      const speed = offered(normal(s.speed) ? s.speed : 1);
      putSpeed(speed);
      if (s.resumeSpeed && normal(s.resumeSpeed)) resumeSpeed = offered(s.resumeSpeed);
      speedBeforeHold = s.speedBeforeHold !== undefined && normal(s.speedBeforeHold) ? offered(s.speedBeforeHold) : speed;
      // A story chain left mid-read shows its unread pages again, the clock held; its
      // last page resumes the speed saved with it.
      if (Array.isArray(s.storyPages) && s.storyPages.length > 0) {
        store.storyPages = s.storyPages;
        speedBeforeStory = s.speedBeforeStory !== undefined && normal(s.speedBeforeStory) ? offered(s.speedBeforeStory) : 1;
        putSpeed(0);
      }
      // The events whose popup this career has shown.
      told.seenPopups.clear();
      if (Array.isArray(s.seenPopups)) for (const id of s.seenPopups) if (typeof id === 'string') told.seenPopups.add(id);
      // The scenes this career has played and the beat occasions come: none plays again.
      told.scenes.clear();
      if (Array.isArray(s.seenScenes)) for (const id of s.seenScenes) if (typeof id === 'string') told.scenes.add(id);
      // 398: a Text draft lives only in the page and none outlives it, so a tab the engine
      // still counts as drafted (`set_program_draft`) is cleared.
      const drafted = (JSON.parse(game.state) as { run?: { programs?: { draft?: boolean }[] } }).run?.programs ?? [];
      drafted.forEach((p, program) => {
        if (p.draft) applyNow({ type: 'set_program_draft', program, draft: false }, head().career.run_number, 'load');
      });
      startupDue = s.loadStartup === true;
      refresh(true);
      // 399: a game just loaded from a checkpoint takes its mark now, after the libraries
      // were laid over it (`refresh`), so an unplayed copy is known as one.
      if (origin && !origin.mark) origin = { ...origin, mark: markOf(game, engine.fingerprint(game.state)) };
      if (started) captureStart(store.view);
      // A run summary left open is still open, and so is a fall.
      store.summary = s.summary ?? null;
      // Only the fall's phase is saved: its summary is the engine's `saga.last_end`, read
      // again.
      const end = store.view.saga.last_end;
      const phase = s.fall?.phase;
      store.fall = end && (phase === 'battle' || phase === 'story' || phase === 'summary') ? { phase, summary: end } : null;
      // A wave's replay only if the engine still holds its fight.
      const wave = s.wave ?? null;
      store.wave = wave && (store.view.swarm?.battle.fights ?? []).some((f) => f.wave === wave.wave && f.day === wave.day) ? wave : null;
      if (store.fall) {
        putSpeed(0);
      }
      if (s.battlePaused === true && battleNow(store)) store.battleSpeed = 0;
      putSpeed(store.speed);
      stayPaused = s.stayPaused === true && held();
      store.summaryBase = (store.summary && s.summaryBase) || null;
      // Behind it, the ended run's last day, as before the reload (120).
      backdropState = (held() && s.backdrop) || null;
      try {
        if (backdropState && loaded.older) backdropState = engine.rebaseConfig(backdropState, baselineConfig);
        store.backdrop = backdropState ? engine.view(backdropState) : null;
        // What it lists was read before the reload, as the new run's is (`baselineRead`).
        if (store.backdrop) baselineRead(store.backdrop, true);
      } catch {
        // An unreadable backdrop costs only the backdrop: the new run shows behind.
        backdropState = null;
        store.backdrop = null;
      }
    } catch (e) {
      // 290: never deleted: set aside to study (the Settings tab lists and exports it).
      // 398: as stored, its whole action list inline (none of it left only in IndexedDB).
      const raw = loaded.text();
      const kept = setAside(raw, `${loaded.older ?? 'this build'}: ${e}`);
      // Storage too full to set it aside: it goes to a downloaded file instead.
      if (!kept) downloadText(raw, 'helium-hustle-save.json');
      // `offline`: written at a later visit, so it has no place in the career's time.
      if (loaded.save.careerId) playlog.log('career_end', { reason: `save unreadable: ${e}`, offline: true }, loaded.save.careerId);
      const where = asideWhere(kept);
      store.loaded = false;
      setNotice(panelText('notice.load_failed', { older: loaded.older ? `, from ${loaded.older},` : '', where }));
    }
  } else if (loaded && 'unavailable' in loaded) {
    // 398: the save stays for a later visit.
    setNotice(loaded.unavailable);
  } else if (loaded) {
    // A discarded save's career keeps its log, closed.
    if (loaded.careerId) playlog.log('career_end', { reason: loaded.discarded, offline: true }, loaded.careerId);
    // 399: not even set aside (storage full).
    if (loaded.lost) downloadText(loaded.lost, 'helium-hustle-save.json');
    setNotice(loaded.discarded);
  }
  // The saved debug checkpoints this build ships: Settings' Cheats lists them once read.
  void loadIndex().then(emit);
  // Claims the career: a tab already playing it stands down (below, in that tab).
  window.removeEventListener('storage', early);
  store.started = true;
  if (claimedElsewhere) standDown();
  save();
  // 632: into the game, or on to the splash screen (always, with no game to go into: the slot's
  // could not be read).
  if (stoodDown) store.screen = store.loaded && straight ? 'game' : 'splash';
  else if (store.loaded && straight) enterGame();
  else if (fresh) begin(fresh.newGame, fresh.mode, 'new');
  else if (scripted() && slotEmpty(activeSlot())) begin(activeSlot(), 'programmer', 'first visit');
  else store.screen = 'splash';
  emit();
  // One page plays a career at a time: when another tab of this game claims it or saves
  // (`storage` fires only in the other pages), this one stands down rather than overwrite it.
  window.addEventListener('storage', (e) => {
    if (isSlotKey(e.key) || e.key === CLAIM_KEY) standDown();
  });
  // Leaving the page pauses the game (no offline progress): save what was played.
  window.addEventListener('pagehide', () => {
    if (stoodDown || !sessionOpen) return;
    clock.wake();
    checkpoint();
    // The days to here were the autoplayer's: the log hands the game back now (it comes
    // back Off).
    if (autoplayLive()) stopAutoplay(false);
    playlog.log('session_end');
    save();
    playlog.flushOnLeave();
  });
  // A page restored from the back/forward cache resumes where it left off.
  window.addEventListener('pageshow', (e) => {
    if (e.persisted && !stoodDown) {
      // A cached page hears no storage events: another tab may have claimed the career.
      // 399: nor the claim of a page still reading the save.
      const claimed = readClaim(storageGet(CLAIM_KEY));
      // 632: with no game in hand (the splash screen) no save names this page.
      if ((store.loaded && readSavePage() !== playlog.pageId) || (claimed && claimed.page !== playlog.pageId)) {
        standDown();
        return;
      }
      clock.forgetTimeAway();
      if (sessionOpen) playlog.log('session_start', { how: 'restored' });
      else emit();
    }
  });
  document.addEventListener('visibilitychange', () => {
    if (stoodDown || !sessionOpen) return;
    if (document.visibilityState === 'hidden') {
      checkpoint();
      playlog.log('hidden');
      save();
      void playlog.flush(true);
    } else playlog.log('visible');
  });
}
