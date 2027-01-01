// The splash screen's picture (637, Matt) and everything that sits on it: the still painting, the
// places of the small pieces laid over it, and how they move. Places are in percent of the
// painting (x and widths of its width, y of its height), so they hold at every window size.
// Another painting is another `SplashScene`, its pieces cut by the scripts beside 637's write-up
// (experiments/results/637_splash_background_and_motion/art/).

import painting from '../assets/splash/behind.webp';
import beacon from '../assets/splash/light_beacon.webp';
import habitat1 from '../assets/splash/light_habitat1.webp';
import habitat2 from '../assets/splash/light_habitat2.webp';
import habitat3 from '../assets/splash/light_habitat3.webp';
import habitat4 from '../assets/splash/light_habitat4.webp';
import pad1 from '../assets/splash/light_pad1.webp';
import pad2 from '../assets/splash/light_pad2.webp';
import pad3 from '../assets/splash/light_pad3.webp';
import pad4 from '../assets/splash/light_pad4.webp';
import refinery1 from '../assets/splash/light_refinery1.webp';
import refinery2 from '../assets/splash/light_refinery2.webp';
import arm from '../assets/splash/excavator_arm.webp';
import body from '../assets/splash/excavator_body.webp';

/** Every number of the motion, in one place. Times in seconds, angles in degrees (up is plus). */
export const MOTION = {
  /** How often the pieces are moved. */
  stepMs: 50,
  /** How long the lights take to come into their rhythms, from as painted, when the splash opens. */
  wake: 5,
  /** `dim`: how far a light sinks below the painting, 0 (not at all) to 1 (a dull red glow, never
   * dark). `every`: how long one slow swell takes, times the light's own `pace`. */
  lights: {
    window: { dim: 0.6, every: 13 },
    lamp: { dim: 0.7, every: 9 },
    beacon: { dim: 0.75, every: 5 },
  },
  excavator: {
    /** Its creep, in percent of the painting's width a second. */
    speed: 0.22,
    /** How long it takes to get going, and to stop. */
    ease: 1.5,
    /** Bites it takes at a stop, and how long each is. */
    bites: 4,
    bite: 8,
    /** How long it stands still after digging, when no shuttle crosses. */
    rest: 5,
    /** The arm's angle on the move and at rest, at the top of a bite, and in the ground. */
    carry: 4,
    lift: 9,
    dig: -9,
  },
  shuttle: {
    /** The first one, from when the splash opens; then at least this long from one to the next.
     * Each waits for the excavator to have dug and stand still. */
    first: 60,
    every: 200,
    /** How long a crossing takes, and the share of it spent fading in, and again out. */
    crossing: 26,
    fade: 0.12,
  },
};

export type LightKind = keyof typeof MOTION.lights;

export interface SplashLight {
  id: string;
  kind: LightKind;
  /** Its patch: the painting there with the light turned down. */
  image: string;
  x: number;
  y: number;
  w: number;
  /** Its own rhythm: its swell's length over its kind's, and where in the swell it starts (0 to 1). */
  pace: number;
  phase: number;
}

export interface SplashScene {
  painting: string;
  lights: SplashLight[];
  excavator: {
    /** The machine's box: `w` of the painting's width, `h` of its height. `y` is its top. */
    w: number;
    h: number;
    y: number;
    /** The ground it works: where the box's left edge may be. Open and level from `from` to the box's
     * right edge at `to`, so nothing there should hide it. */
    from: number;
    to: number;
    /** Where it stops to dig, in shares of that ground, over and over. It backs up, never turns
     * round: the sun is painted on its left side. */
    stops: number[];
    /** Where it stands when nothing moves, a share too. */
    parked: number;
    /** The two pieces, in percent of the box; `pivot`: the arm's shoulder, in percent of the arm. */
    body: { image: string; x: number; y: number; w: number };
    arm: { image: string; x: number; y: number; w: number; pivot: [number, number] };
  };
  /** The shuttle's way across the far sky: start, a point that bends it, end. */
  shuttle: [from: [number, number], bend: [number, number], to: [number, number]];
}

export const SCENE: SplashScene = {
  painting,
  lights: [
    { id: 'habitat1', kind: 'window', image: habitat1, x: 47.383, y: 80.486, w: 2.227, pace: 1, phase: 0.1 },
    { id: 'habitat2', kind: 'window', image: habitat2, x: 49.805, y: 80.278, w: 2.227, pace: 1.37, phase: 0.65 },
    { id: 'habitat3', kind: 'window', image: habitat3, x: 52.148, y: 80.069, w: 2.148, pace: 0.83, phase: 0.4 },
    { id: 'habitat4', kind: 'window', image: habitat4, x: 56.914, y: 79.653, w: 2.07, pace: 1.19, phase: 0.9 },
    { id: 'refinery1', kind: 'window', image: refinery1, x: 78.203, y: 73.333, w: 2.188, pace: 1.53, phase: 0.25 },
    { id: 'refinery2', kind: 'window', image: refinery2, x: 79.922, y: 73.333, w: 2.148, pace: 1.09, phase: 0.75 },
    { id: 'pad1', kind: 'lamp', image: pad1, x: 60.078, y: 75.556, w: 2.656, pace: 1, phase: 0 },
    { id: 'pad2', kind: 'lamp', image: pad2, x: 64.062, y: 73.958, w: 2.656, pace: 1.23, phase: 0.3 },
    { id: 'pad3', kind: 'lamp', image: pad3, x: 72.578, y: 75.347, w: 2.656, pace: 0.89, phase: 0.55 },
    { id: 'pad4', kind: 'lamp', image: pad4, x: 70.859, y: 78.611, w: 1.445, pace: 1.41, phase: 0.8 },
    { id: 'beacon', kind: 'beacon', image: beacon, x: 85.703, y: 50.972, w: 4.297, pace: 1, phase: 0.5 },
  ],
  excavator: {
    w: 8.862,
    h: 4.991,
    y: 76.2,
    from: 20.4,
    to: 40,
    stops: [0.9, 0.55, 0.2, 0, 0.35, 0.7, 1],
    parked: 0.9,
    body: { image: body, x: 39.614, y: 16.522, w: 58.402 },
    arm: { image: arm, x: 0.386, y: 2.087, w: 42.865, pivot: [96.015, 70.968] },
  },
  shuttle: [
    [100.5, 42],
    [92, 20],
    [79, 7],
  ],
};
