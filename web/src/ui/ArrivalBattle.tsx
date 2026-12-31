// The battle at Act 2's arrival (216, 232; split from BattleView.tsx in 253): one wave
// replayed from the rules' own record, as a takeover (the modal layout) or embedded on the
// Space screen (250), drawn as flocks (338, `flock/`). Its readouts, banners and icons
// are BattleView.tsx's. Spec: docs/ui/battle-view.md.

import { useEffect, useRef, useState } from 'preact/hooks';
import { type BattleSummary, type SwarmView, type WaveFight } from '../engine';
import { BattleSummaryPanel } from './BattleSummary';
import { intelMult, num } from '../format';
import { DEFS, TICKS_PER_SECOND } from './battleData';
import { ColorMark } from './FleetMix';
import { Bar, PanelLine, FromIntel } from './common';
import { AFTER_END_TICKS, Arrival, Ending, Readouts, TypeIcon, replayFailed } from './BattleView';
import { tip } from './helpText';
import { WaveReplay } from './flock/wave';
import { store } from '../store';
import { World } from './flock/world';
import { fitCanvas } from './battleDraw';
import { panelText } from '../panelText';
import { DEV } from '../dev';

/** An arrival wave's place in words (there are three). */
const ordinal = (wave: number): string => panelText(wave === 1 ? 'arrival.first' : wave === 2 ? 'arrival.second' : 'arrival.third');

/** Continue's hover while the wave still plays (398). */
const EARLY_CONTINUE = () => panelText('arrival.skip');

/** The battle's Skip button and its "fights alone" line, in both layouts: a timeline's last
 * wave (the fall's fight) holds the clock, so its line says the base waits (341). */
function WatchControls({ skip, ending }: { skip: (() => void) | null; ending: boolean }) {
  return (
    <>
      {skip && (
        <button type="button" data-testid="battle-skip" onClick={skip}>
          Skip
        </button>
      )}
      <span class="muted small" data-testid="battle-fights-alone">
        <PanelLine id={ending ? 'arrival.fights_alone_fall' : 'arrival.fights_alone'} />
      </span>
    </>
  );
}

/** One wave of the battle at Act 2's arrival (216, 232): it takes over the screen the day
 * the wave was fought, joined at once. It replays the rules' own record of that wave (its
 * start: the fleet with its hulls, the swarm's strength and the seed,
 * through wasm), so it ends as the rules' did. Continue, live from the start (398), goes on: after a wave beaten, back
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
  held = false,
  ending = false,
}: {
  year: number;
  fight: WaveFight;
  onDone: () => void;
  auto?: boolean;
  /** Drawn on the Space screen (250): a battle strip and the field, no takeover frame. */
  embedded?: boolean;
  /** The wave's battle summary (273), shown once it is over. */
  summary?: BattleSummary | null;
  /** The swarm view of the battle's day: what built the fleet (the summary's lower lines). */
  behind?: SwarmView | null;
  /** A story page is over it (338): the wave waits for it, unseen fighting none. */
  held?: boolean;
  /** A timeline's last wave (a fall, or the Resonator destroyed): the clock is held. */
  ending?: boolean;
}) {
  const start = fight.start;
  const [, setFrame] = useState(0);
  const canvas = useRef<HTMLCanvasElement>(null);
  const replay = useRef<WaveReplay | null>(null);
  const world = useRef(new World());
  const [settled, setSettled] = useState(false);
  /** Why the wave can't replay (`replayFailed`), or null. */
  const [failed, setFailed] = useState<string | null>(null);
  const holding = useRef(held);
  holding.current = held;

  useEffect(() => {
    if (auto && settled) onDone();
  }, [auto, settled, onDone]);

  useEffect(() => {
    let r: WaveReplay;
    try {
      r = new WaveReplay(fight, AFTER_END_TICKS);
    } catch (e) {
      // A wasm that refuses the battle config (stale): no replay, but Continue goes on.
      setFailed(replayFailed(e));
      setSettled(true);
      return;
    }
    replay.current = r;
    // The follow camera (Matt, Dec 12; 339): `World.draw` frames Earth and every craft, eased.
    // Craft at their own size: drawn in screen pixels, no zoom shrinks them.
    const w = new World();
    w.update(r.units(), [], [], 0, false);
    world.current = w;
    // Click through doesn't watch: the wave goes straight to its ending.
    if (auto) skipTo(r, w);
    setFrame((n) => n + 1);
    return () => {
      r.free();
      replay.current = null;
    };
    // The record is the wave's: a new one remounts (keyed by wave and day).
  }, [start]);

  useEffect(() => {
    let raf = 0;
    let last = performance.now();
    let shown = -1;
    const loop = (now: number) => {
      // The next frame first: a throw in this one can't stop the loop.
      raf = requestAnimationFrame(loop);
      // 612 (Matt): sim seconds a real second, by the speed bar: 1, 3, or 0, which stands the
      // fight still (drawn, not played).
      const speed = store.battleSpeed;
      const dt = Math.min(0.1, Math.max(0, (now - last) / 1000)) * speed;
      last = now;
      const r = replay.current;
      const w = world.current;
      if (!r || holding.current) return;
      if (!r.done) {
        const { shots, deaths } = r.advance(dt);
        w.lost = r.frame.outcome === 'lost';
        w.update(r.units(), shots, deaths, dt, true);
      } else w.update(r.units(), [], [], dt, true);
      if (r.frame.tick !== shown) {
        shown = r.frame.tick;
        setFrame((n) => n + 1);
      }
      if (r.done) setSettled(true);
      const c = canvas.current;
      const ctx = c?.getContext('2d');
      if (c && ctx) {
        const [cw, ch] = fitCanvas(c, ctx);
        if (cw > 1 && ch > 1) w.draw(ctx, cw, ch, speed);
      }
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, []);

  const skip = () => {
    const r = replay.current;
    if (!r) return;
    skipTo(r, world.current);
    setFrame((n) => n + 1);
  };
  const result = replay.current?.result ?? null;
  const f = replay.current?.frame ?? null;
  // 398 (Matt, 322's deferred row): Continue from the start. Pressed before the end it skips
  // to the result, then goes on as a Continue after the replay does: the engine already holds
  // the wave's result (the replay is display), so it lands in the same place.
  const goOn = () => {
    if (!f?.outcome) skip();
    onDone();
  };
  if (failed !== null) {
    // No replay (`replayFailed`): the wave is the rules' all the same, so Continue goes on.
    return (
      <div class={embedded ? 'space space-battle' : 'takeover arrival-battle'} role={embedded ? undefined : 'dialog'} aria-label={panelText('arrival.title')} data-testid="arrival-battle">
        <div class={embedded ? 'space-strip' : 'takeover-head'}>
          <span class="muted small" data-testid="battle-failed">
            <PanelLine id="arrival.no_replay" vars={{ year, wave: fight.wave, why: failed }} />
          </span>
          <button type="button" class="primary" data-testid="arrival-continue" onClick={onDone}>
            Continue
          </button>
        </div>
      </div>
    );
  }
  if (embedded) {
    // 250: fought on the Space screen. The card column is a slim strip of battle cards
    // (Earth's fleet, the swarm, the strength matchup, the waves to come); the fight takes the rest;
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
    // The group on the field, or the last one there while the next is on its way (612).
    const group = summary?.swarm.groups[Math.min(f?.group ?? 0, summary.swarm.groups.length - 1)];
    // An endless wave cleared, its next coming (timeline 1): the field is empty a while. Not
    // the opening's lead-in, before any wave came (341: it read "0 s" at every
    // wave's start, and all the while a story page held it).
    const regroup = f && !f.outcome && f.cleared && f.wave_size > 0 && f.next_wave_at !== null ? Math.max(0, (f.next_wave_at - f.tick) / TICKS_PER_SECOND) : null;
    return (
      <div class="space space-battle" data-testid="arrival-battle">
        <div class="space-strip" data-testid="battle-strip">
          <div class="space-card space-card-earth space-card-slim" data-testid="battle-ours">
            <div class="space-card-title"><PanelLine id="arrival.our_ships" /></div>
            <div class="space-card-big">
              {shipsLeft}
              <span class="space-card-unit">{' '}<PanelLine id="arrival.of_left" vars={{ count: start.ships.length }} /></span>
            </div>
            <Bar frac={start.ships.length > 0 ? shipsLeft / start.ships.length : 0} tone="blue" />
            <div class="space-strip-types">
              {ours.map(([d, n]) => (
                <span key={d} class="space-strip-type" {...tip(`${DEFS[d].name}: ${DEFS[d].does}`)}>
                  <TypeIcon def={d} />
                  {n}
                  {DEFS[d].color && <ColorMark id={DEFS[d].color} size={12} />}
                </span>
              ))}
            </div>
          </div>
          <div class="space-card space-card-swarm space-card-slim" data-testid="battle-theirs">
            <div class="space-card-title"><PanelLine id="arrival.the_swarm" /></div>
            <div class="space-card-big">
              {regroup !== null ? (
                <span class="space-card-unit" data-testid="battle-regroup">
                  <PanelLine id="arrival.regroup" vars={{ seconds: regroup.toFixed(0) }} />
                </span>
              ) : f && f.wave_size > 0 ? (
                <>
                  {swarmLeft}
                  <span class="space-card-unit">{' '}<PanelLine id="arrival.of_left" vars={{ count: f.wave_size }} /></span>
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
                  {DEFS[d].color && <ColorMark id={DEFS[d].color} size={12} />}
                </span>
              ))}
            </div>
          </div>
          {/* 344 (Matt): each side's combined strength as the wave began, and in timeline 1's second wave
              each group's as it arrives (612), never that more will come; gone once the summary itself shows them (528). */}
          {!(f?.outcome && summary) && (
            <div class="space-card space-card-slim" data-testid="battle-matchup">
              <div class="space-card-title">Strength</div>
              {summary && (
                <>
                  <div class="space-card-big space-matchup-slim">
                    <span class="space-earth-text">{num(summary.earth.total)}</span>
                    <span class="space-vs"> vs </span>
                    <span class="space-swarm-text" data-testid="battle-swarm-strength">{num(group?.points ?? summary.swarm.wave_total)}</span>
                  </div>
                  <div class="space-swarm-text">
                    {group && f && f.group > 0 ? (
                      <span class="from-intel" data-testid="battle-stronger">{panelText('arrival.stronger', { base: num(summary.swarm.wave_total), mult: intelMult(group.times) })}</span>
                    ) : (
                      <FromIntel base={summary.swarm.rows.find((x) => x.key === 'wave')?.points ?? 0} mult={summary.swarm.swarm_strength} />
                    )}
                  </div>
                  <div class="space-card-sentence"><PanelLine id={f && f.group > 0 ? 'arrival.strength_group' : 'arrival.strength'} /></div>
                </>
              )}
            </div>
          )}
          <div class="space-card space-card-swarm space-card-slim" data-testid="battle-waves">
            <div class="space-card-title"><PanelLine id="arrival.waves_to_come" /></div>
            {/* Before the first frame the wave count isn't known yet. */}
            <div class="space-card-big">{waves > 0 ? Math.max(0, waves - fight.wave) : '…'}</div>
            <div class="space-card-sentence">
              {lost ? (
                <><PanelLine id="arrival.fell_on" vars={{ wave: fight.wave, of: waves > 0 ? ` ${panelText('arrival.of_waves', { waves })}` : '' }} /></>
              ) : waves > 0 ? (
                <><PanelLine id="arrival.this_wave_of" vars={{ wave: fight.wave, waves, resonator: fight.wave === waves ? panelText('arrival.the_resonator') : '' }} /></>
              ) : (
                <><PanelLine id="arrival.this_wave" vars={{ wave: fight.wave }} /></>
              )}
            </div>
          </div>
          <WatchControls skip={f?.outcome ? null : skip} ending={ending} />
          {!f?.outcome && (
            <button type="button" class="primary" data-testid="arrival-continue" {...tip(EARLY_CONTINUE())} onClick={goOn}>
              Continue
            </button>
          )}
        </div>
        <div class={`space-main battle-field${f?.outcome ? ` battle-${f.outcome}` : ''}`}>
          <canvas ref={canvas} data-testid="battle-canvas" />
          {f && <Arrival f={f} />}
          {f?.outcome && (
            <div class={`space-result space-result-${f.outcome}`} data-testid="battle-ending">
              <div class="space-result-head">{lost ? panelText('arrival.earth_falls') : last ? panelText('arrival.resonator_destroyed') : panelText('arrival.wave_beaten', { wave: fight.wave })}</div>
              <div>
                {year} ·{' '}
                {lost
                  ? panelText(start.ships.length > 0 ? 'arrival.fleet_gone' : 'arrival.no_ships', { wave: ordinal(fight.wave) })
                  : panelText('arrival.ships_left', { left: shipsLeft, ships: start.ships.length, next: last ? '' : ` ${panelText('arrival.next_wave', { wave: fight.wave + 1 })}` })}
              </div>
              {DEV && result && (
                <div class="battle-ending-note" data-testid="battle-fingerprint">
                  result {result.fingerprint}
                </div>
              )}
              {summary && <BattleSummaryPanel s={summary} behind={behind} />}
              <button type="button" class="primary" data-testid="arrival-continue" onClick={onDone}>
                Continue
              </button>
            </div>
          )}
        </div>
      </div>
    );
  }
  return (
    <div class="takeover arrival-battle" role="dialog" aria-label={panelText('arrival.title')} data-testid="arrival-battle">
      <div class="takeover-head">
        <h2>
          {year}: {fight.wave === 1 ? panelText('arrival.arrives') : panelText('arrival.wave_title', { wave: fight.wave })}
        </h2>
        <WatchControls skip={f?.outcome ? null : skip} ending={ending} />
        <button type="button" class="primary" data-testid="arrival-continue" {...(f?.outcome ? {} : tip(EARLY_CONTINUE()))} onClick={goOn}>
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

/** Skip: the wave played to its outcome at once; the picture starts again from its ending
 * (the survivors, the fall or the scatter still to play). */
function skipTo(r: WaveReplay, w: World): void {
  r.skip();
  w.reset();
  w.lost = r.frame.outcome === 'lost';
  w.update(r.units(), [], [], 0, false);
}
