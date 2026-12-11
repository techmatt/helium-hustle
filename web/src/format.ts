// Number display. Every number shown is an engine value; these only format it.

import type { CommandView, Fx } from './engine';
// With its extension: Node runs this file directly in the unit checks.
import { panelEntries } from './ui/resourceOrder.ts';

const SUFFIXES: [number, string][] = [
  [1e12, 'T'],
  [1e9, 'B'],
  [1e6, 'M'],
  [1e3, 'K'],
];

/** `toLocaleString('en-US')`'s format, made once: that call builds a formatter each
 * time, and was the page's costliest function at 200x (094). */
const WHOLE = new Intl.NumberFormat('en-US');

/** A display number: K/M/B/T past 10,000; whole numbers plain; else up to `digits` decimals. */
export function num(x: Fx | number, digits = 1): string {
  const n = typeof x === 'number' ? x : Number(x);
  if (!Number.isFinite(n)) return '∞';
  // Fx::MAX: a price past the number range.
  if (Math.abs(n) >= 9e12) return '∞';
  const a = Math.abs(n);
  // From 100 up, whole numbers: rounded first, so 9,999.6 is 10K and 1,234.5 is 1,235.
  const r = a >= 100 ? Math.round(n) : n;
  if (Math.abs(r) >= 10_000) {
    // The suffix from the rounded mantissa: 999,600 is 1M, not 1000K.
    for (let i = SUFFIXES.length - 1; i >= 0; i--) {
      const [v, s] = SUFFIXES[i];
      const m = a / v;
      const shown = Number(m.toFixed(m >= 100 ? 0 : m >= 10 ? 1 : 2));
      if (shown < 1000 || i === 0) return `${n < 0 ? '-' : ''}${trim(String(shown))}${s}`;
    }
  }
  if (Number.isInteger(r)) return WHOLE.format(r);
  return trim(n.toFixed(digits));
}

/** A stretch of calendar days in words: "1 day", "140 days" under a year, then years to one
 * decimal ("2.3 years"); never "0.0 years" or "1 years" (227). Display only: the engine's
 * year length is passed in. */
export function span(days: number, daysPerYear: number): string {
  const d = Math.max(0, Math.round(days));
  if (d < daysPerYear) return `${d} day${d === 1 ? '' : 's'}`;
  return `${(d / daysPerYear).toFixed(1)} years`;
}

/** `num`, but a positive figure too small to show reads "<0.1" (at 1 digit), never "0":
 * a speculator pool of 0.04 still takes some demand, and an arrival odds of
 * 0.03% still says one may come (165). Under 10, `digits` places; from 10 up, whole. */
export function small(x: Fx | number, digits = 1): string {
  const n = typeof x === 'number' ? x : Number(x);
  const s = num(n, n < 10 ? digits : 0);
  return n > 0 && s === '0' ? `<${(10 ** -digits).toFixed(digits)}` : s;
}

/** A stock on hand: `num`'s format, rounded down to what it shows under 10,000, so a stock
 * never reads as more than is held there. Prices are whole units, shown exactly under 10,000:
 * 5.96 titanium read "6" beside a Solar Panel's price of 6, short of titanium (138). From
 * 10,000 up, stocks and prices both abbreviate (K/M/B/T), so the stock rounds as the price
 * does (`num`): one rounding keeps an affordable stock from reading under its price. */
export function held(x: Fx | number, digits = 1): string {
  const n = typeof x === 'number' ? x : Number(x);
  if (!Number.isFinite(n) || Math.abs(n) >= 10_000) return num(n, digits);
  // The shown precision: `digits` decimals under 100, whole numbers to 10,000.
  const step = Math.abs(n) < 100 ? 10 ** -digits : 1;
  // A hair's tolerance, so 0.3 held stays 0.3 through the division's float error.
  return num(Math.floor(n / step + 1e-9) * step, digits);
}

/** A signed figure (an ideology score or rank) with a minus sign (U+2212), none when it
 * shows as 0: −12.5, 3, 0 for −0.01 (134: "−0", and "-2" beside "−124"). */
export function signed(x: Fx | number, digits = 1): string {
  const n = Number(x);
  const s = num(Math.abs(n), digits);
  return n < 0 && s !== '0' ? `−${s}` : s;
}

function trim(s: string): string {
  return s.includes('.') ? s.replace(/\.?0+$/, '') : s;
}

/** A signed rate: "+5/day", "−2.5/day". */
export function perDay(x: Fx | number, digits = 1): string {
  const n = typeof x === 'number' ? x : Number(x);
  const shown = num(Math.abs(n), digits);
  if (shown === '0') return '0/day';
  return `${n < 0 ? '−' : '+'}${shown}/day`;
}

/** The alert level's fill as a percent to one place, a trailing .0 dropped ("37.5%",
 * "40%"): the shipyards' output is the exact fill, so a whole-percent figure didn't
 * multiply out (Space view). */
export function alertPercent(fill: Fx | number): string {
  return `${num(Number(fill) * 100, 1)}%`;
}

/** Boredom's amount, the one format everywhere it shows (the Resources panel, the status
 * bar, the takeover strip): `num`'s, so the panel and the bar never disagree. */
export function boredomAmount(x: Fx | number): string {
  return num(x);
}

/** Boredom's rate, the one format everywhere it shows: two decimals (its growth is small;
 * at one, +0.01/day read "0/day"). */
export function boredomRate(x: Fx | number): string {
  return perDay(x, 2);
}

/** An event's mechanics text (`effect`) with its `{rate}` filled as the Stats panel shows
 * boredom growth. */
export function fillRate(text: string, rate?: Fx | null): string {
  return rate == null ? text : text.replaceAll('{rate}', boredomRate(rate));
}

/** A multiplier: "×1.05". */
export function mult(x: Fx | number): string {
  const n = typeof x === 'number' ? x : Number(x);
  return `×${trim(n.toFixed(3))}`;
}

/** A value's change from an earlier one, rounded to `places` (the row's display precision:
 * credits 0, multipliers 2); null when unknown or when it rounds to zero, so a change too
 * small to read is neither shown nor colored. */
export function delta(now: Fx | number, was: Fx | number | undefined, places: number): number | null {
  if (was === undefined) return null;
  const r = Number((Number(now) - Number(was)).toFixed(places));
  return r === 0 ? null : r;
}

/** What a command tooltip reads from the view: names, and the resources' order. */
export type TipView = { names: Record<string, string>; resources: readonly { id: string }[] };

/** A command's "−2 Energy" lines: costs, then produces, each in the Resources panel's order,
 * then boredom (the Commands card's order). */
function flowLines(c: CommandView, v: TipView, times: number): string[] {
  const nm = (id: string) => v.names[id] ?? id;
  const out: string[] = [];
  for (const [res, amt] of panelEntries(v.resources, c.costs)) out.push(`−${num(Number(amt) * times)} ${nm(res)}`);
  for (const [res, amt] of panelEntries(v.resources, c.produces)) out.push(`+${num(Number(amt) * times)} ${nm(res)}`);
  const b = boredomText(Number(c.boredom) * times);
  if (b) out.push(`${b} ${nm('boredom')}`);
  return out;
}

/** A command's signed boredom figure ("+0.1", "−2"); empty for none. The view's value
 * (already × its axis), only formatted. */
export function boredomText(x: Fx | number): string {
  const n = Number(x);
  const shown = num(Math.abs(n), 2);
  return n === 0 || shown === '0' ? '' : `${n < 0 ? '−' : '+'}${shown}`;
}

/** A calendar date from a day count (stored as days, 0 the first): "Year 4, day 112". */
export function dateText(day: number, daysPerYear: number): string {
  const d = Math.max(0, Math.floor(day));
  return `Year ${Math.floor(d / daysPerYear) + 1}, day ${(d % daysPerYear) + 1}`;
}

/** The calendar year of a timeline's calendar day (0: `startYear`'s first day). */
/** A typed number as the engine's decimal ("5", "0.5", "-2.25"), rounded to 6 places; null
 * for text that isn't a number. 329: the Variables panel sent `.5`, `5.`, `+5` or `1e3` as
 * typed, and the engine's refusal came back as a raw "bad action JSON" notice. */
export function decimalOf(text: string): string | null {
  const t = text.trim();
  if (t === '') return null;
  const n = Number(t);
  if (!Number.isFinite(n)) return null;
  // Past toFixed's range: as written, for the engine to refuse as out of range.
  if (Math.abs(n) >= 1e21) return String(n);
  const s = n.toFixed(6).replace(/\.?0+$/, '');
  return s === '-0' || s === '' ? '0' : s;
}

export function yearOf(calendarDay: number, startYear: number, daysPerYear: number): number {
  return startYear + Math.floor(Math.max(0, Math.floor(calendarDay)) / daysPerYear);
}

/** Act 2's calendar date (Matt, Dec 3; 234): the calendar year and the day within it,
 * "2134, day 40", from the timeline's calendar day (0: `startYear`'s first day). */
export function calendarDateText(calendarDay: number, startYear: number, daysPerYear: number): string {
  const d = Math.max(0, Math.floor(calendarDay));
  return `${yearOf(d, startYear, daysPerYear)}, day ${(d % daysPerYear) + 1}`;
}

/** What `runDateText` reads of a view. */
export interface RunDateView {
  day: number;
  days_per_year: number;
  saga: {
    start_year: number;
    days_per_year: number;
    timeline: { day: number; chronicle: { runs: { start: { day: number; act1?: boolean }; end: unknown }[] } } | null;
  };
}

/** A day of this run dated as the status bar dates it (297): Act 2 on, the calendar's
 * ("2134, day 40"; run day 0 is the run's start on the calendar, and never past the
 * calendar's today: Sandbox days stop the calendar while the run's days go on, so today is
 * always the status bar's date and a day to come counts on from it; a day between a Sandbox
 * stretch and today reads up to the stretch's length ahead, a cheat's cost); Act 1, "Year N,
 * day D". */
export function runDateText(v: RunDateView, runDay: number): string {
  const t = v.saga.timeline;
  if (!t) return dateText(runDay, v.days_per_year);
  const mark = t.chronicle.runs[t.chronicle.runs.length - 1];
  const start = mark && mark.end === null && !mark.start.act1 ? mark.start.day : t.day - v.day;
  const day = runDay >= v.day ? t.day + (runDay - v.day) : Math.min(start + runDay, t.day);
  return calendarDateText(day, v.saga.start_year, v.saga.days_per_year);
}

/** A command's expenses and incomes as tooltip text, one per line ("−2 Energy", "+5 Credits",
 * "+0.1 Boredom", or for a reducer such as Dream "−2 Boredom" at its axis's rank now; nothing
 * about boredom for a command with no effect on it): "Each run:", then for a repeat count over
 * 1 "N runs:" and the totals. The one builder for every hover that names a command. The
 * figures are the view's; the total only multiplies them for display. Empty when the command
 * costs and makes nothing. */
export function commandTip(c: CommandView, v: TipView, count = 1): string {
  const each = flowLines(c, v, 1);
  if (each.length === 0) return '';
  const parts = [`Each run:\n${each.join('\n')}`];
  if (count > 1) parts.push(`${count} runs:\n${flowLines(c, v, count).join('\n')}`);
  return parts.join('\n\n');
}

/** A program slot's name in the UI: its letter, A for the first (index 0). Past Z (a config
 * with more tabs than letters), its number. */
export function slotLetter(i: number): string {
  return i >= 0 && i < 26 ? String.fromCharCode(65 + i) : String(i + 1);
}

export function capitalize(s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1);
}
