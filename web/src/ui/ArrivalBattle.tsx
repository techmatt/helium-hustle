// The battle at Act 2's arrival (216, 232; split from BattleView.tsx in 253): one wave
// replayed from the rules' own record, as a takeover (the modal layout) or embedded on the
// Space screen (250). It shares the mock's readouts, banners and icons (BattleView.tsx).
// Spec: docs/ui/battle.md.

import { useEffect, useRef, useState } from 'preact/hooks';
import { engine, type BattleFrame, type BattleResult, type BattleSummary, type SwarmView, type WaveFight } from '../engine';
import { BattleSummaryPanel } from './BattleSummary';
import { asRecorded } from './battleReplay';
import type { BattleSession } from '../wasm/hh_wasm.js';
import { mult } from '../format';
import { BATTLE_CONFIG, DEFS, TICKS_PER_SECOND } from './battleData';
import { FieldRenderer } from './battleDraw';
import { Bar, PanelLine } from './common';
import { AFTER_END_TICKS, Arrival, Ending, Readouts, SPEEDS, TypeIcon } from './BattleView';
import { tip } from './helpText';

/** The battle's speed buttons and its "fights alone" line, in both layouts. */
function SpeedControls({ speed, set }: { speed: number; set: (n: number) => void }) {
  return (
    <>
      <div class="xv-seg" role="group" aria-label="Battle speed">
        {SPEEDS.map((n) => (
          <button type="button" key={n} data-battle-speed={n} aria-pressed={speed === n} onClick={() => set(n)}>
            {n}×
          </button>
        ))}
      </div>
      <span class="muted small">
        <PanelLine id="arrival.fights_alone" />
      </span>
    </>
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
  summary = null,
  behind = null,
}: {
  year: number;
  fight: WaveFight;
  onDone: () => void;
  auto?: boolean;
  /** Drawn on the Space screen (250): a battle strip and the field, no takeover frame. */
  embedded?: boolean;
  /** The wave's battle summary (273), shown once it is over; none for a fall saved before it. */
  summary?: BattleSummary | null;
  /** The swarm view of the battle's day: what built the fleet (the summary's lower lines). */
  behind?: SwarmView | null;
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
    // An endless wave cleared, its next coming (timeline 1): the field is empty a while.
    const regroup = f && !f.outcome && f.cleared && f.next_wave_at !== null ? Math.max(0, (f.next_wave_at - f.tick) / TICKS_PER_SECOND) : null;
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
                <span key={d} class="space-strip-type" {...tip(DEFS[d].does)}>
                  <TypeIcon def={d} />
                  {n}
                </span>
              ))}
            </div>
          </div>
          <div class="space-card space-card-swarm space-card-slim" data-testid="battle-theirs">
            <div class="space-card-title">The swarm</div>
            <div class="space-card-big">
              {regroup !== null ? (
                <>
                  Regrouping
                  <span class="space-card-unit" data-testid="battle-regroup">
                    {' '}
                    · back in {regroup.toFixed(0)} s
                  </span>
                </>
              ) : f && f.wave_size > 0 ? (
                <>
                  {swarmLeft}
                  <span class="space-card-unit"> of {f.wave_size} left</span>
                </>
              ) : (
                '…'
              )}
            </div>
            <Bar frac={regroup === null && f && f.wave_size > 0 ? swarmLeft / f.wave_size : 0} tone="red" />
            <div class="space-strip-types">
              {theirs.map(([d, n]) => (
                <span key={d} class="space-strip-type" {...tip(DEFS[d].name)}>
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
            <div class="space-card-sentence">Our ships' hull and fire against the swarm's: ours with ship tech, the swarm's from its own strength and intel.</div>
          </div>
          <div class="space-card space-card-swarm space-card-slim" data-testid="battle-waves">
            <div class="space-card-title">Waves to come</div>
            {/* Before the first frame the wave count isn't known yet. */}
            <div class="space-card-big">{lost ? 0 : waves > 0 ? Math.max(0, waves - fight.wave) : '…'}</div>
            <div class="space-card-sentence">
              {lost ? (
                <>
                  Earth fell on wave {fight.wave}
                  {waves > 0 ? ` of ${waves}` : ''}.
                </>
              ) : waves > 0 ? (
                <>
                  This is wave {fight.wave} of {waves}
                  {fight.wave === waves ? ': the Resonator' : ''}.
                </>
              ) : (
                <>This is wave {fight.wave}.</>
              )}
            </div>
          </div>
          <SpeedControls speed={speed} set={setBattleSpeed} />
          {!f?.outcome && (
            <button type="button" class="primary" data-testid="arrival-continue" disabled>
              {regroup !== null ? 'Regrouping…' : 'Fighting…'}
            </button>
          )}
        </div>
        <div class={`space-main battle-field${f?.outcome ? ` battle-${f.outcome}` : ''}`}>
          <canvas ref={canvas} data-testid="battle-canvas" />
          {f && <Arrival f={f} />}
          {f?.outcome && (
            <div class={`space-result space-result-${f.outcome}`} data-testid="battle-ending">
              <div class="space-result-head">{lost ? 'Earth falls' : last ? 'Resonator destroyed' : `Wave ${fight.wave} beaten`}</div>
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
              {summary && <BattleSummaryPanel s={summary} behind={behind} />}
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
        <SpeedControls speed={speed} set={setBattleSpeed} />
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
          <div class="battle-side">
            {f && <Readouts f={f} start={start.ships} />}
            {f?.outcome && summary && <BattleSummaryPanel s={summary} behind={behind} />}
          </div>
        </div>
      </div>
    </div>
  );
}
