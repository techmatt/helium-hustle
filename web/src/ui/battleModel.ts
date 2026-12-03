// The Act 2 space battle's placeholder model (208): a mock, behind cheats, wired into
// nothing (no rules, content, save data or sim player). A pure, seeded function of the
// starting forces: `newBattle` then `stepBattle` once per battle tick; the view only animates
// its states, one drawn unit per model unit. Spec: docs/ui/battle.md.
//
// Space around Earth is a grid of cells: `rings` rings, each cut into `sectors` sectors.
// Every unit sits in a cell. A unit's reach is the cells within `range` grid steps (one step
// is one ring in or out, or one sector around), so range 0 is its own cell. Each tick a
// unit with an enemy in reach splits its damage evenly over every enemy there.
//
// A real battle would live in hh-core, in `Fx` and config; this is a client-side draft on
// plain numbers to see whether the picture carries.

export type Side = 'human' | 'enemy';
export type Kind = 'station' | 'moon' | 'frigate' | 'drone' | 'lancer' | 'mothership';

export type UnitStats = {
  side: Side;
  name: string;
  hp: number;
  /** Damage a second (the tick's share is dps / ticksPerSecond). */
  dps: number;
  /** Reach in grid steps: 0 is its own cell. */
  range: number;
  /** Ticks per cell moved; 0 never moves (the Moon moves on its own clock). */
  move: number;
};

export type WaveSpec = { drones: number; lancers: number; mothership: boolean; entries: number };

/** How a unit spends its tick of damage on the enemies in reach: `split` evenly over all of
 * them, or `focus` on one, the weakest still standing after the fire already aimed this tick
 * (so a crowd thins one by one instead of fading together). */
export type FireRule = 'split' | 'focus';

export type BattleConfig = {
  fire: FireRule;
  rings: number;
  sectors: number;
  ticksPerSecond: number;
  units: Record<Kind, UnitStats>;
  waves: WaveSpec[];
  /** Ticks before the first wave arrives. */
  leadTicks: number;
  /** Ticks from a wave cleared to the next arriving. */
  gapTicks: number;
  /** A wave not cleared by then: the next arrives anyway, on top of it. */
  maxWaveTicks: number;
  stationRing: number;
  frigateRing: number;
  moonRing: number;
  /** Ticks per sector the Moon moves round its orbit. */
  moonStepTicks: number;
};

/** What humanity has when the battle starts: everything that decides it. */
export type BattleStart = {
  stations: number;
  frigates: number;
  moon: boolean;
  /** Multiplies humanity's damage. */
  firepower: number;
  /** The share of its lost hit points each survivor gets back when a wave is cleared. */
  repair: number;
  seed: number;
};

export type Unit = {
  id: number;
  kind: Kind;
  ring: number;
  sector: number;
  hp: number;
  maxHp: number;
  /** The wave an enemy came with (0 for humanity's units). */
  wave: number;
  /** A frigate's station when no enemy is left. */
  homeRing: number;
  homeSector: number;
  /** The tick it may next move. */
  nextMove: number;
};

/** One attacker's beam this tick, to one of the enemies it is hitting. */
export type Shot = { from: number; to: number; targets: number };
export type Death = { id: number; kind: Kind; ring: number; sector: number };

export type Battle = {
  start: BattleStart;
  tick: number;
  units: Unit[];
  /** The wave on the field (0 before the first). */
  wave: number;
  waveArrivedAt: number;
  waveSize: number;
  waveKilled: number;
  /** The tick the next wave arrives, or null when none is left. */
  nextWaveAt: number | null;
  /** The current wave is cleared (repair applied). */
  cleared: boolean;
  shots: Shot[];
  deaths: Death[];
  /** Damage each side dealt this tick. */
  dealt: Record<Side, number>;
  /** The damage each side's units could have dealt this tick (those alive when it fired). */
  firepower: Record<Side, number>;
  outcome: 'won' | 'lost' | null;
  lost: Record<Kind, number>;
  nextId: number;
  rng: number;
};

const KINDS: Kind[] = ['station', 'moon', 'frigate', 'drone', 'lancer', 'mothership'];
const zeroKinds = (): Record<Kind, number> => Object.fromEntries(KINDS.map((k) => [k, 0])) as Record<Kind, number>;

/** The placeholder numbers, every one a guess picked to make the picture read. */
export const BATTLE_PLACEHOLDER: BattleConfig = {
  fire: 'focus',
  rings: 4,
  sectors: 12,
  ticksPerSecond: 10,
  units: {
    station: { side: 'human', name: 'Station', hp: 600, dps: 24, range: 1, move: 0 },
    moon: { side: 'human', name: 'Moon base', hp: 2500, dps: 50, range: 2, move: 0 },
    frigate: { side: 'human', name: 'Frigate', hp: 160, dps: 16, range: 0, move: 4 },
    drone: { side: 'enemy', name: 'Drone', hp: 22, dps: 3, range: 0, move: 6 },
    lancer: { side: 'enemy', name: 'Lancer', hp: 160, dps: 10, range: 1, move: 10 },
    mothership: { side: 'enemy', name: 'Mothership', hp: 4000, dps: 50, range: 2, move: 25 },
  },
  waves: [
    { drones: 30, lancers: 0, mothership: false, entries: 2 },
    { drones: 64, lancers: 4, mothership: false, entries: 3 },
    { drones: 72, lancers: 5, mothership: false, entries: 3 },
    { drones: 95, lancers: 7, mothership: false, entries: 4 },
    { drones: 120, lancers: 10, mothership: true, entries: 4 },
  ],
  leadTicks: 30,
  gapTicks: 50,
  maxWaveTicks: 300,
  stationRing: 0,
  frigateRing: 1,
  moonRing: 2,
  moonStepTicks: 40,
};

/** The mock's default forces: enough to fall on an early wave. */
export const DEFAULT_START: BattleStart = { stations: 3, frigates: 5, moon: true, firepower: 1, repair: 0.5, seed: 1 };

// ---- the grid ----

export const cellOf = (cfg: BattleConfig, ring: number, sector: number): number => ring * cfg.sectors + sector;

/** Steps around the ring between two sectors, the short way. */
export function sectorGap(cfg: BattleConfig, a: number, b: number): number {
  const d = Math.abs(a - b) % cfg.sectors;
  return Math.min(d, cfg.sectors - d);
}

export function gridDistance(cfg: BattleConfig, r1: number, s1: number, r2: number, s2: number): number {
  return Math.abs(r1 - r2) + sectorGap(cfg, s1, s2);
}

const reachCache = new WeakMap<BattleConfig, Map<number, number[][]>>();

/** The cells within `range` steps of each cell, by cell index (cached per config). */
export function reach(cfg: BattleConfig, range: number): number[][] {
  let byRange = reachCache.get(cfg);
  if (!byRange) reachCache.set(cfg, (byRange = new Map()));
  let r = byRange.get(range);
  if (!r) {
    r = [];
    for (let ring = 0; ring < cfg.rings; ring++)
      for (let sector = 0; sector < cfg.sectors; sector++) {
        const cells: number[] = [];
        for (let r2 = 0; r2 < cfg.rings; r2++)
          for (let s2 = 0; s2 < cfg.sectors; s2++) if (gridDistance(cfg, ring, sector, r2, s2) <= range) cells.push(cellOf(cfg, r2, s2));
        r.push(cells);
      }
    byRange.set(range, r);
  }
  return r;
}

// ---- the seeded stream (mulberry32: one stream, drawn only as a wave arrives: its entry
// sectors, then each enemy's staggered first move) ----

function draw(b: Battle): number {
  b.rng = (b.rng + 0x6d2b79f5) | 0;
  let t = b.rng;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

// ---- the battle ----

function addUnit(cfg: BattleConfig, b: Battle, kind: Kind, ring: number, sector: number, wave: number): Unit {
  const st = cfg.units[kind];
  const u: Unit = { id: b.nextId++, kind, ring, sector, hp: st.hp, maxHp: st.hp, wave, homeRing: ring, homeSector: sector, nextMove: b.tick + st.move };
  b.units.push(u);
  return u;
}

export function newBattle(cfg: BattleConfig, start: BattleStart): Battle {
  const b: Battle = {
    start,
    tick: 0,
    units: [],
    wave: 0,
    waveArrivedAt: 0,
    waveSize: 0,
    waveKilled: 0,
    nextWaveAt: cfg.leadTicks,
    cleared: true,
    shots: [],
    deaths: [],
    dealt: { human: 0, enemy: 0 },
    firepower: { human: 0, enemy: 0 },
    outcome: null,
    lost: zeroKinds(),
    nextId: 1,
    rng: start.seed | 0,
  };
  const S = cfg.sectors;
  // Spread evenly round their rings; frigates offset half a gap from the stations.
  for (let i = 0; i < start.stations; i++) addUnit(cfg, b, 'station', cfg.stationRing, Math.floor((i * S) / start.stations) % S, 0);
  if (start.moon) addUnit(cfg, b, 'moon', cfg.moonRing, 0, 0);
  for (let i = 0; i < start.frigates; i++)
    addUnit(cfg, b, 'frigate', cfg.frigateRing, Math.floor(((i + 0.5) * S) / start.frigates) % S, 0);
  return b;
}

function spawnWave(cfg: BattleConfig, b: Battle): void {
  b.wave += 1;
  const spec = cfg.waves[b.wave - 1];
  // Distinct entry sectors, drawn from the seed.
  const free = Array.from({ length: cfg.sectors }, (_, i) => i);
  const entries: number[] = [];
  for (let i = 0; i < Math.min(spec.entries, cfg.sectors); i++) entries.push(free.splice(Math.floor(draw(b) * free.length), 1)[0]);
  const outer = cfg.rings - 1;
  let n = 0;
  const place = (kind: Kind, count: number) => {
    for (let i = 0; i < count; i++) {
      const u = addUnit(cfg, b, kind, outer, entries[n++ % entries.length], b.wave);
      // Staggered first moves, so a swarm streams in rather than marching in step.
      u.nextMove = b.tick + 1 + Math.floor(draw(b) * cfg.units[kind].move * 2);
    }
  };
  if (spec.mothership) place('mothership', 1);
  place('lancer', spec.lancers);
  place('drone', spec.drones);
  b.waveArrivedAt = b.tick;
  b.waveSize = spec.drones + spec.lancers + (spec.mothership ? 1 : 0);
  b.waveKilled = 0;
  b.cleared = false;
  b.nextWaveAt = b.wave < cfg.waves.length ? b.tick + cfg.maxWaveTicks : null;
}

/** The units of `side` per cell (live counts, kept up to date as units move). */
function census(cfg: BattleConfig, b: Battle, side: Side): number[] {
  const n = new Array<number>(cfg.rings * cfg.sectors).fill(0);
  for (const u of b.units) if (cfg.units[u.kind].side === side) n[cellOf(cfg, u.ring, u.sector)]++;
  return n;
}

function nearestCell(cfg: BattleConfig, counts: number[], ring: number, sector: number): number | null {
  let best: number | null = null;
  let bestD = Infinity;
  for (let c = 0; c < counts.length; c++) {
    if (counts[c] === 0) continue;
    const d = gridDistance(cfg, ring, sector, Math.floor(c / cfg.sectors), c % cfg.sectors);
    if (d < bestD) {
      bestD = d;
      best = c;
    }
  }
  return best;
}

/** One step toward a cell: the enemy closes rings first, humanity's ships go round first. */
function stepToward(cfg: BattleConfig, u: Unit, ring: number, sector: number, ringsFirst: boolean): void {
  const ringStep = () => (u.ring += Math.sign(ring - u.ring));
  const sectorStep = () => {
    const fwd = (sector - u.sector + cfg.sectors) % cfg.sectors;
    u.sector = (u.sector + (fwd <= cfg.sectors / 2 ? 1 : cfg.sectors - 1)) % cfg.sectors;
  };
  if (u.ring !== ring && (ringsFirst || u.sector === sector)) ringStep();
  else if (u.sector !== sector) sectorStep();
}

/** Plays one battle tick, in place. A finished battle stays as it is. */
export function stepBattle(cfg: BattleConfig, b: Battle): void {
  if (b.outcome) return;
  b.tick += 1;
  b.shots = [];
  b.deaths = [];
  b.dealt = { human: 0, enemy: 0 };
  b.firepower = { human: 0, enemy: 0 };
  if (b.nextWaveAt !== null && b.tick >= b.nextWaveAt) spawnWave(cfg, b);
  // The Moon keeps its orbit.
  if (b.tick % cfg.moonStepTicks === 0) for (const u of b.units) if (u.kind === 'moon') u.sector = (u.sector + 1) % cfg.sectors;

  // Fire: every unit splits its tick's damage over the enemies in its reach.
  const cells = cfg.rings * cfg.sectors;
  const at: Record<Side, number[][]> = { human: [], enemy: [] };
  for (let c = 0; c < cells; c++) {
    at.human.push([]);
    at.enemy.push([]);
  }
  b.units.forEach((u, i) => at[cfg.units[u.kind].side][cellOf(cfg, u.ring, u.sector)].push(i));
  const damage = new Array<number>(b.units.length).fill(0);
  const engaged = new Array<boolean>(b.units.length).fill(false);
  b.units.forEach((u, i) => {
    const st = cfg.units[u.kind];
    const foes = at[st.side === 'human' ? 'enemy' : 'human'];
    const tick = (st.dps / cfg.ticksPerSecond) * (st.side === 'human' ? b.start.firepower : 1);
    b.firepower[st.side] += tick;
    const targets: number[] = [];
    for (const c of reach(cfg, st.range)[cellOf(cfg, u.ring, u.sector)]) for (const j of foes[c]) targets.push(j);
    if (targets.length === 0) return;
    engaged[i] = true;
    b.dealt[st.side] += tick;
    if (cfg.fire === 'split') {
      const hit = tick / targets.length;
      for (const j of targets) damage[j] += hit;
      // The beam drawn goes to one of them, a different one each tick.
      b.shots.push({ from: u.id, to: b.units[targets[(b.tick + u.id) % targets.length]].id, targets: targets.length });
      return;
    }
    // Focus: the weakest target not already doomed by this tick's fire (else the weakest).
    let pick = -1;
    let pickLeft = Infinity;
    let fallback = targets[0];
    for (const j of targets) {
      const left = b.units[j].hp - damage[j];
      if (left > 1e-9 && left < pickLeft) {
        pick = j;
        pickLeft = left;
      }
      if (left < b.units[fallback].hp - damage[fallback]) fallback = j;
    }
    const j = pick >= 0 ? pick : fallback;
    damage[j] += tick;
    b.shots.push({ from: u.id, to: b.units[j].id, targets: targets.length });
  });
  let mothershipDown = false;
  const alive: Unit[] = [];
  const keep: boolean[] = [];
  b.units.forEach((u, i) => {
    u.hp -= damage[i];
    if (u.hp > 1e-9) {
      alive.push(u);
      keep.push(engaged[i]);
      return;
    }
    b.deaths.push({ id: u.id, kind: u.kind, ring: u.ring, sector: u.sector });
    b.lost[u.kind]++;
    if (u.wave === b.wave && u.wave > 0) b.waveKilled++;
    if (u.kind === 'mothership') mothershipDown = true;
  });
  b.units = alive;

  // Move: a mobile unit with nothing in reach steps toward the nearest enemy (a frigate with
  // none left goes home). Counts update as units move, so two never pass through each other.
  const counts: Record<Side, number[]> = { human: census(cfg, b, 'human'), enemy: census(cfg, b, 'enemy') };
  b.units.forEach((u, i) => {
    const st = cfg.units[u.kind];
    if (st.move === 0 || b.tick < u.nextMove) return;
    const foe = counts[st.side === 'human' ? 'enemy' : 'human'];
    const here = cellOf(cfg, u.ring, u.sector);
    // Humanity's ships hold once something is in reach; the enemy keeps closing, firing as
    // it comes, until it sits on top of a target (so nothing can outrange the defense for good).
    if (st.side === 'human' ? keep[i] || reach(cfg, st.range)[here].some((c) => foe[c] > 0) : foe[here] > 0) return;
    const target = nearestCell(cfg, foe, u.ring, u.sector);
    const own = counts[st.side];
    own[here]--;
    if (target !== null) stepToward(cfg, u, Math.floor(target / cfg.sectors), target % cfg.sectors, st.side === 'enemy');
    else if (u.kind === 'frigate') stepToward(cfg, u, u.homeRing, u.homeSector, false);
    own[cellOf(cfg, u.ring, u.sector)]++;
    u.nextMove = b.tick + st.move;
  });

  // One loss condition, checked first: humanity gone is a loss even on the tick the
  // mothership falls.
  if (!b.units.some((u) => cfg.units[u.kind].side === 'human')) b.outcome = 'lost';
  else if (mothershipDown) b.outcome = 'won';
  else if (!b.cleared && !b.units.some((u) => cfg.units[u.kind].side === 'enemy')) {
    // Cleared: repair, then the next wave after the gap.
    b.cleared = true;
    for (const u of b.units) u.hp += (u.maxHp - u.hp) * b.start.repair;
    if (b.nextWaveAt !== null) b.nextWaveAt = Math.min(b.nextWaveAt, b.tick + cfg.gapTicks);
  }
}

/** The share of the current wave destroyed, 0 to 1. */
export const waveShare = (b: Battle): number => (b.waveSize > 0 ? b.waveKilled / b.waveSize : 0);

/** The units of a kind on the field. */
export const countOf = (b: Battle, kind: Kind): number => b.units.reduce((n, u) => n + (u.kind === kind ? 1 : 0), 0);

export type BattleResult = { outcome: 'won' | 'lost' | 'unfinished'; wave: number; share: number; ticks: number };

/** A whole battle without the view (what a sim player would call). */
export function playBattle(cfg: BattleConfig, start: BattleStart, maxTicks = 100_000): BattleResult {
  const b = newBattle(cfg, start);
  while (!b.outcome && b.tick < maxTicks) stepBattle(cfg, b);
  return { outcome: b.outcome ?? 'unfinished', wave: b.wave, share: waveShare(b), ticks: b.tick };
}
