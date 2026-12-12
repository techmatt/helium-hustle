// Earth's warships on the Space field as flocks (338), over `drawSpace`'s scene. Where each
// ship is comes from the calendar (`shipsAt`: parked in a slow orbit round Earth, under way,
// or at the scout it hunts); the rest is staged for the picture (Matt, Dec 11): a scout under
// fire darts often and fast to new points, away from the hunters, while their wings make
// runs at it and fire at their weapons' own pace. A scout fight has no tick battle in the
// rules (its hull falls a little each day, docs/rules/scouts.md, *Fire*), so nothing drawn
// here is a rule: the scout's hull and its end (destroyed, or gone on its day) are the view's.

import type { ScoutView, SwarmView } from '../../engine';
import { DEFS, TICKS_PER_SECOND, defIndex } from '../battleData';
import { drawSpace, frameOf, scoutAt, shipsAt, type Frame } from '../spaceDraw';
import { World, type DeathIn, type ShotIn, type UnitIn } from './world';

/** The staging (display only): a dart's reach round the scout's point and its pace, in the
 * field's picker pixels (`Frame.unit`) and seconds; the hunters' ring round the scout. */
const DART_MIN = 70;
const DART_MAX = 170;
const DART_EVERY: [number, number] = [0.6, 1.3];
const DART_PACE = 380;
const RING = 120;
/** A ring's turn, radians a second. */
const RING_TURN = 0.35;
/** Sprites this many times their battle size: the Space field is framed closer. */
const SIZE_K = 1.2;

const SCOUT_ID = 1_000_000;
const ease = (k: number) => (k < 0.5 ? 2 * k * k : 1 - (-2 * k + 2) ** 2 / 2);
const rnd = (a: number, b: number) => a + Math.random() * (b - a);

type Dart = { fx: number; fy: number; tx: number; ty: number; t: number; dur: number; next: number };

export class SpaceFleet {
  private world = new World();
  private darts = new Map<number, Dart>();
  /** Each hunter's weapons: time to the next shot, as a share of its period. */
  private guns = new Map<number, number[]>();
  /** Each ship's id by fleet place (its kind with it: a new ship there is a new flock). */
  private ids: { key: string; id: number }[] = [];
  private nextId = 1;
  private scouts = new Map<number, ScoutView>();
  private last = 0;
  constructor() {
    this.world.overlay = true;
    this.world.sizeK = SIZE_K;
  }

  /** Draws the field and the flocks over it. `now` in ms. */
  draw(ctx: CanvasRenderingContext2D, w: number, h: number, sw: SwarmView, day: number, now: number): void {
    const f0 = frameOf(sw, w, h);
    const ships = shipsAt(f0, sw, day, now);
    const flocked = new Set<number>();
    for (const d of ships) if (d.fighting) flocked.add(d.fighting.number);
    const f = drawSpace(ctx, w, h, sw, day, now, flocked);
    const dt = this.last ? Math.min(0.1, Math.max(0, (now - this.last) / 1000)) : 0;
    this.last = now;

    // Ids by kind in fleet order: survivors keep their order, so the old list is matched as a
    // subsequence and a ship gone (lost in an arrival wave, drawn there) leaves quietly.
    const was = new Set(this.ids.map((x) => x.id));
    const next: { key: string; id: number }[] = [];
    let j = 0;
    for (const s of sw.ships) {
      let k = j;
      while (k < this.ids.length && this.ids[k].key !== s.kind) k++;
      if (k < this.ids.length) {
        next.push(this.ids[k]);
        j = k + 1;
      } else next.push({ key: s.kind, id: this.nextId++ });
    }
    this.ids = next;
    for (const x of this.ids) was.delete(x.id);
    for (const id of was) {
      this.world.drop(id);
      this.guns.delete(id);
    }
    const units: UnitIn[] = [];
    const deaths: DeathIn[] = [];
    const shots: ShotIn[] = [];
    // Each scout's hunters, in fleet order: their places round it.
    const rings = new Map<number, number[]>();
    ships.forEach((d, i) => {
      if (d.fighting) rings.set(d.fighting.number, [...(rings.get(d.fighting.number) ?? []), i]);
    });
    const scoutPos = new Map<number, { x: number; y: number }>();
    for (const s of sw.scouts) {
      if (!flocked.has(s.number)) continue;
      scoutPos.set(s.number, this.dart(f, s, dt));
    }
    const t = now / 1000;
    ships.forEach((d, i) => {
      const w = sw.ships[i];
      const id = this.ids[i].id;
      let p = d.p;
      const s = d.fighting;
      const sp = s ? scoutPos.get(s.number) : undefined;
      if (s && sp) {
        // The hunters' ring round the darting scout, turning on the page's clock (the
        // calendar's would spin it at 200x).
        const ring = rings.get(s.number) ?? [i];
        const k = ring.indexOf(i);
        const r = (RING + 12 * ring.length) * f.unit;
        const a = (2 * Math.PI * k) / ring.length + t * RING_TURN + s.number;
        const base = scoutAt(f, s, s.land);
        p = { x: base.x + Math.cos(a) * r, y: base.y + Math.sin(a) * r };
        // Their fire: each weapon at its own period (seconds at 1x), a share of a period off.
        const def = DEFS[defIndex(w.kind)];
        let g = this.guns.get(id);
        if (!g) {
          g = def.abilities.map(() => Math.random());
          this.guns.set(id, g);
        }
        def.abilities.forEach((ab, j) => {
          if (ab.kind === 'repair') return;
          g[j] -= dt / Math.max(0.2, ab.period / TICKS_PER_SECOND);
          if (g[j] <= 0) {
            g[j] += 1;
            shots.push({ from: id, to: SCOUT_ID + s.number, kind: ab.kind });
          }
        });
      } else this.guns.delete(id);
      const share = Number(w.max_hull) > 0 ? Number(w.hull) / Number(w.max_hull) : 1;
      units.push({ id, def: defIndex(w.kind), x: p.x, y: p.y, share });
    });
    for (const s of sw.scouts) {
      const p = scoutPos.get(s.number);
      if (!p) continue;
      const share = Number(s.max_hull) > 0 ? Number(s.hull) / Number(s.max_hull) : 0;
      units.push({ id: SCOUT_ID + s.number, def: defIndex(s.kind), x: p.x, y: p.y, share });
    }
    // A fought scout gone from the view: destroyed, or (on its day) teleported away.
    const here = new Set(sw.scouts.map((s) => s.number));
    for (const [n, s] of this.scouts) {
      if (here.has(n)) continue;
      deaths.push({ id: SCOUT_ID + n, x: 0, y: 0, away: day >= s.escapes });
      this.darts.delete(n);
    }
    this.scouts = new Map(sw.scouts.filter((s) => flocked.has(s.number)).map((s) => [s.number, s]));
    // A scout no longer fought but still here (the hunters recalled): back to the field's
    // drawing, quietly.
    for (const n of [...this.darts.keys()]) if (!flocked.has(n) && here.has(n)) {
      this.darts.delete(n);
      this.world.drop(SCOUT_ID + n);
    }
    this.world.labels.clear();
    for (const s of sw.scouts)
      if (flocked.has(s.number)) this.world.labels.set(SCOUT_ID + s.number, `${s.name}: hull ${Math.round((100 * Number(s.hull)) / Math.max(1e-9, Number(s.max_hull)))}% · staged`);
    this.world.update(units, shots, deaths, dt, false);
    this.world.drawOver(ctx, f.scale);
    ctx.restore();
  }

  /** Where a fought scout is drawn: darting from point to point round its calendar point,
   * each new point the one of a few tried farthest from Earth's craft. */
  private dart(f: Frame, s: ScoutView, dt: number): { x: number; y: number } {
    // Its point as it landed (the calendar's slow drift would spin at 200x): the darts move it.
    const base = scoutAt(f, s, s.land);
    let d = this.darts.get(s.number);
    if (!d) {
      d = { fx: 0, fy: 0, tx: 0, ty: 0, t: 1, dur: 1, next: rnd(...DART_EVERY) * 0.5 };
      this.darts.set(s.number, d);
    }
    d.t = Math.min(d.dur, d.t + dt);
    d.next -= dt;
    const k = ease(d.t / d.dur);
    const ox = d.fx + (d.tx - d.fx) * k;
    const oy = d.fy + (d.ty - d.fy) * k;
    if (d.next <= 0) {
      let best = { x: ox, y: oy };
      let far = -1;
      const hunters = this.world.craftOf(true);
      for (let i = 0; i < 8; i++) {
        const a = rnd(0, 2 * Math.PI);
        const r = rnd(DART_MIN, DART_MAX) * f.unit;
        const c = { x: Math.cos(a) * r, y: Math.sin(a) * r };
        let near = Infinity;
        for (const h of hunters) near = Math.min(near, Math.hypot(base.x + c.x - h.x, base.y + c.y - h.y));
        // Never a hop in place: the farther from where it is, the better too.
        const score = (hunters.length ? near : 0) + 0.3 * Math.hypot(c.x - ox, c.y - oy);
        if (score > far) {
          far = score;
          best = c;
        }
      }
      d.fx = ox;
      d.fy = oy;
      d.tx = best.x;
      d.ty = best.y;
      d.t = 0;
      d.dur = Math.max(0.15, Math.hypot(best.x - ox, best.y - oy) / (DART_PACE * f.unit));
      d.next = rnd(...DART_EVERY);
    }
    return { x: base.x + ox, y: base.y + oy };
  }
}
