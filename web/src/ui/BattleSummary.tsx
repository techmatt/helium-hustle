// The battle summary after an arrival wave (273): each side's combined strength as the
// wave began, the multipliers behind it and, for a loss, the likely cause. The engine
// computes every number (hh-core `view::battle_summary`); this only words them. The lines
// on what built the fleet come from the swarm view of the battle's day (`behind`): the one
// kept as a beaten wave came (`waveBehind`, 341: the calendar runs on beneath it), the
// fallen timeline's last day behind a fall.
// Spec: docs/ui/battle-summary.md.

import type { BattleSummary, Fx, Part, SwarmView, WaveFight } from '../engine';
import { alertPercent, mult, num, small } from '../format';
import type { Store } from '../store';
import { DEFS } from './battleData';
import { Term } from './HelpCard';
import type { ComponentChildren } from 'preact';

const same = (x: BattleSummary, f: WaveFight) => x.wave === f.wave && x.day === f.day;

/** The summary and the swarm view behind it for `fight`: a wave beaten in the live
 * timeline (the view's own), or a fall's last wave (its ended timeline's, over the fallen
 * timeline's last day kept as the backdrop). */
export function summaryFor(s: Store, fight: WaveFight): { summary: BattleSummary | null; behind: SwarmView | null } {
  const live = s.view.swarm?.battle.summaries.find((x) => same(x, fight));
  // The swarm view kept as the wave came (341): the calendar runs on under a beaten wave.
  if (live && !s.fall) return { summary: live, behind: (s.wave && same(live, s.wave) ? s.waveBehind : null) ?? s.view.swarm ?? null };
  const ended = s.fall?.summary.battle_summaries?.find((x) => same(x, fight)) ?? null;
  return { summary: ended, behind: s.backdrop?.swarm ?? null };
}

const nameOf = (id: string): string => DEFS.find((d) => d.id === id)?.name ?? id;
/** The hull a fleet carried in, as a percent of its full strength: floored, so a hurt fleet
 * never reads 100% (the alert level is format.ts's alertPercent, as on the Space view). */
const hullPct = (x: Fx | number): string => `${Math.floor(Number(x) * 100 + 1e-9)}%`;

function Types({ by }: { by: Record<string, number> }) {
  const parts = Object.entries(by).map(([id, n]) => `${n} ${nameOf(id)}`);
  return <div class="bsum-types">{parts.join(' · ')}</div>;
}

function Line({ label, value, sub = false }: { label: ComponentChildren; value: string; sub?: boolean }) {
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

/** The ratio and its odds (278): "ahead 1.25× — about 90%". */
export function oddsText(s: BattleSummary): string {
  const r = Number(s.ratio);
  // Rounded down to hundredths, so a shown ratio never passes the real one (Overwhelming
  // Force's 2.5 reads 2.50× only once it is earned): the Fx's millionths first, exactly.
  const hundredths = Math.floor(Math.round(r * 1e6) / 1e4);
  const side = hundredths === 100 ? 'even' : r > 1 ? 'ahead' : 'behind';
  const p = Number(s.odds) * 100;
  const odds = p < 5 ? 'under 5%' : p > 95 ? 'over 95%' : `about ${Math.round(p / 5) * 5}%`;
  return `${side} ${(hundredths / 100).toFixed(2)}× — ${odds}`;
}

/** After a loss, what to build (278), from the engine's lever. */
export function buildText(s: BattleSummary): string {
  const l = s.levers.find((x) => x.key === s.build);
  if (!l) return '';
  switch (l.key) {
    case 'alert_level': {
      // 329: a sliver of a level read "up to ×12195.1 as fast"; past ×100, "over ×100".
      const times = Number(l.most) / Number(l.now);
      return Number(l.now) > 0
        ? `Raise the alert level: it stood at ${alertPercent(l.now)} on the battle's day, and a full alert runs the shipyards ${times > 100 ? `over ${mult(100)}` : `up to ${mult(Math.round(times * 10) / 10)}`} as fast.`
        : 'Raise the alert level: the shipyards stood idle (alert level 0%), so no ship was built for this wave.';
    }
    case 'shipyard_output':
      return `Build up shipyard output (Industry track, Total Mobilization, shipments): its multiplier was ${mult(l.now)}, and this timeline could reach ${mult(l.most)}.`;
    case 'ship_tech':
      return `Raise ship tech (the Aerospace track): ${mult(l.now)} now, and this timeline could reach ${mult(l.most)}.`;
    default:
      return '';
  }
}

/** A loss's likely cause, worded from the engine's largest gap. */
/** A strength estimate as shown (281, 355: wave 1 at intel rank 0 reads 100): whole. */
const est = (x: Fx | number) => num(x, 0);

export function causeText(s: BattleSummary): string {
  const g = (k: string) => s.gaps.find((x) => x.key === k);
  switch (s.cause) {
    case 'numbers': {
      const x = g('numbers');
      return `Too few ships: before ship tech and intel the fleet counted ${est(x?.ours ?? 0)} against the wave's ${est(x?.theirs ?? 0)}.`;
    }
    case 'hull':
      return `Ships came in hurt: the fleet began with ${hullPct(s.earth.hull_share)} of its full strength after the last wave.`;
    case 'strength':
      return `Outmatched ship for ship: our combat strength ${mult(s.earth.combat_strength)} against the swarm's ${mult(s.swarm.swarm_strength)} from intel.`;
    case 'intel_units':
      return `Intel's reinforcements: ${s.swarm.extra_units} extra ${s.swarm.extra_units === 1 ? 'unit' : 'units'} the scouts' intel brought.`;
    case 'estimate':
      return "Ahead on the estimate, yet lost: the odds left that chance, and a mix's counters and reach can swing a fight past the average worth the estimate gives each type.";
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
          <div class="bsum-big">{est(e.strength)}</div>
          <Types by={e.by_type} />
          <Line label={`${e.ships} ${e.ships === 1 ? 'ship' : 'ships'}, at full hull`} value={est(e.base)} />
          {Number(e.hull_share) < 1 && <Line label="Hull carried in" value={hullPct(e.hull_share)} />}
          <Line label="Combat strength" value={mult(e.combat_strength)} />
          {Number(e.config_strength) !== 1 && <Line label="Base" value={mult(e.config_strength)} sub />}
          <Line label="Ship tech" value={mult(e.ship_tech)} sub />
          {behind && <Parts parts={behind.ship_tech_parts} fmt={mult} />}
          {behind && (
            <>
              <div class="bsum-head">What built the fleet</div>
              {/* Full output (280): Space's Shipyard output card headlines it after the alert level. */}
              <Line label="Full shipyard output a year" value={num(behind.points_per_year, 0)} />
              <Parts parts={behind.production_mult_parts} fmt={mult} />
              {/* Its parts are in the bar's own units (280: "+10 a day" read as points of the %). */}
              <Line label={<Term id="alert" />} value={`${alertPercent(behind.concern_fill)} · ${num(behind.concern, 0)} of ${num(behind.concern_max, 0)}`} />
              {/* As the Space view's alert breakdown shows them. */}
              <Parts parts={behind.concern_parts} fmt={(x) => `+${small(x, 1)} a day`} />
            </>
          )}
        </div>
        <div class="bsum-side bsum-swarm" data-testid="battle-summary-swarm">
          <div class="bsum-title">The swarm</div>
          <div class="bsum-big">{est(w.strength)}</div>
          <Types by={w.by_type} />
          <Line label={`Wave ${s.wave}'s ${w.units - w.extra_units} ${w.units - w.extra_units === 1 ? 'unit' : 'units'}`} value={est(w.base)} />
          {Number(w.threat) !== 1 && <Line label="Wave strength (threat)" value={mult(w.threat)} sub />}
          {Number(w.scale ?? 1) !== 1 && <Line label="The swarm's own strength" value={mult(w.scale)} sub />}
          {w.extra_units > 0 && <Line label={`Intel's ${w.extra_units} extra ${w.extra_units === 1 ? 'unit' : 'units'}`} value={`+${est(w.extra)}`} />}
          <Line label={w.intel_rank == null ? 'Intel strength' : `Intel rank ${w.intel_rank}`} value={mult(w.swarm_strength)} />
        </div>
      </div>
      <div class="bsum-ratio">
        Strength {est(e.strength)} vs {est(w.strength)}:{' '}
        <span data-testid="battle-summary-odds">{oddsText(s)}</span>
      </div>
      {lost && s.cause && (
        <div class="bsum-cause" data-testid="battle-summary-cause">
          <span class="bsum-cause-head">Likely cause</span> {causeText(s)}
          {s.build && (
            <div class="bsum-build" data-testid="battle-summary-build">
              {buildText(s)}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
