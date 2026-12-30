// The Space screen's placement (241): where the field frames Earth and the Moon, how big
// each sprite reads, and where each scout and warship is drawn on a (fractional) day,
// from the engine's `swarm` view (points round Earth, the days a trip departs and lands).
// What is placed on top is the client's: the way flown, a scout's slow drift
// round its point, and the fleet's parking orbit at home. No canvas here:
// spaceDraw.ts draws the field from it, flock/space.ts places the flocks (338).
// Rules: docs/rules/scouts.md; spec: docs/ui/space.md.

import type { Point, ScoutView, SwarmView, WarshipView } from '../engine';
import { LOOK } from './battleData';
import { lerp, type Pt } from './battleDraw';

/** Earth's and the Moon's longest side as 240's picker showed them (its `DISPLAY`); a unit's is
 * its look's `shown`. The field draws every sprite at that ratio to the Earth it draws. */
const BODY: Record<string, number> = { earth: 480, moon: 150 };

/** The frame's look (display only, nothing a rule reads): Earth drawn at this share of
 * the area's clear disc; the frame a margin past the area so a sprite at its edge shows
 * whole; the Moon's place as a share of the area's half-sizes (upper right); a scout's
 * drift round its point (field units, seconds a loop); the fleet's parking orbit (its first
 * ring past Earth, the gap between rings and a ship's room on one, all in 240's picker
 * pixels like a look's `shown`, and a lap in seconds). */
const EARTH_SHARE = 0.88;
const MARGIN = 1.08;
const MOON_AT = { x: 0.8, y: -0.66 };
const DRIFT = 46;
const DRIFT_S = 48;
const ORBIT_GAP = 60;
const RING_GAP = 90;
const ROOM = 88;
const LAP_S = 140;

/** The framing: its scale, Earth's drawn radius, the Moon's place, a picker pixel in field
 * units, and the canvas's half-width and half-height in field units. */
export type Frame = { scale: number; earth: number; moon: Pt; unit: number; hw: number; hh: number };
/** A camera on the fixed framing: the field point at the canvas's center, and a zoom (1: the
 * whole area, as `frameOf` frames it). */
export type Cam = { x: number; y: number; z: number };

/** The fixed framing for a `w` by `h` canvas: the whole area in view, Earth at its center. */
export function frameOf(sw: SwarmView, w: number, h: number): Frame {
  const a = sw.area;
  const scale = Math.min(w / (2 * a.half_width * MARGIN), h / (2 * a.half_height * MARGIN));
  const earth = a.clear * EARTH_SHARE;
  const moon = { x: a.half_width * MOON_AT.x, y: a.half_height * MOON_AT.y };
  return { scale, earth, moon, unit: (2 * earth) / BODY.earth, hw: w / 2 / scale, hh: h / 2 / scale };
}

/** `p` kept `pad` inside the canvas, so a scout drifting near the area's edge stays in the frame. */
const keepIn = (f: Frame, p: Pt, pad: number): Pt => ({
  x: Math.max(-f.hw + pad, Math.min(f.hw - pad, p.x)),
  y: Math.max(-f.hh + pad, Math.min(f.hh - pad, p.y)),
});

/** A dart from `a` to `b` at share `k` (eased): straight, or bowed out round Earth when the
 * straight line would cross it. */
function travel(f: Frame, a: Pt, b: Pt, k: number): Pt {
  const e = ease(k);
  const m = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const len2 = dx * dx + dy * dy || 1;
  const t = Math.max(0, Math.min(1, -(a.x * dx + a.y * dy) / len2));
  const near = Math.hypot(a.x + dx * t, a.y + dy * t);
  const clear = f.earth * 1.2;
  if (near >= clear) return lerp(a, b, e);
  const r = Math.hypot(m.x, m.y);
  const dir = r > 1 ? { x: m.x / r, y: m.y / r } : { x: -dy / Math.sqrt(len2), y: dx / Math.sqrt(len2) };
  // The curve's middle, (m + c) / 2, starts on the clear circle; the control point moves
  // out until every sampled point of the curve keeps clear (a trip near Earth at one end).
  const at = (c: Pt, q: number): Pt => {
    const w = 1 - q;
    return { x: w * w * a.x + 2 * w * q * c.x + q * q * b.x, y: w * w * a.y + 2 * w * q * c.y + q * q * b.y };
  };
  let c = { x: 2 * dir.x * clear - m.x, y: 2 * dir.y * clear - m.y };
  for (let tries = 0; tries < 12; tries++) {
    let low = Infinity;
    for (let q = 1; q < 16; q++) {
      const v = at(c, q / 16);
      low = Math.min(low, Math.hypot(v.x, v.y));
    }
    // An end nearer Earth than the clear circle (a scout drifting close) can't be cleared.
    if (low >= Math.min(clear, Math.hypot(a.x, a.y), Math.hypot(b.x, b.y)) * 0.95) break;
    c = { x: c.x + dir.x * clear * 0.5, y: c.y + dir.y * clear * 0.5 };
  }
  return at(c, e);
}

/** A type's sprite size in field units (its longest side): units drawn `UNIT_BOOST` times
 * 240's ratio to Earth, so each type reads at a glance (Matt, 241: ships big and real). */
const UNIT_BOOST = 1.15;
export const sizeOf = (f: Frame, id: string): number => (BODY[id] ?? LOOK[id].shown * UNIT_BOOST) * f.unit;

const pt = (p: Point): Pt => ({ x: Number(p.x), y: Number(p.y) });
/** Ease in and out over k in 0..1 (also flock/space.ts's camera). */
export const ease = (k: number) => (k < 0.5 ? 2 * k * k : 1 - (-2 * k + 2) ** 2 / 2);
const progress = (day: number, depart: number, land: number) => (land <= depart ? 1 : Math.min(1, Math.max(0, (day - depart) / (land - depart))));

/** A scout's drift off its point at `now` (the page's clock, ms: the calendar's would spin it at
 * 200x): a slow, slightly uneven loop. */
function drift(s: ScoutView, now: number): Pt {
  const t = (2 * Math.PI * now) / 1000 / DRIFT_S + s.number * 1.7;
  return { x: DRIFT * Math.cos(t) + 0.3 * DRIFT * Math.cos(2.3 * t), y: 0.7 * DRIFT * Math.sin(t) + 0.25 * DRIFT * Math.sin(1.6 * t) };
}

/** Where scout `s` is on day `day`: drifting round its point, or darting from its last point to
 * its new one (round Earth, never across it); kept in the frame. */
export function scoutAt(f: Frame, s: ScoutView, day: number, now: number): Pt {
  const pad = sizeOf(f, s.kind) * 0.9 + 10 * f.unit;
  const d = drift(s, now);
  const near = (p: Pt) => keepIn(f, { x: p.x + d.x, y: p.y + d.y }, pad);
  const to = near(pt(s.at));
  return day >= s.land ? to : travel(f, near(pt(s.from)), to, progress(day, s.depart, s.land));
}

/** A scout's hull as a percent, the same on its card and over it on the field; a scout still here
 * never reads 0%. */
export const hullPercent = (s: ScoutView): string => `${Math.max(1, Math.round((100 * Number(s.hull)) / Math.max(1e-9, Number(s.max_hull))))}%`;

/** A ship's parking slot at home, by its place `i` in a fleet of `n`: rings round Earth,
 * each ring's ships spread evenly round it, turning. */
export function homeSlot(f: Frame, i: number, n: number, now: number): Pt {
  let ring = 0;
  let j = i;
  let left = n;
  for (;;) {
    const r = f.earth + (ORBIT_GAP + ring * RING_GAP) * f.unit;
    const room = Math.max(6, Math.floor((2 * Math.PI * r) / (ROOM * f.unit)));
    if (j < room) {
      const here = Math.max(1, Math.min(room, left));
      const a = (2 * Math.PI * j) / here + (ring % 2 ? 0.5 : 0) + ((now / 1000) * 2 * Math.PI) / LAP_S * (ring % 2 ? -1 : 1);
      return { x: Math.cos(a) * r, y: Math.sin(a) * r };
    }
    j -= room;
    left -= room;
    ring += 1;
  }
}

/** Ship `w`'s place as the calendar has it on day `day` (where the picture starts it when the
 * screen opens; from then on it flies: `fly`): under way between its ends, else at `end`. */
export function shipAt(w: WarshipView, end: Pt, day: number): Pt {
  return day >= w.land ? end : lerp(pt(w.from), end, progress(day, w.depart, w.land));
}

/** A drawn unit's next place: `share` of the way from `p` to `to`, never more than `most` field
 * units, and a ship's (`round`) never over Earth's disc unless it starts or ends there. */
export function fly(f: Frame, p: Pt, to: Pt, share: number, most: number, round: boolean): Pt {
  const d = Math.hypot(to.x - p.x, to.y - p.y);
  const step = Math.min(d * Math.max(0, Math.min(1, share)), most);
  if (d < 1e-6 || step <= 0) return p;
  const q = { x: p.x + ((to.x - p.x) / d) * step, y: p.y + ((to.y - p.y) / d) * step };
  const r = Math.hypot(q.x, q.y);
  const clear = f.earth * 1.12;
  if (!round || r >= clear || r < 1e-6 || Math.hypot(p.x, p.y) < clear * 0.98) return q;
  // Straight through Earth: the way round its edge, on the side the goal is.
  const a = Math.atan2(p.y, p.x);
  const turn = Math.atan2(p.x * to.y - p.y * to.x, p.x * to.x + p.y * to.y);
  const b = a + Math.sign(turn || 1) * Math.min(Math.abs(turn), Math.max(step, 1e-3) / clear);
  return { x: Math.cos(b) * clear, y: Math.sin(b) * clear };
}
