// The play record's recorder and the play log's opening, for `store.ts`: the recorder for
// the career in play (every state the page reaches goes through it, its lines go to the
// play log), the advance, observe and autopilot-step paths through it, and `openLog`.
// Observation only: a recorder that fails costs the record, never the game. It holds no
// game state; the store passes in what it needs.

import type { CheckpointRef } from './save';
import { engine, type Advanced, type AutopilotStatus, type RecordLine, type Scenario, type Stamped } from './engine';
import type { Autopilot, Recorder } from './wasm/hh_wasm.js';
import * as playlog from './playlog';

/** The play record's recorder for the career in play (`engine.recorder`). */
let recorder: Recorder | null = null;

/** Logs play record lines (their own `tick`, `run` and `day`). */
export function logRecord(lines: RecordLine[]): void {
  for (const l of lines) playlog.log(l.kind, l);
}

/** The recorder for the game in hand (`state`): `saved`, resumed, or a new record
 * (`resumed`: the career began before it). A recorder the engine can't read starts a new
 * record. */
export function startRecorder(state: string, saved: string | null, resumed: boolean): void {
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
    recorder = engine.recorder(state, resumed);
    logRecord(JSON.parse(recorder.take_start()) as RecordLine[]);
  } catch (e) {
    // Observation only: a recorder that fails costs the record, never the game.
    console.warn(`play record: off (${e})`);
    recorder = null;
  }
}

/** The recorder as a save carries it (null when there is none). */
export function recorderJson(): string | null {
  return recorder?.to_json() ?? null;
}

/** Turns the recorder off after it threw (the record ends there). After a panic wasm
 * may still count it borrowed, so `free` can throw too: it is dropped either way. */
function dropRecorder(e: unknown): void {
  console.warn(`play record: off (${e})`);
  freeQuietly(recorder);
  recorder = null;
}

/** Frees a wasm object; after a panic mid-call it may still count as borrowed and refuse
 * (its memory is then lost). */
export function freeQuietly(o: { free(): void } | null | undefined): void {
  try {
    o?.free();
  } catch {
    // ignored: see above
  }
}

/** `advance_run`, through the recorder when there is one. A recorder that throws is
 * turned off (the record ends there) and the days play on without it. */
export function advance(state: string, n: number, watch = ''): Advanced {
  if (recorder) {
    try {
      return JSON.parse(recorder.advance_run(state, n, watch)) as Advanced;
    } catch (e) {
      dropRecorder(e);
    }
  }
  return engine.advanceRun(state, n, watch);
}

/** Records the state in hand (after actions). */
export function observe(state: string): void {
  if (!recorder) return;
  try {
    logRecord(JSON.parse(recorder.observe(state)) as RecordLine[]);
  } catch (e) {
    console.warn(`play record: ${e}`);
  }
}

/** An autopilot chunk of `chunk` days, the recorder following its days and looks. */
export function pilotStep(ap: Autopilot, chunk: number): AutopilotStatus {
  if (recorder) {
    try {
      const r = JSON.parse(ap.step_recorded(chunk, recorder)) as { status: AutopilotStatus; record: RecordLine[] };
      logRecord(r.record);
      return r.status;
    } catch (e) {
      dropRecorder(e);
    }
  }
  return JSON.parse(ap.step(chunk)) as AutopilotStatus;
}

/** What a play log's header carries about the game in hand. */
export interface LogGame {
  seed: string;
  scenario: Scenario | null;
  /** The state's own config (its `config` field). */
  config: unknown;
  configHash: string;
  /** (632) `Save.actionsFrom`: the actions before this tick are not held, so the log does not replay
   * from its seed. */
  actionsFrom?: number;
}

/** Starts a play log for the game in hand; `prior` are its actions taken before. */
export function openLog(g: LogGame, prior: Stamped[], humanFrom?: number, checkpoint?: CheckpointRef): string {
  const id = playlog.newCareerId(g.seed);
  playlog.open(id, {
    ...(humanFrom !== undefined ? { human_from_tick: humanFrom } : {}),
    ...(checkpoint ? { checkpoint } : {}),
    career: id,
    rules_revision: engine.rulesRevision(),
    config_hash: g.configHash,
    engine: engine.version(),
    config: g.config,
    seed: g.seed,
    scenario: g.scenario,
    prior_actions: prior,
    ...(g.actionsFrom === undefined ? {} : { actions_from_tick: g.actionsFrom }),
  });
  return id;
}
