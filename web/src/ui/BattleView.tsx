// The space battle's shared pieces, used by the arrival's replay (`ArrivalBattle`,
// ArrivalBattle.tsx): a wave's banner, the ending, the side readouts, a type's icon, and the
// notice when the wasm can't replay a battle. Every frame and result is hh-core's (`battle`,
// through wasm): these only show them and hold no rules. Spec: docs/ui/battle-view.md.

import { useEffect, useRef } from 'preact/hooks';
import { setNotice } from '../store';
import type { BattleFrame, BattleResult } from '../engine';
import { DEFS, SHIP_IDS, TICKS_PER_SECOND, defIndex } from './battleData';
import { drawIcon } from './battleDraw';

/** Ticks the view keeps playing after the end (the fall, or the scatter). */
export const AFTER_END_TICKS = 70;

/** Says why a battle can't play here and returns it: the wasm refused the battle config
 * (configs/battle.json is always this build's, and its structs refuse a field a stale wasm
 * doesn't know). The game itself plays on (the arrival's replay shows nothing). */
export function replayFailed(e: unknown): string {
  const text = `The battle can't replay on this build (${String(e)}): the wasm is likely stale; rebuild it (npm run wasm).`;
  setNotice(text);
  return text;
}

/** A ship type's silhouette, drawn on a small canvas. */
export function TypeIcon({ def }: { def: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    if (ref.current) drawIcon(ref.current, def);
  }, [def]);
  return <canvas ref={ref} class="battle-icon" aria-hidden="true" />;
}

/** A wave's size, as a banner, for its first couple of seconds. */
export function Arrival({ f }: { f: BattleFrame }) {
  if (f.outcome || f.wave === 0 || f.tick - f.wave_arrived_at > 2.5 * TICKS_PER_SECOND) return null;
  const ms = f.wave === f.waves;
  return (
    <div class={`battle-arrival${ms ? ' battle-arrival-ms' : ''}`} data-testid="battle-arrival">
      <div class="battle-arrival-head">{ms ? 'The Resonator' : `Wave ${f.wave}`}</div>
      <div>{f.wave_size} incoming</div>
    </div>
  );
}

export function Ending({ f, result }: { f: BattleFrame; result: BattleResult | null }) {
  if (!f.outcome) return null;
  const pct = f.wave_size > 0 ? Math.round((f.wave_killed / f.wave_size) * 100) : 0;
  const s = ((f.ended_at ?? f.tick) / TICKS_PER_SECOND).toFixed(0);
  return (
    <div class={`battle-ending battle-ending-${f.outcome}`} data-testid="battle-ending">
      {f.outcome === 'lost' ? (
        <>
          <div class="battle-ending-head">Earth falls</div>
          <div>{f.wave === 0 && f.ships_start === 0 ? 'No fleet: nothing met the first wave' : `Wave ${Math.max(f.wave, 1)} of ${f.waves} · ${pct}% of it destroyed · ${s} s`}</div>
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
          <div class="battle-ending-head">Resonator destroyed</div>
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

export function Readouts({ f, start }: { f: BattleFrame; start: string[] }) {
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
        {f.wave === f.waves && <span class="battle-ms-tag">Resonator</span>}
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
