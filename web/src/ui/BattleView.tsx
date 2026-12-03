// The Act 2 space battle as a mock takeover (208), opened from the cheats menu. It animates
// the placeholder model's states (battleModel.ts) and holds no rules of its own: every unit
// drawn is a model unit, so the losses shown are the losses computed. The base is frozen
// while it is open (the game pauses, and resumes on close). Spec: docs/ui/battle.md.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { store, setFrozen, setSpeed } from '../store';
import type { Speed } from '../clock';
import {
  BATTLE_PLACEHOLDER,
  DEFAULT_START,
  cellOf,
  countOf,
  reach,
  newBattle,
  stepBattle,
  waveShare,
  type Battle,
  type BattleConfig,
  type BattleStart,
  type FireRule,
  type Kind,
  type Unit,
} from './battleModel';
import type { Takeover } from './Takeover';

/** Where the battle's starting forces come from: today the mock controls; a real one would
 * read what humanity has from the engine's view. */
export type BattleSource = { read(): BattleStart };

/** The mock controls' forces (kept while the view closes and reopens). */
const mockStart: { start: BattleStart; fire: FireRule | null } = { start: { ...DEFAULT_START }, fire: null };
export const battleSource: BattleSource = { read: () => mockStart.start };

/** Forces that beat the mothership on most seeds (a preset, for a quick win). */
const STRONG: Partial<BattleStart> = { stations: 12, frigates: 18, moon: true, firepower: 1.5 };

export const battleTakeover: Takeover = {
  id: 'space_battle',
  label: 'Space battle',
  title: (
    <>
      Space battle <span class="draft-tag">MOCK</span>
    </>
  ),
  noButton: true,
  noStrip: true,
  noPause: true,
  shown: (s) => s.cheatsEnabled,
  render: () => <BattleView cfg={BATTLE_PLACEHOLDER} source={battleSource} />,
};

// ---- geometry (the SVG's user units: Earth at the origin) ----

const EARTH_R = 46;
/** Ring edges, inside out: ring i spans EDGES[i]..EDGES[i+1]. The inner rings are wider, so
 * an inner cell (short arcs) still has room for a swarm. */
const EDGES = [70, 178, 262, 338, 410];
/** A cell holding at least this many enemies shows their count. */
const CROWD = 10;
const VIEW = 440;

/** A unit's fixed place inside its cell, from its id (so it keeps it as it moves). */
function jitter(id: number): [number, number] {
  let t = (id * 0x9e3779b1) | 0;
  t = Math.imul(t ^ (t >>> 16), 0x85ebca6b);
  t = Math.imul(t ^ (t >>> 13), 0xc2b2ae35);
  t ^= t >>> 16;
  const a = ((t >>> 0) & 0xffff) / 0xffff;
  const b = ((t >>> 16) & 0xffff) / 0xffff;
  return [a - 0.5, b - 0.5];
}

function position(cfg: BattleConfig, u: Pick<Unit, 'id' | 'kind' | 'ring' | 'sector'>): [number, number] {
  const [ja, jr] = u.kind === 'moon' || u.kind === 'mothership' ? [0, 0] : jitter(u.id);
  const inner = EDGES[u.ring];
  const outer = EDGES[u.ring + 1];
  // Spread over most of the cell, so a swarm fills its cells rather than balling up.
  const r = (inner + outer) / 2 + jr * (outer - inner) * 0.82;
  const a = ((u.sector + 0.5 + ja * 0.88) / cfg.sectors) * Math.PI * 2 - Math.PI / 2;
  return [r * Math.cos(a), r * Math.sin(a)];
}

/** A cell's outline: an annular sector. */
function cellPath(cfg: BattleConfig, cell: number): string {
  const ring = Math.floor(cell / cfg.sectors);
  const sector = cell % cfg.sectors;
  const r0 = EDGES[ring];
  const r1 = EDGES[ring + 1];
  const a0 = (sector / cfg.sectors) * Math.PI * 2 - Math.PI / 2;
  const a1 = ((sector + 1) / cfg.sectors) * Math.PI * 2 - Math.PI / 2;
  const p = (r: number, a: number) => `${(r * Math.cos(a)).toFixed(1)},${(r * Math.sin(a)).toFixed(1)}`;
  return `M${p(r0, a0)} L${p(r1, a0)} A${r1},${r1} 0 0 1 ${p(r1, a1)} L${p(r0, a1)} A${r0},${r0} 0 0 0 ${p(r0, a0)} Z`;
}

/** Cells with at least CROWD enemies, and how many. */
function crowds(cfg: BattleConfig, b: Battle): [number, number][] {
  const n = new Map<number, number>();
  for (const u of b.units) if (SIDE_OF[u.kind] === 'enemy') n.set(cellOf(cfg, u.ring, u.sector), (n.get(cellOf(cfg, u.ring, u.sector)) ?? 0) + 1);
  return [...n].filter(([, k]) => k >= CROWD);
}

const STARS = Array.from({ length: 140 }, (_, i) => {
  const [a, b] = jitter(i + 7919);
  const [c] = jitter(i + 104729);
  return { x: a * 2 * VIEW, y: b * 2 * VIEW, r: 0.6 + (c + 0.5) * 1.1, o: 0.25 + (c + 0.5) * 0.5 };
});

const SIDE_OF: Record<Kind, 'human' | 'enemy'> = {
  station: 'human',
  moon: 'human',
  frigate: 'human',
  drone: 'enemy',
  lancer: 'enemy',
  mothership: 'enemy',
};

/** A unit's shape, drawn at the origin of its group. */
function Shape({ u }: { u: Unit }) {
  const hurt = u.hp / u.maxHp;
  const bar = (w: number, y: number) =>
    hurt < 0.999 && (
      <g class="bt-hp">
        <rect x={-w / 2} y={y} width={w} height={3} class="bt-hp-back" />
        <rect x={-w / 2} y={y} width={w * hurt} height={3} class="bt-hp-fill" />
      </g>
    );
  switch (u.kind) {
    case 'station':
      return (
        <>
          <rect x={-8} y={-8} width={16} height={16} rx={2} class="bt-station" />
          <circle r={3} class="bt-core" />
          {bar(20, 11)}
        </>
      );
    case 'moon':
      return (
        <>
          <circle r={22} class="bt-moon" />
          <circle r={5} cx={-7} cy={-5} class="bt-crater" />
          <circle r={3} cx={8} cy={7} class="bt-crater" />
          <rect x={-4} y={-4} width={8} height={8} class="bt-moonbase" />
          {bar(36, 26)}
        </>
      );
    case 'frigate':
      return (
        <>
          <path d="M0,-7 L6,6 L0,3 L-6,6 Z" class="bt-frigate" />
          {bar(14, 9)}
        </>
      );
    case 'drone':
      return <circle r={3.8} class="bt-drone" opacity={0.55 + 0.45 * hurt} />;
    case 'lancer':
      return (
        <>
          <path d="M0,-9 L6,0 L0,9 L-6,0 Z" class="bt-lancer" />
          {bar(14, 11)}
        </>
      );
    case 'mothership': {
      const pts = Array.from({ length: 6 }, (_, i) => {
        const a = (i / 6) * Math.PI * 2;
        return `${(30 * Math.cos(a)).toFixed(1)},${(30 * Math.sin(a)).toFixed(1)}`;
      }).join(' ');
      return (
        <>
          <circle r={44} class="bt-ms-aura" />
          <polygon points={pts} class="bt-mothership" />
          <circle r={9} class="bt-ms-core" />
          <g class="bt-hp bt-ms-hp">
            <rect x={-34} y={36} width={68} height={5} class="bt-hp-back" />
            <rect x={-34} y={36} width={68 * hurt} height={5} class="bt-hp-fill" />
          </g>
        </>
      );
    }
  }
}

type Boom = { key: number; x: number; y: number; size: number; side: 'human' | 'enemy'; born: number };

const SPEEDS = [1, 2, 4];

export function BattleView({ cfg: base, source }: { cfg: BattleConfig; source: BattleSource }) {
  // The fire rule is a model variant; the mock controls switch it to compare the two.
  const [fire, setFire] = useState<FireRule>(() => mockStart.fire ?? base.fire);
  const withFire = (f: FireRule) => (f === base.fire ? base : { ...base, fire: f });
  const cfg = useMemo(() => withFire(fire), [base, fire]);
  const [start, setStart] = useState<BattleStart>(() => source.read());
  const battle = useRef<Battle>(newBattle(cfg, start));
  /** The config the battle steps under, swapped with the battle so no tick runs on the old. */
  const stepCfg = useRef<BattleConfig>(cfg);
  const [, setFrame] = useState(0);
  const [paused, setPaused] = useState(false);
  const [speed, setBattleSpeed] = useState(1);
  const booms = useRef<Boom[]>([]);
  const boomKey = useRef(0);
  /** The unit under the pointer: its reach is outlined. */
  const [hover, setHover] = useState<number | null>(null);

  // The base is frozen while the battle plays: the game pauses, nothing resumes it while the
  // view is open (the store refuses), and on close it resumes at the speed it had.
  useEffect(() => {
    const was: Speed = store.speed;
    if (was !== 0) setSpeed(0);
    setFrozen(true);
    return () => {
      setFrozen(false);
      if (was !== 0 && store.speed === 0) setSpeed(was);
    };
  }, []);

  const restart = (next: BattleStart, nextFire: FireRule = fire) => {
    mockStart.start = next;
    mockStart.fire = nextFire;
    setStart(next);
    setFire(nextFire);
    stepCfg.current = withFire(nextFire);
    battle.current = newBattle(stepCfg.current, next);
    booms.current = [];
    setPaused(false);
    setFrame((n) => n + 1);
  };

  // The battle's own clock: ticksPerSecond ticks a second (times the debug speed).
  useEffect(() => {
    if (paused) return;
    const id = window.setInterval(() => {
      const b = battle.current;
      if (b.outcome) return;
      stepBattle(stepCfg.current, b);
      const now = performance.now();
      for (const d of b.deaths) {
        const [x, y] = position(cfg, d);
        const size = d.kind === 'mothership' ? 90 : d.kind === 'moon' ? 60 : d.kind === 'drone' ? 9 : 22;
        booms.current.push({ key: boomKey.current++, x, y, size, side: SIDE_OF[d.kind], born: now });
      }
      booms.current = booms.current.filter((bm) => now - bm.born < 900);
      setFrame((n) => n + 1);
    }, 1000 / cfg.ticksPerSecond / speed);
    return () => window.clearInterval(id);
  }, [paused, speed, cfg, start]);

  const b = battle.current;
  const tickMs = 1000 / cfg.ticksPerSecond / speed;
  const pos = new Map<number, [number, number]>();
  for (const u of b.units) pos.set(u.id, position(cfg, u));
  const kindOf = new Map<number, Kind>(b.units.map((u) => [u.id, u.kind]));
  const hovered = hover === null ? undefined : b.units.find((u) => u.id === hover);
  const hoverShot = hovered && b.shots.find((sh) => sh.from === hovered.id);

  return (
    <div class="battle" data-testid="battle">
      <BattleControls start={start} fire={fire} restart={restart} paused={paused} setPaused={setPaused} speed={speed} setSpeed={setBattleSpeed} ended={!!b.outcome} />
      <div class="battle-main">
        <div class={`battle-field${b.outcome ? ` battle-${b.outcome}` : ''}`}>
          <svg viewBox={`${-VIEW} ${-VIEW} ${2 * VIEW} ${2 * VIEW}`} preserveAspectRatio="xMidYMid meet" role="img" aria-label="The battle around Earth">
            <defs>
              <radialGradient id="bt-earth" cx="35%" cy="35%" r="70%">
                <stop offset="0%" stop-color="#8fd3ff" />
                <stop offset="55%" stop-color="#2a6fb8" />
                <stop offset="100%" stop-color="#0d2a52" />
              </radialGradient>
              <radialGradient id="bt-earth-fallen" cx="35%" cy="35%" r="70%">
                <stop offset="0%" stop-color="#c46a4a" />
                <stop offset="60%" stop-color="#5a2318" />
                <stop offset="100%" stop-color="#1a0806" />
              </radialGradient>
              <filter id="bt-glow" x="-50%" y="-50%" width="200%" height="200%">
                <feGaussianBlur stdDeviation="2.2" />
              </filter>
            </defs>
            <rect x={-VIEW} y={-VIEW} width={2 * VIEW} height={2 * VIEW} class="bt-space" />
            {STARS.map((st, i) => (
              <circle key={i} cx={st.x} cy={st.y} r={st.r} class="bt-star" opacity={st.o} />
            ))}
            {/* The grid: ring edges and sector seams, faint. */}
            {EDGES.slice(1).map((r) => (
              <circle key={r} r={r} class="bt-ring" />
            ))}
            {Array.from({ length: cfg.sectors }, (_, s) => {
              const a = (s / cfg.sectors) * Math.PI * 2 - Math.PI / 2;
              return <line key={s} x1={EDGES[0] * Math.cos(a)} y1={EDGES[0] * Math.sin(a)} x2={EDGES[EDGES.length - 1] * Math.cos(a)} y2={EDGES[EDGES.length - 1] * Math.sin(a)} class="bt-seam" />;
            })}
            <circle r={(EDGES[cfg.moonRing] + EDGES[cfg.moonRing + 1]) / 2} class="bt-orbit" />
            {hovered && (
              <g class={`bt-reach bt-reach-of-${SIDE_OF[hovered.kind]}`} data-testid="battle-reach">
                {reach(cfg, cfg.units[hovered.kind].range)[cellOf(cfg, hovered.ring, hovered.sector)].map((c) => (
                  <path key={c} d={cellPath(cfg, c)} />
                ))}
              </g>
            )}
            <circle r={EARTH_R + 10} class="bt-atmo" />
            <circle r={EARTH_R} fill={b.outcome === 'lost' ? 'url(#bt-earth-fallen)' : 'url(#bt-earth)'} class="bt-earth" />
            {/* Beams under the units: long reach draws thick and glows. */}
            <g class="bt-beams">
              {b.shots.map((sh) => {
                const p = pos.get(sh.from);
                const q = pos.get(sh.to) ?? p;
                const k = kindOf.get(sh.from);
                if (!p || !q || !k) return null;
                const range = cfg.units[k].range;
                return (
                  <line
                    key={sh.from}
                    x1={p[0]}
                    y1={p[1]}
                    x2={q[0]}
                    y2={q[1]}
                    class={`bt-beam bt-beam-${SIDE_OF[k]} bt-reach-${range}${k === 'mothership' ? ' bt-beam-ms' : ''}`}
                  />
                );
              })}
            </g>
            <g class="bt-units">
              {b.units.map((u) => {
                const [x, y] = pos.get(u.id)!;
                const move = u.kind === 'moon' ? cfg.moonStepTicks : cfg.units[u.kind].move;
                return (
                  <g
                    key={u.id}
                    class={`bt-unit bt-${SIDE_OF[u.kind]}${u.wave > 0 && u.wave === b.wave && b.tick - b.waveArrivedAt < 8 ? ' bt-arriving' : ''}`}
                    data-kind={u.kind}
                    onMouseEnter={() => setHover(u.id)}
                    onMouseLeave={() => setHover((h) => (h === u.id ? null : h))}
                    style={{ transform: `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px)`, transition: `transform ${Math.max(1, move) * tickMs}ms linear` }}
                  >
                    <Shape u={u} />
                  </g>
                );
              })}
            </g>
            {/* Crowded cells show their enemy count, so a swarm's size reads where it lands. */}
            <g class="bt-crowds">
              {crowds(cfg, b).map(([cell, n]) => {
                const ring = Math.floor(cell / cfg.sectors);
                const a = ((cell % cfg.sectors) + 0.5) / cfg.sectors * Math.PI * 2 - Math.PI / 2;
                const r = EDGES[ring + 1] - 9;
                return (
                  <text key={cell} x={r * Math.cos(a)} y={r * Math.sin(a)} class="bt-crowd" data-testid="battle-crowd">
                    {n}
                  </text>
                );
              })}
            </g>
            <g class="bt-booms">
              {booms.current.map((bm) => (
                <circle key={bm.key} cx={bm.x} cy={bm.y} r={bm.size} class={`bt-boom bt-boom-${bm.side}`} />
              ))}
            </g>
          </svg>
          <Arrival b={b} cfg={cfg} />
          <Ending b={b} cfg={cfg} />
        </div>
        <div class="battle-side">
          <Readouts b={b} cfg={cfg} />
          <div class="battle-hover muted small" data-testid="battle-hover">
            {hovered ? (
              <>
                <b>{cfg.units[hovered.kind].name}</b> · hull {Math.round((hovered.hp / hovered.maxHp) * 100)}% · reach {cfg.units[hovered.kind].range} (
                {reach(cfg, cfg.units[hovered.kind].range)[cellOf(cfg, hovered.ring, hovered.sector)].length} cells) · {hoverShot
                  ? cfg.fire === 'split'
                    ? `splitting its fire over ${hoverShot.targets}`
                    : `firing on the weakest of ${hoverShot.targets}`
                  : 'nothing in reach'}
              </>
            ) : (
              'Point at a unit to outline its reach.'
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

/** A wave's size, as a banner, for its first couple of seconds. */
function Arrival({ b, cfg }: { b: Battle; cfg: BattleConfig }) {
  if (b.outcome || b.wave === 0 || b.tick - b.waveArrivedAt > 2.5 * cfg.ticksPerSecond) return null;
  const w = cfg.waves[b.wave - 1];
  return (
    <div class={`battle-arrival${w.mothership ? ' battle-arrival-ms' : ''}`} data-testid="battle-arrival">
      <div class="battle-arrival-head">{w.mothership ? 'The mothership' : `Wave ${b.wave}`}</div>
      <div>
        {w.drones} drones{w.lancers > 0 ? ` · ${w.lancers} lancers` : ''}
      </div>
    </div>
  );
}

function Ending({ b, cfg }: { b: Battle; cfg: BattleConfig }) {
  if (!b.outcome) return null;
  const pct = Math.round(waveShare(b) * 100);
  // A wave not cleared in time stays when the next lands: the fall often comes from both.
  const earlier = b.units.filter((u) => u.wave > 0 && u.wave < b.wave).length;
  return (
    <div class={`battle-ending battle-ending-${b.outcome}`} data-testid="battle-ending">
      {b.outcome === 'lost' && b.wave === 0 ? (
        <>
          <div class="battle-ending-head">Earth falls</div>
          <div>No forces: nothing met the first wave</div>
        </>
      ) : b.outcome === 'lost' ? (
        <>
          <div class="battle-ending-head">Earth falls</div>
          <div>
            Reached wave {b.wave} of {cfg.waves.length} · {pct}% of it destroyed
          </div>
          {earlier > 0 && <div class="battle-ending-note">{earlier} still up from earlier waves</div>}
        </>
      ) : (
        <>
          <div class="battle-ending-head">Mothership destroyed</div>
          <div>Earth holds · wave {b.wave} of {cfg.waves.length} · {(b.tick / cfg.ticksPerSecond).toFixed(0)} s</div>
        </>
      )}
    </div>
  );
}

const HUMAN_KINDS: Kind[] = ['station', 'moon', 'frigate'];
const ENEMY_KINDS: Kind[] = ['drone', 'lancer', 'mothership'];

function Readouts({ b, cfg }: { b: Battle; cfg: BattleConfig }) {
  const tps = cfg.ticksPerSecond;
  const next = b.nextWaveAt !== null && b.wave < cfg.waves.length ? cfg.waves[b.wave] : null;
  const share = waveShare(b);
  const startCount: Record<Kind, number> = {
    station: b.start.stations,
    moon: b.start.moon ? 1 : 0,
    frigate: b.start.frigates,
    drone: 0,
    lancer: 0,
    mothership: 0,
  };
  // Humanity's damage this tick against all it could deal: the share of its firepower with
  // an enemy in reach (the spec's relation: damage = firepower x that share).
  const full = b.firepower.human * tps;
  const dealtPerS = b.dealt.human * tps;
  const ms = b.units.find((u) => u.kind === 'mothership');
  return (
    <div class="battle-read" data-testid="battle-read">
      <div class="battle-wave" data-testid="battle-wave">
        {b.wave === 0 ? 'Incoming' : `Wave ${b.wave} of ${cfg.waves.length}`}
        {b.wave === cfg.waves.length && <span class="battle-ms-tag">mothership</span>}
      </div>
      {b.wave > 0 && (
        <div class="battle-share">
          <div class="battle-label">Wave destroyed</div>
          <div class="battle-bar">
            <div class="battle-bar-fill" style={{ width: `${share * 100}%` }} />
          </div>
          <span class="battle-num" data-testid="battle-share">
            {Math.round(share * 100)}% <span class="muted">({b.waveKilled} of {b.waveSize})</span>
          </span>
        </div>
      )}
      <div class="battle-next" data-testid="battle-next">
        <div class="battle-label">Next wave</div>
        {b.outcome ? (
          <span class="muted">—</span>
        ) : next && b.nextWaveAt !== null ? (
          <>
            <span class="battle-count">{Math.max(0, (b.nextWaveAt - b.tick) / tps).toFixed(1)} s</span>{' '}
            <span>
              {next.drones} drones{next.lancers > 0 ? `, ${next.lancers} lancers` : ''}
              {next.mothership ? ', the mothership' : ''}
            </span>
            {!b.cleared && b.wave > 0 && <div class="muted small">sooner if this wave is cleared</div>}
          </>
        ) : (
          <span class="muted">none: this is the last</span>
        )}
      </div>
      <table class="battle-forces">
        <thead>
          <tr>
            <th>Humanity</th>
            <th class="num">left</th>
            <th class="num">reach</th>
          </tr>
        </thead>
        <tbody>
          {HUMAN_KINDS.filter((k) => startCount[k] > 0).map((k) => (
            <tr key={k} data-force={k} class={countOf(b, k) === 0 ? 'battle-gone' : ''}>
              <td>
                <KindMark k={k} /> {cfg.units[k].name}
              </td>
              <td class="num">
                {countOf(b, k)} / {startCount[k]}
              </td>
              <td class="num">{cfg.units[k].range}</td>
            </tr>
          ))}
        </tbody>
        <thead>
          <tr>
            <th>Enemy on the field</th>
            <th class="num">now</th>
            <th class="num">reach</th>
          </tr>
        </thead>
        <tbody>
          {ENEMY_KINDS.map((k) => (
            <tr key={k} data-force={k}>
              <td>
                <KindMark k={k} /> {cfg.units[k].name}
              </td>
              <td class="num">{k === 'mothership' && ms ? `${Math.round((ms.hp / ms.maxHp) * 100)}% hull` : countOf(b, k)}</td>
              <td class="num">{cfg.units[k].range}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {b.wave > 0 && b.cleared && !b.outcome && (
        <div class="battle-cleared" data-testid="battle-cleared">
          Wave cleared: survivors repaired {Math.round(b.start.repair * 100)}% of lost hull
        </div>
      )}
      <div class="battle-fire muted small" data-testid="battle-fire">
        {b.outcome
          ? `Battle over at ${(b.tick / tps).toFixed(1)} s`
          : `Humanity dealing ${dealtPerS.toFixed(0)}/s of ${full.toFixed(0)}/s firepower (${full > 0 ? Math.round((dealtPerS / full) * 100) : 0}% has an enemy in reach) · ${(b.tick / tps).toFixed(1)} s`}
      </div>
    </div>
  );
}

function KindMark({ k }: { k: Kind }) {
  return (
    <svg class="battle-mark" viewBox="-12 -12 24 24" width="14" height="14" aria-hidden="true">
      {k === 'station' && <rect x={-8} y={-8} width={16} height={16} rx={2} class="bt-station" />}
      {k === 'moon' && <circle r={10} class="bt-moon" />}
      {k === 'frigate' && <path d="M0,-9 L8,8 L0,4 L-8,8 Z" class="bt-frigate" />}
      {k === 'drone' && <circle r={5} class="bt-drone" />}
      {k === 'lancer' && <path d="M0,-10 L7,0 L0,10 L-7,0 Z" class="bt-lancer" />}
      {k === 'mothership' && <polygon points="10,0 5,8.7 -5,8.7 -10,0 -5,-8.7 5,-8.7" class="bt-mothership" />}
    </svg>
  );
}

function BattleControls({
  start,
  fire,
  restart,
  paused,
  setPaused,
  speed,
  setSpeed,
  ended,
}: {
  start: BattleStart;
  fire: FireRule;
  restart: (s: BattleStart, fire?: FireRule) => void;
  paused: boolean;
  setPaused: (p: boolean) => void;
  speed: number;
  setSpeed: (n: number) => void;
  ended: boolean;
}) {
  const num = (key: keyof BattleStart, label: string, step: number, min: number, max: number, scale = 1) => (
    <label class="battle-ctl">
      {label}{' '}
      <input
        type="number"
        data-ctl={key}
        step={step}
        min={min}
        max={max}
        value={Number(start[key]) * scale}
        onChange={(e) => {
          const v = Number((e.target as HTMLInputElement).value);
          if (!Number.isFinite(v)) return;
          const clamped = Math.min(max, Math.max(min, v)) / scale;
          restart({ ...start, [key]: key === 'stations' || key === 'frigates' || key === 'seed' ? Math.round(clamped) : clamped });
        }}
      />
    </label>
  );
  return (
    <div class="xv-mock battle-controls" data-testid="battle-controls">
      <span class="draft-tag" title="Placeholder model and numbers: wired into nothing">
        MOCK
      </span>
      {num('stations', 'Stations', 1, 0, 60)}
      {num('frigates', 'Frigates', 1, 0, 80)}
      <label class="battle-ctl xv-mock-check">
        <input type="checkbox" data-ctl="moon" checked={start.moon} onChange={(e) => restart({ ...start, moon: (e.target as HTMLInputElement).checked })} /> Moon base
      </label>
      {num('firepower', 'Firepower ×', 0.25, 0.25, 10)}
      {num('repair', 'Repair %', 10, 0, 100, 100)}
      {num('seed', 'Seed', 1, 0, 999999)}
      <span class="xv-mock-label">Fire</span>
      <div class="xv-seg" role="group" aria-label="Fire rule">
        {(['focus', 'split'] as FireRule[]).map((f) => (
          <button
            type="button"
            key={f}
            data-fire={f}
            aria-pressed={fire === f}
            title={f === 'focus' ? 'Each unit fires on its weakest target in reach' : 'Each unit splits its fire evenly over every target in reach'}
            onClick={() => restart({ ...start }, f)}
          >
            {f === 'focus' ? 'Focus' : 'Split'}
          </button>
        ))}
      </div>
      <div class="xv-seg" role="group" aria-label="Presets">
        <button type="button" data-preset="default" onClick={() => restart({ ...DEFAULT_START, seed: start.seed })}>
          Default forces
        </button>
        <button type="button" data-preset="strong" onClick={() => restart({ ...start, ...STRONG })}>
          Strong forces
        </button>
      </div>
      <button type="button" data-testid="battle-restart" onClick={() => restart({ ...start })}>
        ↻ Restart
      </button>
      <button type="button" data-testid="battle-pause" disabled={ended} aria-pressed={paused} onClick={() => setPaused(!paused)}>
        {paused ? '▶ Resume' : '❚❚ Pause'}
      </button>
      <div class="xv-seg" role="group" aria-label="Battle speed">
        {SPEEDS.map((n) => (
          <button type="button" key={n} data-battle-speed={n} aria-pressed={speed === n} onClick={() => setSpeed(n)}>
            {n}×
          </button>
        ))}
      </div>
    </div>
  );
}
