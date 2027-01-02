// What the story modal tells, and when: the pages of a main-story transition, a side
// quest's completion, a one-off event's popup and a project completion's, built from the
// engine's view. Pure (type imports only, the effect filler passed in), so scripts/unit.mjs
// runs it under Node; the store (`store.ts` `tell`) holds the `Told` record and opens the
// pages.

import type { ProjectDoneView, SceneView, ShipDoneView, ShowsView, SideQuestView, SlideView, Span, StoryView, View } from './engine';
import { panelText } from './panelText.ts';

/** One page of the story modal: one panel of a story or payoff (its paragraphs split by a
 * blank line, `paragraphsOf`). A quest boundary is two modals (Matt, 2026-11-28, 139):
 * the finished quest's completion (`payoff` pages: its conclusion, if any, then its
 * reward) and the next quest's intro (`story` pages, its goal on the last); the modal
 * redraws fresh where the quest or the kind changes (StoryModal.tsx). */
export interface StoryPage {
  /** The quest it belongs to. */
  quest: string;
  title: string;
  /** `story`: the quest's opening text (its intro); `payoff`: its completion; `slide`: one
   * full-screen slide of an act scene (`slide`; Scene.tsx draws it, not the modal). */
  kind: 'story' | 'payoff' | 'slide';
  /** Empty on a completion with no conclusion text (its title, goal and reward only). */
  text: string;
  /** The quest's own one-line task (its goal), on its intro's last page (mechanics text,
   * shown apart from the paragraph). */
  task?: string;
  /** An objective modal's arrival date line (258: Act 2's, a UI line, not narrative). */
  arrival?: boolean;
  /** The quest's own reward, on its completion's last page (mechanics text). */
  reward?: string;
  /** A completion's goal, met, under the title (357, 582, Matt). */
  doneGoal?: string;
  /** A one-off event's effect, on its last page (mechanics text). */
  effect?: string;
  /** Its quest's picture's file stem (above the paragraph), null when it has none. */
  picture: string | null;
  /** The last page's button ("Begin" when absent: a main-story transition). */
  close?: string;
  /** A project completion's popup (`text` empty): the project, whose card's picture,
   * description and effects it draws. A ship's (667): which of its class it was this timeline, and
   * its scene, story and fleet (`ui/ShipScene.tsx`). */
  project?: { id: string; completion?: number; ship?: ShipDoneView };
  /** (564) Ahead of Schedule's: the main quests a win skipped, and what each gave. */
  ahead?: { id: string; title: string; reward: string }[];
  /** A new system's card (594): the scene it follows. The chain's end leads where that scene's
   * does (First Contact's, the Space screen). */
  follows?: string;
  /** A system card's picture (603, `ui/CardPicture.tsx`), on its first page. */
  shows?: ShowsView;
  /** An act scene's slide (`kind: 'slide'`; `quest` is the scene's id). */
  slide?: SlideView;
  /** A modal beat's or an objective modal's painting (a scene panel's stem, art.tsx
   * `scenePanel`), over its text. */
  panel?: string;
  /** The active main quest's intro, told as a timeline ends (609: Busy Skies after a fall): it waits
   * for the timeline summary, so it never shows over the timeline that ended. */
  afterSummary?: boolean;
}

/** (609) The timeline summary is up: a fall's battle and story are done, and what is left of the
 * pages waits for its Continue. */
export function summaryUp(s: { fall: { phase: string } | null; storyPages: StoryPage[] }): boolean {
  return s.fall?.phase === 'summary' && (s.storyPages.length === 0 || !!s.storyPages[0].afterSummary);
}

/** What this page session has told. */
export interface Told {
  /** Completed quests (by id) and this run's one-off events (`run:id`) already told (or
   * found at a load), so each is told once. */
  stories: Set<string>;
  /** One-off events whose popup this career has shown (by id), saved with the game: with
   * "Hide popups for events you've already seen" on, one already here doesn't pop up again. */
  seenPopups: Set<string>;
  /** Active quests whose opening was told (or found active at a load). */
  opened: Set<string>;
  /** The main-story quest active at the last redraw (a change is a transition). */
  lastQuest: string | null;
  /** Scenes this career has played (by id), saved with the game: an act scene plays once a
   * career (Story's act bands replay a reached act's scene anytime), a big beat shows in
   * Story's Scenes once played. Also each beat occasion already come (`beatKey`), played or
   * not, so none plays twice. */
  scenes: Set<string>;
  /** The act of the main-story quest at the last redraw (a change in play is a boundary). */
  lastAct: number | null;
  /** Earth's falls at the last redraw (`fallCount`; null before the first): a rise in
   * play is a fall. */
  falls: number | null;
}

export function newTold(): Told {
  return { stories: new Set(), seenPopups: new Set(), opened: new Set(), lastQuest: null, scenes: new Set(), lastAct: null, falls: null };
}

/** Forgets the session's story (a new game). */
export function clearTold(t: Told): void {
  t.stories.clear();
  t.seenPopups.clear();
  t.opened.clear();
  t.lastQuest = null;
  t.scenes.clear();
  t.lastAct = null;
  t.falls = null;
}

/** A panel's paragraphs: split at blank lines (display only). */
export function paragraphsOf(text: string): string[] {
  return text
    .split(/\n[ \t]*\n/)
    .map((p) => p.trim())
    .filter((p) => p.length > 0);
}

/** A finished quest's completion modal, main or side: its title marked complete, its goal
 * under it on every page (357, 582), its payoff panels (one page with no text when it has
 * none), its reward on the last page (no line when it has none). Nothing of the next
 * quest's: that is its intro. */
export function completionPages(q: StoryView, close: string): StoryPage[] {
  const texts = q.payoff && q.payoff.length > 0 ? q.payoff : [''];
  const doneGoal = q.goal || undefined;
  const pages: StoryPage[] = texts.map((text) => ({ quest: q.id, title: q.title, kind: 'payoff', text, picture: q.picture ?? null, doneGoal }));
  const last = pages[pages.length - 1];
  last.close = close;
  if (q.reward) last.reward = q.reward;
  return pages;
}

/** A quest's intro modal: its story panels (the engine's view splits its `story` at `--`
 * lines), its goal on the last page, no reward (none of another quest's, and its own shows
 * on its completion and its Story card). */
function introPages(q: { id: string; title: string; goal?: string; story?: string[]; picture?: string | null }): StoryPage[] {
  const pages: StoryPage[] = (q.story ?? []).map((text) => ({ quest: q.id, title: q.title, kind: 'story' as const, text, picture: q.picture ?? null }));
  if (pages.length > 0 && q.goal) pages[pages.length - 1].task = q.goal;
  return pages;
}

/** A one-off event's popup: its story (its body when it has none), its effect; a system card's
 * picture over its text. */
export function eventPages(e: StoryView): StoryPage[] {
  const texts = e.story && e.story.length > 0 ? e.story : [e.body || e.summary];
  const pages: StoryPage[] = texts.map((text) => ({ quest: e.id, title: e.title, kind: 'story', text, picture: e.picture ?? null }));
  if (e.shows) pages[0].shows = e.shows;
  pages[pages.length - 1].close = 'OK';
  if (e.effect) pages[pages.length - 1].effect = e.effect;
  return pages;
}

/** A project completion's popup: one page, its name and what it gives. */
export function projectPages(p: ProjectDoneView): StoryPage[] {
  return [{ quest: p.id, title: p.name, kind: 'payoff', text: '', picture: null, close: 'OK', project: { id: p.id, completion: p.completion, ship: p.ship ?? undefined } }];
}

/** (564, Matt) Ahead of Schedule: one popup listing the main quests a win completed unplayed
 * (`skipped`), in place of their own popups and scenes. */
function aheadPage(quests: StoryView[]): StoryPage {
  return {
    quest: 'ahead_of_schedule',
    title: panelText('quests.ahead_title'),
    kind: 'story',
    text: panelText('quests.ahead'),
    picture: null,
    close: 'OK',
    ahead: quests.map((q) => ({ id: q.id, title: q.title, reward: q.reward })),
  };
}

/** An act scene (docs/rulings/story-ui.md, *Act scenes*): its slides, one full-screen page
 * each, then its objective modal (where things stand, the act's first goal), which
 * replaces that quest's intro. */
export function scenePages(s: SceneView): StoryPage[] {
  const slides: StoryPage[] = s.slides.map((l) => ({ quest: s.id, title: l.title, kind: 'slide', text: l.text, picture: null, slide: l }));
  // 261: an objective's own painting (a scene panel) replaces its quest's picture.
  const objective: StoryPage = {
    quest: s.quest,
    title: s.title,
    kind: 'story',
    text: s.summary.join('\n\n'),
    task: s.goal || undefined,
    picture: s.panel ? null : (s.picture ?? null),
    panel: s.panel ?? undefined,
    arrival: s.arrival || undefined,
  };
  return [...slides, objective];
}

/** Whether the first of `pages`, a slide, ends its scene (475: Pause stands there): a big
 * beat's last one. An act scene's last slide goes on to its objective modal (its quest's own). */
export function endsScene(pages: StoryPage[], scenes: SceneView[]): boolean {
  const [now, next] = pages;
  if (next?.quest === now.quest) return false;
  return !scenes.some((s) => s.id === now.quest && !s.trigger);
}

/** The scene opening the act `quest` belongs to, if this career has not played it. */
function sceneDue(quest: { act: number | null }, scenes: SceneView[], t: Told): SceneView | undefined {
  return scenes.find((s) => s.act != null && s.act === quest.act && !t.scenes.has(s.id));
}

/** A big beat's pages (215; Matt: same slides and controls as an act scene): its slides,
 * one full-screen page each, and no objective modal; a modal beat (`modal`) is one normal
 * modal instead, its slide's painting over its text, its name the title. */
export function beatPages(s: SceneView): StoryPage[] {
  if (s.modal) {
    const l = s.slides[0];
    return [{ quest: s.id, title: s.name, kind: 'story', text: l.text, picture: null, panel: l.image, close: 'OK' }];
  }
  return s.slides.map((l) => ({ quest: s.id, title: l.title, kind: 'slide', text: l.text, picture: null, slide: l }));
}

/** A scene's pages, either kind: an act scene's (`scenePages`) or a beat's (`beatPages`). */
export function anyScenePages(s: SceneView): StoryPage[] {
  return s.trigger ? beatPages(s) : scenePages(s);
}

/** The calendar year, the hook the year beats wait on (215): the engine's (216), null in
 * Act 1 (no calendar), so Dr. Quinn's forum fires at 2140 on its own. */
export function calendarYear(v: Pick<View, 'saga'>): number | null {
  return v.saga.year ?? null;
}

/** Earth's falls this career: finished timelines the swarm won (`fell`), the reset's hook
 * for the fall beats (a timeline won is no fall). */
function fallCount(v: Pick<View, 'saga'>): number {
  return v.saga.history.filter((h) => h.outcome === 'fell').length;
}

/** A beat occasion's key in the told record: the beat and its timeline or fall. */
export function beatKey(id: string, occasion: string): string {
  return `${id}@${occasion}`;
}

/** A once-a-career beat already played this career (261: a kill beat; 357: a `once` scouts
 * beat): played (its id) and one of its timeline occasions come. Cheats' Play scene alone
 * (the id, no occasion) doesn't count, nor an occasion passed unplayed (the autopilot, a
 * load: no id). */
function playedOnce(id: string, t: Told): boolean {
  if (!t.scenes.has(id)) return false;
  const at = beatKey(id, 't');
  for (const k of t.scenes) if (k.startsWith(at)) return true;
  return false;
}

function inSpan(n: number, s: Span): boolean {
  return n >= s.from && (s.to == null || n <= s.to);
}

/** The big beats due now (215), each once an occasion: a year beat once a timeline, when
 * the calendar (`calendarYear`) reaches its year in a timeline in its span; a fall beat at
 * each fall in its span (counted from the last redraw's `falls`); a scouts beat at each wave
 * in its span, once a timeline (a `once` one once a career, 357); a scout-kills beat at a kill in its span, once a career
 * (261: until played, each timeline in its span gets its own chance); the ATLAS beat once a
 * career, when the view first has him (306). Only in play: a load, a
 * scenario's start or a new game marks what has come as come, playing nothing. Under the
 * autopilot nothing plays and nothing counts as seen, but the occasion passes. A `won` beat plays
 * once a career, at the first arrival won (609). A played
 * beat's id joins `t.scenes` (Story's Scenes lists it). */
function beatsDue(
  v: View,
  mode: 'load' | 'intro' | 'play',
  t: Told,
  scenes: SceneView[],
  pilot: boolean,
  calendar: (v: View) => number | null,
): SceneView[] {
  const due: SceneView[] = [];
  if (!scenes.some((s) => s.trigger)) return due;
  const come = (s: SceneView, occasion: string) => {
    const key = beatKey(s.id, occasion);
    if (t.scenes.has(key)) return;
    t.scenes.add(key);
    if (mode !== 'play' || pilot) return;
    t.scenes.add(s.id);
    due.push(s);
  };
  const falls = fallCount(v);
  const before = t.falls ?? falls;
  t.falls = falls;
  const year = calendar(v);
  const timeline = v.saga.timeline?.number;
  const waves = v.swarm?.waves ?? 0;
  const kills = v.swarm?.destroyed ?? 0;
  for (const s of scenes) {
    const tr = s.trigger;
    if (tr?.on === 'fall') {
      for (let n = before + 1; n <= falls; n++) if (inSpan(n, tr.falls)) come(s, `f${n}`);
    } else if (tr?.on === 'year' && year != null && timeline != null && year >= tr.year && inSpan(timeline, tr.timelines)) {
      come(s, `t${timeline}`);
    } else if (tr?.on === 'scouts' && timeline != null && inSpan(timeline, tr.timelines) && !(tr.once && playedOnce(s.id, t))) {
      // Each wave of scouts this timeline (225), once; a `once` beat once a career (357).
      for (let n = 1; n <= waves; n++) if (inSpan(n, tr.waves)) come(s, `t${timeline}w${n}`);
    } else if (tr?.on === 'scout_kills' && timeline != null && inSpan(timeline, tr.timelines) && !playedOnce(s.id, t)) {
      // Each scout Earth destroys this timeline, once; and a kill beat plays once a career
      // (261, Matt: the First Kill comes in whichever timeline first destroys a scout).
      for (let n = 1; n <= kills; n++) if (inSpan(n, tr.kills)) come(s, `t${timeline}k${n}`);
    } else if (tr?.on === 'atlas_met' && v.atlas) {
      // ATLAS met (306): once a career, from the first view that has him.
      come(s, 'met');
    } else if (tr?.on === 'won' && v.saga.history.some((h) => h.outcome === 'won')) {
      come(s, 'won');
    }
  }
  return due;
}

/** This run's part of a told or Events key: its number, after a timeline's end with the
 * timelines ended before it, as a new timeline starts again at run 1 (134: its run 1 met
 * the first timeline's keys and lost its popups). The first timeline keeps the plain number,
 * so a save's told and read records still match. */
export function runTag(v: Pick<View, 'run' | 'saga'>): string {
  return v.saga.ended > 0 ? `t${v.saga.ended}:${v.run}` : String(v.run);
}

/** A project completion's key in the told record and the Events list: the run, the
 * project and which completion it was. */
export function projectKey(v: Pick<View, 'run' | 'saga'>, p: ProjectDoneView): string {
  return `${runTag(v)}:project:${p.id}:${p.completion}`;
}

/** What a card that follows a quest's completion popup is kept under, apart from the scenes' ids. */
function questFollowed(id: string): string {
  return `quest:${id}`;
}

/** A finished chain quest's modals again (Story's Replay): its intro (its story, its
 * goal; none if its turn never came, 629), then its completion (its payoff, if any, then its reward). */
export function replayPages(q: StoryView): StoryPage[] {
  return [...introPages(q), ...completionPages(q, 'OK')];
}

/** An open side quest's popup (the right column): its intro, one page a panel (one with
 * no text when it has no story), its goal on the last; its reward shows in its
 * cell's hover, on its completion and on its Story card. */
export function sideQuestPages(q: SideQuestView): StoryPage[] {
  const pages = introPages(q);
  if (pages.length === 0) pages.push({ quest: q.id, title: q.title, kind: 'story', text: '', picture: q.picture ?? null, task: q.goal || undefined });
  pages[pages.length - 1].close = 'OK';
  return pages;
}

/** The pages `v` tells, recording what it told in `t`. A main-story transition (the
 * active quest changed from X to Y) gives, for each chain quest completed since in chain
 * order, its completion modal (one that opened and finished between two redraws gets its
 * intro first; one whose turn never came has no `story`, so no intro: 629), then Y's
 * intro: two modals a boundary, never a quest's reward in another's (Matt, 2026-11-28,
 * 139). On load nothing is given; a brand-new game (run 1, day 0, nothing completed) gives
 * only its first quest's intro (`intro`). A completed side quest gives its completion.
 * Every one-off event fired gives its popup, unless the engine marks it `quiet` (635) or `hideSeen` is on and
 * this career has shown it before; every project completion its own, but a ship's after its class's
 * first in the timeline (667). Under the autopilot (`pilot`)
 * nothing is given and no popup counts as seen; the told record still moves on.
 *
 * An act scene (`scenes`) plays once a career, when a brand-new game opens Act 1 or play
 * crosses into a new act (never at a load, a scenario's start or mid-act). It replaces the
 * act's first quest's intro and comes after everything else due that tick (the finished
 * act's last completion included); when the act's first quest also finished in the same
 * tell, it comes before that quest's completion. Under the autopilot it doesn't play and
 * doesn't count as seen.
 *
 * The quests a win skipped (564) are one popup, Ahead of Schedule, after everything the win
 * itself tells.
 *
 * A big beat (a scene with a `trigger`, `beatsDue`) plays after everything else but that, once an
 * occasion. As a timeline ends (`ending`), the active main quest's intro (a fall opens Busy Skies)
 * comes last and waits for the timeline summary (609).
 *
 * A new system's card (`after_scene`, `after_quest`; 582, 594) comes right after the scene or the
 * quest's completion that introduces the system (a quest a win skipped: after Ahead of Schedule).
 * Without that in the same tell (a career already past the moment) it gives no popup: Events lists it.
 *
 * `calendar` stands in for the `calendarYear` hook (the unit checks). */
export function tellPages(
  v: View,
  mode: 'load' | 'intro' | 'play',
  t: Told,
  opts: { pilot: boolean; hideSeen: boolean; scenes?: SceneView[]; ending?: boolean; calendar?: (v: View) => number | null },
): StoryPage[] {
  // Popups due together (Matt, 140): the trigger-based ones first (side quests, events,
  // project completions), then the main-quest boundary last and together, never split: the
  // finished quest's completion, then the next quest's intro.
  const pages: StoryPage[] = [];
  const boundary: StoryPage[] = [];
  const scene: StoryPage[] = [];
  const ahead: StoryView[] = [];
  // The cards told, by what each follows.
  const cards = new Map<string, StoryPage[]>();
  const cardsAfter = (what: string) => cards.get(what) ?? [];
  for (const e of v.event_texts) {
    const follows = e.after_quest ? questFollowed(e.after_quest) : e.after_scene;
    const key = `${runTag(v)}:${e.id}`;
    if (!follows || t.stories.has(key)) continue;
    t.stories.add(key);
    if (mode !== 'play' || opts.pilot) continue;
    cards.set(follows, [...cardsAfter(follows), ...eventPages(e).map((p) => (e.after_scene ? { ...p, follows: e.after_scene } : p))]);
  }
  const quest = v.quest;
  const fresh = mode === 'intro' && v.run === 1 && v.day === 0 && v.completed_quests.length === 0;
  const entering = !!quest && quest.id !== t.lastQuest && !t.opened.has(quest.id);
  const crossed = quest?.act != null && (fresh || (mode === 'play' && t.lastAct !== null && quest.act !== t.lastAct));
  const due = quest && entering && crossed && !opts.pilot ? sceneDue(quest, opts.scenes ?? [], t) : undefined;
  let placed = false;
  for (const q of v.story) {
    if (t.stories.has(q.id)) continue;
    t.stories.add(q.id);
    if (mode !== 'play') continue;
    // 299: a quest a later one skipped has no completion, intro or scene; 564: one popup lists them.
    if (q.skipped) {
      ahead.push(q);
      continue;
    }
    if (!q.chain) {
      pages.push(...completionPages(q, 'OK'));
      continue;
    }
    // The act's first quest finished in the same tell: its scene stands in for its intro.
    if (due && q.id === due.quest) {
      boundary.push(...scenePages(due));
      placed = true;
    } else if (q.id !== t.lastQuest) boundary.push(...introPages(q));
    boundary.push(...completionPages(q, 'Continue'), ...cardsAfter(questFollowed(q.id)));
  }
  for (const e of v.event_texts) {
    const key = `${runTag(v)}:${e.id}`;
    if (t.stories.has(key)) continue;
    t.stories.add(key);
    // Seen: popped up now. Not what the autopilot played past, a scenario started with or
    // a load found: the player saw no popup.
    if (mode !== 'play' || opts.pilot || e.quiet) continue;
    const seenBefore = t.seenPopups.has(e.id);
    t.seenPopups.add(e.id);
    // 638: a new system's card (`shows`) comes again when the run ends the day after it, for Events alone.
    if (seenBefore && (opts.hideSeen || e.shows)) continue;
    pages.push(...eventPages(e));
  }
  // A project completion pops up as a quest completion does: told once, never on a load,
  // never hidden as already seen (each completion is new). Of a ship, only the first of its class in
  // a timeline (667): each later one is its Events line, whose click opens the popup.
  for (const p of v.project_done) {
    const key = projectKey(v, p);
    if (t.stories.has(key)) continue;
    t.stories.add(key);
    if (mode === 'play' && !(p.ship && p.completion > 1)) pages.push(...projectPages(p));
  }
  if (due) t.scenes.add(due.id);
  if (quest && entering) {
    t.opened.add(quest.id);
    if (due && !placed && due.quest === quest.id) scene.push(...scenePages(due));
    else if (mode === 'play' || fresh) {
      // A scene whose objective is neither this quest nor one finished now (content
      // checks it is the act's): it still plays, then this quest's intro.
      if (due && !placed) scene.push(...scenePages(due));
      scene.push(...introPages(quest));
    }
  }
  // A big beat plays alone, after everything else due this tick (as an act scene does), but for a main
  // quest's intro as a timeline ends, which waits for its summary. Each scene is followed by its card.
  const beats = beatsDue(v, mode, t, opts.scenes ?? [], opts.pilot, opts.calendar ?? calendarYear);
  const beatPagesDue = beats.flatMap((b) => [...beatPages(b), ...cardsAfter(b.id)]);
  if (due) scene.push(...cardsAfter(due.id));
  pages.push(...boundary, ...(opts.ending ? [] : scene), ...beatPagesDue);
  if (ahead.length > 0) pages.push(aheadPage(ahead), ...ahead.flatMap((q) => cardsAfter(questFollowed(q.id))));
  if (opts.ending) pages.push(...scene.map((p) => ({ ...p, afterSummary: true })));
  // A chain completion nothing follows ends the chain: its button closes it.
  const end = pages.at(-1);
  if (end?.kind === 'payoff' && end.close === 'Continue') end.close = 'OK';
  t.lastQuest = quest?.id ?? null;
  t.lastAct = quest?.act ?? t.lastAct;
  return opts.pilot ? [] : pages;
}
