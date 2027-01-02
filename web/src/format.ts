// Number display. Every number shown is an engine value; these only format it.

import type { Fx } from './engine';
import { panelText } from './panelText.ts';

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
  const shown = trim(n.toFixed(digits));
  return shown === '-0' ? '0' : shown;
}

/** `num(x)`, but an `x` under `limit` never reads equal to it ("2,000 / 2,000" for
 * 1,999.6): floored to two decimals then, or "under" the limit. */
export function numBelow(x: Fx | number, limit: Fx | number): string {
  const shown = num(limit);
  if (Number(x) >= Number(limit) || num(x) !== shown) return signed(x);
  // Past 10,000 the suffix form stays: "under 20K", not "19,996 / 20K".
  if (Math.abs(Number(limit)) >= 10_000) return `under ${shown}`;
  const h = (Math.floor(Number(x) * 100) / 100).toLocaleString('en-US', { maximumFractionDigits: 2 });
  return h !== shown ? h : `under ${shown}`;
}

/** Two amounts, `a` under `b`, each as `num` shows it, but in full where that reads the same for both (650): "110,009"
 * and "110,010", never "110K" twice. `a` is rounded down then. */
export function numsApart(a: Fx | number, b: Fx | number): [string, string] {
  const [x, y] = [num(a), num(b)];
  return x === y ? [WHOLE.format(Math.floor(Number(a))), WHOLE.format(Math.ceil(Number(b)))] : [x, y];
}

/** `num`, never above `x`: a count toward a threshold ("499K pts", not "500K" a day early). */
export function numDown(x: number, digits = 1): string {
  const a = Math.abs(x);
  if (x <= 0 || !Number.isFinite(x) || a >= 9e12) return num(x, digits);
  const v = SUFFIXES.find(([w]) => a >= w && a >= 10_000)?.[0] ?? 1;
  const m = a / v;
  const places = v === 1 ? (a >= 100 ? 0 : digits) : m >= 100 ? 0 : m >= 10 ? 1 : 2;
  const step = 10 ** places;
  // A hair up first, so a figure already at its places never drops one (0.29 * 100 = 28.99...).
  return num((Math.floor(m * step + 1e-6) / step) * v, digits);
}

/** A stretch of calendar days in words: "1 day", "140 days" under a year, then years to one
 * decimal ("2.3 years"); never "0.0 years" or "1 years" (227). Display only: the engine's
 * year length is passed in. */
export function span(days: number, daysPerYear: number): string {
  const d = Math.max(0, Math.round(days));
  if (d < daysPerYear) return `${d} day${d === 1 ? '' : 's'}`;
  return `${(d / daysPerYear).toFixed(1)} years`;
}

/** Time left on the calendar (609, Matt): whole years, rounded down ("3 years", "1 year"), then days
 * in the last year ("364 days", "1 day"). */
export function timeLeft(days: number, daysPerYear: number): string {
  const [n, unit] = days >= daysPerYear ? [Math.floor(days / daysPerYear), 'year'] : [Math.max(0, days), 'day'];
  return `${n} ${unit}${n === 1 ? '' : 's'}`;
}

/** A run's length (445, Matt), the one format for it: years and days by the game's own year,
 * "9 years, 113 days", "9 years" at exactly nine, days only in a first year; `short`, where
 * the full form has no room: "9y 113d". `days` is the count a program's `run day` reads. */
export function uptimeText(days: number, daysPerYear: number, short = false): string {
  const d = Math.max(0, Math.floor(days));
  const [years, rest] = [Math.floor(d / daysPerYear), d % daysPerYear];
  const part = (n: number, unit: string) => (short ? `${n}${unit[0]}` : `${n} ${unit}${n === 1 ? '' : 's'}`);
  if (years === 0) return part(rest, 'day');
  return rest === 0 ? part(years, 'year') : `${part(years, 'year')}${short ? ' ' : ', '}${part(rest, 'day')}`;
}

/** A run's length in days, in full at any size ("3,398 days", "12,045 days"): `uptimeText`'s hover. */
export function uptimeDays(days: number): string {
  return `${WHOLE.format(days)} day${days === 1 ? '' : 's'}`;
}

/** A count of days: "1 day", "12 days". */
export function daysText(n: number): string {
  return `${num(n)} ${n === 1 ? 'day' : 'days'}`;
}

/** Boredom resistance's cut (371) in percent, from the view's growth multiplier. */
export function resistanceCut(m: Fx | number): number {
  return (1 - Number(m)) * 100;
}

/** Boredom resistance (371) in words: the career's longest run and its cut to boredom
 * growth, "4 years, 219 days · boredom growth −1.2%", or "no cut yet" while the run is no longer
 * than an idle one (the view's multiplier, only formatted). */
export function resistanceText(days: number, m: Fx | number, daysPerYear: number): string {
  const cut = num(resistanceCut(m));
  return `${uptimeText(days, daysPerYear)} · ${cut === '0' ? panelText('stats.no_growth_cut') : panelText('stats.growth_cut', { cut })}`;
}

/** `num`, but a positive figure too small to show reads "<0.1" (at 1 digit), never "0":
 * 0.04 speculators on a market still take some of its demand (165). Under 10, `digits`
 * places; from 10 up, whole. */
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

/** `held`, but an amount above 0 that it rounds down to 0 shows as "<0.1" (552): 2 credits sent
 * to Earth are 0.08 ship points, not none. */
export function heldSome(x: Fx | number): string {
  const s = held(x);
  return s === '0' && Number(x) > 0 ? '<0.1' : s;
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

/** A 0-1 share as a percent, at most two places ("3%", "2.5%"). */
export function sharePercent(x: Fx | number): string {
  return `${+(Number(x) * 100).toFixed(2)}%`;
}

/** What an investment record cuts (528): a factor as a whole percent less, "15%" for 0.85. The
 * timeline summary, the Timeline view, Retirement and Ideologies all show it this way. */
export function percentLess(factor: Fx | number): string {
  return `${Math.round((1 - Number(factor)) * 100)}%`;
}

/** The ideologies other than `axis`, as funding names them: "Nationalists or Humanists". */
export function otherFactions(axes: { axis: string }[], axis: string): string {
  return axes.filter((a) => a.axis !== axis).map((a) => `${capitalize(a.axis)}s`).join(' or ');
}

/** A factor as a signed percent, up to two places: "+15%" for 1.15, "−4.5%" for 0.955. */
export function percentChange(factor: Fx | number): string {
  const n = +((Number(factor) - 1) * 100).toFixed(2);
  return `${n < 0 ? '−' : '+'}${Math.abs(n)}%`;
}

/** The alert level's fill as a percent to one place, a trailing .0 dropped ("37.5%",
 * "40%"): the shipyards' output is the exact fill, so a whole-percent figure didn't
 * multiply out (Space view). Under full it never reads "100%" (668). */
export function alertPercent(fill: Fx | number): string {
  const x = Number(fill) * 100;
  return `${num(x < 100 ? Math.min(99.9, x) : x, 1)}%`;
}

/** The alert level, whole; under `max` it never reads as it (668: "10K of 10K" a day early). */
export function alertAmount(alert: Fx | number, max: Fx | number): string {
  const shown = num(alert, 0);
  return Number(alert) < Number(max) && shown === num(max, 0) ? numDown(Number(alert), 0) : shown;
}

/** What an uneven fleet's mix leaves of its strength: "67%", and under 1 never "100%" (552). */
export function mixPercent(factor: Fx | number): string {
  const x = Number(factor);
  return `${x < 1 ? Math.min(99, Math.round(x * 100)) : 100}%`;
}

/** Boredom's amount, the status bar's format: `num`'s. The left column's Resources row alone reads it `compact` (398). */
export function boredomAmount(x: Fx | number): string {
  return num(x);
}

/** A compact number for a narrow slot (398: the left column's boredom row at 1280, where a
 * four-digit cap squeezed every name): `held`'s under 1,000, then K to at most one decimal
 * ("1.2K", "2K"). An amount rounds down and a cap (`cap`) up, so a figure short of its cap
 * never reads as it (1,249 of 1,250 reads "1.2K / 1.3K"). From a million, `num`'s. Display
 * only. */
export function compact(x: Fx | number, cap = false): string {
  const n = Number(x);
  const a = Math.abs(n);
  if (!Number.isFinite(n) || a >= 1e6) return num(n);
  if (a < 1000) return cap ? num(n) : held(n);
  const tenths = cap ? Math.ceil(a / 100 - 1e-9) : Math.floor(a / 100 + 1e-9);
  return `${n < 0 ? '-' : ''}${trim((tenths / 10).toFixed(1))}K`;
}

/** Boredom's rate, the one format everywhere it shows: two decimals (its growth is small;
 * at one, +0.01/day read "0/day"). */
export function boredomRate(x: Fx | number): string {
  return perDay(x, 2);
}

/** A multiplier: "×1.05". */
export function mult(x: Fx | number): string {
  const n = typeof x === 'number' ? x : Number(x);
  return `×${trim(n.toFixed(3))}`;
}

/** A multiplier always at two places: "×1.21", "×1.40". */
export function times2(x: Fx | number): string {
  return `×${Number(x).toFixed(2)}`;
}

/** The swarm's intel multiplier, one way everywhere it shows (599): two places, "1.10". */
export function intelMult(x: Fx | number): string {
  return Number(x).toFixed(2);
}

/** A value's change from an earlier one, rounded to `places` (the row's display precision:
 * credits 0, multipliers 2); null when unknown or when it rounds to zero, so a change too
 * small to read is neither shown nor colored. */
export function delta(now: Fx | number, was: Fx | number | undefined, places: number): number | null {
  if (was === undefined) return null;
  const r = Number((Number(now) - Number(was)).toFixed(places));
  return r === 0 ? null : r;
}

/** A signed amount ("+5", "−2"; blank when it shows as 0), to `digits` places. */
export function signedAt(x: Fx | number, digits: number): string {
  const n = Number(x);
  const shown = num(Math.abs(n), digits);
  return shown === '0' ? '' : `${n < 0 ? '−' : '+'}${shown}`;
}

/** A signed amount for a table's cell, never blank: "0" for none, and "+<0.1" or "−<0.1" for one
 * too small to show at `digits` places. Under the engine's step (a sum's float dust) is none. */
export function signedCell(x: Fx | number, digits: number): string {
  const n = Number(x);
  if (Math.abs(n) < 5e-7) return '0';
  return signedAt(n, digits) || `${n < 0 ? '−' : '+'}${small(Math.abs(n), digits)}`;
}

/** A signed rate that keeps a small gain in sight: "+0.5", "+<0.1", "−0.5"; 0 for a loss that
 * shows as none (never "-0"). */
export function signedSmall(x: Fx | number, digits = 1): string {
  return Number(x) < 0 ? signedAt(x, digits) || '0' : `+${small(x, digits)}`;
}

/** A command's signed boredom figure ("+0.1", "−2"); empty for none. The view's value
 * (already × its axis), only formatted. */
export function boredomText(x: Fx | number): string {
  return signedAt(x, 2);
}

/** A calendar date from a day count (stored as days, 0 the first): "Year 4, day 112". */
export function dateText(day: number, daysPerYear: number): string {
  const d = Math.max(0, Math.floor(day));
  return `Year ${Math.floor(d / daysPerYear) + 1}, day ${(d % daysPerYear) + 1}`;
}

/** A typed number as the engine's decimal ("5", "0.5", "-2.25"), rounded to 6 places; null
 * for text that isn't a number. 329: the Variables panel sent `.5`, `5.`, or `+5` as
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

/** A typed number without the commas between its thousands (`1,234,567`), for a box that shows a number with
 * them (668); any other comma stays, so it is still no number. */
export function uncomma(text: string): string {
  return /^\s*\d{1,3}(,\d{3})+\s*$/.test(text) ? text.replaceAll(',', '') : text;
}

/** The calendar year of a timeline's calendar day (0: `startYear`'s first day). */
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

/** A day of this run dated as the status bar's hover dates it (297): Act 2 on, the calendar's
 * ("2134, day 40"; run day 0 is the run's start on the calendar, today is always that hover's
 * date, and a day to come counts on from it); Act 1, "Year N, day D". */
export function runDateText(v: RunDateView, runDay: number): string {
  const t = v.saga.timeline;
  if (!t) return dateText(runDay, v.days_per_year);
  const mark = t.chronicle.runs[t.chronicle.runs.length - 1];
  const start = mark && mark.end === null && !mark.start.act1 ? mark.start.day : t.day - v.day;
  const day = runDay >= v.day ? t.day + (runDay - v.day) : start + runDay;
  return calendarDateText(day, v.saga.start_year, v.saga.days_per_year);
}

/** A program slot's name in the UI: its letter, A for the first (index 0). Past Z (a config
 * with more tabs than letters), its number. */
export function slotLetter(i: number): string {
  return i >= 0 && i < 26 ? String.fromCharCode(65 + i) : String(i + 1);
}

/** (442) A line's tab as it is written: its letter, or `this` (the tab the line runs in). */
export function tabText(tab: number | 'this'): string {
  return tab === 'this' ? tab : slotLetter(tab);
}

/** (442) What `this` means in a line of tab `program`, a full sentence for the line's card, or
 * null when the line has none. Inside an inline load's braces it is the tab they load into. */
export function thisTabText(e: { op: string; verb?: string; target?: string | null; tab?: number | 'this' | null; shares?: { tab: number | 'this' }[] }, program: number): string | null {
  if (e.shares?.some((x) => x.tab === 'this')) return panelText('programs.this_tab', { program: slotLetter(program) });
  if (e.op !== 'act' || e.tab == null) return null;
  if (e.tab === 'this') return panelText('programs.this_tab', { program: slotLetter(program) });
  // The braces' lines as the engine writes them, quoted program names aside.
  const inner = e.verb === 'load_inline' ? (e.target ?? '').replace(/"[^"]*"/g, '""') : '';
  if (!/ (into|processors) this\b|processors [^;]*, this\b/.test(inner)) return null;
  return panelText('programs.this_tab_inline', { program: slotLetter(e.tab) });
}

/** A span of days as years at one decimal, by the game's days per year (423, the Ideologies
 * fade's half-life): 730 days of 365 is "2.0". */
export function fadeYears(days: Fx | number, daysPerYear: number): string {
  return (Number(days) / daysPerYear).toFixed(1);
}

/** Names as prose: "A", "A and B", "A, B, and C". */
export function andList(names: string[]): string {
  if (names.length < 3) return names.join(' and ');
  return `${names.slice(0, -1).join(', ')}, and ${names[names.length - 1]}`;
}

export function capitalize(s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1);
}
