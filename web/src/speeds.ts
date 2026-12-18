// The game speeds the player picks from (the clock runs them: clock.ts). The list and the
// fastest speed before Accelerated Scheduling are the engine's (398: the view's
// `game_speeds` and `slow_speed_max`, hh-core `programs::GAME_SPEEDS`; Matt,
// docs/rulings/game.md, *Speed*); this file only picks from them. Plain TypeScript, so the
// unit checks load it in Node.

/** A game speed, 0 being pause: one of the view's `game_speeds`. */
export type Speed = number;

/** What the view says about the speeds. */
export interface Speeds {
  game_speeds: readonly number[];
  slow_speed_max: number;
}

/** Whether `x` is one of the game's speeds. */
export function isSpeed(v: Speeds, x: unknown): x is Speed {
  return typeof x === 'number' && v.game_speeds.includes(x);
}

/** The speeds offered: those past `slow_speed_max` (50x and 200x) only once `fast` (the
 * view's `fast_speeds`). */
export function speedsOffered(v: Speeds, fast: boolean): readonly Speed[] {
  return fast ? v.game_speeds : v.game_speeds.filter((s) => s <= v.slow_speed_max);
}

/** A speed as offered now: one past the slow speeds drops to the slow maximum until `fast`. */
export function offeredSpeed(v: Speeds, s: Speed, fast: boolean): Speed {
  return fast || s <= v.slow_speed_max ? s : v.slow_speed_max;
}
