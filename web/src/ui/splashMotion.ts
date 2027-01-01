// How the splash screen's pieces move (637, Matt: alive at a glance, calm after a minute): where
// each is at a second of the splash's own clock. Only arithmetic, no drawing and no chance, so a
// check can run an hour of it. At most one thing moves at a time, the lights aside: the excavator
// travels, digs, then stands still, and a shuttle crosses only while it stands.

import type { MOTION, SplashLight, SplashScene } from './splashScene';

type Motion = typeof MOTION;

export interface SplashFrame {
  /** Each light's patch, 0 (as painted) up to its kind's `dim`. */
  lights: number[];
  /** The left edge of the excavator's box, in percent of the painting; its arm, in degrees, up plus. */
  excavator: { x: number; arm: number };
  /** Null: none in the sky. */
  shuttle: { x: number; y: number; opacity: number } | null;
  doing: Doing;
}

export type Doing = 'travel' | 'dig' | 'rest' | 'shuttle';

const smooth = (u: number): number => u * u * (3 - 2 * u);
const between = (a: number, b: number, u: number): number => a + (b - a) * u;

/** A light's patch: a slow swell with a slower one across it, so no two turns are quite alike. */
export function lightAt(l: SplashLight, m: Motion, t: number): number {
  const { dim, every } = m.lights[l.kind];
  const turn = t / (every * l.pace) + l.phase;
  const wave = 0.75 * Math.cos(2 * Math.PI * turn) + 0.25 * Math.cos(2 * Math.PI * (turn * 0.381 + l.phase));
  return dim * (0.5 - 0.5 * wave);
}

/** How far along a move of `dur` seconds it is at `t`: an even pace, eased in and out over `ease`. */
function along(t: number, dur: number, ease: number): number {
  const e = Math.min(ease, dur / 2);
  const full = dur - e;
  if (t < e) return (t * t) / (2 * e) / full;
  if (t > dur - e) return 1 - (dur - t) ** 2 / (2 * e) / full;
  return (t - e / 2) / full;
}

/** The arm through one bite: up, down into the ground, a drag through it, and back. */
function biteAt(u: number, x: Motion['excavator']): number {
  if (u < 0.2) return between(x.carry, x.lift, smooth(u / 0.2));
  if (u < 0.5) return between(x.lift, x.dig, smooth((u - 0.2) / 0.3));
  if (u < 0.65) return x.dig;
  return between(x.dig, x.carry, smooth((u - 0.65) / 0.35));
}

/** With nothing moving: the painting's own lights, the excavator parked, an empty sky. */
export function stillFrame(s: SplashScene, m: Motion): SplashFrame {
  return { lights: s.lights.map(() => 0), excavator: { x: ground(s, s.excavator.parked), arm: m.excavator.carry }, shuttle: null, doing: 'rest' };
}

const ground = ({ excavator: e }: SplashScene, share: number): number => between(e.from, e.to - e.w, share);

/** The pieces at `t` seconds, for a `t` that only grows (it remembers the step it is in). It opens
 * as `stillFrame` is: the lights as painted, the excavator setting off from its parked place. */
export function splashMotion(s: SplashScene, m: Motion): (t: number) => SplashFrame {
  const x = m.excavator;
  const { stops } = s.excavator;
  let stop = -1;
  let began = 0;
  let doing: Doing = 'rest';
  let lasts = 0;
  let from = ground(s, s.excavator.parked);
  let to = from;
  let due = m.shuttle.first;

  /** The next step, begun where the last one ended. */
  const next = () => {
    began += lasts;
    if (doing === 'travel') {
      doing = 'dig';
      from = to;
      lasts = x.bites * x.bite;
    } else if (doing === 'dig') {
      doing = began >= due ? 'shuttle' : 'rest';
      if (doing === 'shuttle') due = began + m.shuttle.every;
      lasts = doing === 'shuttle' ? m.shuttle.crossing : x.rest;
    } else {
      doing = 'travel';
      do {
        stop = (stop + 1) % stops.length;
        to = ground(s, stops[stop]);
      } while (to === from);
      lasts = Math.abs(to - from) / x.speed + x.ease;
    }
  };
  next();

  return (t) => {
    while (t >= began + lasts) next();
    const into = t - began;
    let shuttle: SplashFrame['shuttle'] = null;
    if (doing === 'shuttle') {
      const u = into / lasts;
      const [a, b, c] = s.shuttle;
      const at = (i: 0 | 1) => (1 - u) ** 2 * a[i] + 2 * u * (1 - u) * b[i] + u * u * c[i];
      shuttle = { x: at(0), y: at(1), opacity: smooth(Math.min(1, u / m.shuttle.fade, (1 - u) / m.shuttle.fade)) };
    }
    return {
      lights: s.lights.map((l) => lightAt(l, m, t) * smooth(Math.min(1, t / m.wake))),
      excavator: {
        x: doing === 'travel' ? between(from, to, along(into, lasts, x.ease)) : from,
        arm: doing === 'dig' ? biteAt((into % x.bite) / x.bite, x) : x.carry,
      },
      shuttle,
      doing,
    };
  };
}
