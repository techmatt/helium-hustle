// The speculators and the demand they cut, in words (483, docs/rules/speculators.md and
// demand.md): their card's sentences, a market's demand hover and their Recent Activity line.
// Every number is the view's, only formatted here. Pure, for Node.

import type { CrowdView, DemandChart, DemandMark, Fx, MarketView, SpeculatorsView, WaveView } from '../engine';
import { num, small } from '../format.ts';
import { panelText } from '../panelText.ts';

/** A share as a percent, never "0%" for one above 0. */
function percent(share: Fx | number): string {
  return `${small(Number(share) * 100)}%`;
}

/** "45 speculators", "1 speculator". */
function speculators(n: Fx): string {
  const shown = small(n);
  return `${shown} ${shown === '1' ? 'speculator' : 'speculators'}`;
}

/** Some speculators are on a market now. */
export function speculatorsHere(s: SpeculatorsView): boolean {
  return s.markets.some((m) => Number(m.speculators) > 0);
}

/** A market's speculators and what they do to its price; `good` is its name. */
export function crowdText(good: string, c: CrowdView): string {
  if (Number(c.speculators) <= 0) return panelText('speculators.none_on', { good });
  const who = speculators(c.speculators);
  if (Number(c.taken) <= 0) return panelText('speculators.no_cut', { speculators: who, are: who.endsWith('s') ? 'are' : 'is', good });
  return panelText('speculators.cut', { speculators: who, cut: who.endsWith('s') ? 'cut' : 'cuts', good, share: percent(c.taken) });
}

/** The next wave's size as it stands today and what it comes from (Threat Forecasting): only this
 * run's credits count, so a run of `day` days younger than that says so (493). */
export function waveText(w: WaveView, daysPerYear: number, day: number): string {
  const years = num(w.credit_days / daysPerYear);
  const since = day < w.credit_days ? panelText('speculators.so_far') : panelText('speculators.past_years', { years: years === '1' ? 'year' : `${years} years` });
  const from = panelText('speculators.wave_from', { credits: num(w.credits), since });
  const talents = Number(w.mult) < 1 ? ` ${panelText('speculators.wave_talents', { share: percent(1 - Number(w.mult)) })}` : '';
  if (w.lands) return panelText('speculators.wave_today', { size: speculators(w.size), from, talents });
  return panelText('speculators.wave_small', { size: speculators(w.size), from, min: w.min, talents });
}

/** How the speculators on every market leave: their daily share, the working engines', and the
 * last of them (548). */
export function leaveText(s: SpeculatorsView): string {
  const engines = Number(s.removed) > 0 ? ` ${panelText('speculators.engines_remove', { amount: num(s.removed, 4) })}` : '';
  return panelText('speculators.leave', { share: percent(s.leave), engines, last: panelText('speculators.last_leave', { least: speculators(s.crowd_min) }) });
}

/** What a Promote removes with the Rhetoric talent, as a counter. */
export function promoteText(s: SpeculatorsView): string {
  return panelText('speculators.promote', { amount: num(s.promote_removed, 3) });
}

/** A market's demand as a program reads it: floored, so 59.96% never shows 60%, to one decimal
 * as an `if` line's hover shows it (493). */
export function demandPercent(demand: Fx): string {
  return `${num(Math.floor(Number(demand) * 1000 + 1e-6) / 10, 1)}%`;
}

/** A factor of a good's pay in the Launch Pads table's hovers (489): "×0.714". */
function timesText(x: Fx): string {
  return `×${num(x, 3)}`;
}

/** A demand as a factor of the pay: "84.25%". */
function sharePercentText(x: Fx): string {
  return `${num(Number(x) * 100, 2)}%`;
}

/** The Markets table's demand cell (495, Matt: fewer digits than the hovers): to one decimal,
 * floored as [`demandPercent`] (516), "×47.5%". Its speculators' and bonuses' factors are `times2`. */
export function demandCell(x: Fx): string {
  return `×${demandPercent(x)}`;
}

/** The Speculators column's hover (489): who is on the good and what they take. */
export function keptTip(m: MarketView): string {
  return crowdText(m.name, { good: m.good, speculators: m.speculators ?? '0', taken: String(1 - Number(m.pay.kept)) });
}

/** The Bonuses column's hover (489): each bonus by its source, then all of them together. */
export function bonusTip(m: MarketView): string {
  return [...m.pay.bonuses.map((f) => `× ${num(f.value, 3)} (${f.label})`), `= ${timesText(m.pay.bonus)}`].join('\n');
}

/** A market's demand hover: the parts that make it, in the formula's order, then (with some
 * speculators on the good) the demand left, which a program's "demand" reads (`reads`: Conditional
 * Logic is owned), then what moves the level (`promotes`: Promote is unlocked). Nothing before Market Awareness. */
export function demandTip(m: MarketView, promotes: boolean, reads: boolean): string | undefined {
  const p = m.parts;
  const clean = m.pay.demand;
  if (!p || m.demand === null || clean === null) return undefined;
  const bound = (x: Fx) => (Number(x) <= Number(p.min) ? ` ${panelText('demand.lowest')}` : Number(x) >= Number(p.max) ? ` ${panelText('demand.highest')}` : '');
  return [
    panelText('demand.level', { level: num(Number(p.level) * 100) }),
    panelText('demand.swing', { factor: Number(p.swing).toFixed(2) }),
    `= ${sharePercentText(clean)}${bound(clean)}`,
    ...(m.speculators !== null && Number(m.speculators) > 0
      ? [panelText('demand.with_speculators', { speculators: speculators(m.speculators), reads: reads ? panelText('demand.programs_read') : panelText('demand.is'), demand: demandPercent(m.demand), bound: bound(m.demand) })]
      : []),
    panelText('demand.launch', { promote: promotes ? panelText('demand.promote') : '' }),
    panelText('demand.drifts'),
  ].join('\n');
}

/** The lowest and highest demand a chart shows (650), beside it: "34–69%", floored as [`demandPercent`] is, so
 * neither reads as a label's cutoff it never reached. */
export function chartRange(c: DemandChart): string {
  const [low, high] = [c.low, c.high].map((x) => Math.floor(Number(x.demand) * 100 + 1e-6));
  return low === high ? `${low}%` : `${low}–${high}%`;
}

/** A demand chart's hover (644): the highest and lowest of its days, and when; then (650) what its paler line
 * is, and what moves it (`promotes`: Promote is unlocked). */
export function chartText(c: DemandChart, promotes: boolean): string {
  const level = [panelText('demand.chart_level'), panelText('demand.launch', { promote: promotes ? panelText('demand.promote') : '' })].join(' ');
  return `${rangeText(c)}\n${level}`;
}

function rangeText(c: DemandChart): string {
  const n = c.values.length;
  if (n === 1) return panelText('demand.chart_starts');
  const when = (x: DemandMark) => (x.days_ago === 0 ? panelText('demand.chart_today') : panelText('demand.chart_ago', { days: x.days_ago, s: x.days_ago === 1 ? '' : 's' }));
  return panelText('demand.chart_range', { days: n, high: demandPercent(c.high.demand), high_when: when(c.high), low: demandPercent(c.low.demand), low_when: when(c.low) });
}

/** Recent Activity's line for a wave, up to the name of the good hit most. */
export function waveLine(size: Fx, most: Fx): string {
  return panelText('speculators.arrived', { size: num(size, 0), most: num(most, 0) });
}
