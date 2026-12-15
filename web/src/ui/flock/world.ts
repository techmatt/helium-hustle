// The space battle's picture (336's prototype, the game's since 338): each battle unit drawn
// as a flock of small craft (or one big ship), with momentum, banking, engine trails,
// weapons, impacts and debris. Display only: where a unit is, its hull, who fires at whom and
// who dies all come from the driver (an arrival wave's replay, `wave.ts`; the Space field's
// calendar and its staged scout fights, `space.ts`); nothing here decides a fight.
// Spec: docs/ui/battle-view.md, *The arrival's picture*.

import { BATTLE_CONFIG, DEFS, LOOK, FIELD, type AbilityKind, type Def } from '../battleData';
import { drawBackdrop } from '../battleDraw';
import { SPACE_ART } from '../spaceDraw';

/** The Carrier's escort pair as the engine reads it (configs/battle.json `pairs`): its reach
 * and whether it boosts small ships. Read for the picture, not applied. */
const ESCORT = (() => {
  const pairs = (JSON.parse(BATTLE_CONFIG) as { pairs?: { list?: { from: string; to: string; reach: string }[] } }).pairs?.list ?? [];
  const p = pairs.find((x) => x.from === 'carrier');
  return { reach: p ? Number(p.reach) : 0, small: p?.to === 'small' };
})();

/** The flocks' look, fixed (Matt, Dec 11: no slider, no effects-quality setting). Craft a
 * flock at full hull: Earth's wings 8 (336's 6, grown with 337's ships three times stronger,
 * so fewer of them), a Drone cloud 8, a Lancer pack 3. Display numbers, not rules. */
export const P = {
  earthCraft: 8,
  droneCraft: 8,
  lancerCraft: 3,
  inertia: 1,
  turn: 3.5,
  cohesion: 1,
  separation: 1,
  particles: 1,
  craftSize: 1,
} as const;

/** The most particles alive at once: the frame's cost stays flat in a big fight (200x). */
const MAX_PARTS = 2500;

export type UnitIn = { id: number; def: number; x: number; y: number; share: number };
export type ShotIn = { from: number; to: number; kind: AbilityKind };
/** A unit's end: destroyed, or (`away`) gone from the field unharmed. */
export type DeathIn = { id: number; x: number; y: number; away?: boolean };

type Style = 'wing' | 'cloud' | 'pack' | 'single';
const STYLE: Record<string, Style> = {
  picket: 'wing',
  cutter: 'wing',
  hornet: 'wing',
  ranger: 'wing',
  drone: 'cloud',
  lancer: 'pack',
};
/** A craft's drawn size in screen pixels (before the size slider). */
const PX: Record<string, number> = {
  picket: 15,
  cutter: 16,
  hornet: 16,
  ranger: 18,
  tender: 24,
  carrier: 46,
  dreadnought: 54,
  ark: 46,
  aegis: 96,
  drone: 10,
  lancer: 15,
  mothership: 110,
  scout: 26,
  surveyor: 32,
};

const TAU = Math.PI * 2;
export const rnd = (a: number, b: number) => a + Math.random() * (b - a);
const clamp = (v: number, a: number, b: number) => (v < a ? a : v > b ? b : v);
/** The arrival battle's Earth view (357), half its width and least half height in field
 * units: past the Moon (drawn at x 760) with room round it. */
const BOX_HALF_W = 900;
const BOX_HALF_H = 560;
// Closed form: a wing's loop and a craft's heading build up turns without bound.
const wrap = (a: number) => a - TAU * Math.round(a / TAU);
/** A whole count from a fractional expectation (particle density). */
const many = (n: number) => {
  const k = n * P.particles;
  return Math.floor(k) + (Math.random() < k - Math.floor(k) ? 1 : 0);
};

// ---------- sprites, scaled once into small canvases ----------

const SPRITES = new Map<string, HTMLCanvasElement | null>();
function sprite(id: string): HTMLCanvasElement | null {
  if (SPRITES.has(id)) return SPRITES.get(id) ?? null;
  const url = SPACE_ART[id];
  SPRITES.set(id, null);
  if (!url) return null;
  const im = new Image();
  im.onload = () => {
    const side = id === 'earth' || id === 'moon' || id === 'mothership' || id === 'aegis' ? 360 : 128;
    const k = side / Math.max(im.naturalWidth, im.naturalHeight);
    const c = document.createElement('canvas');
    c.width = Math.max(1, Math.round(im.naturalWidth * k));
    c.height = Math.max(1, Math.round(im.naturalHeight * k));
    c.getContext('2d')?.drawImage(im, 0, 0, c.width, c.height);
    SPRITES.set(id, c);
  };
  im.src = url;
  return null;
}

// ---------- craft and flocks ----------

type Craft = {
  x: number;
  y: number;
  vx: number;
  vy: number;
  h: number;
  bank: number;
  trail: number[];
  slot: number;
  seed: number;
  /** 0 in formation, 1 strafing in, 2 strafing out (wings). */
  mode: number;
  t: number;
  jx: number;
  jy: number;
  hitAt: number;
  /** A launched craft (Carrier, mothership): its sprite, life left, and whether it reached its flock. */
  extra?: { sprite: string; life: number; joined: boolean };
};

class Group {
  def: Def;
  style: Style;
  ax = 0;
  ay = 0;
  avx = 0;
  avy = 0;
  heading = 0;
  share = 1;
  craft: Craft[] = [];
  extras: Craft[] = [];
  target: number | null = null;
  firedAt = -99;
  launchIn = rnd(0.5, 1.5);
  /** A wing holding station: its loop's phase. */
  idle = false;
  loop = rnd(0, TAU);
  seen = true;
  /** A wing closing on the enemy with nothing in range yet (338): it weaves and sends craft
   * ahead on runs toward `near`, the nearest enemy, so it never just drifts in. */
  advancing = false;
  near: Group | null = null;
  constructor(
    public id: number,
    public defIdx: number,
    x: number,
    y: number,
  ) {
    this.def = DEFS[defIdx];
    this.style = STYLE[this.def.id] ?? 'single';
    this.ax = x;
    this.ay = y;
    this.heading = Math.atan2(-y, -x) + (this.def.human ? Math.PI : 0);
  }
  get human(): boolean {
    return this.def.human;
  }
  /** Screen pixels (times the world's `sizeK`). */
  sizeK = 1;
  get size(): number {
    return (PX[this.def.id] ?? 16) * (this.style === 'single' ? 1 : P.craftSize) * this.sizeK;
  }
  want(): number {
    if (this.style === 'single') return 1;
    const n = this.style === 'wing' ? P.earthCraft : this.style === 'cloud' ? P.droneCraft : P.lancerCraft;
    return Math.max(1, Math.ceil(this.share * n - 1e-6));
  }
  all(): Craft[] {
    return this.extras.length ? this.craft.concat(this.extras.filter((e) => e.extra?.joined)) : this.craft;
  }
  pick(): Craft | undefined {
    const a = this.all();
    return a[(Math.random() * a.length) | 0];
  }
}

// ---------- effects ----------

type Part = {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  max: number;
  size: number;
  color: string;
  kind: 'spark' | 'fire' | 'smoke' | 'debris' | 'flash' | 'ring' | 'glint';
  rot: number;
  vr: number;
  drag: number;
  /** Debris: its hot edge's color. */
  glow?: string;
};
type Bolt = {
  kind: 'tracer' | 'missile' | 'slug';
  x: number;
  y: number;
  vx: number;
  vy: number;
  to: Craft;
  tg: Group;
  color: string;
  speed: number;
  life: number;
  dmg: number;
  smokeIn: number;
};
type Beam = { a: Craft; b: Craft; life: number; max: number; color: string; width: number; kind: 'lance' | 'rail' | 'repair' };

/** Each side at a glance (Matt, Dec 11: one color for a side's trails, shots and rings, the
 * opposite for the other's): Earth's azure, the swarm's orange-red, as the Space cards' blue
 * and red. Explosions burn hot on both; debris keeps each side's art (bronze hulls, crystal). */
export const SIDE = {
  human: {
    trail: '80,170,255',
    engine: '#8fd0ff',
    tracer: '#9fdcff',
    lance: '#5cb8ff',
    missile: '#bfe6ff',
    hot: ['#f0f8ff', '#ffc070', '#ff8a4a'],
    debris: ['#8c7c6c', '#a89070', '#5e5650'],
    ember: '#ffb35f',
    shield: '#5cb8ff',
    spark: '#d8f0ff',
    warp: '#7cc4ff',
    flak: '#a8dcff',
  },
  swarm: {
    trail: '255,96,56',
    engine: '#ff9a6a',
    tracer: '#ff7a4a',
    lance: '#ff5a3c',
    missile: '#ffb08a',
    flak: '#ffb08a',
    hot: ['#fff0e0', '#ff9a50', '#ff4a2a'],
    debris: ['#5fd8f0', '#9a6cff', '#3fa8c8'],
    ember: '#ff9a6a',
    shield: '#ff6a4a',
    spark: '#ffd0b0',
    warp: '#ff5a3c',
  },
};
const side = (human: boolean) => (human ? SIDE.human : SIDE.swarm);

/** The last framed picture's craft count and those outside the canvas (341; read by
 * `hhDebug.flock()` for the browser checks, display only). */
export type FlockFrame = { craft: number; outside: number; scale: number; w: number; h: number; t: number };
let lastFrame: FlockFrame | null = null;
export const flockFrame = (): FlockFrame | null => lastFrame;

/** A box in field units (`World.bounds`). */
export type Box = { x0: number; x1: number; y0: number; y1: number };

/** The share of a box's half size inside which a place is left as it is; past it, places
 * ease toward the edge and never cross it (357). */
const BOX_FREE = 0.8;

/** A place eased into [lo, hi] (357): unchanged in the box's inner `BOX_FREE`, past it
 * squeezed (tanh) into the rest, so a unit far outside sits just inside the edge. */
export function softIn(v: number, lo: number, hi: number): number {
  const mid = (lo + hi) / 2;
  const half = (hi - lo) / 2;
  if (half <= 0) return mid;
  const d = v - mid;
  const free = half * BOX_FREE;
  if (Math.abs(d) <= free) return v;
  const room = half - free;
  return mid + Math.sign(d) * (free + room * Math.tanh((Math.abs(d) - free) / room));
}

export class World {
  groups = new Map<number, Group>();
  parts: Part[] = [];
  bolts: Bolt[] = [];
  beams: Beam[] = [];
  /** The camera's shake (field units), set by a big death and dying away. */
  shake = 0;
  t = 0;
  /** Earth fallen: 0 to 1. */
  fallen = 0;
  lost = false;
  scale = 1;
  camX = 0;
  camY = 0;
  lastDraw = 0;
  /** Blasts still to come (a big ship's chain). */
  later: { at: number; x: number; y: number; vx: number; vy: number; s: number; human: boolean; last: boolean }[] = [];
  /** Screen pixels a panel covers on the left (none in the game). */
  inset = 0;
  /** Drawn over the Space field (`space.ts`): no camera, backdrop or Earth of its own, in
   * the caller's transform at `scale`. */
  overlay = false;
  /** Sprites this many times their `PX` (the Space field's closer framing). */
  sizeK = 1;
  /** The Earth view's box (357, Matt): units' places are eased inside it and craft near its
   * edges steer back in, so the camera never zooms out past it. Null: no box. */
  bounds: Box | null = null;
  w = 0;
  h = 0;

  reset(): void {
    this.groups.clear();
    this.parts = [];
    this.bolts = [];
    this.beams = [];
    this.later = [];
    this.shake = 0;
    this.fallen = 0;
    this.lost = false;
    this.lastDraw = 0;
  }

  /** Field units a screen pixel. */
  get unit(): number {
    return 1 / this.scale;
  }

  /** One update: the driver's units (interpolated), this step's shots and deaths, and the
   * step's sim seconds. */
  update(units: UnitIn[], shots: ShotIn[], deaths: DeathIn[], dt: number, warp: boolean): void {
    this.t += dt;
    for (const g of this.groups.values()) g.seen = false;
    const box = this.bounds;
    for (const unit of units) {
      // 357: a unit's place eased inside the Earth view's box (display only).
      const u = box ? { ...unit, x: softIn(unit.x, box.x0, box.x1), y: softIn(unit.y, box.y0, box.y1) } : unit;
      let g = this.groups.get(u.id);
      if (!g) {
        g = new Group(u.id, u.def, u.x, u.y);
        g.sizeK = this.sizeK;
        this.groups.set(u.id, g);
        if (warp && !g.human) this.warpIn(u.x, u.y, g);
      }
      g.seen = true;
      // A jump no craft could fly (the calendar at 200x carries a ship across the field in a
      // frame): the flock moves with it, formation kept, its trails cut.
      const jx = u.x - g.ax;
      const jy = u.y - g.ay;
      if (Math.hypot(jx, jy) > Math.max(80 * this.unit, 900 * dt)) {
        for (const c of g.craft.concat(g.extras)) {
          c.x += jx;
          c.y += jy;
          c.trail.length = 0;
        }
        g.avx = 0;
        g.avy = 0;
      } else if (dt > 0) {
        const vx = jx / dt;
        const vy = jy / dt;
        const k = clamp(dt * 6, 0, 1);
        g.avx += (vx - g.avx) * k;
        g.avy += (vy - g.avy) * k;
      }
      g.ax = u.x;
      g.ay = u.y;
      g.share = clamp(u.share, 0, 1);
    }
    for (const d of deaths) {
      const g = this.groups.get(d.id);
      if (!g) continue;
      if (d.away) {
        // Gone, not destroyed (a scout teleporting away): a warp ring where it was.
        const c = g.craft[0];
        if (c) this.warpIn(c.x, c.y, g);
        this.groups.delete(g.id);
      } else this.kill(g);
    }
    for (const g of [...this.groups.values()]) if (!g.seen) this.kill(g);
    for (const s of shots) this.fire(s);

    // Substeps keep fast playback stable.
    const n = Math.max(1, Math.ceil(dt / 0.025));
    for (let i = 0; i < n; i++) this.step(dt / n);
  }

  private warpIn(x: number, y: number, g: Group): void {
    const big = g.style === 'single';
    this.parts.push(part(x, y, 0, 0, big ? 0.9 : 0.45, (big ? 70 : 26) * this.unit, side(g.human).warp, 'ring'));
    this.parts.push(part(x, y, 0, 0, 0.3, (big ? 40 : 14) * this.unit, side(g.human).hot[0], 'flash'));
  }

  /** A unit's end: every craft blows up; a big one shakes the frame. */
  private kill(g: Group): void {
    for (const c of g.craft) this.explode(c.x, c.y, c.vx, c.vy, g.style === 'single' ? (g.def.boss ? 6 : g.def.big ? 3.5 : 1.6) : 1, g.human);
    for (const e of g.extras) this.explode(e.x, e.y, e.vx, e.vy, 0.6, g.human);
    if (g.def.big || g.def.boss) {
      this.shake = Math.max(this.shake, g.def.boss ? 22 : 9);
      // A big hull goes in a chain of secondary blasts across its length.
      const c = g.craft[0];
      if (c) {
        const n = g.def.boss ? 9 : 3;
        const r = g.size * 0.4 * this.unit;
        for (let i = 1; i <= n; i++)
          this.later.push({ at: this.t + i * rnd(0.08, 0.22), x: c.x + rnd(-r, r), y: c.y + rnd(-r, r), vx: c.vx * 0.3, vy: c.vy * 0.3, s: g.def.boss ? rnd(1.5, 3.5) : rnd(0.8, 1.6), human: g.human, last: i === n && g.def.boss });
      }
    }
    this.groups.delete(g.id);
  }

  explode(x: number, y: number, vx: number, vy: number, s: number, human: boolean): void {
    const u = this.unit;
    const sd = side(human);
    const hot = sd.hot;
    this.parts.push(part(x, y, vx * 0.3, vy * 0.3, 0.14 + 0.06 * s, 11 * s * u, hot[0], 'flash'));
    if (s >= 2.5) this.parts.push(part(x, y, 0, 0, 0.5 + 0.12 * s, 40 * s * u, hot[0], 'ring'));
    for (let i = many(4 * s); i > 0; i--) {
      const a = rnd(0, TAU);
      const v = rnd(10, 60) * Math.sqrt(s);
      this.parts.push(part(x, y, vx * 0.4 + Math.cos(a) * v, vy * 0.4 + Math.sin(a) * v, rnd(0.4, 0.9), rnd(4, 9) * Math.sqrt(s) * u, hot[1 + ((Math.random() * 2) | 0)], 'fire', 1.6));
    }
    for (let i = many(7 * Math.sqrt(s)); i > 0; i--) {
      const a = rnd(0, TAU);
      const v = rnd(120, 320) * Math.sqrt(s);
      this.parts.push(part(x, y, vx * 0.5 + Math.cos(a) * v, vy * 0.5 + Math.sin(a) * v, rnd(0.2, 0.55), rnd(1, 2) * u, hot[0], 'spark', 2.5));
    }
    for (let i = many(3 * s + 1); i > 0; i--) {
      const a = rnd(0, TAU);
      const v = rnd(20, 90) * Math.sqrt(s);
      const p = part(x, y, vx * 0.7 + Math.cos(a) * v, vy * 0.7 + Math.sin(a) * v, rnd(2.5, 7), rnd(1, 2.4) * Math.sqrt(s) * u, sd.debris[(Math.random() * 3) | 0], 'debris', 0.35);
      p.vr = rnd(-8, 8);
      p.glow = sd.ember;
      this.parts.push(p);
    }
    for (let i = many(3 * s); i > 0; i--) {
      const a = rnd(0, TAU);
      this.parts.push(part(x + Math.cos(a) * 4 * u, y + Math.sin(a) * 4 * u, vx * 0.2 + Math.cos(a) * 15, vy * 0.2 + Math.sin(a) * 15, rnd(1, 2.2), rnd(3, 7) * Math.sqrt(s) * u, 'rgba(120,116,124,1)', 'smoke', 0.8));
    }
  }

  private fire(s: ShotIn): void {
    const a = this.groups.get(s.from);
    const b = this.groups.get(s.to);
    if (!a || !b) return;
    a.target = b.id;
    a.firedAt = this.t;
    const sd = side(a.human);
    const shooters = s.kind === 'beam' || s.kind === 'rail' || a.style === 'single' ? 1 : Math.max(1, many(Math.min(3, a.all().length) * 0.8));
    for (let i = 0; i < shooters; i++) {
      const c = a.pick();
      const t = b.pick();
      if (!c || !t) return;
      const big = a.style === 'single';
      switch (s.kind) {
        case 'burst': {
          // Earth's area guns (flak at several targets) lob shells that air-burst; single-target
          // guns spray tracers; the swarm's stings are glowing darts.
          const flak = a.human && (a.def.abilities.find((x) => x.kind === 'burst')?.targets ?? 1) > 1;
          for (let k = many(big ? 3 : 1.5); k > 0; k--) this.bolt(flak ? 'slug' : 'tracer', c, t, b, sd.tracer, flak ? 750 : a.human ? 1300 : 900, k * 0.04);
          break;
        }
        case 'missiles':
          for (let k = Math.max(1, many(big ? 1.5 : 1)); k > 0; k--) this.bolt('missile', c, t, b, sd.missile, 160, k * 0.08);
          break;
        case 'beam':
          this.beams.push({ a: c, b: t, life: 0.16, max: 0.16, color: sd.lance, width: big ? 3.2 : a.def.id === 'lancer' ? 2.4 : 1.4, kind: 'lance' });
          if (Math.random() < 0.5) this.impact(t, b, a, 0.6);
          break;
        case 'rail':
          this.beams.push({ a: c, b: t, life: 0.45, max: 0.45, color: '#f4f0ff', width: big ? 2.6 : 1.8, kind: 'rail' });
          this.impact(t, b, a, 2.2);
          this.parts.push(part(c.x, c.y, 0, 0, 0.12, 6 * this.unit, sd.tracer, 'flash'));
          break;
        case 'repair':
          this.beams.push({ a: c, b: t, life: 0.5, max: 0.5, color: '#7dffa0', width: 1.6, kind: 'repair' });
          for (let k = many(4); k > 0; k--) this.parts.push(part(t.x + rnd(-6, 6) * this.unit, t.y + rnd(-6, 6) * this.unit, rnd(-10, 10), rnd(-25, -5), rnd(0.5, 1), 1.6 * this.unit, '#a8ffc0', 'glint'));
          break;
      }
      // Muzzle flash.
      if (s.kind !== 'repair') this.parts.push(part(c.x + Math.cos(c.h) * a.size * 0.4 * this.unit, c.y + Math.sin(c.h) * a.size * 0.4 * this.unit, c.vx, c.vy, 0.06, (big ? 7 : 3.5) * this.unit, sd.tracer, 'flash'));
    }
  }

  private bolt(kind: Bolt['kind'], c: Craft, t: Craft, tg: Group, color: string, speed: number, delay: number): void {
    const a = Math.atan2(t.y - c.y, t.x - c.x) + (kind === 'missile' ? rnd(-1.2, 1.2) : rnd(-0.03, 0.03));
    this.bolts.push({ kind, x: c.x - Math.cos(a) * delay * speed, y: c.y - Math.sin(a) * delay * speed, vx: c.vx + Math.cos(a) * speed, vy: c.vy + Math.sin(a) * speed, to: t, tg, color, speed, life: kind === 'missile' ? 5 : 1.6, dmg: kind === 'missile' ? 1.6 : 0.5, smokeIn: 0 });
  }

  /** A flak shell's air-burst (Earth's): a quick flash in Earth's color, a ring of fragments, a gray puff. */
  private flak(x: number, y: number, vx: number, vy: number): void {
    const u = this.unit;
    this.parts.push(part(x, y, vx * 0.3, vy * 0.3, 0.12, 7 * u, SIDE.human.flak, 'flash'));
    for (let i = many(5); i > 0; i--) {
      const a = rnd(0, TAU);
      this.parts.push(part(x, y, vx * 0.3 + Math.cos(a) * 160, vy * 0.3 + Math.sin(a) * 160, rnd(0.1, 0.25), 1 * u, SIDE.human.spark, 'spark', 4));
    }
    if (Math.random() < P.particles * 0.6) this.parts.push(part(x, y, vx * 0.2, vy * 0.2, rnd(0.6, 1.1), rnd(3, 5) * u, 'rgba(150,140,130,1)', 'smoke', 1.2));
  }

  /** A hit on a craft: sparks, its flash, and a big ship's shield. */
  private impact(t: Craft, g: Group, from: Group | null, s: number): void {
    const u = this.unit;
    t.hitAt = this.t;
    for (let i = many(4 * s); i > 0; i--) {
      const a = rnd(0, TAU);
      const v = rnd(60, 220);
      this.parts.push(part(t.x, t.y, t.vx + Math.cos(a) * v, t.vy + Math.sin(a) * v, rnd(0.12, 0.35), 1.2 * u, side(from ? from.human : !g.human).spark, 'spark', 3));
    }
    // A big ship's shield flares in its drawing (`craft`), off `hitAt`.
    if (!(g.style === 'single' && (g.def.big || g.def.boss)) && s >= 1.5) this.parts.push(part(t.x, t.y, t.vx, t.vy, 0.1, 4 * s * u, side(!g.human).hot[1], 'flash'));
  }

  private step(dt: number): void {
    const u = this.unit;
    const T = this.t;
    const foes = [...this.groups.values()].filter((g) => !g.human && !g.def.scout);
    for (const g of this.groups.values()) {
      // The flock follows its hull: craft lost or (repaired) back.
      const want = g.want();
      while (g.craft.length > want) {
        let k = 0;
        for (let i = 1; i < g.craft.length; i++) if (g.craft[i].hitAt > g.craft[k].hitAt) k = i;
        const c = g.craft.splice(k, 1)[0];
        this.explode(c.x, c.y, c.vx, c.vy, g.style === 'cloud' ? 0.6 : 1, g.human);
      }
      while (g.craft.length < want) {
        const a = rnd(0, TAU);
        const r = g.style === 'single' ? 0 : rnd(4, 20) * u * Math.sqrt(g.craft.length + 1);
        g.craft.push({ x: g.ax + Math.cos(a) * r, y: g.ay + Math.sin(a) * r, vx: g.avx, vy: g.avy, h: g.heading, bank: 0, trail: [], slot: g.craft.length, seed: Math.random() * 100, mode: 0, t: 0, jx: 0, jy: 0, hitAt: -99 });
      }
      g.craft.forEach((c, i) => (c.slot = i));
      // The flock's heading: its way, else toward what it fights.
      const sp = Math.hypot(g.avx, g.avy);
      const tgt = g.target !== null ? this.groups.get(g.target) : undefined;
      if (!tgt) g.target = null;
      // A wing holding station flies a slow loop round its unit's place (never hangs still).
      const engaged = !!tgt && this.t - g.firedAt < 2;
      g.near = null;
      if (g.human && g.style === 'wing' && !engaged && foes.length > 0) {
        let best = Infinity;
        for (const f of foes) {
          const d = Math.hypot(f.ax - g.ax, f.ay - g.ay);
          if (d < best) {
            best = d;
            g.near = f;
          }
        }
      }
      g.advancing = g.near !== null;
      g.idle = g.style === 'wing' && sp <= 6 && !engaged && !g.advancing;
      if (g.idle || g.advancing) g.loop += dt * (g.advancing ? 1.3 : 0.55);
      const near = g.near;
      const want_h = g.idle ? g.loop + Math.PI / 2 : near ? Math.atan2(near.ay - g.ay, near.ax - g.ax) : sp > 6 ? Math.atan2(g.avy, g.avx) : tgt ? Math.atan2(tgt.ay - g.ay, tgt.ax - g.ax) : g.heading;
      g.heading += wrap(want_h - g.heading) * clamp(dt * 1.5, 0, 1);
      this.launch(g, dt);
      this.steer(g, dt, tgt);
    }
    for (const g of this.groups.values()) this.steerExtras(g, dt);
    // Bolts.
    for (const b of this.bolts) {
      b.life -= dt;
      const dx = b.to.x - b.x;
      const dy = b.to.y - b.y;
      const d = Math.hypot(dx, dy);
      if (b.kind === 'missile') {
        b.speed = Math.min(620, b.speed + 600 * dt);
        const want = Math.atan2(dy, dx);
        const cur = Math.atan2(b.vy, b.vx);
        const na = cur + clamp(wrap(want - cur), -5 * dt, 5 * dt);
        b.vx = Math.cos(na) * b.speed;
        b.vy = Math.sin(na) * b.speed;
        b.smokeIn -= dt;
        if (b.smokeIn <= 0) {
          b.smokeIn = 0.025 / Math.max(0.2, P.particles);
          this.parts.push(part(b.x, b.y, rnd(-5, 5), rnd(-5, 5), rnd(0.5, 0.9), rnd(1.5, 2.5) * u, 'rgba(200,200,210,1)', 'smoke', 1));
        }
      }
      const step = Math.hypot(b.vx, b.vy) * dt;
      if (d <= Math.max(step, 4 * u)) {
        b.life = -1;
        const g = this.groups.get(b.tg.id) ? b.tg : null;
        if (b.kind === 'missile') this.explode(b.to.x, b.to.y, b.to.vx, b.to.vy, 0.7, !b.tg.human);
        if (b.kind === 'slug') this.flak(b.x, b.y, b.to.vx, b.to.vy);
        if (g) this.impact(b.to, g, null, b.dmg);
        continue;
      }
      if (b.kind === 'tracer' && d < 260) {
        // Tracers lead their mark a little.
        const want = Math.atan2(dy, dx);
        const cur = Math.atan2(b.vy, b.vx);
        const na = cur + clamp(wrap(want - cur), -3 * dt, 3 * dt);
        const s = Math.hypot(b.vx, b.vy);
        b.vx = Math.cos(na) * s;
        b.vy = Math.sin(na) * s;
      }
      b.x += b.vx * dt;
      b.y += b.vy * dt;
    }
    this.bolts = this.bolts.filter((b) => b.life > 0);
    for (const b of this.beams) b.life -= dt;
    this.beams = this.beams.filter((b) => b.life > 0);
    for (const p of this.parts) {
      p.life -= dt;
      const k = Math.exp(-p.drag * dt);
      p.vx *= k;
      p.vy *= k;
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      p.rot += p.vr * dt;
    }
    this.parts = this.parts.filter((p) => p.life > 0);
    if (this.parts.length > MAX_PARTS) this.parts.splice(0, this.parts.length - MAX_PARTS);
    for (const e of this.later)
      if (e.at <= this.t) {
        this.explode(e.x, e.y, e.vx, e.vy, e.s, e.human);
        // The mothership's last blast: a shockwave across the field.
        if (e.last) {
          this.parts.push(part(e.x, e.y, 0, 0, 1.6, 420, side(e.human).hot[1], 'ring'));
          this.parts.push(part(e.x, e.y, 0, 0, 0.6, 160, side(e.human).hot[0], 'flash'));
          this.shake = Math.max(this.shake, 28);
        }
      }
    this.later = this.later.filter((e) => e.at > this.t);
    this.shake *= Math.exp(-dt * 4);
    this.fallen = clamp(this.fallen + (this.lost ? dt * 0.4 : -dt), 0, 1);
    // Earth falling: the swarm's fire lands on it, burst after burst on the side facing them.
    if (this.lost && Math.random() < dt * 8 * Math.max(0.3, P.particles)) {
      const swarm = [...this.groups.values()].filter((g) => !g.human);
      const g = swarm[(Math.random() * swarm.length) | 0];
      const a = (g ? Math.atan2(g.ay, g.ax) : rnd(0, TAU)) + rnd(-0.9, 0.9);
      const r = FIELD.earth_radius * rnd(0.75, 1);
      const x = Math.cos(a) * r;
      const y = Math.sin(a) * r;
      const c = g?.pick();
      if (c) this.beams.push({ a: c, b: { x, y, vx: 0, vy: 0, h: 0, bank: 0, trail: [], slot: 0, seed: 0, mode: 0, t: 0, jx: 0, jy: 0, hitAt: 0 }, life: 0.2, max: 0.2, color: SIDE.swarm.lance, width: 1.4, kind: 'lance' });
      this.parts.push(part(x, y, 0, 0, 0.35, rnd(6, 14) * this.unit, '#ffb35f', 'flash'));
      for (let i = many(2); i > 0; i--) this.parts.push(part(x, y, Math.cos(a) * rnd(10, 30), Math.sin(a) * rnd(10, 30), rnd(0.6, 1.2), rnd(3, 6) * this.unit, '#ff7a3d', 'fire', 1));
    }
    void T;
  }

  /** Carriers launch craft that join small ships within the engine's `carrier_escorts` reach
   * (the pair the Carrier boosts, drawn: the boost itself is the engine's); the mothership
   * releases drones into its clouds (drawn only: no rule spawns them). */
  private launch(g: Group, dt: number): void {
    const carrier = g.def.id === 'carrier';
    const mother = g.def.boss;
    if (!carrier && !mother) return;
    g.launchIn -= dt;
    if (g.launchIn > 0) return;
    g.launchIn = carrier ? rnd(1.0, 1.8) : rnd(0.5, 0.9);
    let best: Group | null = null;
    let bd = carrier ? ESCORT.reach : 600;
    for (const o of this.groups.values()) {
      if (o === g || o.human !== g.human) continue;
      if (carrier ? o.def.big || !ESCORT.small : o.style !== 'cloud') continue;
      if (o.extras.length >= (carrier ? 3 : 5)) continue;
      const d = Math.hypot(o.ax - g.ax, o.ay - g.ay);
      if (d < bd) {
        bd = d;
        best = o;
      }
    }
    const host = best ?? (mother ? g : null);
    if (!host || (host === g && g.extras.length >= 6)) return;
    const a = g.heading + rnd(-0.6, 0.6) + (carrier ? Math.PI / 2 * (Math.random() < 0.5 ? 1 : -1) : 0);
    const c = g.craft[0];
    if (!c) return;
    const v = carrier ? 160 : 120;
    host.extras.push({
      x: c.x,
      y: c.y,
      vx: c.vx + Math.cos(a) * v,
      vy: c.vy + Math.sin(a) * v,
      h: a,
      bank: 0,
      trail: [],
      slot: 0,
      seed: Math.random() * 100,
      mode: 0,
      t: 0,
      jx: 0,
      jy: 0,
      hitAt: -99,
      extra: { sprite: carrier ? 'picket' : 'drone', life: carrier ? rnd(10, 14) : rnd(8, 12), joined: host === g },
    });
    this.parts.push(part(c.x, c.y, c.vx, c.vy, 0.15, 7 * this.unit, side(g.human).warp, 'flash'));
  }

  private steer(g: Group, dt: number, tgt: Group | undefined): void {
    const u = this.unit;
    const s = g.size * u;
    const cos = Math.cos(g.heading);
    const sin = Math.sin(g.heading);
    const n = g.craft.length;
    let mx = 0;
    let my = 0;
    for (const c of g.craft) {
      mx += c.x;
      my += c.y;
    }
    mx /= n || 1;
    my /= n || 1;
    const fighting = tgt && this.t - g.firedAt < 2;
    // At most half a wing peels off at once (the rest hold the V), each soon after the last:
    // a wing in a fight is always making runs (Matt, Dec 11: no flock idles).
    let strafing = g.craft.filter((c) => c.mode > 0).length;
    for (const c of g.craft) {
      let tx: number;
      let ty: number;
      let maxSp = 180 + Math.hypot(g.avx, g.avy) * 1.4;
      if (g.style === 'single') {
        tx = g.ax;
        ty = g.ay;
        // A big ship in a fight never sits dead still: it wheels slowly round its place,
        // bringing its broadside to bear (the place is the engine's).
        if (fighting && !g.def.scout && Math.hypot(g.avx, g.avy) < 6) {
          const a = this.t * 0.35 + c.seed;
          tx += Math.cos(a) * s * 0.35;
          ty += Math.sin(a) * s * 0.35;
        }
      } else if (g.style === 'wing') {
        // A V: the leader ahead, the others in echelon behind each side.
        const k = c.slot;
        const row = Math.ceil(k / 2);
        const side = k % 2 ? 1 : -1;
        const lx = (n / 4) * s * 1.5 - row * s * 1.5;
        const ly = side * row * s * 1.25;
        const lr = g.idle ? s * 3.2 : 0;
        // Advancing: the V weaves side to side across its line of approach.
        const weave = g.advancing ? Math.sin(g.loop) * s * 2.4 : 0;
        tx = g.ax + Math.cos(g.loop) * lr + lx * cos - (ly + weave) * sin;
        ty = g.ay + Math.sin(g.loop) * lr + lx * sin + (ly + weave) * cos;
        // Runs ahead: a craft dashes out toward the enemy, turns and rejoins (mode 3, then 2).
        if (c.mode === 0 && g.advancing && k > 0 && strafing < Math.ceil(n / 2) && Math.random() < dt * 0.7) {
          strafing++;
          c.mode = 3;
          c.t = 0;
          c.jx = rnd(-1, 1);
          c.jy = rnd(-1, 1);
        }
        if (c.mode === 3) {
          c.t += dt;
          const near = g.near;
          if (!near || c.t > 1.4) {
            c.mode = 2;
            c.t = 0;
            c.jx = -cos;
            c.jy = -sin;
          } else {
            const d = Math.hypot(near.ax - g.ax, near.ay - g.ay) || 1;
            const reach = Math.min(d * 0.5, s * 10);
            tx = g.ax + ((near.ax - g.ax) / d) * reach + c.jx * s * 2;
            ty = g.ay + ((near.ay - g.ay) / d) * reach + c.jy * s * 2;
            maxSp = Math.max(maxSp, 340);
          }
        }
        // Strafing runs: a craft peels off, dives through the target and comes back round.
        if (c.mode === 0 && fighting && k > 0 && strafing < Math.ceil(n / 2) && Math.random() < dt * 0.9) {
          strafing++;
          c.mode = 1;
          c.t = 0;
          c.jx = rnd(-1, 1);
          c.jy = rnd(-1, 1);
        }
        if (c.mode === 3) {
          // (handled above)
        } else if (c.mode === 2 && !tgt) {
          // Back from a run ahead: a wide turn home to the V.
          c.t += dt;
          tx = c.x + c.jx * 120 - c.jy * 60 * (c.slot % 2 ? 1 : -1);
          ty = c.y + c.jy * 120 + c.jx * 60 * (c.slot % 2 ? 1 : -1);
          if (c.t > 0.7) c.mode = 0;
          maxSp = Math.max(maxSp, 340);
        } else if (c.mode > 0 && tgt) {
          c.t += dt;
          const ts = tgt.size * u;
          const dx = tgt.ax - c.x;
          const dy = tgt.ay - c.y;
          const d = Math.hypot(dx, dy) || 1;
          if (c.mode === 1) {
            tx = tgt.ax + c.jx * ts * 0.6;
            ty = tgt.ay + c.jy * ts * 0.6;
            if (d < ts * 0.9 + 12 * u || c.t > 2.2) {
              c.mode = 2;
              c.t = 0;
              c.jx = c.vx / (Math.hypot(c.vx, c.vy) || 1);
              c.jy = c.vy / (Math.hypot(c.vx, c.vy) || 1);
            }
          } else {
            tx = c.x + c.jx * 120 - c.jy * 60 * (c.slot % 2 ? 1 : -1);
            ty = c.y + c.jy * 120 + c.jx * 60 * (c.slot % 2 ? 1 : -1);
            if (c.t > 0.9) c.mode = 0;
          }
          maxSp = Math.max(maxSp, 340);
        } else c.mode = 0;
      } else if (g.style === 'cloud') {
        // A loose, breathing cloud: each drone wanders round the center on its own curve.
        const r = s * (1.2 + Math.sqrt(n) * 0.9);
        const ph = c.seed;
        tx = g.ax + Math.cos(this.t * (0.9 + (ph % 1)) + ph) * r * (0.5 + 0.5 * Math.sin(this.t * 0.7 + ph * 3));
        ty = g.ay + Math.sin(this.t * (1.1 + ((ph * 7) % 1)) + ph * 2) * r * (0.5 + 0.5 * Math.cos(this.t * 0.6 + ph));
        maxSp += 60;
      } else {
        // A tight pack: a little arrowhead, nose on the line.
        const k = c.slot;
        const row = Math.ceil(k / 2);
        const side = k % 2 ? 1 : -1;
        const lx = -row * s * 0.8;
        const ly = side * row * s * 0.55;
        tx = g.ax + lx * cos - ly * sin;
        ty = g.ay + lx * sin + ly * cos;
      }
      let dx = (tx - c.x) * 2.2 + g.avx;
      let dy = (ty - c.y) * 2.2 + g.avy;
      // Cohesion (to the flock's center) and separation (from its neighbors).
      if (g.style !== 'single') {
        const co = g.style === 'cloud' ? 1.2 : 0.4;
        dx += (mx - c.x) * co * P.cohesion;
        dy += (my - c.y) * co * P.cohesion;
        const r = s * (g.style === 'cloud' ? 1.6 : 1.2);
        for (const o of g.craft) {
          if (o === c) continue;
          const ex = c.x - o.x;
          const ey = c.y - o.y;
          const d2 = ex * ex + ey * ey;
          if (d2 < r * r && d2 > 1e-6) {
            const d = Math.sqrt(d2);
            const f = ((r - d) / r) * 260 * P.separation;
            dx += (ex / d) * f;
            dy += (ey / d) * f;
          }
        }
      }
      // A big ship lumbers; a scout darts (its own agility: it outflies the hunters).
      if (g.style === 'single') maxSp = g.def.scout ? 1600 : Math.max(30, Math.hypot(g.avx, g.avy) * 1.3 + 25);
      if (g.def.scout) {
        dx = (tx - c.x) * 7 + g.avx;
        dy = (ty - c.y) * 7 + g.avy;
      }
      this.move(c, dx, dy, maxSp, dt, g.def.scout ? 4 : g.style === 'single' ? 0.35 : g.style === 'cloud' ? 1.5 : 1, g);
    }
  }

  private steerExtras(g: Group, dt: number): void {
    const u = this.unit;
    for (const e of g.extras) {
      const x = e.extra!;
      x.life -= dt;
      const r = g.size * u * (g.style === 'single' ? 0.9 : 2.2);
      const ph = e.seed;
      const tx = g.ax + Math.cos(this.t * 1.3 + ph) * r;
      const ty = g.ay + Math.sin(this.t * 1.3 + ph) * r;
      if (!x.joined && Math.hypot(g.ax - e.x, g.ay - e.y) < r * 1.6) x.joined = true;
      this.move(e, (tx - e.x) * 2 + g.avx, (ty - e.y) * 2 + g.avy, 300, dt, 1.2, g);
      if (x.life <= 0) this.parts.push(part(e.x, e.y, e.vx * 0.3, e.vy * 0.3, 0.25, 5 * u, side(g.human).warp, 'flash'));
    }
    g.extras = g.extras.filter((e) => e.extra!.life > 0);
  }

  /** Momentum: steer toward a wanted velocity with limited thrust and turn rate; bank with the turn. */
  private move(c: Craft, wx: number, wy: number, maxSp: number, dt: number, agility: number, g: Group): void {
    // 357: near the box's edge a craft steers back in, harder the farther past the free part.
    const box = this.bounds;
    if (box) {
      const push = (v: number, lo: number, hi: number) => {
        const half = (hi - lo) / 2;
        const d = v - (lo + hi) / 2;
        const free = half * BOX_FREE;
        return Math.abs(d) <= free ? 0 : -Math.sign(d) * ((Math.abs(d) - free) / Math.max(1e-9, half - free)) * maxSp * 1.5;
      };
      wx += push(c.x, box.x0, box.x1);
      wy += push(c.y, box.y0, box.y1);
    }
    const ws = Math.hypot(wx, wy);
    if (ws > maxSp) {
      wx *= maxSp / ws;
      wy *= maxSp / ws;
    }
    const inertia = Math.max(0.05, P.inertia);
    let ax = (wx - c.vx) * (3 / inertia) * agility;
    let ay = (wy - c.vy) * (3 / inertia) * agility;
    const am = Math.hypot(ax, ay);
    const amax = (700 / inertia) * agility;
    if (am > amax) {
      ax *= amax / am;
      ay *= amax / am;
    }
    let vx = c.vx + ax * dt;
    let vy = c.vy + ay * dt;
    const sp = Math.hypot(vx, vy);
    const old = c.h;
    if (sp > 12) {
      const want = Math.atan2(vy, vx);
      const turn = P.turn * agility * (g.style === 'single' && !g.def.scout ? 0.4 : 1);
      const na = old + clamp(wrap(want - old), -turn * dt, turn * dt);
      // A craft can't slew its velocity faster than it turns its nose.
      vx = Math.cos(na) * sp;
      vy = Math.sin(na) * sp;
      c.h = na;
    } else if (g.target !== null) {
      const t = this.groups.get(g.target);
      if (t) c.h += clamp(wrap(Math.atan2(t.ay - c.y, t.ax - c.x) - c.h), -dt, dt);
    }
    const yaw = dt > 0 ? wrap(c.h - old) / dt : 0;
    c.bank += (clamp(yaw * 0.35, -1, 1) - c.bank) * clamp(dt * 6, 0, 1);
    c.vx = vx;
    c.vy = vy;
    c.x += vx * dt;
    c.y += vy * dt;
    c.trail.push(c.x, c.y);
    const len = 2 * Math.round(clamp(6 + 10 * P.particles, 2, 26) * (g.style === 'single' ? 1.4 : 1));
    if (c.trail.length > len) c.trail.splice(0, c.trail.length - len);
  }

  // ---------- drawing ----------

  /** Over the Space field: the caller has drawn the scene and set its transform (`scale`
   * screen pixels a field unit, Earth at the origin). */
  drawOver(ctx: CanvasRenderingContext2D, scale: number): void {
    this.scale = scale;
    this.layers(ctx);
  }

  draw(ctx: CanvasRenderingContext2D, w: number, h: number): void {
    this.w = w;
    this.h = h;
    // The page's panel covers the left: the field centers in what's left of the width.
    const left = w > 900 ? this.inset : 0;
    w -= left;
    // 357 (Matt): the Earth view's box, Earth and the Moon with room round them at the
    // canvas's shape; units and craft are kept in it (`bounds`), the camera never past it.
    const bw = BOX_HALF_W;
    const bh = Math.max(BOX_HALF_H, (bw * h) / Math.max(1, w));
    const box: Box = { x0: -bw, x1: bw, y0: -bh, y1: bh };
    this.bounds = box;
    // The follow camera (336's prototype; Matt, Dec 12: flock fights follow the action, no
    // held frame): it frames Earth and every craft, eased, so it breathes with the fight.
    const r0 = FIELD.earth_radius * 1.6;
    let [x0, x1, y0, y1] = [-r0, r0, -r0, r0];
    // The biggest sprite's half size on screen (px): sprites keep their screen size, so the
    // frame's margin is in pixels (341: a Resonator at the edge was cut).
    let half = 0;
    for (const g of this.groups.values()) {
      if (g.craft.length) half = Math.max(half, g.size / 2);
      for (const c of g.all()) {
        x0 = Math.min(x0, c.x);
        x1 = Math.max(x1, c.x);
        y0 = Math.min(y0, c.y);
        y1 = Math.max(y1, c.y);
      }
    }
    // Never framing past the box (357): a craft at its edge is steered back, not followed.
    [x0, x1, y0, y1] = [Math.max(x0, box.x0), Math.min(x1, box.x1), Math.max(y0, box.y0), Math.min(y1, box.y1)];
    const pad = 70;
    const tx = (x0 + x1) / 2;
    const ty = (y0 + y1) / 2;
    const least = Math.max(1, Math.min(w, h)) / 2200;
    const tScale = clamp(Math.min(w / (x1 - x0 + pad * 2), h / (y1 - y0 + pad * 2)), least, Math.max(1, Math.min(w, h)) / 700);
    const now = performance.now();
    const k = this.lastDraw ? clamp((now - this.lastDraw) / 1000, 0, 0.1) : 1;
    this.lastDraw = now;
    const snap = k >= 1;
    // Out quickly, in slowly.
    this.scale = snap ? tScale : this.scale + (tScale - this.scale) * clamp(k * (tScale < this.scale ? 3 : 0.7), 0, 1);
    this.camX = snap ? tx : this.camX + (tx - this.camX) * clamp(k * 1.5, 0, 1);
    this.camY = snap ? ty : this.camY + (ty - this.camY) * clamp(k * 1.5, 0, 1);
    // Nothing leaves the frame (341: a wave warping in at the edge was 75% off the canvas for
    // ~1.5 s while the zoom eased out): never closer than keeps every craft, its sprite and a
    // margin inside the canvas around the eased center.
    const m = half + 8;
    const dx = Math.max(x1 - this.camX, this.camX - x0, 1);
    const dy = Math.max(y1 - this.camY, this.camY - y0, 1);
    const fit = Math.min((w / 2 - m) / dx, (h / 2 - m) / dy);
    if (fit > 0 && this.scale > fit) this.scale = Math.max(fit, least);
    drawBackdrop(ctx, w + left, h);
    const S = this.scale;
    ctx.save();
    const sh = this.shake;
    ctx.translate(left + w / 2 + rnd(-sh, sh), h / 2 + rnd(-sh, sh));
    ctx.scale(S, S);
    ctx.translate(-this.camX, -this.camY);

    // Earth and the Moon (the Space view's art).
    const er = FIELD.earth_radius * 1.25;
    const earth = sprite('earth');
    if (earth) ctx.drawImage(earth, -er, -er, er * 2, er * 2);
    else {
      ctx.fillStyle = '#2a6fb8';
      ctx.beginPath();
      ctx.arc(0, 0, FIELD.earth_radius, 0, TAU);
      ctx.fill();
    }
    if (this.fallen > 0) {
      ctx.globalAlpha = this.fallen * 0.55;
      ctx.fillStyle = '#d0402a';
      ctx.beginPath();
      ctx.arc(0, 0, FIELD.earth_radius * 1.02, 0, TAU);
      ctx.fill();
      ctx.globalAlpha = 1;
    }
    const moon = sprite('moon');
    // The Moon at a fixed place in the field, upper right as on the Space screen.
    const mx = 760;
    const my = -470;
    const mr = er * (150 / 480);
    if (moon) ctx.drawImage(moon, mx - mr, my - mr, mr * 2, mr * 2);
    this.layers(ctx);
    ctx.restore();
    // 341: what the camera framed, for the browser checks (`hhDebug.flock()`): craft drawn
    // and how many sit outside the canvas (a ship's center past the edge).
    let craft = 0;
    let outside = 0;
    for (const g of this.groups.values())
      for (const c of g.all()) {
        craft++;
        const sx = left + w / 2 + (c.x - this.camX) * S;
        const sy = h / 2 + (c.y - this.camY) * S;
        if (sx < left || sx > left + w || sy < 0 || sy > h) outside++;
      }
    lastFrame = { craft, outside, scale: S, w, h, t: this.t };
  }

  /** The flocks, their fire and the particles, in field units under the current transform. */
  private layers(ctx: CanvasRenderingContext2D): void {
    const u = this.unit;
    ctx.save();
    // Engine trails.
    ctx.globalCompositeOperation = 'lighter';
    ctx.lineCap = 'round';
    for (const g of this.groups.values()) {
      const col = side(g.human).trail;
      const wd = (g.style === 'single' ? clamp(g.size * 0.06, 2, 5) : Math.max(1.2, g.size * 0.12)) * u;
      for (const c of g.craft) this.trail(ctx, c.trail, col, wd);
      for (const c of g.extras) this.trail(ctx, c.trail, col, 1.2 * u);
    }
    ctx.globalCompositeOperation = 'source-over';

    // Craft: big ships under the flocks.
    const order = [...this.groups.values()].sort((a, b) => (b.style === 'single' ? 1 : 0) - (a.style === 'single' ? 1 : 0));
    for (const g of order) {
      for (const c of g.craft) this.craft(ctx, c, g.def.id, g.size, g);
      for (const e of g.extras) this.craft(ctx, e, e.extra!.sprite, (e.extra!.sprite === 'drone' ? 9 : 10) * P.craftSize * this.sizeK, g, Math.min(1, e.extra!.life));
    }

    // Weapons.
    ctx.globalCompositeOperation = 'lighter';
    for (const b of this.beams) {
      const k = b.life / b.max;
      ctx.strokeStyle = b.color;
      if (b.kind === 'lance') {
        ctx.globalAlpha = 0.35 * k;
        ctx.lineWidth = b.width * 3 * u;
        this.line(ctx, b.a.x, b.a.y, b.b.x, b.b.y);
        ctx.globalAlpha = 0.9 * k;
        ctx.lineWidth = b.width * u * (0.7 + 0.3 * Math.sin(this.t * 90));
        this.line(ctx, b.a.x, b.a.y, b.b.x, b.b.y);
      } else if (b.kind === 'rail') {
        ctx.globalAlpha = k;
        ctx.lineWidth = b.width * u * (0.4 + k);
        this.line(ctx, b.a.x, b.a.y, b.b.x, b.b.y);
      } else {
        // Repair: a soft pulsing tether.
        ctx.globalAlpha = 0.5 * k;
        ctx.setLineDash([4 * u, 5 * u]);
        ctx.lineDashOffset = -this.t * 60 * u;
        ctx.lineWidth = b.width * u;
        this.line(ctx, b.a.x, b.a.y, b.b.x, b.b.y);
        ctx.setLineDash([]);
      }
    }
    ctx.globalAlpha = 1;
    for (const b of this.bolts) {
      const sp = Math.hypot(b.vx, b.vy) || 1;
      const sting = b.kind === 'tracer' && b.tg.human; // a swarm shot (its mark is Earth's)
      const len = (sting ? 7 : b.kind === 'tracer' ? 16 : b.kind === 'slug' ? 5 : 6) * u;
      ctx.strokeStyle = b.color;
      ctx.lineWidth = (b.kind === 'tracer' ? 1.3 : 2.2) * u;
      this.line(ctx, b.x - (b.vx / sp) * len, b.y - (b.vy / sp) * len, b.x, b.y);
      if (sting || b.kind === 'slug') {
        ctx.fillStyle = b.color;
        ctx.globalAlpha = 0.5;
        ctx.beginPath();
        ctx.arc(b.x, b.y, (sting ? 2.6 : 1.8) * u, 0, TAU);
        ctx.fill();
        ctx.globalAlpha = 1;
      }
      if (b.kind === 'missile') {
        ctx.fillStyle = b.color;
        ctx.beginPath();
        ctx.arc(b.x, b.y, 2 * u, 0, TAU);
        ctx.fill();
      }
    }
    // Particles.
    for (const p of this.parts) {
      const k = clamp(p.life / p.max, 0, 1);
      switch (p.kind) {
        case 'spark':
        case 'glint':
          ctx.globalCompositeOperation = 'lighter';
          ctx.globalAlpha = k;
          ctx.strokeStyle = p.color;
          ctx.lineWidth = p.size;
          this.line(ctx, p.x, p.y, p.x - p.vx * 0.03, p.y - p.vy * 0.03);
          break;
        case 'fire': {
          ctx.globalCompositeOperation = 'lighter';
          ctx.globalAlpha = k * 0.45;
          ctx.fillStyle = p.color;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.size * (1.4 - 0.6 * k), 0, TAU);
          ctx.fill();
          break;
        }
        case 'flash': {
          ctx.globalCompositeOperation = 'lighter';
          const r = p.size * (1.2 - 0.4 * k);
          const gr = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, r);
          gr.addColorStop(0, p.color);
          gr.addColorStop(1, 'rgba(0,0,0,0)');
          ctx.globalAlpha = k * 0.8;
          ctx.fillStyle = gr;
          ctx.beginPath();
          ctx.arc(p.x, p.y, r, 0, TAU);
          ctx.fill();
          break;
        }
        case 'ring':
          ctx.globalCompositeOperation = 'lighter';
          ctx.globalAlpha = k * 0.8;
          ctx.strokeStyle = p.color;
          ctx.lineWidth = 2.5 * u * k + 0.5 * u;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.size * (1 - k * k) + 2 * u, 0, TAU);
          ctx.stroke();
          break;
        case 'smoke':
          ctx.globalCompositeOperation = 'source-over';
          ctx.globalAlpha = k * 0.22;
          ctx.fillStyle = p.color;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.size * (1.8 - k), 0, TAU);
          ctx.fill();
          break;
        case 'debris':
          ctx.globalCompositeOperation = 'source-over';
          ctx.globalAlpha = Math.min(1, k * 2);
          ctx.fillStyle = p.color;
          ctx.save();
          ctx.translate(p.x, p.y);
          ctx.rotate(p.rot);
          ctx.fillRect(-p.size, -p.size * 0.45, p.size * 2, p.size * 0.9);
          ctx.restore();
          // A glowing hot edge while it's fresh.
          if (k > 0.6) {
            ctx.globalCompositeOperation = 'lighter';
            ctx.globalAlpha = (k - 0.6) * 2;
            ctx.fillStyle = p.glow ?? '#ffb35f';
            ctx.beginPath();
            ctx.arc(p.x, p.y, p.size * 0.6, 0, TAU);
            ctx.fill();
          }
          break;
      }
    }
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';

    // Hull bars on the big ones.
    for (const g of this.groups.values()) {
      if (g.style !== 'single' || g.share >= 1) continue;
      const c = g.craft[0];
      if (!c) continue;
      const bw = g.size * 0.8 * u;
      const y = c.y + g.size * 0.6 * u;
      ctx.fillStyle = 'rgba(10,14,20,0.8)';
      ctx.fillRect(c.x - bw / 2, y, bw, 3 * u);
      ctx.fillStyle = side(g.human).lance;
      ctx.fillRect(c.x - bw / 2, y, bw * g.share, 3 * u);
    }
    // Labels (the Space field's staged scout fight), above their unit.
    if (this.labels.size > 0) {
      ctx.font = `${12 * u}px system-ui, sans-serif`;
      ctx.textAlign = 'center';
      for (const [id, text] of this.labels) {
        const c = this.groups.get(id)?.craft[0];
        const g = this.groups.get(id);
        if (!c || !g) continue;
        const y = c.y - g.size * 0.75 * u - 6 * u;
        ctx.fillStyle = 'rgba(6,10,16,0.7)';
        const tw = ctx.measureText(text).width;
        ctx.fillRect(c.x - tw / 2 - 4 * u, y - 12 * u, tw + 8 * u, 16 * u);
        ctx.fillStyle = '#e8eef6';
        ctx.fillText(text, c.x, y);
      }
    }
    ctx.restore();
  }

  /** A line of text over a unit, by its id (set by the driver; display only). */
  labels = new Map<number, string>();

  /** A unit taken off the field with no effect (a ship gone from the Space field's fleet, a
   * scout handed back to the field's own drawing). */
  drop(id: number): void {
    this.groups.delete(id);
  }

  /** Every craft of one side, where it is now (the staged scout dodges Earth's). */
  craftOf(human: boolean): { x: number; y: number }[] {
    const out: { x: number; y: number }[] = [];
    for (const g of this.groups.values()) if (g.human === human) for (const c of g.craft) out.push(c);
    return out;
  }

  private line(ctx: CanvasRenderingContext2D, x0: number, y0: number, x1: number, y1: number): void {
    ctx.beginPath();
    ctx.moveTo(x0, y0);
    ctx.lineTo(x1, y1);
    ctx.stroke();
  }

  private trail(ctx: CanvasRenderingContext2D, t: number[], col: string, wd: number): void {
    const n = t.length / 2;
    if (n < 3) return;
    // Two passes: the whole trail faint and wide, its newest half brighter.
    for (const [from, a, lw] of [
      [0, 0.16, 1.7],
      [Math.floor(n / 2), 0.4, 1],
    ] as const) {
      ctx.strokeStyle = `rgba(${col},${a})`;
      ctx.lineWidth = wd * lw;
      ctx.beginPath();
      ctx.moveTo(t[from * 2], t[from * 2 + 1]);
      for (let i = from + 1; i < n; i++) ctx.lineTo(t[i * 2], t[i * 2 + 1]);
      ctx.stroke();
    }
  }

  private craft(ctx: CanvasRenderingContext2D, c: Craft, id: string, px: number, g: Group, alpha = 1): void {
    const u = this.unit;
    const size = px * u;
    ctx.save();
    ctx.globalAlpha = alpha;
    ctx.translate(c.x, c.y);
    ctx.rotate(c.h);
    // Banking: the hull foreshortens across its width as it rolls into the turn.
    ctx.scale(1, 1 - 0.5 * Math.abs(c.bank));
    const im = sprite(id);
    if (im) {
      const k = size / Math.max(im.width, im.height);
      ctx.drawImage(im, (-im.width * k) / 2, (-im.height * k) / 2, im.width * k, im.height * k);
    } else {
      ctx.fillStyle = LOOK[id]?.color ?? '#ccc';
      ctx.beginPath();
      ctx.moveTo(size / 2, 0);
      ctx.lineTo(-size / 2, size / 3);
      ctx.lineTo(-size / 3, 0);
      ctx.lineTo(-size / 2, -size / 3);
      ctx.closePath();
      ctx.fill();
    }
    // Engine glow behind, and the rolled side's sheen.
    ctx.globalCompositeOperation = 'lighter';
    ctx.globalAlpha = alpha * 0.7;
    ctx.fillStyle = side(g.human).engine;
    ctx.beginPath();
    ctx.arc(-size * 0.48, 0, Math.max(0.8 * u, size * 0.09), 0, TAU);
    ctx.fill();
    const hit = this.t - c.hitAt;
    const shielded = g.style === 'single' && (g.def.big || g.def.boss);
    if (hit < 0.12 && !shielded) {
      ctx.globalAlpha = (1 - hit / 0.12) * 0.6;
      ctx.fillStyle = '#ffffff';
      ctx.beginPath();
      ctx.arc(0, 0, size * 0.3, 0, TAU);
      ctx.fill();
    }
    ctx.restore();
    // A big ship's shield: one bubble that flares with each hit and fades.
    if (shielded && hit < 0.35) {
      const r = size * 0.62;
      const k = 1 - hit / 0.35;
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      ctx.globalAlpha = k * 0.55;
      const gr = ctx.createRadialGradient(c.x, c.y, r * 0.75, c.x, c.y, r);
      gr.addColorStop(0, 'rgba(0,0,0,0)');
      gr.addColorStop(0.8, side(g.human).shield);
      gr.addColorStop(1, 'rgba(0,0,0,0)');
      ctx.fillStyle = gr;
      ctx.beginPath();
      ctx.arc(c.x, c.y, r, 0, TAU);
      ctx.fill();
      ctx.restore();
    }
  }
}

function part(x: number, y: number, vx: number, vy: number, life: number, size: number, color: string, kind: Part['kind'], drag = 0): Part {
  return { x, y, vx, vy, life, max: life, size, color, kind, rot: Math.random() * TAU, vr: 0, drag };
}
