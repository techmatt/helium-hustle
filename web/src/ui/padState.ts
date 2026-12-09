// A pad's state, as its card, the Launch Pad building card and the nav tile show it, from the
// engine's pad view (no rule here: `ready` and `fueled` are the engine's). Pure, for Node.

import type { PadView, View } from '../engine';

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

/** What the nav tiles' dots say now (the engine's pad, Earth Tech and Cortex views). */
export interface TileFlags {
  padReady: boolean;
  /** A working pad with No cargo loads nothing until the player picks one. */
  padNoCargo: boolean;
  padsNoFuel: number;
  /** A "Pick one" Earth Tech upgrade waits for the player (224). */
  etWaiting: boolean;
  cortexPoint: boolean;
}

type TileView = Pick<View, 'pads' | 'earth_tech' | 'cortex'>;

export function tileFlags(v: TileView): TileFlags {
  return {
    padReady: v.pads.some((p) => padState(p) === 'ready'),
    padNoCargo: v.pads.some((p) => p.active && p.good === null),
    padsNoFuel: padsShortOfFuel(v.pads),
    etWaiting: !!v.earth_tech?.waiting,
    cortexPoint: !!v.cortex?.spendable,
  };
}

/** Each dot's words, as a tile's help card lists them in its "Now" row (302). */
export const DOT_TEXT = {
  padReady: 'A pad is ready to launch',
  padNoCargo: 'A pad has No cargo: pick one',
  etWaiting: 'An Earth Tech upgrade waits for your pick',
  cortexPoint: 'A talent point to spend: an open talent could take it',
};

/** A tile's "Now" row: what its dots say today, in the dots' order; empty for none. */
export function tileNow(f: TileFlags, id: string): string[] {
  const out: string[] = [];
  if (id === 'launch_pads') {
    if (f.padReady) out.push(DOT_TEXT.padReady);
    if (f.padNoCargo) out.push(DOT_TEXT.padNoCargo);
    if (f.padsNoFuel > 0) out.push(shortOfFuelText(f.padsNoFuel));
  }
  if (id === 'earth_lab' && f.etWaiting) out.push(DOT_TEXT.etWaiting);
  if (id === 'cortex' && f.cortexPoint) out.push(DOT_TEXT.cortexPoint);
  return out;
}
