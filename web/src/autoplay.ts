// The sim players that play the page's game, for `store.ts`: the autopilot (a debug
// accelerator) and the live autoplayer. Neither holds the game: the store hands over its
// internals once, through `initAutoplay`, before anything here runs (nothing at this
// module's top level reads them). `store.ts` re-exports what the UI imports.
//
// Sections (each under a `// ----` marker): the store's hooks; the autopilot; the live
// autoplayer.

import type { Speed } from './clock';
import { engine, type Action, type AutopilotStatus, type AutopilotTarget, type AutoplayLook, type AutoplayParams, type Stamped } from './engine';
import type { Autopilot, Autoplayer } from './wasm/hh_wasm.js';
import * as playlog from './playlog';
import { freeQuietly, pilotStep } from './record';
import { addCheckpoint, storageGet, storageSet, type Save } from './save';

// ---- the store's hooks ---------------------------------------------------------------

/** What of the store's game and machinery the sim players use (`initAutoplay`). */
export interface AutoplayHooks {
  /** The game in hand (replaced on a new game: read it at each use). */
  game(): { state: string; actions: Stamped[]; careerId: string };
  head(): { tick: number; career: { run_number: number }; run: { day: number } };
  applyNow(action: Action, run: number, by: 'autoplayer' | null): boolean;
  save(): void;
  refresh(reset: boolean): void;
  checkpoint(kind?: string): void;
  currentSave(): Save;
  emit(): void;
  stoodDown(): boolean;
  /** A run summary or a popup holds the clock. */
  held(): boolean;
  setNotice(text: string | null): void;
  setSpeed(want: Speed): void;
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

/** Hands the game to a sim player (the debug autopilot, docs/simulator.md *Accelerators*):
 * it plays on, honestly and with the boost when given, until `target` is reached, the
 * budget is spent or Stop. Its actions (the boost and autopilot cheats first) join the
 * record and the play log as any others, so replay stays exact; the jump's days take no
 * play time in the log (`jump_end` closes them, as for jump ahead). */
export function runAutopilot(target: AutopilotTarget, agent: string, boost: string, budget: number): void {
  if (pilot || h.stoodDown() || h.held()) return;
  if (live) return h.setNotice('The autoplayer is on: switch it off first.');
  h.setSpeed(0);
  const career = h.game().careerId;
  const met = pilotMet(career);
  let ap: Autopilot;
  try {
    ap = engine.autopilot(h.game().state, target, agent, boost, budget, met);
  } catch (e) {
    h.setNotice(`Autopilot: ${e}`);
    return;
  }
  const mine = { ap, stop: false };
  pilot = mine;
  pilotStatus.running = true;
  playlog.log('debug', { what: 'autopilot', target, agent, boost, budget });
  const startedAt = performance.now();
  const take = () => {
    const acts = JSON.parse(ap.take_actions()) as Stamped[];
    const game = h.game();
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
    freeQuietly(ap);
    h.clock.forgetTimeAway();
    h.checkpoint('jump_end');
    h.save();
    h.refresh(true);
  };
  const chunk = () => {
    // Aborted (a new game, another tab): the career it played is gone; nothing is taken.
    if (pilot !== mine) return;
    let st: AutopilotStatus;
    try {
      st = pilotStep(ap, PILOT_CHUNK);
      take();
    } catch (e) {
      finish(`Autopilot failed: ${e}`);
      return;
    }
    for (const hit of st.hits) if (!met.includes(hit.id)) met.push(hit.id);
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
    h.save();
    h.refresh(true);
    window.setTimeout(chunk, 0);
  };
  window.setTimeout(chunk, 0);
}

export function stopAutopilot(): void {
  if (pilot) pilot.stop = true;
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
const PILOT_MET_KEY = 'hh.pilotMet';
function pilotMet(career: string): string[] {
  try {
    const v = JSON.parse(storageGet(PILOT_MET_KEY) ?? 'null') as { career?: string; met?: string[] } | null;
    return v?.career === career && Array.isArray(v.met) ? v.met : [];
  } catch {
    return [];
  }
}

/** An autopilot is playing. */
export function pilotRunning(): boolean {
  return pilot !== null;
}

/** While the autopilot plays, the game is its: a hand action, a speed or a jump would
 * land on a state the next chunk replaces. */
export function pilotBusy(): boolean {
  if (!pilot) return false;
  h.setNotice('The autopilot is playing: Stop it first.');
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
  // The plan it plays can change at a look (an axis plan once the medium start's projects are done).
  autoplay.spec = live.ap.spec();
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
  if (pilot) return h.setNotice('The autopilot is playing: Stop it first.');
  try {
    live = { ap: engine.autoplayer(h.game().state, autoplay.params), left: 0 };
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
 * autoplayer left it (not when the career it played is gone). */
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
  if (!keep) {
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
