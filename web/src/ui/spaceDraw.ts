// The Space screen's field (241): one fixed, close framing of Earth, the Moon off to one
// side, the swarm's scouts and Earth's warships, drawn with Matt's picked art
// (`src/assets/space/<id>.webp`: `space_art` for Earth, the Moon and Earth's ships, cut by
// experiments/results/241_space_view_rework/cut_sprites.py with `swarm_art`'s Resonator;
// the crystal Scout, Surveyor, Drone and Lancer and AEGIS from `first_contact_art_r1`/`_r2`,
// cut by experiments/results/261_wire_first_contact_art/cut.py).
// Display only: where each unit is, where it heads and when come from the engine's `swarm`
// view (points round Earth, the days a trip departs and lands). What is drawn on top is
// the client's: the tween along a trip, a scout's slow drift round its point while it
// dwells, the fleet's parking orbit at home, ships ringed round the scout they fight, and
// their fire. Rules: docs/rules/scouts.md; spec: docs/ui/space.md.

import type { Point, ScoutView, SwarmView, WarshipView } from '../engine';
import { stems } from './assets';
import { DEFS, LOOK, defIndex } from './battleData';
import { drawBackdrop, drawUnit, lerp, type Pt } from './battleDraw';

export const SPACE_ART: Record<string, string> = stems(
  import.meta.glob<string>('../assets/space/*.webp', { eager: true, query: '?url', import: 'default' }),
);

const IMAGES: Record<string, HTMLImageElement> = {};
function image(id: string): HTMLImageElement | null {
  const url = SPACE_ART[id];
  if (!url || typeof Image === 'undefined') return null;
  let im = IMAGES[id];
  if (!im) {
    im = new Image();
    im.src = url;
    IMAGES[id] = im;
  }
  return im.complete && im.naturalWidth > 0 ? im : null;
}

/** Each sprite's longest side as 240's picker showed it beside an Earth of 480 (its
 * `DISPLAY`): the field draws every one at that ratio to the Earth it draws. */
const SHOWN: Record<string, number> = {
  earth: 480,
  moon: 150,
  picket: 72,
  cutter: 72,
  hornet: 72,
  tender: 72,
  ranger: 80,
  carrier: 150,
  dreadnought: 170,
  aegis: 340, // 261: twice the Dreadnought (Matt: humanity's one supership)
  ark: 160,
  drone: 36,
  lancer: 64,
  mothership: 280,
  scout: 56,
  surveyor: 84,
};

/** The frame's look (display only, nothing a rule reads): Earth drawn at this share of
 * the area's clear disc; the frame a margin past the area so a sprite at its edge shows
 * whole; the Moon's place as a share of the area's half-sizes (upper right); a scout's
 * drift round its point (field units, days a loop); the fleet's parking orbit (its first
 * ring past Earth, the gap between rings and a ship's room on one, all in 240's picker
 * pixels like `SHOWN`, and a lap in seconds). */
const EARTH_SHARE = 0.88;
const MARGIN = 1.08;
const MOON_AT = { x: 0.8, y: -0.66 };
const DRIFT = 46;
const DRIFT_DAYS = 48;
const ORBIT_GAP = 60;
const RING_GAP = 90;
const ROOM = 88;
const LAP_S = 140;

/** The framing: its scale, Earth's drawn radius, the Moon's place, a picker pixel in field
 * units, and the canvas's half-width and half-height in field units. */
export type Frame = { scale: number; earth: number; moon: Pt; unit: number; hw: number; hh: number };

/** The fixed framing for a `w` by `h` canvas: the whole area in view, Earth at its center. */
export function frameOf(sw: SwarmView, w: number, h: number): Frame {
  const a = sw.area;
  const scale = Math.min(w / (2 * a.half_width * MARGIN), h / (2 * a.half_height * MARGIN));
  const earth = a.clear * EARTH_SHARE;
  const moon = { x: a.half_width * MOON_AT.x, y: a.half_height * MOON_AT.y };
  return { scale, earth, moon, unit: (2 * earth) / SHOWN.earth, hw: w / 2 / scale, hh: h / 2 / scale };
}

/** `p` kept `pad` inside the canvas, so what is drawn round a point near the area's edge (a
 * scout's drift, the ring of ships fighting it) stays in the frame. */
const keepIn = (f: Frame, p: Pt, pad: number): Pt => ({
  x: Math.max(-f.hw + pad, Math.min(f.hw - pad, p.x)),
  y: Math.max(-f.hh + pad, Math.min(f.hh - pad, p.y)),
});

/** A trip from `a` to `b` at share `k` (eased), and its heading: straight, or bowed out
 * round Earth when the straight line would cross it. */
function travel(f: Frame, a: Pt, b: Pt, k: number): { p: Pt; face: number } {
  const e = ease(k);
  const m = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const len2 = dx * dx + dy * dy || 1;
  const t = Math.max(0, Math.min(1, -(a.x * dx + a.y * dy) / len2));
  const near = Math.hypot(a.x + dx * t, a.y + dy * t);
  const clear = f.earth * 1.2;
  if (near >= clear) return { p: lerp(a, b, e), face: Math.atan2(dy, dx) };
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
  const u = 1 - e;
  const p = { x: u * u * a.x + 2 * u * e * c.x + e * e * b.x, y: u * u * a.y + 2 * u * e * c.y + e * e * b.y };
  const v = { x: 2 * u * (c.x - a.x) + 2 * e * (b.x - c.x), y: 2 * u * (c.y - a.y) + 2 * e * (b.y - c.y) };
  return { p, face: Math.atan2(v.y, v.x) };
}

/** A type's sprite size in field units (its longest side): units drawn `UNIT_BOOST` times
 * 240's ratio to Earth, so each type reads at a glance (Matt, 241: ships big and real). */
const UNIT_BOOST = 1.15;
export const sizeOf = (f: Frame, id: string): number => (SHOWN[id] ?? 60) * f.unit * (id === 'earth' || id === 'moon' ? 1 : UNIT_BOOST);

const pt = (p: Point): Pt => ({ x: Number(p.x), y: Number(p.y) });
const same = (a: Point, b: Point) => a.x === b.x && a.y === b.y;
const isHome = (p: Point) => Number(p.x) === 0 && Number(p.y) === 0;
const ease = (k: number) => (k < 0.5 ? 2 * k * k : 1 - (-2 * k + 2) ** 2 / 2);
const progress = (day: number, depart: number, land: number) => (land <= depart ? 1 : Math.min(1, Math.max(0, (day - depart) / (land - depart))));

/** A scout's drift off its point on (fractional) day `day`: a slow, slightly uneven loop. */
function drift(s: ScoutView, day: number): Pt {
  const t = (2 * Math.PI * day) / DRIFT_DAYS + s.number * 1.7;
  return { x: DRIFT * Math.cos(t) + 0.3 * DRIFT * Math.cos(2.3 * t), y: 0.7 * DRIFT * Math.sin(t) + 0.25 * DRIFT * Math.sin(1.6 * t) };
}

/** Where scout `s` is drawn on day `day`: drifting round its point, or darting from its
 * last point to its new one (round Earth, never across it); kept in the frame. */
export function scoutAt(f: Frame, s: ScoutView, day: number): Pt {
  const home = pt(s.at);
  const pad = sizeOf(f, s.kind) * 0.9 + 10 * f.unit;
  if (day >= s.land) {
    const d = drift(s, day);
    return keepIn(f, { x: home.x + d.x, y: home.y + d.y }, pad);
  }
  const a = pt(s.from);
  const da = drift(s, s.depart);
  const db = drift(s, s.land);
  const from = keepIn(f, { x: a.x + da.x, y: a.y + da.y }, pad);
  const to = keepIn(f, { x: home.x + db.x, y: home.y + db.y }, pad);
  return travel(f, from, to, progress(day, s.depart, s.land)).p;
}

/** A ship's parking slot at home, by its place `i` in a fleet of `n`: rings round Earth,
 * each ring's ships spread evenly round it, turning. */
function homeSlot(f: Frame, i: number, n: number, now: number): { p: Pt; face: number } {
  let ring = 0;
  let j = i;
  let left = n;
  for (;;) {
    const r = f.earth + (ORBIT_GAP + ring * RING_GAP) * f.unit;
    const room = Math.max(6, Math.floor((2 * Math.PI * r) / (ROOM * f.unit)));
    if (j < room) {
      const here = Math.max(1, Math.min(room, left));
      const a = (2 * Math.PI * j) / here + (ring % 2 ? 0.5 : 0) + ((now / 1000) * 2 * Math.PI) / LAP_S * (ring % 2 ? -1 : 1);
      return { p: { x: Math.cos(a) * r, y: Math.sin(a) * r }, face: a + (ring % 2 ? -Math.PI / 2 : Math.PI / 2) };
    }
    j -= room;
    left -= room;
    ring += 1;
  }
}

/** A ship's place in the ring round the scout it fights (`k` of `n`): the ring's center
 * kept far enough inside the frame that the whole ring shows. */
function ringSlot(f: Frame, scout: Pt, k: number, n: number, day: number): Pt {
  const r = (95 + 10 * n) * f.unit;
  const a = (2 * Math.PI * k) / Math.max(1, n) + day / 30;
  const o = keepIn(f, scout, r + 50 * f.unit);
  return { x: o.x + Math.cos(a) * r, y: o.y + Math.sin(a) * r };
}

type Drawn = { p: Pt; face: number; fighting: ScoutView | null };

/** Every warship's drawn place and heading on day `day`. */
export function shipsAt(f: Frame, sw: SwarmView, day: number, now: number): Drawn[] {
  const scouts = new Map(sw.scouts.map((s) => [s.number, s]));
  const n = sw.ships.length;
  // Each scout's ring: the ships after it whose trip ends at its point, in fleet order.
  const rings = new Map<number, number[]>();
  sw.ships.forEach((w, i) => {
    const s = w.target !== null ? scouts.get(w.target) : undefined;
    if (s && same(w.at, s.at)) rings.set(s.number, [...(rings.get(s.number) ?? []), i]);
  });
  const end = (w: WarshipView, i: number): { p: Pt; scout: ScoutView | null } => {
    if (isHome(w.at)) return { p: homeSlot(f, i, n, now).p, scout: null };
    const s = w.target !== null ? scouts.get(w.target) : undefined;
    if (s && same(w.at, s.at)) {
      const ring = rings.get(s.number) ?? [i];
      return { p: ringSlot(f, scoutAt(f, s, Math.max(day, s.land)), ring.indexOf(i), ring.length, day), scout: s };
    }
    return { p: pt(w.at), scout: null };
  };
  // The ships that left one point (not home) on one day: they set off from their slots in
  // the ring they fought in, so they never start stacked.
  const leaving = new Map<string, number[]>();
  sw.ships.forEach((w, i) => {
    if (isHome(w.from)) return;
    const key = `${w.from.x},${w.from.y},${w.depart}`;
    leaving.set(key, [...(leaving.get(key) ?? []), i]);
  });
  return sw.ships.map((w, i) => {
    const to = end(w, i);
    if (day >= w.land) {
      if (isHome(w.at)) {
        const h = homeSlot(f, i, n, now);
        return { p: h.p, face: h.face, fighting: null };
      }
      const s = to.scout;
      const fighting = s && day >= s.land ? s : null;
      const aim = s ? scoutAt(f, s, day) : to.p;
      return { p: to.p, face: Math.atan2(aim.y - to.p.y, aim.x - to.p.x), fighting };
    }
    let from = homeSlot(f, i, n, now).p;
    if (!isHome(w.from)) {
      const mates = leaving.get(`${w.from.x},${w.from.y},${w.depart}`) ?? [i];
      from = ringSlot(f, pt(w.from), mates.indexOf(i), mates.length, w.depart);
    }
    const go = travel(f, from, to.p, progress(day, w.depart, w.land));
    return { p: go.p, face: go.face, fighting: null };
  });
}

function sprite(ctx: CanvasRenderingContext2D, id: string, size: number, px: number, now: number, seed: number): void {
  const im = image(id);
  if (!im) {
    drawUnit(ctx, defIndex(id), size * 0.4, px, now, seed);
    return;
  }
  const k = size / Math.max(im.naturalWidth, im.naturalHeight);
  const w = im.naturalWidth * k;
  const h = im.naturalHeight * k;
  ctx.drawImage(im, -w / 2, -h / 2, w, h);
}

function hullBar(ctx: CanvasRenderingContext2D, p: Pt, width: number, top: number, share: number, px: number, hues: [string, string, string]): void {
  ctx.fillStyle = hues[0];
  ctx.fillRect(p.x - width / 2, top, width, 4 * px);
  ctx.fillStyle = share > 0.5 ? hues[1] : hues[2];
  ctx.fillRect(p.x - width / 2, top, width * Math.max(0, share), 4 * px);
}

/** The swarm's glow per scout type (its art's: Scout violet-magenta, Surveyor cyan). */
const GLOW: Record<string, string> = { scout: '#d65cff', surveyor: '#4fe3ff' };

/** Draws the field: `day` is the calendar day with its fraction (the tween's clock), `now`
 * the page's clock in ms (the parking orbit and the fire's flicker). */
export function drawSpace(ctx: CanvasRenderingContext2D, w: number, h: number, sw: SwarmView, day: number, now: number): void {
  drawBackdrop(ctx, w, h);
  const f = frameOf(sw, w, h);
  ctx.save();
  ctx.translate(w / 2, h / 2);
  ctx.scale(f.scale, f.scale);
  const px = 1 / f.scale;
  // Earth, and the Moon off to its upper right.
  const air = ctx.createRadialGradient(0, 0, f.earth * 0.95, 0, 0, f.earth * 1.18);
  air.addColorStop(0, 'rgba(90, 160, 255, 0.22)');
  air.addColorStop(1, 'rgba(90, 160, 255, 0)');
  ctx.fillStyle = air;
  ctx.beginPath();
  ctx.arc(0, 0, f.earth * 1.18, 0, Math.PI * 2);
  ctx.fill();
  for (const [id, at] of [['earth', { x: 0, y: 0 }], ['moon', f.moon]] as const) {
    const im = image(id);
    const size = sizeOf(f, id);
    if (im) {
      const k = size / Math.max(im.naturalWidth, im.naturalHeight);
      ctx.drawImage(im, at.x - (im.naturalWidth * k) / 2, at.y - (im.naturalHeight * k) / 2, im.naturalWidth * k, im.naturalHeight * k);
    } else {
      ctx.fillStyle = id === 'earth' ? '#2a6fb8' : '#8d9097';
      ctx.beginPath();
      ctx.arc(at.x, at.y, size / 2, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  const ships = shipsAt(f, sw, day, now);
  // Fire: each ship fighting its scout, a flickering line in its type's color.
  ships.forEach((d, i) => {
    if (!d.fighting) return;
    const kind = sw.ships[i].kind;
    const s = scoutAt(f, d.fighting, day);
    const flick = 0.5 + 0.5 * Math.sin(now / 90 + i * 2.1);
    ctx.strokeStyle = LOOK[kind]?.color ?? '#ffd35f';
    ctx.globalAlpha = 0.45 + 0.5 * flick;
    ctx.lineWidth = (2 + 2 * flick) * px;
    ctx.beginPath();
    ctx.moveTo(d.p.x, d.p.y);
    ctx.lineTo(s.x, s.y);
    ctx.stroke();
    ctx.globalAlpha = 0.7 * flick;
    ctx.fillStyle = '#fff2c4';
    ctx.beginPath();
    ctx.arc(s.x + Math.cos(now / 70 + i) * 8 * f.unit, s.y + Math.sin(now / 50 + i) * 8 * f.unit, (2 + 3 * flick) * px, 0, Math.PI * 2);
    ctx.fill();
    ctx.globalAlpha = 1;
  });
  // Scouts: a trail while darting, the sprite, its hull bar.
  for (const s of sw.scouts) {
    const p = scoutAt(f, s, day);
    const size = sizeOf(f, s.kind);
    const glow = GLOW[s.kind] ?? '#4fe3ff';
    if (day < s.land) {
      // The trail follows the dart's own path (bowed round Earth), fading behind it.
      const steps = 16;
      ctx.strokeStyle = glow;
      ctx.lineWidth = size * 0.25;
      ctx.lineCap = 'round';
      let q = scoutAt(f, s, s.depart);
      for (let k = 1; k <= steps; k++) {
        const r = scoutAt(f, s, s.depart + ((day - s.depart) * k) / steps);
        ctx.globalAlpha = (0.6 * k) / steps;
        ctx.beginPath();
        ctx.moveTo(q.x, q.y);
        ctx.lineTo(r.x, r.y);
        ctx.stroke();
        q = r;
      }
      ctx.globalAlpha = 1;
    }
    const halo = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, size * 1.1);
    halo.addColorStop(0, glow);
    halo.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.globalAlpha = 0.22;
    ctx.fillStyle = halo;
    ctx.beginPath();
    ctx.arc(p.x, p.y, size * 1.1, 0, Math.PI * 2);
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.save();
    ctx.translate(p.x, p.y);
    ctx.rotate(Math.sin(now / 2600 + s.number) * 0.25);
    sprite(ctx, s.kind, size, px, now, s.number);
    ctx.restore();
    hullBar(ctx, p, size * 1.3, p.y - size * 0.75 - 6 * px, Number(s.hull) / Number(s.max_hull), px, ['#2a1a14', '#ffb03d', '#ff4d3d']);
  }
  // Warships: sprites face +x; a hurt one (an arrival wave hurt it, the calendar mends it)
  // shows its hull.
  ships.forEach((d, i) => {
    const u = sw.ships[i];
    const size = sizeOf(f, u.kind);
    ctx.save();
    ctx.translate(d.p.x, d.p.y);
    ctx.rotate(d.face);
    sprite(ctx, u.kind, size, px, now, i);
    ctx.restore();
    const share = Number(u.hull) / Number(u.max_hull);
    if (share < 1) hullBar(ctx, d.p, size * 0.9, d.p.y - size * 0.55 - 5 * px, share, px, ['#14202a', '#5fd38a', '#ffb03d']);
  });
  ctx.restore();
}

/** A type's sprite as a small picture for the side panel (its name and what it does on
 * hover), or nothing when the type has no art. */
export function artUrl(id: string): string | undefined {
  return SPACE_ART[id];
}

export const typeName = (id: string): string => DEFS[defIndex(id)]?.name ?? id;
export const typeDoes = (id: string): string => DEFS[defIndex(id)]?.does ?? '';
