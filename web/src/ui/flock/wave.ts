// An arrival wave replayed for the flock picture (336, the game's since 338): the wave's
// record (`WaveFight.start`) stepped through `engine.battleSession` a tick at a time, ended as
// the record was (`asRecorded`), with each tick's units interpolated for a smooth frame.
// The fight is the engine's; `world.ts` only draws it.

import { engine, type BattleFrame, type BattleResult, type WaveFight } from '../../engine';
import type { BattleSession } from '../../wasm/hh_wasm.js';
import { BATTLE_CONFIG, DEFS, TICKS_PER_SECOND } from '../battleData';
import { asRecorded } from '../battleReplay';
import type { DeathIn, ShotIn, UnitIn } from './world';

type Row = BattleFrame['units'][number];
const toUnit = (r: Row): UnitIn => ({ id: r[0], def: r[1], x: Number(r[2]), y: Number(r[3]), share: Number(r[5]) > 0 ? Number(r[4]) / Number(r[5]) : 0 });

export class WaveReplay {
  private s: BattleSession;
  frame: BattleFrame;
  result: BattleResult | null = null;
  /** Ticks stepped since the outcome (the fall or the scatter plays on a while). */
  after = 0;
  private prev = new Map<number, UnitIn>();
  private cur = new Map<number, UnitIn>();
  private clock = 0;
  private readonly tick = 1 / TICKS_PER_SECOND;
  constructor(
    private fight: WaveFight,
    /** Ticks the frames play on past the outcome before the replay stops. */
    private afterTicks: number,
  ) {
    this.s = engine.battleSession(BATTLE_CONFIG, fight.start);
    this.frame = JSON.parse(this.s.frame()) as BattleFrame;
    this.cur = new Map(this.frame.units.map((r) => [r[0], toUnit(r)]));
    this.prev = this.cur;
  }
  /** The replay has played out its ending too. */
  get done(): boolean {
    return !!this.frame.outcome && this.after >= this.afterTicks;
  }
  private stepOnce(): BattleFrame {
    // A wave the engine's fight left unfinished at its tick limit ends there (252).
    const f = asRecorded(JSON.parse(this.s.step()) as BattleFrame, this.fight);
    if (this.frame.outcome) this.after++;
    this.frame = f;
    this.prev = this.cur;
    this.cur = new Map(f.units.map((r) => [r[0], toUnit(r)]));
    if (f.outcome && !this.result) this.result = JSON.parse(this.s.result()) as BattleResult;
    return f;
  }
  /** Advance by sim seconds: this step's shots and deaths. */
  advance(dt: number): { shots: ShotIn[]; deaths: DeathIn[] } {
    const shots: ShotIn[] = [];
    const deaths: DeathIn[] = [];
    if (this.done) return { shots, deaths };
    this.clock += dt;
    while (this.clock >= this.tick && !this.done) {
      this.clock -= this.tick;
      const f = this.stepOnce();
      for (const [from, to, ab] of f.shots) {
        const def = this.cur.get(from)?.def ?? this.prev.get(from)?.def;
        const kind = def === undefined ? undefined : DEFS[def].abilities[ab]?.kind;
        if (kind) shots.push({ from, to, kind });
      }
      for (const [id, , x, y] of f.deaths) deaths.push({ id, x: Number(x), y: Number(y) });
    }
    return { shots, deaths };
  }
  /** Skip: the fight played to its outcome at once (nothing drawn on the way), so the
   * picture picks up at its ending. */
  skip(): void {
    if (!this.frame.outcome) {
      // In wasm, to the record's last tick (an unfinished wave ends there, 252); one frame back.
      const f = asRecorded(JSON.parse(this.s.skip_to(this.fight.ticks)) as BattleFrame, this.fight);
      this.frame = f;
      this.cur = new Map(f.units.map((r) => [r[0], toUnit(r)]));
      if (f.outcome && !this.result) this.result = JSON.parse(this.s.result()) as BattleResult;
    }
    // A record the replay didn't end (it can't: the fight is the record's) steps on as before.
    while (!this.frame.outcome) this.stepOnce();
    this.prev = this.cur;
    this.clock = 0;
  }
  units(): UnitIn[] {
    const k = this.done ? 1 : Math.min(1, this.clock / this.tick);
    const out: UnitIn[] = [];
    for (const u of this.cur.values()) {
      const p = this.prev.get(u.id);
      out.push(p ? { ...u, x: p.x + (u.x - p.x) * k, y: p.y + (u.y - p.y) * k } : u);
    }
    return out;
  }
  free(): void {
    this.s.free();
  }
}
