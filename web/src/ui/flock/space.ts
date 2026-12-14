// Earth's warships on the Space field as flocks (338), over `drawSpace`'s scene. Where each
// ship is comes from the calendar (`shipsAt`: parked in a slow orbit round Earth, under way,
// or at the scout it hunts); the rest is staged for the picture (Matt, Dec 11): a scout under
// fire darts often and fast to new points, away from the hunters, while their wings make
// runs at it and fire at their weapons' own pace. A scout fight has no tick battle in the
// rules (its hull falls a little each day, docs/rules/scouts.md, *Fire*), so nothing drawn
// here is a rule: the scout's hull and its end (destroyed, or gone on its day) are the view's.
// While a scout is fought the camera eases in on the fight, and back out to the whole field
// after (Matt, Dec 12; 339: flock fights follow the action).

import type { ScoutView, SwarmView } from '../../engine';
import { DEFS, TICKS_PER_SECOND, defIndex } from '../battleData';
import { drawSpace } from '../spaceDraw';
import { frameOf, scoutAt, shipsAt, type Cam, type Drawn, type Frame } from '../spacePlace';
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
/** The camera on a scout fight (Matt, Dec 12; 339: flock fights follow the action): picker
 * pixels kept round the fight past its darts and ring, the most it zooms in on the field's
 * framing, and its ease (a share of the way a second). */
const CAM_PAD = 70;
const CAM_ZOOM_MAX = 2.5;
const CAM_EASE = 1.6;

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
  /** The camera now, eased toward the fights' bounds (the whole field when none). */
  private cam: Cam = { x: 0, y: 0, z: 1 };
  constructor() {
    this.world.overlay = true;
    this.world.sizeK = SIZE_K;
  }

  /** The battle's own clock (ms): the page's, standing still while the game is paused (357). */
  private clock = 0;
  private wall = 0;

  /** Draws the field and the flocks over it. `wall` in ms, the page's clock; `paused`: the
   * player paused the game, and ships, scouts and their fire stand still (357, Matt). */
  draw(ctx: CanvasRenderingContext2D, w: number, h: number, sw: SwarmView, day: number, wall: number, paused = false): void {
    if (this.wall && !paused) this.clock += Math.min(100, Math.max(0, wall - this.wall));
    this.wall = wall;
    const now = this.clock;
    const f0 = frameOf(sw, w, h);
    // 357: craft kept in the field's frame, steered back from its edges.
    this.world.bounds = { x0: -f0.hw, x1: f0.hw, y0: -f0.hh, y1: f0.hh };
    const ships = shipsAt(f0, sw, day, now);
    const flocked = new Set<number>();
    for (const d of ships) if (d.fighting) flocked.add(d.fighting.number);
    const dt = this.last ? Math.min(0.1, Math.max(0, (now - this.last) / 1000)) : 0;
    const first = !this.last;
    // The camera follows a staged scout fight and goes back to the whole field after; the
    // first frame snaps to its target.
    const to = this.follow(f0, sw, ships, flocked);
    const k = first ? 1 : Math.min(1, dt * CAM_EASE);
    this.cam = { x: this.cam.x + (to.x - this.cam.x) * k, y: this.cam.y + (to.y - this.cam.y) * k, z: this.cam.z + (to.z - this.cam.z) * k };
    this.last = Math.max(1, now);
    const f = drawSpace(ctx, w, h, sw, day, now, flocked, this.cam);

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

  /** The camera's target: the bounds of every staged scout fight (each scout's point with its
   * darts' reach, its hunters' ring and a margin), zoomed in on the field's framing up to
   * `CAM_ZOOM_MAX` and kept inside it; the whole field (no zoom) when none is fought. */
  private follow(f: Frame, sw: SwarmView, ships: Drawn[], flocked: Set<number>): Cam {
    let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
    for (const s of sw.scouts) {
      if (!flocked.has(s.number)) continue;
      const n = ships.filter((d) => d.fighting?.number === s.number).length;
      const p = scoutAt(f, s, s.land);
      const r = (RING + 12 * n + DART_MAX + CAM_PAD) * f.unit;
      x0 = Math.min(x0, p.x - r);
      x1 = Math.max(x1, p.x + r);
      y0 = Math.min(y0, p.y - r);
      y1 = Math.max(y1, p.y + r);
    }
    if (x0 > x1) return { x: 0, y: 0, z: 1 };
    const z = Math.max(1, Math.min(CAM_ZOOM_MAX, (2 * f.hw) / (x1 - x0), (2 * f.hh) / (y1 - y0)));
    // Never past the field's own frame: the center kept where the zoomed view stays inside it.
    const mx = f.hw - f.hw / z;
    const my = f.hh - f.hh / z;
    return { x: Math.max(-mx, Math.min(mx, (x0 + x1) / 2)), y: Math.max(-my, Math.min(my, (y0 + y1) / 2)), z };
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
