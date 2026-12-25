// The speculators and the demand they cut, in words (483, docs/rules/speculators.md and
// demand.md): their card's sentences, a market's demand hover and their Recent Activity line.
// Every number is the view's, only formatted here. Pure, for Node.

import type { CrowdView, Fx, MarketView, SpeculatorsView, WaveView } from '../engine';
import { num, small } from '../format.ts';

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
  if (Number(c.speculators) <= 0) return `No speculators are on ${good}.`;
  const who = speculators(c.speculators);
  if (Number(c.taken) <= 0) return `${who} ${who.endsWith('s') ? 'are' : 'is'} on ${good}, without lowering its price today.`;
  return `${who} ${who.endsWith('s') ? 'cut' : 'cuts'} the price of ${good} by ${percent(c.taken)}.`;
}

/** The next wave's size as it stands today and what it comes from (Threat Forecasting): only this
 * run's credits count, so a run of `day` days younger than that says so (493). */
export function waveText(w: WaveView, daysPerYear: number, day: number): string {
  const years = num(w.credit_days / daysPerYear);
  const since = day < w.credit_days ? 'so far this run' : `in the past ${years === '1' ? 'year' : `${years} years`}`;
  const from = `from the ${num(w.credits)} credits you earned ${since}`;
  const talents = Number(w.mult) < 1 ? ` Your talents make it ${percent(1 - Number(w.mult))} smaller.` : '';
  if (w.lands) return `Today it would bring ${speculators(w.size)}, ${from}.${talents}`;
  return `Today it would be too small to land: ${speculators(w.size)}, ${from}. A wave needs at least ${w.min}.${talents}`;
}

/** How the speculators on every market leave: their daily share and the working engines'. */
export function leaveText(s: SpeculatorsView): string {
  const engines = Number(s.removed) > 0 ? ` Your working Arbitrage Engines remove ${num(s.removed, 3)} more from each market a day.` : '';
  return `${percent(s.leave)} of the speculators on each market leave every day.${engines}`;
}

/** What a Promote removes with the Rhetoric talent, as a counter. */
export function promoteText(s: SpeculatorsView): string {
  return `Each time you promote a good, ${num(s.promote_removed, 3)} speculators leave its market.`;
}

/** A market's demand as a program reads it: floored, so 59.96% never shows 60%, to one decimal
 * as an `if` line's hover shows it (493). */
export function demandPercent(demand: Fx): string {
  return `${num(Math.floor(Number(demand) * 1000 + 1e-6) / 10, 1)}%`;
}

/** A factor of a good's pay in the Launch Pads table's hovers (489): "×0.714". */
export function timesText(x: Fx): string {
  return `×${num(x, 3)}`;
}

/** A demand as a factor of the pay: "84.25%". */
export function sharePercentText(x: Fx): string {
  return `${num(Number(x) * 100, 2)}%`;
}

/** The Markets table's cells (495, Matt: fewer digits than the hovers): a demand to one decimal,
 * "×47.5%"; the speculators' and bonuses' factors to two places, "×1.40". */
export function demandCell(x: Fx): string {
  return `×${num(Number(x) * 100, 1)}%`;
}
export function timesCell(x: Fx): string {
  return `×${Number(x).toFixed(2)}`;
}

/** The Speculators column's hover (489): who is on the good and what they take. */
export function keptTip(m: MarketView): string {
  return crowdText(m.name, { good: m.good, speculators: m.speculators ?? '0', taken: String(1 - Number(m.pay.kept)) });
}

/** The Bonuses column's hover (489): each bonus by its source, then all of them together. */
export function bonusTip(m: MarketView): string {
  return [...m.pay.bonuses.map((f) => `${f.divide ? '÷' : '×'} ${num(f.value, 3)} (${f.label})`), `= ${timesText(m.pay.bonus)}`].join('\n');
}

/** A market's demand hover: the parts that make it, in the formula's order, then (with some
 * speculators on the good) the demand left, which a program's "demand" reads (`reads`: Conditional
 * Logic is owned), then what moves the level (`promotes`: Promote is unlocked). Nothing before Market Awareness. */
export function demandTip(m: MarketView, promotes: boolean, reads: boolean): string | undefined {
  const p = m.parts;
  const clean = m.pay.demand;
  if (!p || m.demand === null || clean === null) return undefined;
  const bound = (x: Fx) => (Number(x) <= Number(p.min) ? ' (demand never falls lower)' : Number(x) >= Number(p.max) ? ' (demand never rises higher)' : '');
  return [
    `Demand level ${num(Number(p.level) * 100)}%`,
    `× ${Number(p.swing).toFixed(2)} (market swing)`,
    `= ${sharePercentText(clean)}${bound(clean)}`,
    ...(m.speculators !== null && Number(m.speculators) > 0
      ? [`With the ${speculators(m.speculators)} on it, ${reads ? 'programs read a demand of' : 'demand is'} ${demandPercent(m.demand)}${bound(m.demand)}.`]
      : []),
    `Each launch lowers the level${promotes ? ', and each Promote raises it' : ''}.`,
    'Every day the level drifts back toward its usual value.',
  ].join('\n');
}

/** Recent Activity's line for a wave, up to the name of the good hit most. */
export function waveLine(size: Fx, most: Fx): string {
  return `A wave of ${num(size, 0)} speculators arrived, ${num(most, 0)} of them on`;
}
