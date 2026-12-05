// The Act 2 space battle as a mock (208, rebuilt in 209), opened from the cheats menu. Two
// phases in one view: the build-up (the fleet as its own storage, ships appearing where
// they will fight as build-up time passes) and, once battle is joined, the full takeover.
// Every fleet, tick and result is hh-core's (`battle`, through wasm): the view animates the
// engine's frames and holds no rules. The base is frozen only while the battle plays.
// Spec: docs/ui/battle.md.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { store, setFrozen, setSpeed } from '../store';
import type { Speed } from '../clock';
import { engine, type BattleFleet, type BattleFrame, type BattleResult, type WaveFight } from '../engine';
import { asRecorded } from './battleReplay';
import type { BattleSession } from '../wasm/hh_wasm.js';
import { mult } from '../format';
import {
  ARRIVAL_YEAR,
  BATTLE_CONFIG,
  DAYS_PER_YEAR,
  DEFS,
  PRESETS,
  SHIP_IDS,
  UNLOCKS,
  TICKS_PER_SECOND,
  battleConfig,
  defIndex,
  type BuildUp,
} from './battleData';
import { FieldRenderer, KIND_COLOR, drawIcon } from './battleDraw';
import { Bar, PanelLine } from './common';
import type { Takeover } from './Takeover';

/** Where the build-up's inputs come from: today the mock controls; a real one would read
 * industry, combat strength, the opening year and the unlocked types from the engine's view. */
export type BattleSource = { read(): BuildUp };

/** The mock controls' inputs (kept while the view closes and reopens). */
const mock: { bu: BuildUp } = { bu: { ...PRESETS[0].start, seed: 1 } };
export const battleSource: BattleSource = { read: () => mock.bu };

export const battleTakeover: Takeover = {
  id: 'space_battle',
  label: 'Space battle',
  title: (
    <>
      Space battle <span class="draft-tag">MOCK</span>
    </>
  ),
  noStrip: true,
  shown: (s) => s.cheatsEnabled,
  render: () => <BattleView source={battleSource} />,
};

/** Build-up speeds, days a second: a year a second, and five. */
const BUILD_RATES = [DAYS_PER_YEAR, 5 * DAYS_PER_YEAR];
const SPEEDS = [1, 2, 4];
/** Ticks the view keeps playing after the end (the fall, or the scatter). */
const AFTER_END_TICKS = 70;

/** A plain number as an `Fx` decimal string (at most six places). */
const fx = (n: number): string => String(Math.round(n * 1e6) / 1e6);

export function BattleView({ source }: { source: BattleSource }) {
  const [bu, setBu] = useState<BuildUp>(() => source.read());
  const [phase, setPhase] = useState<'buildup' | 'battle'>('buildup');
  /** Build-up days elapsed since the opening year. */
  const [day, setDay] = useState(0);
  const [rate, setRate] = useState(BUILD_RATES[0]);
  const [building, setBuilding] = useState(true);
  const [paused, setPaused] = useState(false);
  const [speed, setBattleSpeed] = useState(1);
  const [, setFrame] = useState(0);
  const [hover, setHover] = useState<number | null>(null);
  const [result, setResult] = useState<BattleResult | null>(null);
  /** Bumped to redraw the build-up's formation from scratch (back from a battle, a restart). */
  const [epoch, setEpoch] = useState(0);
  const totalDays = Math.max(0, (ARRIVAL_YEAR - bu.opening) * DAYS_PER_YEAR);
  const fleet: BattleFleet = useMemo(
    () => engine.battleFleet(BATTLE_CONFIG, { industry: fx(bu.industry), combat_strength: fx(bu.combatStrength), days: totalDays, unlocked: bu.unlocked, seed: bu.seed }),
    [bu.industry, bu.combatStrength, totalDays, bu.unlocked.join(','), bu.seed],
  );
  const built = fleet.ships.filter((s) => s.day <= day);
  const renderer = useRef(new FieldRenderer());
  const canvas = useRef<HTMLCanvasElement>(null);
  const session = useRef<BattleSession | null>(null);
  /** Ticks played since the end. */
  const after = useRef(0);
  /** The result is taken once, on the tick the battle ends (the frames after it play on). */
  const resultTaken = useRef(false);

  const update = (next: BuildUp) => {
    mock.bu = next;
    setBu(next);
  };

  // The base is frozen while the battle plays: the game pauses, nothing resumes it, and it
  // resumes at the speed it had when the battle ends its view (or the view closes).
  useEffect(() => {
    if (phase !== 'battle') return;
    const was: Speed = store.speed;
    if (was !== 0) setSpeed(0);
    setFrozen(true);
    return () => {
      setFrozen(false);
      if (was !== 0 && store.speed === 0) setSpeed(was);
    };
  }, [phase]);

  // The build-up: the fleet in formation as it stands today (a session's first frame).
  const shown = built.length;
  useEffect(() => {
    if (phase !== 'buildup') return;
    const s = engine.battleSession(BATTLE_CONFIG, fleetStart(fleet, day, bu.seed));
    renderer.current.push(JSON.parse(s.frame()) as BattleFrame, performance.now(), 400, true);
    s.free();
    setFrame((n) => n + 1);
  }, [phase, shown, fleet, epoch]);

  // The build-up clock: `rate` days a second until the arrival, which joins the battle.
  useEffect(() => {
    if (phase !== 'buildup' || !building) return;
    if (day >= totalDays) {
      // The join as of the latest render: the controls may change while the banner shows.
      const t = window.setTimeout(() => joinRef.current(), 1400);
      return () => window.clearTimeout(t);
    }
    const id = window.setInterval(() => setDay((d) => Math.min(totalDays, d + rate / 20)), 50);
    return () => window.clearInterval(id);
  }, [phase, building, rate, day >= totalDays, totalDays]);

  const join = (startDay = day) => {
    session.current?.free();
    const s = engine.battleSession(BATTLE_CONFIG, fleetStart(fleet, startDay, bu.seed));
    session.current = s;
    after.current = 0;
    resultTaken.current = false;
    const r = new FieldRenderer();
    // One frame for the whole battle (213), held; its ships drawn bigger.
    r.hold();
    r.push(JSON.parse(s.frame()) as BattleFrame, performance.now(), 1000 / TICKS_PER_SECOND);
    renderer.current = r;
    setResult(null);
    setPaused(false);
    setPhase('battle');
  };
  const joinRef = useRef(join);
  joinRef.current = join;

  const backToBuildUp = (next: BuildUp = bu, nextDay = 0) => {
    session.current?.free();
    session.current = null;
    update(next);
    const r = new FieldRenderer();
    r.zoom = renderer.current.zoom;
    renderer.current = r;
    setDay(nextDay);
    setBuilding(true);
    setResult(null);
    setEpoch((n) => n + 1);
    setPhase('buildup');
  };

  useEffect(() => () => session.current?.free(), []);

  // The battle's own clock: ticks_per_second ticks a second (times the battle speed).
  useEffect(() => {
    if (phase !== 'battle' || paused) return;
    const tickMs = 1000 / TICKS_PER_SECOND / speed;
    const id = window.setInterval(() => {
      const s = session.current;
      const r = renderer.current;
      if (!s) return;
      if (r.frame?.outcome && after.current++ >= AFTER_END_TICKS) return;
      const f = JSON.parse(s.step()) as BattleFrame;
      r.push(f, performance.now(), tickMs);
      if (f.outcome && !resultTaken.current) {
        resultTaken.current = true;
        setResult(JSON.parse(s.result()) as BattleResult);
      }
      setFrame((n) => n + 1);
    }, tickMs);
    return () => window.clearInterval(id);
  }, [phase, paused, speed]);

  // Drawing, every animation frame.
  useEffect(() => {
    let raf = 0;
    const loop = () => {
      const c = canvas.current;
      const ctx = c?.getContext('2d');
      if (c && ctx) {
        const d = window.devicePixelRatio || 1;
        const w = c.clientWidth;
        const h = c.clientHeight;
        if (c.width !== Math.round(w * d) || c.height !== Math.round(h * d)) {
          c.width = Math.round(w * d);
          c.height = Math.round(h * d);
        }
        ctx.setTransform(d, 0, 0, d, 0, 0);
        const r = renderer.current;
        const now = performance.now();
        r.draw(ctx, w, h, now, { moonTurns: now / 150000, lost: r.frame?.outcome === 'lost', won: r.frame?.outcome === 'won' });
      }
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, []);

  const onMove = (e: MouseEvent) => {
    const c = canvas.current;
    if (!c) return;
    const box = c.getBoundingClientRect();
    const id = renderer.current.pick(e.clientX - box.left, e.clientY - box.top, performance.now());
    renderer.current.hover = id;
    if (id !== hover) setHover(id);
  };

  const r = renderer.current;
  const f = r.frame;
  const hovered = hover !== null ? r.cur.get(hover) : undefined;
  return (
    <div class={`battle battle-${phase}`} data-testid="battle" data-phase={phase}>
      {phase === 'buildup' ? (
        <BuildUpControls
          bu={bu}
          update={(next) => backToBuildUp(next, Math.min(day, Math.max(0, (ARRIVAL_YEAR - next.opening) * DAYS_PER_YEAR)))}
          rate={rate}
          setRate={setRate}
          building={building}
          setBuilding={setBuilding}
          restart={() => backToBuildUp(bu, 0)}
          toArrival={() => setDay(totalDays)}
          join={() => join()}
        />
      ) : (
        <BattleControls
          paused={paused}
          setPaused={setPaused}
          speed={speed}
          setSpeed={setBattleSpeed}
          ended={!!f?.outcome}
          restart={() => join(Math.min(day, totalDays))}
          back={() => backToBuildUp(bu, 0)}
        />
      )}
      <div class="battle-main">
        <div class={`battle-field${f?.outcome ? ` battle-${f.outcome}` : ''}`}>
          <canvas ref={canvas} onMouseMove={onMove} onMouseLeave={() => ((renderer.current.hover = null), setHover(null))} data-testid="battle-canvas" />
          {phase === 'battle' && f && <Arrival f={f} />}
          {phase === 'battle' && f && <Ending f={f} result={result} />}
          {phase === 'buildup' && day >= totalDays && (
            <div class="battle-arrival battle-arrival-ms" data-testid="battle-arriving">
              <div class="battle-arrival-head">They are here</div>
              <div>{ARRIVAL_YEAR}: the swarm arrives</div>
            </div>
          )}
        </div>
        <div class="battle-side">
          {phase === 'buildup' ? (
            <BuildUpReadouts bu={bu} fleet={fleet} day={day} totalDays={totalDays} />
          ) : (
            f && <Readouts f={f} start={session.current ? fleetStart(fleet, Math.min(day, totalDays), bu.seed).ships : []} />
          )}
          <div class="battle-hover muted small" data-testid="battle-hover">
            {hovered ? (
              <>
                <b>{DEFS[hovered.def].name}</b> · hull {Math.round((hovered.hp / hovered.max) * 100)}% · {DEFS[hovered.def].does}
                <div>
                  {DEFS[hovered.def].abilities.map((a, i) => (
                    <span key={i} class="battle-reach-key" style={{ color: KIND_COLOR[a.kind] }}>
                      ◯ {a.kind} reach {Number(a.reach)}{' '}
                    </span>
                  ))}
                </div>
              </>
            ) : (
              'Point at a ship to see its reach.'
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

function fleetStart(fleet: BattleFleet, day: number, seed: number) {
  return { ships: fleet.ships.filter((s) => s.day <= day).map((s) => s.ship), combat_strength: fleet.combat_strength, swarm_strength: '1', seed };
}

/** A ship type's silhouette, drawn on a small canvas. */
export function TypeIcon({ def }: { def: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    if (ref.current) drawIcon(ref.current, def);
  }, [def]);
  return <canvas ref={ref} class="battle-icon" aria-hidden="true" />;
}

const dateOf = (opening: number, day: number) => {
  const y = Math.floor(day / DAYS_PER_YEAR);
  return `${opening + y} · day ${Math.floor(day - y * DAYS_PER_YEAR) + 1}`;
};

function BuildUpReadouts({ bu, fleet, day, totalDays }: { bu: BuildUp; fleet: BattleFleet; day: number; totalDays: number }) {
  const ships = fleet.ships.filter((s) => s.day <= day);
  const next = fleet.ships.find((s) => s.day > day);
  const count = (id: string) => ships.filter((s) => s.ship === id).length;
  const types = SHIP_IDS.filter((id) => bu.unlocked.includes(id));
  return (
    <div class="battle-read" data-testid="battle-buildup">
      <div class="battle-wave">{dateOf(bu.opening, day)}</div>
      <div class="battle-next">
        <div class="battle-label">The arrival</div>
        {day >= totalDays ? (
          <span class="battle-count neg">now</span>
        ) : (
          <>
            <span class="battle-count">{Math.ceil(totalDays - day)} days</span> <span class="muted">({ARRIVAL_YEAR})</span>
          </>
        )}
        <div class="battle-bar">
          <div class="battle-bar-fill" style={{ width: `${totalDays > 0 ? (day / totalDays) * 100 : 100}%` }} />
        </div>
      </div>
      <div class="battle-storage" data-testid="battle-fleet">
        <div class="battle-label">Fleet</div>
        <div class="battle-storage-total">
          <span class="battle-count" data-testid="battle-fleet-count">
            {ships.length}
          </span>{' '}
          ships <span class="muted">of {fleet.ships.length} by the arrival</span>
        </div>
        <table class="battle-forces">
          <tbody>
            {types.map((id) => (
              <tr key={id} data-ship={id} class={count(id) === 0 ? 'battle-gone-soft' : ''}>
                <td>
                  <TypeIcon def={defIndex(id)} />
                </td>
                <td>{DEFS[defIndex(id)].name}</td>
                <td class="num">{count(id)}</td>
                <td class="muted small">{DEFS[defIndex(id)].does}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {next && (
          <div class="muted small">
            Next: {DEFS[defIndex(next.ship)].name} in {Math.ceil(next.day - day)} days
          </div>
        )}
      </div>
      <div class="muted small">
        Industry {bu.industry}/day · combat strength ×{bu.combatStrength} · every ship takes {battleConfig.warships.build_days} days to build,
        as many at once as industry funds
      </div>
    </div>
  );
}

/** A wave's size, as a banner, for its first couple of seconds. */
function Arrival({ f }: { f: BattleFrame }) {
  if (f.outcome || f.wave === 0 || f.tick - f.wave_arrived_at > 2.5 * TICKS_PER_SECOND) return null;
  const ms = f.wave === f.waves;
  return (
    <div class={`battle-arrival${ms ? ' battle-arrival-ms' : ''}`} data-testid="battle-arrival">
      <div class="battle-arrival-head">{ms ? 'The mothership' : `Wave ${f.wave}`}</div>
      <div>{f.wave_size} incoming</div>
    </div>
  );
}

function Ending({ f, result }: { f: BattleFrame; result: BattleResult | null }) {
  if (!f.outcome) return null;
  const pct = f.wave_size > 0 ? Math.round((f.wave_killed / f.wave_size) * 100) : 0;
  const s = ((f.ended_at ?? f.tick) / TICKS_PER_SECOND).toFixed(0);
  return (
    <div class={`battle-ending battle-ending-${f.outcome}`} data-testid="battle-ending">
      {f.outcome === 'lost' ? (
        <>
          <div class="battle-ending-head">Earth falls</div>
          <div>{f.wave === 0 ? 'No fleet: nothing met the first wave' : `Wave ${f.wave} of ${f.waves} · ${pct}% of it destroyed · ${s} s`}</div>
        </>
      ) : f.wave < f.waves ? (
        // 232: one arrival wave beaten; the calendar plays on to the next.
        <>
          <div class="battle-ending-head">Wave {f.wave} beaten</div>
          <div>
            Earth holds · {s} s · {f.units.filter((u) => DEFS[u[1]].human).length} of {f.ships_start} ships left
          </div>
        </>
      ) : (
        <>
          <div class="battle-ending-head">Mothership destroyed</div>
          <div>
            Earth holds · {s} s · {f.units.filter((u) => DEFS[u[1]].human).length} of {f.ships_start} ships left
          </div>
        </>
      )}
      {result && (
        <div class="battle-ending-note" data-testid="battle-fingerprint">
          result {result.fingerprint}
        </div>
      )}
    </div>
  );
}

function Readouts({ f, start }: { f: BattleFrame; start: string[] }) {
  const tps = TICKS_PER_SECOND;
  const share = f.wave_size > 0 ? f.wave_killed / f.wave_size : 0;
  const on = (def: number) => f.units.filter((u) => u[1] === def).length;
  const human = SHIP_IDS.map(defIndex).filter((d) => start.includes(DEFS[d].id));
  const enemy = DEFS.map((_, i) => i).filter((i) => !DEFS[i].human);
  const boss = f.units.find((u) => DEFS[u[1]].boss);
  return (
    <div class="battle-read" data-testid="battle-read">
      <div class="battle-wave" data-testid="battle-wave">
        {f.wave === 0 ? 'Incoming' : `Wave ${f.wave} of ${f.waves}`}
        {f.wave === f.waves && <span class="battle-ms-tag">mothership</span>}
      </div>
      {f.wave > 0 && (
        <div class="battle-share">
          <div class="battle-label">Wave destroyed</div>
          <div class="battle-bar">
            <div class="battle-bar-fill" style={{ width: `${share * 100}%` }} />
          </div>
          <span class="battle-num" data-testid="battle-share">
            {Math.round(share * 100)}% <span class="muted">({f.wave_killed} of {f.wave_size})</span>
          </span>
        </div>
      )}
      <div class="battle-next" data-testid="battle-next">
        <div class="battle-label">Next wave</div>
        {f.outcome ? (
          <span class="muted">—</span>
        ) : f.next_wave_at !== null ? (
          <>
            <span class="battle-count">{Math.max(0, (f.next_wave_at - f.tick) / tps).toFixed(1)} s</span>
            {!f.cleared && f.wave > 0 && <span class="muted small"> sooner if this wave is cleared</span>}
          </>
        ) : f.wave < f.waves ? (
          // An arrival wave (232) is a battle of its own: the next comes on the calendar.
          <span class="muted">wave {f.wave + 1}, on the calendar once this one is beaten</span>
        ) : (
          <span class="muted">none: this is the last</span>
        )}
      </div>
      <table class="battle-forces">
        <thead>
          <tr>
            <th colSpan={2}>Humanity</th>
            <th class="num">left</th>
            <th>does</th>
          </tr>
        </thead>
        <tbody>
          {human.map((d) => {
            const n0 = start.filter((s) => s === DEFS[d].id).length;
            return (
              <tr key={d} data-force={DEFS[d].id} class={on(d) === 0 ? 'battle-gone' : ''}>
                <td>
                  <TypeIcon def={d} />
                </td>
                <td>{DEFS[d].name}</td>
                <td class="num">
                  {on(d)}/{n0}
                </td>
                <td class="muted small">{DEFS[d].does}</td>
              </tr>
            );
          })}
        </tbody>
        <thead>
          <tr>
            <th colSpan={2}>Enemy on the field</th>
            <th class="num">now</th>
            <th>does</th>
          </tr>
        </thead>
        <tbody>
          {enemy.map((d) => (
            <tr key={d} data-force={DEFS[d].id}>
              <td>
                <TypeIcon def={d} />
              </td>
              <td>{DEFS[d].name}</td>
              <td class="num">{DEFS[d].boss && boss ? `${Math.round((Number(boss[4]) / Number(boss[5])) * 100)}%` : on(d)}</td>
              <td class="muted small">{DEFS[d].does}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <div class="battle-fire muted small" data-testid="battle-fire">
        {f.outcome
          ? `Battle over at ${((f.ended_at ?? f.tick) / tps).toFixed(1)} s`
          : `Humanity dealing ${(Number(f.dealt_human) * tps).toFixed(0)}/s, repairing ${(Number(f.repaired) * tps).toFixed(0)}/s · taking ${(Number(f.dealt_enemy) * tps).toFixed(0)}/s · ${(f.tick / tps).toFixed(1)} s`}
      </div>
    </div>
  );
}

function BuildUpControls({
  bu,
  update,
  rate,
  setRate,
  building,
  setBuilding,
  restart,
  toArrival,
  join,
}: {
  bu: BuildUp;
  update: (b: BuildUp) => void;
  rate: number;
  setRate: (n: number) => void;
  building: boolean;
  setBuilding: (b: boolean) => void;
  restart: () => void;
  toArrival: () => void;
  join: () => void;
}) {
  const num = (key: 'industry' | 'combatStrength' | 'opening' | 'seed', label: string, step: number, min: number, max: number) => (
    <label class="battle-ctl">
      {label}{' '}
      <input
        type="number"
        data-ctl={key}
        step={step}
        min={min}
        max={max}
        value={bu[key]}
        onChange={(e) => {
          const v = Number((e.target as HTMLInputElement).value);
          if (!Number.isFinite(v)) return;
          const c = Math.min(max, Math.max(min, v));
          update({ ...bu, [key]: key === 'opening' || key === 'seed' ? Math.round(c) : c });
        }}
      />
    </label>
  );
  const toggle = (id: string) => update({ ...bu, unlocked: bu.unlocked.includes(id) ? bu.unlocked.filter((t) => t !== id) : SHIP_IDS.filter((t) => t === id || bu.unlocked.includes(t)) });
  return (
    <div class="xv-mock battle-controls" data-testid="battle-controls">
      <span class="draft-tag" title="Placeholder numbers: wired into nothing in the game">
        MOCK
      </span>
      <div class="xv-seg" role="group" aria-label="Presets">
        {PRESETS.map((p) => (
          <button type="button" key={p.id} data-preset={p.id} onClick={() => update({ ...p.start, seed: bu.seed })}>
            {p.label}
          </button>
        ))}
      </div>
      {num('industry', 'Industry/day', 0.5, 0, 200)}
      {num('combatStrength', 'Combat ×', 0.25, 0.25, 10)}
      {num('opening', 'Opens', 1, ARRIVAL_YEAR - 60, ARRIVAL_YEAR)}
      {num('seed', 'Seed', 1, 0, 999999)}
      <span class="xv-mock-label">Unlocked</span>
      <div class="xv-seg" role="group" aria-label="Unlock preset">
        {UNLOCKS.map((s) => (
          <button type="button" key={s.name} data-unlocks={s.name} aria-pressed={s.types.length === bu.unlocked.length && s.types.every((t) => bu.unlocked.includes(t))} onClick={() => update({ ...bu, unlocked: [...s.types] })}>
            {s.name}
          </button>
        ))}
      </div>
      <span class="battle-types">
        {SHIP_IDS.map((id) => (
          <label key={id} class="xv-mock-check" title={DEFS[defIndex(id)].does}>
            <input type="checkbox" data-type={id} checked={bu.unlocked.includes(id)} onChange={() => toggle(id)} />
            {DEFS[defIndex(id)].name}
          </label>
        ))}
      </span>
      <span class="xv-mock-label">Build-up</span>
      <div class="xv-seg" role="group" aria-label="Build-up speed">
        {BUILD_RATES.map((n) => (
          <button type="button" key={n} data-rate={n} aria-pressed={rate === n} onClick={() => setRate(n)}>
            {n / DAYS_PER_YEAR} yr/s
          </button>
        ))}
      </div>
      <button type="button" data-testid="buildup-pause" aria-pressed={!building} onClick={() => setBuilding(!building)}>
        {building ? '❚❚ Hold' : '▶ Build'}
      </button>
      <button type="button" data-testid="buildup-restart" onClick={restart}>
        ↻ Restart
      </button>
      <button type="button" data-testid="buildup-arrival" onClick={toArrival}>
        ⏭ To the arrival
      </button>
      <button type="button" class="battle-join" data-testid="battle-join" onClick={join}>
        Join battle
      </button>
    </div>
  );
}

function BattleControls({
  paused,
  setPaused,
  speed,
  setSpeed,
  ended,
  restart,
  back,
}: {
  paused: boolean;
  setPaused: (p: boolean) => void;
  speed: number;
  setSpeed: (n: number) => void;
  ended: boolean;
  restart: () => void;
  back: () => void;
}) {
  return (
    <div class="xv-mock battle-controls" data-testid="battle-controls">
      <span class="draft-tag" title="Placeholder numbers: wired into nothing in the game">
        MOCK
      </span>
      <button type="button" data-testid="battle-back" onClick={back}>
        ← Build-up
      </button>
      <button type="button" data-testid="battle-restart" onClick={restart}>
        ↻ Restart battle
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
      <span class="muted small">Nothing to do once battle is joined: the fleet fights alone.</span>
    </div>
  );
}

/** One wave of the battle at Act 2's arrival (216, 232): it takes over the screen the day
 * the wave was fought, joined at once. It replays the rules' own record of that wave (its
 * start: the fleet with its hulls, the swarm's strength, intel's extra units and the seed,
 * through wasm), so it ends as the rules' did. Continue goes on: after a wave beaten, back
 * to the calendar; after a fall or the mothership destroyed, to the timeline's end.
 * `auto` (the autoplayer's Click through, 219): Continue presses itself once it's over. */
export function ArrivalBattle({
  year,
  fight,
  onDone,
  auto = false,
  embedded = false,
}: {
  year: number;
  fight: WaveFight;
  onDone: () => void;
  auto?: boolean;
  /** Drawn on the Space screen (250): a battle strip and the field, no takeover frame. */
  embedded?: boolean;
}) {
  const start = fight.start;
  // Click through plays it at its fastest: an unattended loop waits on it.
  const [speed, setBattleSpeed] = useState(auto ? SPEEDS[SPEEDS.length - 1] : 2);
  const [, setFrame] = useState(0);
  const [result, setResult] = useState<BattleResult | null>(null);
  const renderer = useRef(new FieldRenderer());
  const canvas = useRef<HTMLCanvasElement>(null);
  const session = useRef<BattleSession | null>(null);
  const after = useRef(0);
  const taken = useRef(false);
  const [settled, setSettled] = useState(false);
  const record = useRef(fight);
  record.current = fight;

  useEffect(() => {
    if (auto && settled) onDone();
  }, [auto, settled, onDone]);

  useEffect(() => {
    const s = engine.battleSession(BATTLE_CONFIG, start);
    session.current = s;
    const r = new FieldRenderer();
    r.hold();
    r.push(JSON.parse(s.frame()) as BattleFrame, performance.now(), 1000 / TICKS_PER_SECOND);
    renderer.current = r;
    return () => {
      s.free();
      session.current = null;
    };
  }, [start]);

  useEffect(() => {
    if (settled) return;
    const tickMs = 1000 / TICKS_PER_SECOND / speed;
    const id = window.setInterval(() => {
      const s = session.current;
      const r = renderer.current;
      if (!s) return;
      if (r.frame?.outcome && after.current++ >= AFTER_END_TICKS) {
        setSettled(true);
        return;
      }
      // A wave the engine's fight left unfinished at its tick limit ends there (252).
      const f = asRecorded(JSON.parse(s.step()) as BattleFrame, record.current);
      r.push(f, performance.now(), tickMs);
      if (f.outcome && !taken.current) {
        taken.current = true;
        setResult(JSON.parse(s.result()) as BattleResult);
      }
      setFrame((n) => n + 1);
    }, tickMs);
    return () => window.clearInterval(id);
  }, [speed, settled, start]);

  useEffect(() => {
    let raf = 0;
    const loop = () => {
      const c = canvas.current;
      const ctx = c?.getContext('2d');
      if (c && ctx) {
        const d = window.devicePixelRatio || 1;
        const w = c.clientWidth;
        const h = c.clientHeight;
        if (c.width !== Math.round(w * d) || c.height !== Math.round(h * d)) {
          c.width = Math.round(w * d);
          c.height = Math.round(h * d);
        }
        ctx.setTransform(d, 0, 0, d, 0, 0);
        const r = renderer.current;
        const now = performance.now();
        r.draw(ctx, w, h, now, { moonTurns: now / 150000, lost: r.frame?.outcome === 'lost', won: r.frame?.outcome === 'won' });
      }
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, []);

  const f = renderer.current.frame;
  if (embedded) {
    // 250: fought on the Space screen. The card column is a slim strip of battle cards
    // (our ships, theirs, the strength matchup, the waves to come); the fight takes the rest;
    // at the end a result banner with Continue.
    const alive = (human: boolean) => {
      const m = new Map<number, number>();
      for (const u of f?.units ?? []) if (DEFS[u[1]].human === human) m.set(u[1], (m.get(u[1]) ?? 0) + 1);
      return [...m.entries()].sort((a, b) => a[0] - b[0]);
    };
    const ours = alive(true);
    const theirs = alive(false);
    const total = (xs: [number, number][]) => xs.reduce((n, x) => n + x[1], 0);
    const waves = f?.waves ?? 0;
    const lost = f?.outcome === 'lost';
    const last = fight.wave >= waves && waves > 0;
    const shipsLeft = total(ours);
    // The wave's whole size from its first tick (its units enter staggered), less those destroyed.
    const swarmLeft = f ? Math.max(0, f.wave_size - f.wave_killed) : 0;
    return (
      <div class="space space-battle" data-testid="arrival-battle">
        <div class="space-strip" data-testid="battle-strip">
          <div class="space-card space-card-earth space-card-slim" data-testid="battle-ours">
            <div class="space-card-title">Our ships</div>
            <div class="space-card-big">
              {shipsLeft}
              <span class="space-card-unit"> of {start.ships.length} left</span>
            </div>
            <Bar frac={start.ships.length > 0 ? shipsLeft / start.ships.length : 0} tone="blue" />
            <div class="space-strip-types">
              {ours.map(([d, n]) => (
                <span key={d} class="space-strip-type" title={DEFS[d].does}>
                  <TypeIcon def={d} />
                  {n}
                </span>
              ))}
            </div>
          </div>
          <div class="space-card space-card-swarm space-card-slim" data-testid="battle-theirs">
            <div class="space-card-title">The swarm</div>
            <div class="space-card-big">
              {f && f.wave_size > 0 ? (
                <>
                  {swarmLeft}
                  <span class="space-card-unit"> of {f.wave_size} left</span>
                </>
              ) : (
                '…'
              )}
            </div>
            <Bar frac={f && f.wave_size > 0 ? swarmLeft / f.wave_size : 0} tone="red" />
            <div class="space-strip-types">
              {theirs.map(([d, n]) => (
                <span key={d} class="space-strip-type" title={DEFS[d].name}>
                  <TypeIcon def={d} />
                  {n}
                </span>
              ))}
            </div>
          </div>
          <div class="space-card space-card-slim" data-testid="battle-matchup">
            <div class="space-card-title">Strength</div>
            <div class="space-card-big space-matchup-slim">
              <span class="space-earth-text">{mult(start.combat_strength)}</span>
              <span class="space-vs"> vs </span>
              <span class="space-swarm-text">{mult(start.swarm_strength)}</span>
            </div>
            <div class="space-card-sentence">Our ships' hull and fire against the swarm's, from ship tech and intel.</div>
          </div>
          <div class="space-card space-card-swarm space-card-slim" data-testid="battle-waves">
            <div class="space-card-title">Waves to come</div>
            {/* Before the first frame the wave count isn't known yet. */}
            <div class="space-card-big">{waves > 0 ? Math.max(0, waves - fight.wave) : '…'}</div>
            <div class="space-card-sentence">
              {waves > 0 ? (
                <>
                  This is wave {fight.wave} of {waves}
                  {fight.wave === waves ? ': the mothership' : ''}.
                </>
              ) : (
                <>This is wave {fight.wave}.</>
              )}
            </div>
          </div>
          <div class="xv-seg" role="group" aria-label="Battle speed">
            {SPEEDS.map((n) => (
              <button type="button" key={n} data-battle-speed={n} aria-pressed={speed === n} onClick={() => setBattleSpeed(n)}>
                {n}×
              </button>
            ))}
          </div>
          <span class="muted small">
            <PanelLine id="arrival.fights_alone" />
          </span>
          {!f?.outcome && (
            <button type="button" class="primary" data-testid="arrival-continue" disabled>
              Fighting…
            </button>
          )}
        </div>
        <div class={`space-main battle-field${f?.outcome ? ` battle-${f.outcome}` : ''}`}>
          <canvas ref={canvas} data-testid="battle-canvas" />
          {f && <Arrival f={f} />}
          {f?.outcome && (
            <div class={`space-result space-result-${f.outcome}`} data-testid="battle-ending">
              <div class="space-result-head">{lost ? 'Earth falls' : last ? 'Mothership destroyed' : `Wave ${fight.wave} beaten`}</div>
              <div>
                {year} ·{' '}
                {lost
                  ? fight.outcome === 'unfinished'
                    ? `wave ${fight.wave} of ${waves}: still undecided at the battle's time limit, and Earth falls`
                    : `wave ${fight.wave} of ${waves}: the fleet is gone`
                  : `${shipsLeft} of ${start.ships.length} ships left${last ? '' : ` · wave ${fight.wave + 1} comes on the calendar`}`}
              </div>
              {result && (
                <div class="battle-ending-note" data-testid="battle-fingerprint">
                  result {result.fingerprint}
                </div>
              )}
              <button type="button" class="primary" data-testid="arrival-continue" onClick={onDone}>
                {lost ? 'Continue: the fall' : 'Continue'}
              </button>
            </div>
          )}
        </div>
      </div>
    );
  }
  return (
    <div class="takeover arrival-battle" role="dialog" aria-label="The battle at the arrival" data-testid="arrival-battle">
      <div class="takeover-head">
        <h2>
          {year}: {fight.wave === 1 ? 'the swarm arrives' : `wave ${fight.wave}`}
        </h2>
        <div class="xv-seg" role="group" aria-label="Battle speed">
          {SPEEDS.map((n) => (
            <button type="button" key={n} data-battle-speed={n} aria-pressed={speed === n} onClick={() => setBattleSpeed(n)}>
              {n}×
            </button>
          ))}
        </div>
        <span class="muted small">
          <PanelLine id="arrival.fights_alone" />
        </span>
        <button type="button" class="primary" data-testid="arrival-continue" disabled={!f?.outcome} onClick={onDone}>
          Continue
        </button>
      </div>
      <div class="battle battle-battle" data-phase="battle">
        <div class="battle-main">
          <div class={`battle-field${f?.outcome ? ` battle-${f.outcome}` : ''}`}>
            <canvas ref={canvas} data-testid="battle-canvas" />
            {f && <Arrival f={f} />}
            {f && <Ending f={f} result={result} />}
          </div>
          <div class="battle-side">{f && <Readouts f={f} start={start.ships} />}</div>
        </div>
      </div>
    </div>
  );
}
