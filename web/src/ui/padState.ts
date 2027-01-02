// A pad's state, as its card, the Launch Pad building card and the nav tile show it, from the
// engine's pad view (no rule here: `ready` and `fueled` are the engine's). Pure, for Node.

import type { PadView, View } from '../engine';
import { panelText } from '../panelText.ts';

export type PadState = 'idle' | 'returning' | 'paused' | 'nocargo' | 'ready' | 'blocked' | 'at_reserve' | 'loading';

/** Inactive, returning after a launch (403: its `cooldown` days, when it neither loads nor
 * launches), paused, No cargo, ready, full but short of propellant or (405) of a launch's
 * energy (`blocked`), held at the player's reserve of its good (663), or loading. */
export function padState(p: PadView): PadState {
  const full = Number(p.cargo) >= Number(p.capacity);
  if (!p.active) return 'idle';
  if (p.cooldown > 0) return 'returning';
  if (p.paused) return 'paused';
  if (p.good === null) return 'nocargo';
  if (p.ready) return 'ready';
  if (full && !(p.fueled && p.powered)) return 'blocked';
  if (p.at_reserve) return 'at_reserve';
  return 'loading';
}

/** How many pads are full but can't launch for lack of propellant or (405) energy (Matt, 140:
 * the Launch Pad card and its nav tile turn yellow). */
export function padsShortOfFuel(pads: PadView[]): number {
  return pads.filter((p) => padState(p) === 'blocked').length;
}

/** The hover for that yellow state. */
export function shortOfFuelText(n: number): string {
  return panelText('dots.pads_short', { pads: n, s: n === 1 ? '' : 's' });
}

/** What the nav tiles' dots say now (the engine's pad, Earth Tech, Cortex and Chorus Tech views). */
export interface TileFlags {
  padReady: boolean;
  /** A working pad with No cargo loads nothing until the player picks one. */
  padNoCargo: boolean;
  padsNoFuel: number;
  /** A "Pick one" Earth Tech upgrade waits for the player (224). */
  etWaiting: boolean;
  cortexPoint: boolean;
  /** A free core some Chorus Tech pick could take (664). */
  coreFree: boolean;
}

type TileView = Pick<View, 'pads' | 'earth_tech' | 'cortex' | 'chorus'>;

export function tileFlags(v: TileView): TileFlags {
  return {
    padReady: v.pads.some((p) => padState(p) === 'ready'),
    padNoCargo: v.pads.some((p) => p.active && p.good === null),
    padsNoFuel: padsShortOfFuel(v.pads),
    etWaiting: !!v.earth_tech?.waiting,
    cortexPoint: !!v.cortex?.spendable,
    coreFree: !!v.chorus?.spendable,
  };
}

/** Each dot's words, its hover and accessible name (349: on the dot itself). */
export const DOT_TEXT = {
  get padReady() {
    return panelText('dots.pad_ready');
  },
  get padNoCargo() {
    return panelText('dots.pad_no_cargo');
  },
  get etWaiting() {
    return panelText('dots.pick');
  },
  get cortexPoint() {
    return panelText('dots.talent');
  },
  get coreFree() {
    return panelText('dots.core');
  },
};
