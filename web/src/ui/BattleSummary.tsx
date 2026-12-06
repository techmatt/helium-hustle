// The battle summary after an arrival wave (273): each side's combined strength as the
// wave began, the multipliers behind it and, for a loss, the likely cause. The engine
// computes every number (hh-core `view::battle_summary`); this only words them. The lines
// on what built the fleet come from the swarm view of the battle's day (`behind`): the live
// one after a wave beaten, the fallen timeline's last day behind a fall.
// Spec: docs/ui/battle.md, *The battle summary*.

import type { BattleSummary, Fx, Part, SwarmView, WaveFight } from '../engine';
import { mult, num } from '../format';
import type { Store } from '../store';
import { DEFS } from './battleData';

const same = (x: BattleSummary, f: WaveFight) => x.wave === f.wave && x.day === f.day;

/** The summary and the swarm view behind it for `fight`: a wave beaten in the live
 * timeline (the view's own), or a fall's last wave (its ended timeline's, over the fallen
 * timeline's last day kept as the backdrop). */
export function summaryFor(s: Store, fight: WaveFight): { summary: BattleSummary | null; behind: SwarmView | null } {
  const live = s.view.swarm?.battle.summaries.find((x) => same(x, fight));
  if (live && !s.fall) return { summary: live, behind: s.view.swarm ?? null };
  const ended = s.fall?.summary.battle_summaries?.find((x) => same(x, fight)) ?? null;
  return { summary: ended, behind: s.backdrop?.swarm ?? null };
}

const nameOf = (id: string): string => DEFS.find((d) => d.id === id)?.name ?? id;
const pct = (x: Fx | number): string => `${Math.round(Number(x) * 100)}%`;

function Types({ by }: { by: Record<string, number> }) {
  const parts = Object.entries(by).map(([id, n]) => `${n} ${nameOf(id)}`);
  return <div class="bsum-types">{parts.join(' · ')}</div>;
}

function Line({ label, value, sub = false }: { label: string; value: string; sub?: boolean }) {
  return (
    <div class={`bsum-line${sub ? ' bsum-sub' : ''}`}>
      <span>{label}</span>
      <span class="bsum-val">{value}</span>
    </div>
  );
}

function Parts({ parts, fmt }: { parts: Part[]; fmt: (x: Fx) => string }) {
  return (
    <>
      {parts.map((p) => (
        <Line key={p.label} label={p.label} value={fmt(p.amount)} sub />
      ))}
    </>
  );
}

/** A loss's likely cause, worded from the engine's largest gap. */
export function causeText(s: BattleSummary): string {
  const g = (k: string) => s.gaps.find((x) => x.key === k);
  switch (s.cause) {
    case 'numbers': {
      const x = g('numbers');
      return `Too few ships: before any multiplier the fleet counted ${num(x?.ours ?? 0)} against the wave's ${num(x?.theirs ?? 0)}.`;
    }
    case 'hull':
      return `Ships came in hurt: the fleet began with ${pct(s.earth.hull_share)} of its full strength after the last wave.`;
    case 'strength':
      return `Outmatched ship for ship: our combat strength ${mult(s.earth.combat_strength)} against the swarm's ${mult(s.swarm.swarm_strength)} from intel.`;
    case 'intel_units':
      return `Intel's reinforcements: ${s.swarm.extra_units} extra units the scouts' intel brought.`;
    case 'estimate':
      return 'Stronger on the estimate, yet lost: the mix, counters and reach (which the estimate leaves out) decided it.';
    default:
      return '';
  }
}

export function BattleSummaryPanel({ s, behind }: { s: BattleSummary; behind: SwarmView | null | undefined }) {
  const e = s.earth;
  const w = s.swarm;
  const lost = s.outcome !== 'won';
  return (
    <div class="bsum" data-testid="battle-summary">
      <div class="bsum-sides">
        <div class="bsum-side bsum-earth" data-testid="battle-summary-earth">
          <div class="bsum-title">Earth</div>
          <div class="bsum-big">{num(e.strength)}</div>
          <Types by={e.by_type} />
          <Line label={`${e.ships} ships, at full hull`} value={num(e.base)} />
          {Number(e.hull_share) < 1 && <Line label="Hull carried in" value={mult(e.hull_share)} />}
          <Line label="Combat strength" value={mult(e.combat_strength)} />
          {Number(e.config_strength) !== 1 && <Line label="Base" value={mult(e.config_strength)} sub />}
          <Line label="Ship tech" value={mult(e.ship_tech)} sub />
          {behind && <Parts parts={behind.ship_tech_parts} fmt={mult} />}
          {behind && (
            <>
              <div class="bsum-head">What built the fleet</div>
              <Line label="Shipyard output a year" value={num(behind.points_per_year)} />
              <Parts parts={behind.production_mult_parts} fmt={mult} />
              <Line label="Alert level" value={pct(behind.concern_fill)} />
              <Parts parts={behind.concern_parts} fmt={(x) => `+${num(x, 2)} a day`} />
            </>
          )}
        </div>
        <div class="bsum-side bsum-swarm" data-testid="battle-summary-swarm">
          <div class="bsum-title">The swarm</div>
          <div class="bsum-big">{num(w.strength)}</div>
          <Types by={w.by_type} />
          <Line label={`Wave ${s.wave}'s ${w.units - w.extra_units} units`} value={num(w.base)} />
          {w.extra_units > 0 && <Line label={`Intel's ${w.extra_units} extra units`} value={`+${num(w.extra)}`} />}
          <Line label={w.intel_rank == null ? 'Intel strength' : `Intel rank ${w.intel_rank}`} value={mult(w.swarm_strength)} />
        </div>
      </div>
      <div class="bsum-ratio">
        Strength {num(e.strength)} vs {num(w.strength)} ({mult(s.ratio)})
      </div>
      {lost && s.cause && (
        <div class="bsum-cause" data-testid="battle-summary-cause">
          <span class="bsum-cause-head">Likely cause</span> {causeText(s)}
        </div>
      )}
    </div>
  );
}
