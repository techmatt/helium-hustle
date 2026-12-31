// The sim players that play the page's game, for `store.ts`: the autopilot (a debug
// accelerator) and the live autoplayer. Neither holds the game: the store hands over its
// internals once, through `initAutoplay`, before anything here runs (nothing at this
// module's top level reads them). `store.ts` re-exports what the UI imports.
//
// Sections (each under a `// ----` marker): the store's hooks; the autopilot; a game at a
// quest (the debug "Set current quest"); the live autoplayer.

import type { Speed } from './clock';
import { engine, type Action, type AutopilotStatus, type AutopilotTarget, type AutoplayLook, type AutoplayParams, type Stamped } from './engine';
import type { Autopilot, Autoplayer } from './wasm/hh_wasm.js';
import * as playlog from './playlog';
import { freeQuietly, pilotStep } from './record';
import { addCheckpoint, storageGet, storageSet, type Save } from './save';
import { DEV } from './dev';
import { AUTOPLAY_KEY, CLICK_THROUGH_KEY, PILOT_MET_KEY } from './storageKeys';

// ---- the store's hooks ---------------------------------------------------------------

/** What of the store's game and machinery the sim players use (`initAutoplay`). */
export interface AutoplayHooks {
  /** The game in hand (replaced on a new game: read it at each use). */
  game(): { state: string; actions: Stamped[]; careerId: string };
  head(): { tick: number; career: { run_number: number }; run: { day: number } };
  applyNow(action: Action, run: number, by: 'autoplayer' | null): boolean;
  save(): void;
  /** `playedPast`: the game stands days after the last thing it opened (632: no checkpoint of it). */
  refresh(reset: boolean, playedPast?: boolean): void;
  checkpoint(kind?: string): void;
  currentSave(): Save;
  emit(): void;
  stoodDown(): boolean;
  /** A run summary, a popup or a fall holds the clock. */
  held(): boolean;
  setNotice(text: string | null): void;
  setSpeed(want: Speed): void;
  /** The active main quest's id in the game in hand. */
  questNow(): string | null;
  clock: { wake(): void; forgetTimeAway(): void };
}

let h: AutoplayHooks;

export function initAutoplay(hooks: AutoplayHooks): void {
  h = hooks;
}

// ---- the autopilot --------------------------------------------------------------------

/** A running autopilot (debug accelerator), if any. */
let pilot: { ap: Autopilot; stop: boolean } | null = null;
/** Ticks the autopilot plays between redraws. */
const PILOT_CHUNK = 2000;

/** The autopilot's progress line (null while none ran this visit). */
export const pilotStatus: { text: string | null; running: boolean } = { text: null, running: false };

/** Hands the game to a sim player (the debug autopilot, docs/simulator-measuring.md *Accelerators*):
 * it plays on, honestly and with the boost when given, until `target` is reached, the
 * budget is spent or Stop. Its actions (the boost and autopilot cheats first) join the
 * record and the play log as any others, so replay stays exact; the jump's days take no
 * play time in the log (`jump_end` closes them, as for jump ahead). `opts.label` leads its
 * progress line; `opts.done`, when given, runs once it has handed the game back (its last
 * status, or null when it failed). Returns whether it started. */
export function runAutopilot(
  target: AutopilotTarget,
  agent: string,
  boost: string,
  budget: number,
  opts: { label?: string; done?: (st: AutopilotStatus | null) => void; stall?: number } = {},
): boolean {
  if (pilot || h.stoodDown() || h.held()) return false;
  if (live) {
    h.setNotice('The autoplayer is on: switch it off first.');
    return false;
  }
  h.setSpeed(0);
  const career = h.game().careerId;
  const met = pilotMet(career);
  let ap: Autopilot;
  try {
    ap = engine.autopilot(h.game().state, target, agent, boost, budget, met);
  } catch (e) {
    h.setNotice(`Autopilot: ${e}`);
    return false;
  }
  const mine = { ap, stop: false };
  pilot = mine;
  pilotStatus.running = true;
  playlog.log('debug', { what: 'autopilot', target, agent, boost, budget });
  const startedAt = performance.now();
  // `stall`: it stops after that many days with no step met (234: Everything played its whole
  // budget, ~8 minutes, against a step no battle could meet).
  const fromTick = h.head().tick;
  const take = () => {
    const acts = JSON.parse(ap.take_actions()) as Stamped[];
    const game = h.game();
    for (const a of acts) {
      game.actions.push(a);
      playlog.log('action', { tick: a.tick, action: a.action });
    }
    game.state = ap.state();
  };
  const finish = (text: string, st: AutopilotStatus | null) => {
    pilot = null;
    pilotStatus.running = false;
    pilotStatus.text = text;
    freeQuietly(ap);
    h.clock.forgetTimeAway();
    h.checkpoint('jump_end');
    h.save();
    h.refresh(true, !(st?.reached && target.startsWith('current:')));
    opts.done?.(st);
  };
  const chunk = () => {
    // Aborted (a new game, another tab): the career it played is gone; nothing is taken.
    if (pilot !== mine) return;
    let st: AutopilotStatus;
    try {
      st = pilotStep(ap, PILOT_CHUNK);
      take();
    } catch (e) {
      finish(`${opts.label ?? 'Autopilot'} failed: ${e}`, null);
      return;
    }
    for (const hit of st.hits) if (!met.includes(hit.id)) met.push(hit.id);
    storageSet(PILOT_MET_KEY, JSON.stringify({ career, met }));
    const secs = ((performance.now() - startedAt) / 1000).toFixed(1);
    const last = st.hits.length ? st.hits[st.hits.length - 1].name : 'nothing yet';
    const lastHit = st.hits.length ? st.hits[st.hits.length - 1].tick : fromTick;
    const stalled = !st.reached && !st.gave_up && opts.stall !== undefined && st.tick - lastHit >= opts.stall;
    const text =
      `${opts.label ? `${opts.label}: ` : ''}` +
      `${st.reached ? 'Reached' : st.gave_up ? 'Gave up' : stalled ? `Stalled (${opts.stall} days with no step met)` : mine.stop ? 'Stopped' : 'Playing'}: ` +
      `${st.ticks_played} days in ${secs} s, run ${st.run}; ${st.hits.length} steps met (last: ${last}); ` +
      `${st.left.length} left${st.left.length && st.left.length <= 4 ? ` (${st.left.join('; ')})` : ''}`;
    if (st.reached || st.gave_up || stalled || mine.stop) return finish(text, st);
    pilotStatus.text = text;
    // Each chunk saved: the save, the play log and `hh.pilotMet` stay in step if the
    // page dies or another tab takes the career mid-run.
    h.save();
    h.refresh(true);
    window.setTimeout(chunk, 0);
  };
  window.setTimeout(chunk, 0);
  return true;
}

export function stopAutopilot(): void {
  if (pilot) pilot.stop = true;
  if (scouting) scoutStop = true;
}

/** Drops a running autopilot without taking its game (the career it played is gone). */
export function abortAutopilot(): void {
  if (!pilot) return;
  const ap = pilot.ap;
  pilot = null;
  pilotStatus.running = false;
  pilotStatus.text = 'Autopilot dropped: the career changed.';
  freeQuietly(ap);
}

/** The steps the autopilot has met in this career (`hh.pilotMet`): a milestone met in an
 * earlier run (a run's building count, a credit rate) stays met for the next *Next
 * milestone*. */
function pilotMet(career: string): string[] {
  try {
    const v = JSON.parse(storageGet(PILOT_MET_KEY) ?? 'null') as { career?: string; met?: string[] } | null;
    return v?.career === career && Array.isArray(v.met) ? v.met : [];
  } catch {
    return [];
  }
}

/** Set current quest's scout is playing its throwaway copy (`gameAtQuest`): the game in
 * hand must stay as it is until the real run starts from it (204: speeds, hand actions,
 * the accelerators and the autoplayer were all accepted meanwhile, so the real run started
 * from another state, or not at all). */
let scouting = false;
/** Stop pressed during the scout. */
let scoutStop = false;

/** Why something is refused while `pilotRunning`. */
export const PILOT_PLAYING = 'The autopilot is playing: Stop it first.';

/** An autopilot is playing (or Set current quest's scout, before it). */
export function pilotRunning(): boolean {
  return pilot !== null || scouting;
}

/** While the autopilot plays, the game is its: a hand action, a speed or a jump would
 * land on a state the next chunk replaces. */
export function pilotBusy(): boolean {
  if (!pilot && !scouting) return false;
  h.setNotice(PILOT_PLAYING);
  return true;
}

// ---- a game at a quest ----------------------------------------------------------------
// The debug "Set current quest" (Matt, 173): a fresh career played on to a main quest, for
// a quest with no saved checkpoint (193: store.ts `setCurrentQuest` loads one where there
// is one, src/checkpoints.ts; else it starts the career, calls `gameAtQuest` and tidies the
// story after).

/** The ticks the skilled player may play toward a quest (it gives up sooner on a stall:
 * hh-sim `autopilot::STALL` days with no main quest done). */
const REACH_BUDGET = 2_000_000;

/** How the game at a quest was got: `played` ticks by the skilled player, then the main
 * quests forced complete (`forced`, by title) past the furthest one it reached. */
export interface Reached {
  played: number;
  forced: string[];
}

/** Plays the fresh game in hand on until `quest` is its active main quest: the skilled
 * player (its searched plan, whatever the autoplayer's Player says), honestly, no boost,
 * through the autopilot; where it stalls short of `quest`, each main quest left before it
 * is completed by the complete-quest cheat. `done` gets how, or why not (a string: Stop
 * pressed, a failure, or play that went past `quest`), the game then left as it stands.
 * Its actions join the record as any others. */
export function gameAtQuest(quest: string, title: string, done: (r: Reached | string) => void): void {
  const info = engine.autopilotInfo();
  const target: AutopilotTarget = `current:${quest}`;
  const career = h.game().careerId;
  const from = h.head().tick;
  // A scout first plays a throwaway copy to where the player stalls. Play is deterministic,
  // so the real run then stops on the day the player last finished a main quest: the
  // furthest point it reached, not its stall's days after.
  let scout: Autopilot;
  try {
    scout = engine.autopilot(h.game().state, target, info.skilled, '', REACH_BUDGET, []);
  } catch (e) {
    return done(`the autopilot could not start: ${e}`);
  }
  h.setSpeed(0);
  scouting = true;
  pilotStatus.running = true;
  const end = () => {
    scouting = false;
    pilotStatus.running = false;
    freeQuietly(scout);
  };
  scoutStop = false;
  const look = () => {
    if (h.game().careerId !== career) return end();
    if (scoutStop) {
      end();
      pilotStatus.text = `Set current quest (${title}): stopped.`;
      return done('stopped');
    }
    let st: AutopilotStatus;
    try {
      st = JSON.parse(scout.step(PILOT_CHUNK)) as AutopilotStatus;
    } catch (e) {
      end();
      return done(`the player failed: ${e}`);
    }
    pilotStatus.text = `Set current quest (${title}): finding the skilled player's furthest point: ${st.ticks_played} days`;
    h.emit();
    if (!st.reached && !st.gave_up) return void window.setTimeout(look, 0);
    end();
    const last = st.hits.filter((x) => st.aim.includes(x.id)).at(-1);
    playToQuest(quest, title, target, st.reached ? REACH_BUDGET : (last?.tick ?? from) - from, info, done);
  };
  window.setTimeout(look, 0);
}

/** `gameAtQuest`'s real run: the skilled player for at most `budget` days, then forced
 * completions up to `quest`. */
function playToQuest(
  quest: string,
  title: string,
  target: AutopilotTarget,
  budget: number,
  info: ReturnType<typeof engine.autopilotInfo>,
  done: (r: Reached | string) => void,
): void {
  const at = new Map(info.chain.map((q, i) => [q.id, i]));
  const started = runAutopilot(target, info.skilled, '', budget, {
    label: `Set current quest (${title})`,
    done: (st) => {
      if (!st) return done('the player failed');
      // Stop hands the game back where it stands: nothing forced.
      if (!st.reached && !st.gave_up) return done('stopped');
      const forced: string[] = [];
      const titles = new Map(info.chain.map((q) => [q.id, q.name]));
      let run = h.head().career.run_number;
      for (let guard = 0; guard < info.chain.length; guard++) {
        const now = h.questNow();
        if (now === null || now === quest) break;
        // Play went past it (a quest done the same day it opened): nothing to force.
        if ((at.get(now) ?? 0) > (at.get(quest) ?? 0)) return done(`play went on past it, to ${titles.get(now) ?? now}`);
        if (!h.applyNow({ type: 'cheat', cheat: { kind: 'complete_quest' } }, run, null)) break;
        forced.push(titles.get(now) ?? now);
        run = h.head().career.run_number;
      }
      if (h.questNow() !== quest) return done('a quest could not be forced');
      h.save();
      h.refresh(true);
      done({ played: st.ticks_played, forced });
    },
  });
  if (!started) done('the autopilot could not start');
}

// ---- the live autoplayer --------------------------------------------------------------
// A sim player handed the live game (Matt, 2026-11-28; 158): it plays at the page's speed,
// looking when its last look said, through the action path every action takes (`applyNow`,
// tagged `by: autoplayer` in the play log). No stop conditions: it waits while a modal
// holds the clock, and Off hands the game back, saving a named checkpoint. It comes back
// Off after a reload (its player's memory is not saved); its choices are kept.

/** The Player a browser with no choice kept starts on (354: `strong`, the generalist as
 * skilled since 369; hh-sim `live::PLAYERS`). */
const DEFAULT_PLAYER = 'strong';

function loadAutoplayParams(): AutoplayParams {
  try {
    const v = JSON.parse(storageGet(AUTOPLAY_KEY) ?? 'null') as Partial<AutoplayParams> | null;
    return { player: v?.player ?? DEFAULT_PLAYER, ideology: v?.ideology ?? 'none' };
  } catch {
    return { player: DEFAULT_PLAYER, ideology: 'none' };
  }
}

// The toolbar's Click through (Matt, 219, message 6911): off by default, remembered per
// browser (`CLICK_THROUGH_KEY`).

/** The toolbar's state: on or off, its choices, the agent spec playing, and Click through:
 * while the autoplayer is on, the store presses on through every screen that holds the clock
 * (a run summary, a popup, a fall's battle, scene and timeline summary), so timelines loop
 * unattended (`store.ts` *click through*). */
export const autoplay: { on: boolean; params: AutoplayParams; spec: string; clickThrough: boolean } = {
  on: false,
  params: loadAutoplayParams(),
  spec: '',
  clickThrough: storageGet(CLICK_THROUGH_KEY) === '1',
};

export function setAutoplayClickThrough(on: boolean): void {
  autoplay.clickThrough = on;
  storageSet(CLICK_THROUGH_KEY, on ? '1' : '0');
  playlog.log('debug', { what: 'click_through', on });
  h.emit();
}

/** The autoplayer is on with Click through. */
export function clickingThrough(): boolean {
  return live !== null && autoplay.clickThrough;
}
/** The autoplayer at the game, and the ticks to its next look (0 or less: due). */
let live: { ap: Autoplayer; left: number } | null = null;

/** The autoplayer is at the game. */
export function autoplayLive(): boolean {
  return live !== null;
}

/** The ticks to the autoplayer's next look (null: it is off). */
export function autoplayLeft(): number | null {
  return live ? live.left : null;
}

/** `ran` ticks played while it is on; `newRun`: they ended in a forced retirement, which
 * wakes it at the new run's first look. */
export function autoplayRan(ran: number, newRun: boolean): void {
  if (!live) return;
  live.left -= ran;
  if (newRun) live.left = 0;
}

/** One look: the autoplayer's actions applied in order (one it can't make here is logged
 * as rejected and the rest still go), then its next look is set. */
export function autoplayLook(): boolean {
  if (!live) return false;
  let look: AutoplayLook;
  try {
    look = JSON.parse(live.ap.look(h.game().state)) as AutoplayLook;
  } catch (e) {
    stopAutoplay(false);
    h.setNotice(`Autoplayer failed and is off: ${e}`);
    return false;
  }
  live.left = look.next;
  if (look.actions.length === 0) return false;
  let run = h.head().career.run_number;
  for (const a of look.actions) {
    h.applyNow(a, run, 'autoplayer');
    run = h.head().career.run_number;
  }
  return true;
}

export function setAutoplay(on: boolean): void {
  if (on === autoplay.on || h.stoodDown()) return;
  if (!on) return stopAutoplay(true);
  if (pilotRunning()) return h.setNotice(PILOT_PLAYING);
  try {
    live ={ ap: engine.autoplayer(h.game().state, autoplay.params), left: 0 };
  } catch (e) {
    return h.setNotice(`Autoplayer: ${e}`);
  }
  autoplay.on = true;
  autoplay.spec = live.ap.spec();
  playlog.log('autoplay', { on: true, ...autoplay.params, spec: autoplay.spec });
  h.emit();
}

export function setAutoplayParam(id: keyof AutoplayParams, value: string): void {
  const params = { ...autoplay.params, [id]: value };
  if (live) {
    try {
      live.ap.set(params.player, params.ideology);
    } catch (e) {
      // Refused: the old choice plays on, and the toolbar shows it.
      h.setNotice(`Autoplayer: ${e}`);
      return;
    }
    live.left = 0;
    autoplay.spec = live.ap.spec();
    playlog.log('autoplay', { on: true, ...params, spec: autoplay.spec });
  }
  autoplay.params = params;
  storageSet(AUTOPLAY_KEY, JSON.stringify(params));
  h.emit();
}

/** Off: the game is the player's again. `keep`: save a named checkpoint of where the
 * autoplayer left it (not when the career it played is gone; only behind `?dev`, 372). */
export function stopAutoplay(keep: boolean): void {
  if (!live) return;
  // The days owed are still the autoplayer's.
  if (keep) h.clock.wake();
  if (!live) return;
  const ap = live.ap;
  live = null;
  autoplay.on = false;
  autoplay.spec = '';
  freeQuietly(ap);
  // Its saved checkpoints load only from the Developer section (372): without `?dev` none is kept.
  if (!keep || !DEV) {
    playlog.log('autoplay', { on: false });
    h.emit();
    return;
  }
  const g = h.head();
  const name = `autoplay off · Run ${g.career.run_number} day ${g.run.day}`;
  // No recorder: a loaded checkpoint starts a new record (and log).
  const failed = addCheckpoint({ name, at: Date.now(), save: { ...h.currentSave(), record: null, humanFrom: g.tick } });
  playlog.log('autoplay', { on: false, checkpoint: name });
  h.setNotice(failed ? `Autoplayer off; the checkpoint could not be kept (${failed}).` : `Autoplayer off: saved checkpoint "${name}".`);
}
