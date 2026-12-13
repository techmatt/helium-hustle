// The space battle's field, drawn on a canvas (209). It animates the engine's frames: each
// unit drawn is an engine unit, glided between ticks; each hit is drawn by its ability's
// kind (flak tracers, a held laser, a railgun's flash, missiles in flight, a repair line);
// each death bursts. Display only: no rule lives here (positions, hits and deaths all come
// from hh-core's `Frame`). Spec: docs/ui/battle-view.md.

import type { BattleFrame } from '../engine';
import { DEFS, FIELD, LOOK, type AbilityKind, type Def } from './battleData';

export type Pt = { x: number; y: number };
type U = { id: number; def: number; x: number; y: number; hp: number; max: number; wave: number; awake: boolean };

type Effect =
  | { t: 'tracer' | 'beam' | 'rail' | 'repair' | 'missile'; from: number; to: number; a: Pt; b: Pt; born: number; life: number; color: string; width: number; bend: number }
  | { t: 'boom'; at: Pt; born: number; life: number; size: number; human: boolean; seed: number }
  | { t: 'spawn'; at: Pt; born: number; life: number; size: number; color: string };

/** 319: how long a unit's engine trail is (drawn positions kept), by kind. */
const TRAIL_LEN = { drone: 7, small: 11, big: 15 };
/** A hit unit flashes this long (ms). */
const HIT_FLASH = 140;

const EFFECT_LIFE: Record<AbilityKind, number> = { burst: 140, beam: 0, rail: 380, missiles: 650, repair: 420 };

function hash(n: number): number {
  let t = (n * 0x9e3779b1) | 0;
  t = Math.imul(t ^ (t >>> 16), 0x85ebca6b);
  t = Math.imul(t ^ (t >>> 13), 0xc2b2ae35);
  return ((t ^ (t >>> 16)) >>> 0) / 4294967296;
}

const STARS = Array.from({ length: 220 }, (_, i) => ({ x: hash(i * 3 + 1), y: hash(i * 3 + 2), r: 0.4 + hash(i * 3 + 3) * 1.2, o: 0.2 + hash(i * 7 + 5) * 0.6 }));

function unitsOf(f: BattleFrame): Map<number, U> {
  const m = new Map<number, U>();
  for (const [id, def, x, y, hp, max, wave, awake] of f.units) m.set(id, { id, def, x: Number(x), y: Number(y), hp: Number(hp), max: Number(max), wave, awake });
  return m;
}

/** A battle's held frame (Matt, 213): the field radius it shows on the canvas's short side,
 * a share of the field's (just past the fleet's leash; a wave enters from beyond the edge
 * there, in view on a wide canvas's sides). View framing, not a rule. */
export const HOLD_FRAME = 0.8;
/** The ships' least on-screen sizes in a battle, times `minSize`'s (Matt, 213: ships
 * slightly bigger than the 21 to 35 px 214 measured for small ships at the old rest zoom). */
const HOLD_FLOOR = 2.2;

/** The field's renderer: feed it frames (`push`), draw it each animation frame (`draw`). */
export class FieldRenderer {
  prev = new Map<number, U>();
  cur = new Map<number, U>();
  frame: BattleFrame | null = null;
  tickAt = 0;
  tickMs = 100;
  effects: Effect[] = [];
  heading = new Map<number, number>();
  /** 319: the angle each unit is drawn at, easing toward `heading` (no snapping). */
  face = new Map<number, number>();
  /** 319: each unit's recent drawn places (its engine trail), newest last. */
  trails = new Map<number, Pt[]>();
  /** 319: when each unit was last hit (it flashes). */
  hitAt = new Map<number, number>();
  /** 319: the camera's shake (field units), set by a big death and dying away. */
  shake = 0;
  /** The field radius the camera shows, easing toward `zoomTo`. */
  zoom = 420;
  zoomTo = 420;
  /** Follow the units (zoom to fit them all), within these bounds: the build-up's
   * formation only. A battle holds one frame from start to end (`hold`). */
  follow = true;
  minZoom = 300;
  maxZoom = 1120;
  /** The ships' least on-screen size (`minSize`) times this. */
  floor = 1;
  lastDraw = 0;
  /** The unit under the pointer (its reach is drawn). */
  hover: number | null = null;
  /** Earth's state: 0 blue, 1 fallen (eases in after a loss). */
  fallen = 0;
  /** Where Earth's fall or the win was told, so the view can wait for the picture. */
  endedAt = 0;
  private scale = 1;
  private cx = 0;
  private cy = 0;

  /** A battle's frame (Matt, 213): set at once and held, so the ships move and the frame
   * doesn't; its ships drawn bigger. */
  hold(): void {
    this.follow = false;
    this.zoom = this.zoomTo = FIELD.radius * HOLD_FRAME;
    this.floor = HOLD_FLOOR;
  }

  /** A new tick's frame: glide from the last, and turn its hits and deaths into effects. */
  push(f: BattleFrame, now: number, tickMs: number, spawnNew = false): void {
    const first = this.frame === null;
    this.prev = this.cur;
    this.cur = unitsOf(f);
    this.frame = f;
    this.tickAt = now;
    this.tickMs = tickMs;
    for (const id of this.trails.keys()) if (!this.cur.has(id)) this.trails.delete(id);
    for (const u of this.cur.values()) {
      const p = this.prev.get(u.id);
      if (!p) {
        // New: faces inward (the enemy) or outward (a ship); a built ship flashes in, and
        // (319) an enemy warps in with a red flash.
        const h = Math.atan2(u.y, u.x) + (DEFS[u.def].human ? 0 : Math.PI);
        this.heading.set(u.id, h);
        this.face.set(u.id, h);
        const d = DEFS[u.def];
        if (spawnNew && d.human) this.effects.push({ t: 'spawn', at: { x: u.x, y: u.y }, born: now, life: 700, size: LOOK[d.id].size, color: '#bfeaff' });
        else if (!first && !d.human) this.effects.push({ t: 'spawn', at: { x: u.x, y: u.y }, born: now, life: d.boss ? 1600 : 520, size: LOOK[d.id].size * (d.boss ? 2.2 : 1.4), color: d.boss ? '#ffb347' : '#ff6a5a' });
        continue;
      }
      const dx = u.x - p.x;
      const dy = u.y - p.y;
      if (dx * dx + dy * dy > 0.01) this.heading.set(u.id, Math.atan2(dy, dx));
    }
    for (const [from, to, ab] of f.shots) {
      const a = this.cur.get(from) ?? this.prev.get(from);
      const b = this.cur.get(to) ?? this.prev.get(to) ?? f.deaths.map(([id, , x, y]) => ({ id, x: Number(x), y: Number(y) })).find((d) => d.id === to);
      if (!a || !b) continue;
      const def = DEFS[a.def];
      const ability = def.abilities[ab];
      // Shooters face what they hit (unless moving).
      if (!this.prev.get(from) || Math.hypot(a.x - (this.prev.get(from)?.x ?? a.x), a.y - (this.prev.get(from)?.y ?? a.y)) < 0.1)
        this.heading.set(from, Math.atan2(b.y - a.y, b.x - a.x));
      this.effects.push(shotEffect(def, ability.kind, from, to, a, b, now, tickMs));
      if (ability.kind !== 'repair' && ability.kind !== 'missiles') this.hitAt.set(to, now);
      else if (ability.kind === 'missiles') this.hitAt.set(to, now + EFFECT_LIFE.missiles * 0.85);
    }
    for (const [id, def, x, y] of f.deaths) {
      const d = DEFS[def];
      this.effects.push({ t: 'boom', at: { x: Number(x), y: Number(y) }, born: now, life: d.boss ? 2600 : d.big ? 1300 : 700, size: Math.max(LOOK[d.id].size * (d.boss ? 4 : 2.6), this.drawn(d) * 1.6), human: d.human, seed: id });
      // 319: a big ship's or the Resonator's death shakes the frame.
      if (d.boss) this.shake = Math.max(this.shake, 22);
      else if (d.big) this.shake = Math.max(this.shake, 9);
      this.hitAt.delete(id);
    }
    if (f.outcome && !this.endedAt) this.endedAt = now;
    if (this.follow) {
      // The camera follows the action: out as a wave arrives at the edge, in as it closes.
      let far = 0;
      for (const u of this.cur.values()) far = Math.max(far, Math.hypot(u.x, u.y) + LOOK[DEFS[u.def].id].size);
      this.zoomTo = Math.min(this.maxZoom, Math.max(this.minZoom, far * 1.08));
    }
  }

  /** A unit's place now, glided between its last two ticks. */
  pos(id: number, now: number): Pt | null {
    const c = this.cur.get(id);
    if (!c) return null;
    const p = this.prev.get(id) ?? c;
    const k = Math.min(1, Math.max(0, (now - this.tickAt) / this.tickMs));
    return { x: p.x + (c.x - p.x) * k, y: p.y + (c.y - p.y) * k };
  }

  /** A type's drawn size in field units: its own, or its least on-screen size if that is
   * more (a zoomed-out field still reads; a battle's floor bigger). */
  drawn(def: Def): number {
    return Math.max(LOOK[def.id].size, (minSize(def) * this.floor) / this.scale);
  }

  /** The unit nearest a point on the canvas (CSS pixels), if one is close. */
  pick(px: number, py: number, now: number): number | null {
    const w = { x: (px - this.cx) / this.scale, y: (py - this.cy) / this.scale };
    let best: number | null = null;
    let bestD = (14 / this.scale) ** 2;
    for (const u of this.cur.values()) {
      const p = this.pos(u.id, now)!;
      const d = (p.x - w.x) ** 2 + (p.y - w.y) ** 2 - (DEFS[u.def].big ? (this.drawn(DEFS[u.def]) * 0.8) ** 2 : 0);
      if (d < bestD) {
        bestD = d;
        best = u.id;
      }
    }
    return best;
  }

  draw(ctx: CanvasRenderingContext2D, w: number, h: number, now: number, opts: { moonTurns: number; lost: boolean; won: boolean }): void {
    const dt = this.lastDraw ? now - this.lastDraw : 16;
    this.lastDraw = now;
    this.zoom += (this.zoomTo - this.zoom) * (1 - Math.exp(-dt / 450));
    if (opts.lost) this.fallen = Math.min(1, this.fallen + dt / 2500);
    this.scale = Math.min(w, h) / 2 / this.zoom;
    this.cx = w / 2;
    this.cy = h / 2;
    ctx.save();
    drawBackdrop(ctx, w, h);
    // 319: a big death's shake, dying away; the frame holds still otherwise.
    this.shake *= Math.exp(-dt / 260);
    if (this.shake < 0.3) this.shake = 0;
    const sx = this.shake ? Math.sin(now / 23) * this.shake * this.scale : 0;
    const sy = this.shake ? Math.cos(now / 31) * this.shake * this.scale : 0;
    ctx.translate(this.cx + sx, this.cy + sy);
    ctx.scale(this.scale, this.scale);
    const px = 1 / this.scale; // one screen pixel in field units

    // The Moon: scenery on its own slow orbit.
    const moonR = FIELD.leash * 0.72;
    ctx.strokeStyle = '#3a4560';
    ctx.lineWidth = px;
    ctx.setLineDash([2 * px, 5 * px]);
    ctx.beginPath();
    ctx.arc(0, 0, moonR, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
    const ma = opts.moonTurns * Math.PI * 2;
    drawMoon(ctx, Math.cos(ma) * moonR, Math.sin(ma) * moonR);

    drawEarth(ctx, this.fallen);

    // The hovered unit's reach, one circle per ability.
    if (this.hover !== null) {
      const u = this.cur.get(this.hover);
      const p = u && this.pos(u.id, now);
      if (u && p) {
        for (const a of DEFS[u.def].abilities) {
          ctx.strokeStyle = KIND_COLOR[a.kind];
          ctx.globalAlpha = 0.6;
          ctx.lineWidth = 1.5 * px;
          ctx.setLineDash([6 * px, 5 * px]);
          ctx.beginPath();
          ctx.arc(p.x, p.y, Number(a.reach), 0, Math.PI * 2);
          ctx.stroke();
          ctx.globalAlpha = 0.06;
          ctx.fillStyle = KIND_COLOR[a.kind];
          ctx.fill();
        }
        ctx.setLineDash([]);
        ctx.globalAlpha = 1;
      }
    }

    // Effects under the units, then the units, then the booms over them.
    this.effects = this.effects.filter((e) => now - e.born < (e.life || this.tickMs * 1.15));
    const units = [...this.cur.values()].sort((a, b) => Number(DEFS[a.def].big) - Number(DEFS[b.def].big));
    const at = new Map<number, Pt>();
    for (const u of units) at.set(u.id, this.pos(u.id, now)!);
    // 319: engine trails, glowing (additive), under everything that moves.
    ctx.globalCompositeOperation = 'lighter';
    // No tick for a while (the fight settled, or it's paused): every unit is at rest.
    const still = now - this.tickAt > this.tickMs * 1.5;
    for (const u of units) this.drawTrail(ctx, u, at.get(u.id)!, px, still);
    for (const e of this.effects) if (e.t !== 'boom' && e.t !== 'spawn' && e.t !== 'repair') this.drawShot(ctx, e, now, px);
    ctx.globalCompositeOperation = 'source-over';
    for (const e of this.effects) if (e.t === 'repair') this.drawShot(ctx, e, now, px);
    for (const u of units) {
      const p = at.get(u.id)!;
      const def = DEFS[u.def];
      // The drawn angle eases toward the unit's heading (a turn reads, it doesn't snap).
      const want = this.heading.get(u.id) ?? 0;
      const was = this.face.get(u.id) ?? want;
      const turn = Math.atan2(Math.sin(want - was), Math.cos(want - was));
      const face = was + turn * (1 - Math.exp(-dt / (def.big ? 260 : def.id === 'drone' ? 60 : 120)));
      this.face.set(u.id, face);
      ctx.save();
      ctx.translate(p.x, p.y);
      const s = this.drawn(def);
      ctx.rotate(face);
      if (!u.awake) ctx.globalAlpha = 0.55;
      if (def.id === 'drone') ctx.globalAlpha *= 0.55 + 0.45 * (u.hp / u.max);
      drawShape(ctx, def, s, px, now, u.id);
      // A hit flashes the hull (additive white), a big one longer.
      const hit = this.hitAt.get(u.id);
      if (hit !== undefined && now >= hit && now - hit < HIT_FLASH * (def.big ? 1.6 : 1)) {
        const k = 1 - (now - hit) / (HIT_FLASH * (def.big ? 1.6 : 1));
        ctx.globalCompositeOperation = 'lighter';
        ctx.globalAlpha = 0.55 * k;
        ctx.fillStyle = def.human ? '#bfe8ff' : '#ffd0a0';
        ctx.beginPath();
        ctx.arc(0, 0, s * (def.big ? 1.15 : 0.95), 0, Math.PI * 2);
        ctx.fill();
        ctx.globalCompositeOperation = 'source-over';
      }
      ctx.restore();
      if ((u.hp < u.max * 0.999 && (def.human || def.big || def.id === 'lancer')) || def.boss) drawHull(ctx, p, s, u.hp / u.max, def, px);
    }
    ctx.globalCompositeOperation = 'lighter';
    for (const e of this.effects) if (e.t === 'boom') drawBoom(ctx, e, now, px);
    for (const e of this.effects) if (e.t === 'spawn') drawSpawn(ctx, e, now, px);
    ctx.globalCompositeOperation = 'source-over';
    ctx.restore();
    // The fall: space reddens round a dead Earth.
    if (this.fallen > 0) {
      const g = ctx.createRadialGradient(w / 2, h / 2, Math.min(w, h) * 0.2, w / 2, h / 2, Math.max(w, h) * 0.75);
      g.addColorStop(0, 'rgba(255,60,40,0)');
      g.addColorStop(1, `rgba(255,60,40,${0.28 * this.fallen})`);
      ctx.fillStyle = g;
      ctx.fillRect(0, 0, w, h);
    }
  }

  /** 319: a unit's engine trail, its recent places fading behind it, and a glow at its
   * engines while it moves; a unit at rest (or every unit, `still`: no ticks are coming)
   * lets its trail shrink away. */
  private drawTrail(ctx: CanvasRenderingContext2D, u: U, p: Pt, px: number, still: boolean): void {
    const def = DEFS[u.def];
    const kind = def.id === 'drone' ? 'drone' : def.big ? 'big' : 'small';
    let tr = this.trails.get(u.id);
    if (!tr) {
      tr = [p];
      this.trails.set(u.id, tr);
    }
    const last = tr[tr.length - 1];
    if (still) {
      if (tr.length > 1) tr.shift();
    } else if (Math.hypot(p.x - last.x, p.y - last.y) > 2.5 * px) {
      tr.push(p);
      if (tr.length > TRAIL_LEN[kind]) tr.shift();
    } else if (tr.length > 1) {
      // At rest (it didn't move this tick): the trail shrinks away.
      const was = this.prev.get(u.id);
      if (!was || Math.hypot(u.x - was.x, u.y - was.y) < 0.01) tr.shift();
    }
    if (tr.length < 2) return;
    const color = def.human ? LOOK[def.id].color : def.boss ? '#ffb347' : '#ff5a3d';
    const s = this.drawn(def);
    const base = (kind === 'big' ? 0.5 : kind === 'drone' ? 0.35 : 0.42) * s;
    ctx.strokeStyle = color;
    ctx.lineCap = 'round';
    for (let i = 1; i < tr.length; i++) {
      const k = i / tr.length;
      ctx.globalAlpha = (def.human ? 0.42 : 0.32) * k;
      ctx.lineWidth = Math.max(px, base * k);
      line(ctx, tr[i - 1], i === tr.length - 1 ? p : tr[i]);
    }
    // The engines' glow, behind the hull (none once no ticks are coming).
    if (still) {
      ctx.globalAlpha = 1;
      return;
    }
    const f = this.face.get(u.id) ?? 0;
    const back = { x: p.x - Math.cos(f) * s * 0.85, y: p.y - Math.sin(f) * s * 0.85 };
    ctx.globalAlpha = def.human ? 0.55 : 0.4;
    spark(ctx, back, Math.max(1.2 * px, s * (kind === 'big' ? 0.32 : 0.26)), def.human ? '#9fe0ff' : '#ff8a5a');
    ctx.globalAlpha = 1;
  }

  private drawShot(ctx: CanvasRenderingContext2D, e: Extract<Effect, { from: number }>, now: number, px: number): void {
    // Ends follow the units while they live.
    const a = this.pos(e.from, now) ?? e.a;
    const b = this.pos(e.to, now) ?? e.b;
    const age = (now - e.born) / (e.life || this.tickMs * 1.15);
    ctx.lineCap = 'round';
    switch (e.t) {
      case 'beam': {
        ctx.strokeStyle = e.color;
        ctx.globalAlpha = 0.35;
        ctx.lineWidth = (e.width + 4) * px;
        line(ctx, a, b);
        ctx.globalAlpha = 0.95;
        ctx.lineWidth = e.width * px;
        line(ctx, a, b);
        spark(ctx, b, (e.width + 2) * px, e.color);
        break;
      }
      case 'tracer': {
        // A short dash flying from shooter to target, then a spark.
        const k = Math.min(1, age * 1.6);
        const head = lerp(a, b, k);
        const tail = lerp(a, b, Math.max(0, k - 0.35));
        ctx.strokeStyle = e.color;
        ctx.globalAlpha = 0.9;
        ctx.lineWidth = e.width * px;
        line(ctx, tail, head);
        if (k >= 1) spark(ctx, b, 3 * px * (1.6 - age), e.color);
        break;
      }
      case 'rail': {
        ctx.strokeStyle = e.color;
        ctx.globalAlpha = 1 - age;
        ctx.lineWidth = (e.width + 6 * (1 - age)) * px;
        ctx.globalAlpha = 0.25 * (1 - age);
        line(ctx, a, b);
        ctx.globalAlpha = 1 - age;
        ctx.lineWidth = e.width * px;
        ctx.strokeStyle = '#ffffff';
        line(ctx, e.a, b);
        spark(ctx, b, 9 * px * (1 - age) + 2 * px, e.color);
        spark(ctx, e.a, 5 * px * (1 - age), '#ffffff');
        break;
      }
      case 'missile': {
        // Drawn only (the damage landed when it fired): a head on a bent path, with a trail.
        const k = Math.min(1, age * 1.15);
        const mid = { x: (e.a.x + b.x) / 2 - (b.y - e.a.y) * e.bend, y: (e.a.y + b.y) / 2 + (b.x - e.a.x) * e.bend };
        const at = (t: number) => quad(e.a, mid, b, t);
        if (k < 1) {
          ctx.strokeStyle = '#ff9a3d';
          ctx.lineWidth = 1.4 * px;
          ctx.globalAlpha = 0.55;
          ctx.beginPath();
          for (let i = 0; i <= 6; i++) {
            const q = at(Math.max(0, k - 0.25 + (i / 6) * 0.25));
            if (i === 0) ctx.moveTo(q.x, q.y);
            else ctx.lineTo(q.x, q.y);
          }
          ctx.stroke();
          ctx.globalAlpha = 1;
          const hd = at(k);
          ctx.fillStyle = e.color;
          ctx.beginPath();
          ctx.arc(hd.x, hd.y, 2.2 * px, 0, Math.PI * 2);
          ctx.fill();
        } else {
          spark(ctx, b, 7 * px * (1.15 - age) * 3, '#ffb347');
        }
        break;
      }
      case 'repair': {
        ctx.strokeStyle = e.color;
        ctx.globalAlpha = 0.85 * (1 - age);
        ctx.lineWidth = 2 * px;
        ctx.setLineDash([4 * px, 4 * px]);
        ctx.lineDashOffset = -now / 30;
        line(ctx, a, b);
        ctx.setLineDash([]);
        // A green cross over the mended ship.
        const r = (6 + 6 * age) * px;
        ctx.lineWidth = 2.2 * px;
        ctx.beginPath();
        ctx.moveTo(b.x - r, b.y);
        ctx.lineTo(b.x + r, b.y);
        ctx.moveTo(b.x, b.y - r);
        ctx.lineTo(b.x, b.y + r);
        ctx.stroke();
        break;
      }
    }
    ctx.globalAlpha = 1;
  }
}

/** A unit's least size on screen (pixels), so a zoomed-out field still reads. */
const minSize = (def: Def): number => (def.boss ? 24 : def.big ? 14 : def.human ? 8.5 : def.id === 'drone' ? 4.6 : 7.5);

export const KIND_COLOR: Record<AbilityKind, string> = {
  burst: '#ffe08a',
  beam: '#6fc8ff',
  rail: '#e6d4ff',
  missiles: '#ffd35f',
  repair: '#6fe08a',
};

function shotEffect(def: Def, kind: AbilityKind, from: number, to: number, a: Pt, b: Pt, now: number, tickMs: number): Effect {
  const look = LOOK[def.id];
  const enemy = !def.human;
  const base = { from, to, a: { x: a.x, y: a.y }, b: { x: b.x, y: b.y }, born: now };
  switch (kind) {
    case 'burst':
      return { ...base, t: 'tracer', life: Math.max(EFFECT_LIFE.burst, tickMs * 1.4), color: enemy ? '#ff6a5a' : '#ffe08a', width: def.big ? 2 : 1.3, bend: 0 };
    case 'beam':
      return { ...base, t: 'beam', life: 0, color: enemy ? (def.boss ? '#ffb347' : '#ff8a3d') : def.id === 'dreadnought' ? '#e8f6ff' : look.color, width: def.boss ? 5 : def.big ? 3.5 : 1.8, bend: 0 };
    case 'rail':
      return { ...base, t: 'rail', life: EFFECT_LIFE.rail, color: def.id === 'ranger' ? '#c39bff' : '#bfe6ff', width: def.big ? 3 : 2, bend: 0 };
    case 'missiles':
      return { ...base, t: 'missile', life: EFFECT_LIFE.missiles, color: enemy ? '#ff6a5a' : '#fff2c4', width: 1, bend: (hash(from * 131 + to) - 0.5) * 0.7 };
    case 'repair':
      return { ...base, t: 'repair', life: EFFECT_LIFE.repair, color: '#6fe08a', width: 2, bend: 0 };
  }
}

export const lerp = (a: Pt, b: Pt, k: number): Pt => ({ x: a.x + (b.x - a.x) * k, y: a.y + (b.y - a.y) * k });
const quad = (a: Pt, m: Pt, b: Pt, t: number): Pt => ({
  x: (1 - t) * (1 - t) * a.x + 2 * (1 - t) * t * m.x + t * t * b.x,
  y: (1 - t) * (1 - t) * a.y + 2 * (1 - t) * t * m.y + t * t * b.y,
});

function line(ctx: CanvasRenderingContext2D, a: Pt, b: Pt): void {
  ctx.beginPath();
  ctx.moveTo(a.x, a.y);
  ctx.lineTo(b.x, b.y);
  ctx.stroke();
}

function spark(ctx: CanvasRenderingContext2D, p: Pt, r: number, color: string): void {
  if (r <= 0) return;
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.arc(p.x, p.y, r, 0, Math.PI * 2);
  ctx.fill();
}

function drawEarth(ctx: CanvasRenderingContext2D, fallen: number): void {
  const r = FIELD.earth_radius;
  const mix = (a: number[], b: number[]) => `rgb(${a.map((v, i) => Math.round(v + (b[i] - v) * fallen)).join(',')})`;
  ctx.fillStyle = mix([58, 143, 224], [224, 86, 58]);
  ctx.globalAlpha = 0.16;
  ctx.beginPath();
  ctx.arc(0, 0, r * 1.25, 0, Math.PI * 2);
  ctx.fill();
  ctx.globalAlpha = 1;
  const g = ctx.createRadialGradient(-r * 0.3, -r * 0.3, r * 0.1, 0, 0, r);
  g.addColorStop(0, mix([143, 211, 255], [196, 106, 74]));
  g.addColorStop(0.55, mix([42, 111, 184], [90, 35, 24]));
  g.addColorStop(1, mix([13, 42, 82], [26, 8, 6]));
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.arc(0, 0, r, 0, Math.PI * 2);
  ctx.fill();
}

function drawMoon(ctx: CanvasRenderingContext2D, x: number, y: number): void {
  ctx.fillStyle = '#8d9097';
  ctx.beginPath();
  ctx.arc(x, y, 20, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = '#74777e';
  ctx.beginPath();
  ctx.arc(x - 6, y - 5, 5, 0, Math.PI * 2);
  ctx.arc(x + 7, y + 6, 3.5, 0, Math.PI * 2);
  ctx.fill();
}

function poly(ctx: CanvasRenderingContext2D, pts: number[][]): void {
  ctx.beginPath();
  pts.forEach(([x, y], i) => (i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y)));
  ctx.closePath();
}

/** A type's silhouette, facing +x, `s` its size. */
function drawShape(ctx: CanvasRenderingContext2D, def: Def, s: number, px: number, now: number, id: number): void {
  const look = LOOK[def.id];
  ctx.fillStyle = look.color;
  ctx.strokeStyle = look.trim;
  ctx.lineWidth = Math.min(1.2 * px, s * 0.12);
  ctx.lineJoin = 'round';
  switch (def.id) {
    case 'picket': // a swept chevron: fast flak
      poly(ctx, [[s, 0], [-0.8 * s, 0.75 * s], [-0.35 * s, 0], [-0.8 * s, -0.75 * s]]);
      ctx.fill();
      ctx.stroke();
      break;
    case 'cutter': // a long dart with a lens at the nose: the laser
      poly(ctx, [[1.3 * s, 0], [-0.8 * s, 0.45 * s], [-0.55 * s, 0], [-0.8 * s, -0.45 * s]]);
      ctx.fill();
      ctx.stroke();
      ctx.fillStyle = '#ffffff';
      ctx.beginPath();
      ctx.arc(0.7 * s, 0, 0.16 * s, 0, Math.PI * 2);
      ctx.fill();
      break;
    case 'hornet': // a box with fins and two pods: missiles
      ctx.fillRect(-0.7 * s, -0.42 * s, 1.4 * s, 0.84 * s);
      ctx.strokeRect(-0.7 * s, -0.42 * s, 1.4 * s, 0.84 * s);
      poly(ctx, [[-0.7 * s, -0.42 * s], [-1.05 * s, -0.8 * s], [-0.35 * s, -0.42 * s]]);
      ctx.fill();
      poly(ctx, [[-0.7 * s, 0.42 * s], [-1.05 * s, 0.8 * s], [-0.35 * s, 0.42 * s]]);
      ctx.fill();
      ctx.fillStyle = '#ff9a3d';
      ctx.fillRect(-0.2 * s, -0.7 * s, 0.7 * s, 0.24 * s);
      ctx.fillRect(-0.2 * s, 0.46 * s, 0.7 * s, 0.24 * s);
      break;
    case 'tender': // a round hull with a cross: repair
      ctx.beginPath();
      ctx.arc(0, 0, 0.72 * s, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
      ctx.strokeStyle = '#0b3d1a';
      ctx.lineWidth = 0.22 * s;
      ctx.beginPath();
      ctx.moveTo(-0.4 * s, 0);
      ctx.lineTo(0.4 * s, 0);
      ctx.moveTo(0, -0.4 * s);
      ctx.lineTo(0, 0.4 * s);
      ctx.stroke();
      break;
    case 'ranger': // a needle: the railgun's long barrel
      ctx.strokeStyle = look.trim;
      ctx.lineWidth = 0.16 * s;
      ctx.beginPath();
      ctx.moveTo(-0.6 * s, 0);
      ctx.lineTo(1.6 * s, 0);
      ctx.stroke();
      poly(ctx, [[0.3 * s, 0], [-0.3 * s, 0.42 * s], [-0.9 * s, 0], [-0.3 * s, -0.42 * s]]);
      ctx.fill();
      break;
    case 'carrier': // a long deck with bays: missiles and flak
      roundRect(ctx, -1.1 * s, -0.5 * s, 2.2 * s, 1 * s, 0.25 * s);
      ctx.fill();
      ctx.stroke();
      ctx.fillStyle = '#0d1f3d';
      ctx.fillRect(-0.85 * s, -0.12 * s, 1.6 * s, 0.24 * s);
      ctx.fillStyle = '#ffd35f';
      for (const x of [-0.6, -0.1, 0.4]) {
        ctx.fillRect(x * s, -0.42 * s, 0.22 * s, 0.14 * s);
        ctx.fillRect(x * s, 0.28 * s, 0.22 * s, 0.14 * s);
      }
      break;
    case 'aegis': // 248: the supership, drawn here as a Dreadnought twice its size (LOOK; 261: its phoenix sprite is the Space screen's)
    case 'dreadnought': // a long hexagonal hull, a spine and a forward turret: laser, rail, flak
      poly(ctx, [[1.3 * s, 0], [0.8 * s, 0.42 * s], [-1 * s, 0.42 * s], [-1.2 * s, 0], [-1 * s, -0.42 * s], [0.8 * s, -0.42 * s]]);
      ctx.fill();
      ctx.stroke();
      ctx.strokeStyle = '#5b6b84';
      ctx.lineWidth = 0.1 * s;
      ctx.beginPath();
      ctx.moveTo(-0.9 * s, 0);
      ctx.lineTo(1.6 * s, 0);
      ctx.stroke();
      ctx.fillStyle = '#e8f6ff';
      ctx.beginPath();
      ctx.arc(0.55 * s, 0, 0.18 * s, 0, Math.PI * 2);
      ctx.arc(-0.35 * s, 0, 0.14 * s, 0, Math.PI * 2);
      ctx.fill();
      break;
    case 'ark': // a ring with a cross at its hub: the fleet's repair yard
      ctx.lineWidth = 0.3 * s;
      ctx.strokeStyle = look.color;
      ctx.beginPath();
      ctx.arc(0, 0, 0.8 * s, 0, Math.PI * 2);
      ctx.stroke();
      ctx.lineWidth = 0.06 * s;
      ctx.strokeStyle = look.trim;
      ctx.stroke();
      ctx.fillStyle = look.trim;
      ctx.fillRect(-0.4 * s, -0.12 * s, 0.8 * s, 0.24 * s);
      ctx.fillRect(-0.12 * s, -0.4 * s, 0.24 * s, 0.8 * s);
      for (let k = 0; k < 4; k++) {
        const a = (k / 4) * Math.PI * 2 + now / 2400;
        ctx.beginPath();
        ctx.arc(Math.cos(a) * 0.8 * s, Math.sin(a) * 0.8 * s, 0.14 * s, 0, Math.PI * 2);
        ctx.fill();
      }
      break;
    case 'drone':
      poly(ctx, [[s, 0], [-0.7 * s, 0.65 * s], [-0.7 * s, -0.65 * s]]);
      ctx.fill();
      break;
    case 'lancer':
      poly(ctx, [[1.2 * s, 0], [0, 0.55 * s], [-0.9 * s, 0], [0, -0.55 * s]]);
      ctx.fill();
      ctx.stroke();
      break;
    case 'scout': // a thin open ring round an eye: it watches, it has no weapons
    case 'surveyor': {
      ctx.lineWidth = Math.max(1.2 * px, s * 0.16);
      ctx.beginPath();
      ctx.arc(0, 0, s, 0.35, Math.PI * 2 - 0.35);
      ctx.stroke();
      if (def.id === 'surveyor') {
        ctx.beginPath();
        ctx.arc(0, 0, 0.7 * s, 0, Math.PI * 2);
        ctx.stroke();
      }
      ctx.beginPath();
      ctx.arc(0.15 * s, 0, 0.38 * s, 0, Math.PI * 2);
      ctx.fill();
      break;
    }
    case 'mothership': {
      ctx.globalAlpha = 0.14;
      ctx.fillStyle = '#ff4d3d';
      ctx.beginPath();
      ctx.arc(0, 0, 1.5 * s, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 1;
      ctx.fillStyle = look.color;
      ctx.lineWidth = 2.5 * px;
      poly(ctx, Array.from({ length: 6 }, (_, i) => [Math.cos((i / 6) * Math.PI * 2) * s, Math.sin((i / 6) * Math.PI * 2) * s]));
      ctx.fill();
      ctx.stroke();
      ctx.strokeStyle = '#ff8a3d';
      ctx.lineWidth = 1.5 * px;
      ctx.setLineDash([6 * px, 6 * px]);
      ctx.lineDashOffset = now / 40;
      ctx.beginPath();
      ctx.arc(0, 0, 0.62 * s, 0, Math.PI * 2);
      ctx.stroke();
      ctx.setLineDash([]);
      ctx.fillStyle = '#ffb347';
      ctx.globalAlpha = 0.6 + 0.4 * Math.sin(now / 200 + id);
      ctx.beginPath();
      ctx.arc(0, 0, 0.22 * s, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 1;
      break;
    }
  }
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number): void {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
}

function drawHull(ctx: CanvasRenderingContext2D, p: Pt, s: number, share: number, def: Def, px: number): void {
  const w = Math.max(def.boss ? 90 * px : 16 * px, s * 1.8);
  const h = (def.boss ? 5 : 2.5) * px;
  const y = p.y + s * (def.boss ? 1.25 : 1.15) + 2 * px;
  ctx.fillStyle = 'rgba(0,0,0,0.65)';
  ctx.fillRect(p.x - w / 2, y, w, h);
  ctx.fillStyle = def.human ? '#6fe08a' : '#ffb347';
  ctx.fillRect(p.x - w / 2, y, w * Math.max(0, share), h);
}

function drawBoom(ctx: CanvasRenderingContext2D, e: Extract<Effect, { t: 'boom' }>, now: number, px: number): void {
  const k = (now - e.born) / e.life;
  const r = e.size * (0.3 + 0.9 * Math.sqrt(k));
  // 319: a white-hot flash, a fireball, a thin shockwave racing out, and glowing debris
  // flying on and fading (drawn additively by the caller).
  if (k < 0.18) {
    ctx.globalAlpha = 0.9 * (1 - k / 0.18);
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(e.at.x, e.at.y, e.size * 0.45, 0, Math.PI * 2);
    ctx.fill();
  }
  const g = ctx.createRadialGradient(e.at.x, e.at.y, 0, e.at.x, e.at.y, r * 0.7);
  g.addColorStop(0, e.human ? 'rgba(200,240,255,1)' : 'rgba(255,240,200,1)');
  g.addColorStop(0.4, e.human ? 'rgba(90,180,255,0.8)' : 'rgba(255,150,60,0.8)');
  g.addColorStop(1, e.human ? 'rgba(40,80,200,0)' : 'rgba(200,40,20,0)');
  ctx.globalAlpha = 0.9 * (1 - k);
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.arc(e.at.x, e.at.y, r * 0.7, 0, Math.PI * 2);
  ctx.fill();
  ctx.strokeStyle = e.human ? '#d8f3ff' : '#ffe2b0';
  ctx.globalAlpha = 0.7 * (1 - k) * (1 - k);
  ctx.lineWidth = (1 + 2 * (1 - k)) * px;
  ctx.beginPath();
  ctx.arc(e.at.x, e.at.y, e.size * (0.4 + 1.6 * k), 0, Math.PI * 2);
  ctx.stroke();
  // Debris flying out.
  const n = e.size > 30 ? 22 : 9;
  ctx.fillStyle = e.human ? '#cfefff' : '#ffd2a8';
  for (let i = 0; i < n; i++) {
    const a = hash(e.seed * 31 + i) * Math.PI * 2;
    const d = r * (0.5 + hash(e.seed * 17 + i) * 1.3) * (0.6 + 0.8 * k);
    const z = (1.2 + hash(e.seed * 7 + i) * 1.8) * px;
    ctx.globalAlpha = (1 - k) * (0.5 + 0.5 * hash(e.seed * 5 + i));
    ctx.fillRect(e.at.x + Math.cos(a) * d, e.at.y + Math.sin(a) * d, z, z);
  }
  ctx.globalAlpha = 1;
}

function drawSpawn(ctx: CanvasRenderingContext2D, e: Extract<Effect, { t: 'spawn' }>, now: number, px: number): void {
  const k = (now - e.born) / e.life;
  ctx.globalAlpha = 1 - k;
  ctx.strokeStyle = e.color;
  ctx.lineWidth = 2 * px;
  ctx.beginPath();
  ctx.arc(e.at.x, e.at.y, e.size * (1 + 2.5 * k), 0, Math.PI * 2);
  ctx.stroke();
  if (k < 0.3) {
    ctx.globalAlpha = 0.6 * (1 - k / 0.3);
    spark(ctx, e.at, e.size * 0.8, e.color);
  }
  ctx.globalAlpha = 1;
}

/** 319: the backdrop's faint nebulae, fixed on the canvas (scenery, not the field). */
const NEBULAE = [
  { x: 0.18, y: 0.22, r: 0.55, c: '60,40,120' },
  { x: 0.85, y: 0.78, r: 0.6, c: '20,70,110' },
  { x: 0.7, y: 0.12, r: 0.35, c: '110,30,60' },
];

/** The field's backdrop and a unit type's silhouette (a sprite's stand-in until its art
 * loads), for the Space screen (`spaceDraw.ts`), which draws the calendar's scouts and
 * warships. */
export function drawBackdrop(ctx: CanvasRenderingContext2D, w: number, h: number): void {
  ctx.fillStyle = '#04060c';
  ctx.fillRect(0, 0, w, h);
  const m = Math.max(w, h);
  for (const n of NEBULAE) {
    const g = ctx.createRadialGradient(n.x * w, n.y * h, 0, n.x * w, n.y * h, n.r * m);
    g.addColorStop(0, `rgba(${n.c},0.16)`);
    g.addColorStop(1, `rgba(${n.c},0)`);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, w, h);
  }
  for (const s of STARS) {
    ctx.globalAlpha = s.o;
    ctx.fillStyle = '#cfd8ff';
    ctx.beginPath();
    ctx.arc(s.x * w, s.y * h, s.r, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}
export function drawUnit(ctx: CanvasRenderingContext2D, defIdx: number, s: number, px: number, now: number, id: number): void {
  drawShape(ctx, DEFS[defIdx], s, px, now, id);
}

/** A type's silhouette for the legend (a small canvas, facing +x). */
export function drawIcon(canvas: HTMLCanvasElement, defIdx: number): void {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const def = DEFS[defIdx];
  const d = window.devicePixelRatio || 1;
  canvas.width = canvas.clientWidth * d;
  canvas.height = canvas.clientHeight * d;
  ctx.setTransform(d, 0, 0, d, 0, 0);
  ctx.clearRect(0, 0, canvas.clientWidth, canvas.clientHeight);
  ctx.translate(canvas.clientWidth / 2, canvas.clientHeight / 2);
  const s = def.boss ? 7.5 : def.big ? 7 : def.id === 'drone' ? 4.5 : 6.5;
  drawShape(ctx, def, s, 0.6, 0, 1);
}
