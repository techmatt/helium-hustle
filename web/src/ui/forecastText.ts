// How the Retirement page's boredom forecast (643) words its distance and lays out its axes: pure
// helpers of RetireForecast.tsx, tested by scripts/unit/forecastText.mjs. The forecast itself is the
// engine's (`View.boredom.forecast`).

const count = (n: number, unit: string): string => `${n} ${unit}${n === 1 ? '' : 's'}`;

/** A distance as its length allows: days under two months, then months, from a year on years and
 * months ("45 days", "7 months", "1 year, 4 months", "2 years"). */
export function roughTime(days: number, daysPerYear: number): string {
  const month = daysPerYear / 12;
  if (days < 2 * month) return count(Math.max(1, Math.round(days)), 'day');
  const months = Math.round(days / month);
  const [years, rest] = [Math.floor(months / 12), months % 12];
  if (years === 0) return count(rest, 'month');
  return rest === 0 ? count(years, 'year') : `${count(years, 'year')}, ${count(rest, 'month')}`;
}

/** The end shown: the run it is for, its run day, and the run day it was last shown on. */
export type HeldEnd = { run: string; day: number; on: number };

/** The run day to show as the end on day `today`, the engine's being `end`: the one shown so far until
 * the engine's is half a month away, less as the end nears (a twelfth of what is left, a day at least), so
 * the days shown at last are never far off. A program that dreams every few days moves `end` a little each
 * day; the text then counts down with the days and never flickers. An earlier day than the last shown is
 * another game, or a checkpoint: it starts afresh. */
export function heldEnd(held: HeldEnd | null, run: string, end: number, today: number, daysPerYear: number): HeldEnd {
  const slack = Math.max(1, Math.min(daysPerYear / 24, (end - today) / 12));
  const keep = held && held.run === run && held.on <= today && held.day > today && Math.abs(held.day - end) <= slack;
  return { run, day: keep ? held.day : end, on: today };
}

/** Round axis ticks from `from` to `to`, about `n` of them (1, 2 or 5 times a power of ten apart), whole. */
export function axisTicks(from: number, to: number, n: number): number[] {
  const raw = Math.max(1, (to - from) / Math.max(1, n));
  const power = 10 ** Math.floor(Math.log10(raw));
  const step = ([1, 2, 5, 10].find((k) => k * power >= raw - 1e-9) ?? 10) * power;
  const out: number[] = [];
  for (let t = Math.ceil(from / step) * step; t <= to; t += step) out.push(t);
  return out;
}
