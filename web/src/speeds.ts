// The game speeds the player picks from (the clock runs them: clock.ts). The list and the
// fastest speed open now are the engine's (398, 563: the view's `game_speeds` and
// `speed_max`, hh-core `programs::GAME_SPEEDS` and `speed_max`; Matt,
// docs/rulings/game.md, *Speed*); this file only picks from them. Plain TypeScript, so the
// unit checks load it in Node.

/** A game speed, 0 being pause: one of the view's `game_speeds`. */
export type Speed = number;

/** What the view says about the speeds. */
export interface Speeds {
  game_speeds: readonly number[];
  speed_max: number;
}

/** Whether `x` is one of the game's speeds. */
export function isSpeed(v: Speeds, x: unknown): x is Speed {
  return typeof x === 'number' && v.game_speeds.includes(x);
}

/** The speeds offered: up to the fastest open now. */
export function speedsOffered(v: Speeds): readonly Speed[] {
  return v.game_speeds.filter((s) => s <= v.speed_max);
}

/** A speed as offered now: one not open yet drops to the fastest that is. */
export function offeredSpeed(v: Speeds, s: Speed): Speed {
  return Math.min(s, v.speed_max);
}
