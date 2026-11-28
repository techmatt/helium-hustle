// A pad's state, as its card, the Launch Pad building card and the nav tile show it, from the
// engine's pad view (no rule here: `ready` and `fueled` are the engine's). Pure, for Node.

import type { PadView } from '../engine';

export type PadState = 'idle' | 'paused' | 'nocargo' | 'ready' | 'blocked' | 'cooling' | 'loading';

/** Inactive, paused, No cargo, ready, full but short of propellant (`blocked`), full and
 * cooling down, or loading. */
export function padState(p: PadView): PadState {
  const full = Number(p.cargo) >= Number(p.capacity);
  if (!p.active) return 'idle';
  if (p.paused) return 'paused';
  if (p.good === null) return 'nocargo';
  if (p.ready) return 'ready';
  if (full && !p.fueled) return 'blocked';
  if (full && p.cooldown > 0) return 'cooling';
  return 'loading';
}

/** How many pads are full but can't launch for lack of propellant (Matt, 140: the Launch
 * Pad card and its nav tile turn yellow). */
export function padsShortOfFuel(pads: PadView[]): number {
  return pads.filter((p) => padState(p) === 'blocked').length;
}

/** The hover for that yellow state. */
export function shortOfFuelText(n: number): string {
  return `${n} pad${n === 1 ? '' : 's'} full, need propellant to launch`;
}
