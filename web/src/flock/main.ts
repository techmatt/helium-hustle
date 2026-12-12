// The flock battle prototype (336): a standalone page that replays real recorded arrival
// waves through the engine's battle and draws each unit as a flock (world.ts). It reads
// the game's battle config, rules and art and changes none of them. Open it at
// /flock.html on the dev server (web/README.md).
//
// Scenes:
// - Each recorded wave in fights.json (a skilled career's arrivals, picked by
//   experiments/results/336_flock_battle_prototype/pick_fights.py): the record's start
//   stepped through `engine.battleSession` a tick at a time, ended as the record was
//   (`asRecorded`); the page says whether the replay still matches the record.
// - The scout fight: choreography, not the sim. A scout fight is a daily drain
//   (docs/rules/scouts.md, *Fire*), with no tick battle to replay, so the warships' runs
//   and the scout's falling hull here are paced for the picture.

import { engine, loadEngine, type BattleFrame, type BattleResult, type WaveFight } from '../engine';
import type { BattleSession } from '../wasm/hh_wasm.js';
import { BATTLE_CONFIG, DEFS, TICKS_PER_SECOND, defIndex } from '../ui/battleData';
import { asRecorded } from '../ui/battleReplay';
import fightsData from './fights.json';
import { P, World, type DeathIn, type ShotIn, type UnitIn } from './world';

type Fall = { label: string; seed: number; timeline: number; fights: WaveFight[] };
const FIXTURE = fightsData as unknown as { source: string; rules_revision: number; commit: string; falls: Fall[] };
const FALLS = FIXTURE.falls;

interface Driver {
  /** Advance by sim seconds: this step's shots and deaths. */
  advance(dt: number): { shots: ShotIn[]; deaths: DeathIn[] };
  units(): UnitIn[];
  status(): string;
  lost(): boolean;
  free(): void;
}

// ---------- the recorded wave, replayed ----------

type Row = BattleFrame['units'][number];
const toUnit = (r: Row): UnitIn => ({ id: r[0], def: r[1], x: Number(r[2]), y: Number(r[3]), share: Number(r[5]) > 0 ? Number(r[4]) / Number(r[5]) : 0 });

class Replay implements Driver {
  private s: BattleSession;
  private frame: BattleFrame;
  private prev = new Map<number, UnitIn>();
  private cur = new Map<number, UnitIn>();
  private clock = 0;
  private result: BattleResult | null = null;
  private readonly tick = 1 / TICKS_PER_SECOND;
  constructor(private fight: WaveFight) {
    this.s = engine.battleSession(BATTLE_CONFIG, fight.start);
    this.frame = JSON.parse(this.s.frame()) as BattleFrame;
    this.cur = new Map(this.frame.units.map((r) => [r[0], toUnit(r)]));
    this.prev = this.cur;
  }
  advance(dt: number): { shots: ShotIn[]; deaths: DeathIn[] } {
    const shots: ShotIn[] = [];
    const deaths: DeathIn[] = [];
    if (this.frame.outcome) return { shots, deaths };
    this.clock += dt;
    while (this.clock >= this.tick && !this.frame.outcome) {
      this.clock -= this.tick;
      const f = asRecorded(JSON.parse(this.s.step()) as BattleFrame, this.fight);
      this.frame = f;
      this.prev = this.cur;
      this.cur = new Map(f.units.map((r) => [r[0], toUnit(r)]));
      for (const [from, to, ab] of f.shots) {
        const def = this.cur.get(from)?.def ?? this.prev.get(from)?.def;
        const kind = def === undefined ? undefined : DEFS[def].abilities[ab]?.kind;
        if (kind) shots.push({ from, to, kind });
      }
      for (const [id, , x, y] of f.deaths) deaths.push({ id, x: Number(x), y: Number(y) });
      if (f.outcome && !this.result) this.result = JSON.parse(this.s.result()) as BattleResult;
    }
    return { shots, deaths };
  }
  units(): UnitIn[] {
    const k = this.frame.outcome ? 1 : Math.min(1, this.clock / this.tick);
    const out: UnitIn[] = [];
    for (const u of this.cur.values()) {
      const p = this.prev.get(u.id);
      out.push(p ? { ...u, x: p.x + (u.x - p.x) * k, y: p.y + (u.y - p.y) * k } : u);
    }
    return out;
  }
  status(): string {
    const f = this.frame;
    const human = f.units.filter((r) => DEFS[r[1]].human).length;
    const swarm = f.units.length - human;
    const head = `Wave ${this.fight.wave} · tick ${f.tick} · Earth ships ${human}/${f.ships_start} · swarm ${swarm}`;
    if (!f.outcome) return head;
    const recorded = this.fight.outcome === 'unfinished' ? 'lost (unfinished)' : this.fight.outcome;
    const same = this.result ? this.result.fingerprint === this.fight.fingerprint : f.ended_at === this.fight.ticks;
    const check = same ? 'matches the record' : `differs from the record (${recorded} at tick ${this.fight.ticks}): the rules have moved since the snapshot`;
    return `${head} · ${f.outcome === 'won' ? 'WAVE BEATEN' : 'EARTH FALLS'} · ${check}`;
  }
  lost(): boolean {
    return this.frame.outcome === 'lost';
  }
  free(): void {
    this.s.free();
  }
}

// ---------- the scout fight, choreographed ----------

const SCOUT_AT = { x: 330, y: -170 };
/** Seconds: the fleet's run out, and the scout's hull falling (the picture's pacing, not a rule). */
const RUN_OUT = 6;
const DRAIN = 28;

class ScoutFight implements Driver {
  private t = 0;
  private ships: { id: number; def: number; park: { x: number; y: number }; r: number; ph: number; next: number[] }[];
  private scoutDef: number;
  private dead = false;
  constructor(fleet: string[], kind: 'scout' | 'surveyor') {
    this.scoutDef = defIndex(kind);
    // The hunters: up to ten of the fleet, the first of each type it has first.
    const types = [...new Set(fleet)];
    const pickd: string[] = [...types];
    for (const s of fleet) if (pickd.length < 10) pickd.push(s);
    const toward = Math.atan2(SCOUT_AT.y, SCOUT_AT.x);
    this.ships = pickd.slice(0, 10).map((id, i) => {
      const a = toward + (i - 4.5) * 0.12;
      return {
        id: i + 1,
        def: defIndex(id),
        park: { x: Math.cos(a) * 235, y: Math.sin(a) * 235 },
        r: 110 + (i % 3) * 40,
        ph: (i / 10) * Math.PI * 2,
        next: DEFS[defIndex(id)].abilities.map(() => Math.random()),
      };
    });
  }
  private scoutShare(): number {
    return this.dead ? 0 : Math.max(0, 1 - Math.max(0, this.t - RUN_OUT) / DRAIN);
  }
  private scoutPos(): { x: number; y: number } {
    return { x: SCOUT_AT.x + Math.cos(this.t / 4) * 14, y: SCOUT_AT.y + Math.sin(this.t / 3) * 10 };
  }
  advance(dt: number): { shots: ShotIn[]; deaths: DeathIn[] } {
    this.t += dt;
    const shots: ShotIn[] = [];
    const deaths: DeathIn[] = [];
    if (!this.dead && this.scoutShare() <= 0) {
      this.dead = true;
      const p = this.scoutPos();
      deaths.push({ id: 1000, x: p.x, y: p.y });
    }
    if (!this.dead && this.t > RUN_OUT * 0.7) {
      for (const s of this.ships) {
        DEFS[s.def].abilities.forEach((a, i) => {
          if (a.kind === 'repair') return;
          s.next[i] -= dt / (a.period / TICKS_PER_SECOND);
          if (s.next[i] <= 0) {
            s.next[i] += 1;
            shots.push({ from: s.id, to: 1000, kind: a.kind });
          }
        });
      }
    }
    return { shots, deaths };
  }
  units(): UnitIn[] {
    const sp = this.scoutPos();
    const out: UnitIn[] = [];
    const going = this.dead ? Math.max(0, 1 - (this.t - RUN_OUT - DRAIN) / RUN_OUT) : Math.min(1, this.t / RUN_OUT);
    const e = going * going * (3 - 2 * going);
    for (const s of this.ships) {
      const a = s.ph + this.t * (0.25 + 22 / s.r);
      const o = { x: sp.x + Math.cos(a) * s.r, y: sp.y + Math.sin(a) * s.r * 0.8 };
      out.push({ id: s.id, def: s.def, x: s.park.x + (o.x - s.park.x) * e, y: s.park.y + (o.y - s.park.y) * e, share: 1 });
    }
    if (!this.dead) out.push({ id: 1000, def: this.scoutDef, x: sp.x, y: sp.y, share: this.scoutShare() });
    return out;
  }
  status(): string {
    const pct = Math.round(this.scoutShare() * 100);
    const head = `Scout fight (choreographed: the drain is paced for the picture, not the rules) · ${DEFS[this.scoutDef].name} hull ${pct}%`;
    return this.dead ? `${head} · DESTROYED` : this.t < RUN_OUT ? `${head} · warships under way` : head;
  }
  lost(): boolean {
    return false;
  }
  free(): void {}
}

// ---------- the page ----------

type Scene = { id: string; label: string; make: () => Driver; warp: boolean };
const SCENES: Scene[] = [];
FALLS.forEach((f, fi) => {
  for (const w of [...f.fights].sort((a, b) => b.wave - a.wave)) {
    const out = w.outcome === 'won' ? 'won' : 'lost';
    SCENES.push({ id: `f${fi}w${w.wave}`, label: `Wave ${w.wave}: ${f.label}, ${w.start.ships.length} ships, Earth ${out}`, make: () => new Replay(w), warp: true });
  }
});
// Wave 3 with the mothership first, the one Earth wins (the mothership's fall) leading: the showcase.
const rank = (s: Scene) => (s.id.endsWith('w3') ? 2 : 0) + (s.label.endsWith('Earth won') ? 1 : 0);
SCENES.sort((a, b) => rank(b) - rank(a));
for (const kind of ['scout', 'surveyor'] as const)
  SCENES.push({ id: `scout-${kind}`, label: `Scout fight: Earth's warships hunt a ${DEFS[defIndex(kind)].name} (choreographed)`, make: () => new ScoutFight(FALLS[0].fights[0].start.ships, kind), warp: false });

const SLIDERS: { key: keyof typeof P; label: string; min: number; max: number; step: number }[] = [
  { key: 'speed', label: 'Playback speed', min: 0.1, max: 4, step: 0.05 },
  { key: 'earthCraft', label: 'Earth craft a flock', min: 1, max: 14, step: 1 },
  { key: 'droneCraft', label: 'Drones a cloud', min: 1, max: 18, step: 1 },
  { key: 'lancerCraft', label: 'Lancers a pack', min: 1, max: 8, step: 1 },
  { key: 'craftSize', label: 'Craft size', min: 0.4, max: 2, step: 0.05 },
  { key: 'inertia', label: 'Inertia', min: 0.1, max: 4, step: 0.05 },
  { key: 'turn', label: 'Turn rate (rad/s)', min: 0.3, max: 12, step: 0.1 },
  { key: 'cohesion', label: 'Cohesion', min: 0, max: 4, step: 0.05 },
  { key: 'separation', label: 'Separation', min: 0, max: 4, step: 0.05 },
  { key: 'particles', label: 'Particle density', min: 0, max: 3, step: 0.05 },
];
const DEFAULTS = { ...P };

function el<K extends keyof HTMLElementTagNameMap>(tag: K, attrs: Record<string, string> = {}, text = ''): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
  if (text) e.textContent = text;
  return e;
}

async function main(): Promise<void> {
  const app = document.getElementById('app')!;
  await loadEngine();
  app.textContent = '';
  const canvas = el('canvas', { id: 'field' });
  const panel = el('div', { id: 'panel' });
  const status = el('div', { id: 'status' });
  app.append(canvas, panel, status);

  panel.append(el('h1', {}, 'Flock battle prototype'));
  const pick = el('select');
  for (const s of SCENES) pick.append(el('option', { value: s.id }, s.label));
  panel.append(pick);
  const buttons = el('div', { class: 'row' });
  const play = el('button', {}, 'Pause');
  const restart = el('button', {}, 'Restart');
  const reset = el('button', {}, 'Default knobs');
  buttons.append(play, restart, reset);
  panel.append(buttons);
  const inputs: Record<string, [HTMLInputElement, HTMLElement]> = {};
  for (const s of SLIDERS) {
    const row = el('label', { class: 'slider' });
    const name = el('span', {}, s.label);
    const val = el('b');
    const inp = el('input', { type: 'range', min: String(s.min), max: String(s.max), step: String(s.step) });
    inp.value = String(P[s.key]);
    val.textContent = inp.value;
    inp.addEventListener('input', () => {
      P[s.key] = Number(inp.value);
      val.textContent = inp.value;
      // Paused, the flocks still take a new size at once.
      if (paused && driver) world.update(driver.units(), [], [], 0, false);
    });
    row.append(name, val, inp);
    panel.append(row);
    inputs[s.key] = [inp, val];
  }
  panel.append(
    el(
      'p',
      { class: 'note' },
      `Recorded on rules revision ${FIXTURE.rules_revision} (commit ${FIXTURE.commit}). ` +
        'A wave scene replays a recorded arrival through the battle engine: each flock follows its unit, its craft count follows its hull, and the outcome is the sim\'s. Flock motion, launches and effects are the picture only. The scout fight has no tick battle in the rules, so its scene is choreographed.',
    ),
  );

  const world = new World();
  let driver: Driver | null = null;
  let scene = SCENES[0];
  let paused = false;
  const load = (id: string) => {
    driver?.free();
    scene = SCENES.find((s) => s.id === id) ?? SCENES[0];
    world.reset();
    driver = scene.make();
    world.update(driver.units(), [], [], 0, false);
  };
  pick.addEventListener('change', () => load(pick.value));
  restart.addEventListener('click', () => load(scene.id));
  play.addEventListener('click', () => {
    paused = !paused;
    play.textContent = paused ? 'Play' : 'Pause';
  });
  reset.addEventListener('click', () => {
    Object.assign(P, DEFAULTS);
    for (const [k, [inp, val]] of Object.entries(inputs)) {
      inp.value = String(P[k as keyof typeof P]);
      val.textContent = inp.value;
    }
  });
  // `?scene=f0w3&speed=0.5&inertia=2`: a scene and any knob from the address.
  const params = new URLSearchParams(location.search);
  for (const [k, [inp, val]] of Object.entries(inputs)) {
    const v = Number(params.get(k));
    if (params.has(k) && Number.isFinite(v)) {
      P[k as keyof typeof P] = v;
      inp.value = String(v);
      val.textContent = inp.value;
    }
  }
  const fromUrl = params.get('scene');
  load(fromUrl && SCENES.some((s) => s.id === fromUrl) ? fromUrl : SCENES[0].id);
  pick.value = scene.id;

  let last = performance.now();
  const frame = (now: number) => {
    // The next frame first: a throw in this one can't stop the loop.
    requestAnimationFrame(frame);
    const real = Math.min(0.1, (now - last) / 1000);
    last = now;
    const ctx = canvas.getContext('2d');
    const d = window.devicePixelRatio || 1;
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (canvas.width !== Math.round(w * d) || canvas.height !== Math.round(h * d)) {
      canvas.width = Math.round(w * d);
      canvas.height = Math.round(h * d);
    }
    if (ctx && driver && w > 1 && h > 1) {
      const dt = paused ? 0 : real * P.speed;
      if (dt > 0) {
        const { shots, deaths } = driver.advance(dt);
        world.lost = driver.lost();
        world.update(driver.units(), shots, deaths, dt, scene.warp);
      }
      ctx.setTransform(d, 0, 0, d, 0, 0);
      world.draw(ctx, w, h);
      status.textContent = driver.status();
    }
  };
  requestAnimationFrame(frame);
  // For a scripted check: the page's scene and state.
  (window as unknown as { __flock: unknown }).__flock = { world, P, scenes: SCENES.map((s) => s.id), status: () => driver?.status() };
}

main().catch((e) => {
  const app = document.getElementById('app');
  if (app) app.textContent = `Could not start: ${e instanceof Error ? e.message : String(e)}`;
  console.error(e);
});
