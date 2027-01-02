// Numbers, dates and lengths as the page writes them (format.ts, the Resources panel's order). A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import {
  alertAmount,
  alertPercent,
  signedCell,
  boredomText,
  calendarDateText,
  compact,
  dateText,
  decimalOf,
  delta,
  fadeYears,
  held,
  heldSome,
  mixPercent,
  num,
  numDown,
  perDay,
  percentChange,
  resistanceText,
  signed,
  slotLetter,
  small,
  span,
  tabText,
  thisTabText,
  uncomma,
  uptimeDays,
  uptimeText,
} from '../../src/format.ts';
import { inPanelOrder, panelEntries } from '../../src/ui/resourceOrder.ts';
import { tally } from './setup.mjs';

// 552: an uneven fleet never fought at "100%" (the battle summary's hover).
assert.deepEqual(['1.000000', '0.998348', '0.666667', 0.666666].map(mixPercent), ['100%', '99%', '67%', '67%']);

// 552: 2 credits sent to Earth are 0.08 ship points, not 0; a true 0 stays 0.
assert.deepEqual(['0.080000', '0.000000', '0.120000', '1.000000'].map((x) => heldSome(x)), ['<0.1', '0', '0.1', '1']);

const cases = [
  [0, '0'],
  [5, '5'],
  [2.5, '2.5'],
  [99.94, '99.9'],
  [1234, '1,234'],
  // Fractional amounts from 100 up round to whole numbers, with separators.
  [1234.5, '1,235'],
  [9999.4, '9,999'],
  // ...and one that rounds to 10,000 takes the suffix.
  [9999.6, '10K'],
  [10_000, '10K'],
  [15_250, '15.3K'],
  [1_234_567, '1.23M'],
  [123_456, '123K'],
  // The suffix comes from the rounded mantissa: never "1000K".
  [999_600, '1M'],
  [999_400, '999K'],
  [999_600_000, '1B'],
  [2_500_000_000, '2.5B'],
  [-999_600, '-1M'],
  // 656: a small negative rounds to no "-0".
  [-0.04, '0'],
  [9e12, '∞'],
];
for (const [n, want] of cases) assert.equal(num(n), want, `num(${n})`);
tally.n += cases.length + 4;
// 446: a count toward a threshold never reads as reached before it is, and says the same
// as `num` once it is.
for (const [n, want] of [[499_999.9, '499K'], [500_000, '500K'], [999_999, '999K'], [1_000_000, '1M'], [12_399, '12.3K'], [1_239_999, '1.23M'], [9_999.9, '9,999'], [99.99, '99.9'], [0.29, '0.2'], [100, '100'], [0, '0']]) assert.equal(numDown(n), want, `numDown(${n})`);
// Whole numbers read as toLocaleString('en-US') does (num keeps one formatter, 094).
for (const n of [-0, -9999, -150, 0, 7, 100, 1000, 9999, 3.25e3]) assert.equal(num(n), n.toLocaleString('en-US'), `num(${n})`);
// The left column's boredom row (398): K from 1,000, one decimal at most, an amount rounded
// down and a cap up, so an amount short of its cap never reads as it.
for (const [n, want] of [[12.34, '12.3'], [999, '999'], [999.96, '999'], [1000, '1K'], [1202, '1.2K'], [1249.9, '1.2K'], [1999.6, '1.9K'], [2000, '2K'], [12_345, '12.3K'], [999_999, '999.9K'], [2_500_000, '2.5M']]) {
  assert.equal(compact(n), want, `compact(${n})`);
}
for (const [n, want] of [[1000, '1K'], [1250, '1.3K'], [1562.5, '1.6K'], [2000, '2K'], [999, '999']]) {
  assert.equal(compact(n, true), want, `compact(${n}, cap)`);
}
// A stock rounds down to what it shows: 5.96 held is not the 6 a price asks (138).
const heldCases = [
  [5.96, '5.9'],
  [6, '6'],
  [0.3, '0.3'],
  [99.96, '99.9'],
  [134.6, '134'],
  [9999.6, '9,999'],
  // From 10,000 up, as prices round (num): 12,360 and 12,380 both read 12.4K.
  [12_380, '12.4K'],
  [999_600, '1M'],
  [-2.57, '-2.6'],
];
for (const [n, want] of heldCases) assert.equal(held(n), want, `held(${n})`);
assert.equal(perDay(-2.5), '−2.5/day');
assert.equal(perDay(0.001), '0/day');
assert.equal(perDay(1500.4), '+1,500/day');
// The Resources panel's order: energy, credits, land, boredom, processors, then the engine's
// order; an id not a resource last, as given.
{
  const res = [{ id: 'helium' }, { id: 'land' }, { id: 'energy' }, { id: 'regolith' }];
  assert.deepEqual(
    inPanelOrder(res, ['zz', 'regolith', 'land', 'helium', 'credits', 'energy'], (x) => x),
    ['energy', 'credits', 'land', 'helium', 'regolith', 'zz'],
  );
  assert.deepEqual(panelEntries(res, { regolith: 1, land: 2 }), [['land', 2], ['regolith', 1]]);
}
// Dates: stored as days from 0, shown as 365-day years.
assert.equal(dateText(0, 365), 'Year 1, day 1');
assert.equal(dateText(364, 365), 'Year 1, day 365');
assert.equal(dateText(365, 365), 'Year 2, day 1');
assert.equal(dateText(3 * 365 + 111, 365), 'Year 4, day 112');
// Act 2's status bar: the calendar year (234).
assert.equal(calendarDateText(0, 2100, 365), '2100, day 1');
assert.equal(calendarDateText(34 * 365 + 39, 2100, 365), '2134, day 40');
// The Variables panel's typed numbers as the engine's decimals (329: `.5` came back as a raw
// "bad action JSON" notice).
for (const [typed, want] of [['.5', '0.5'], ['5.', '5'], ['+5', '5'], ['1e3', '1000'], ['0.1234567', '0.123457'], ['-2.25', '-2.25'], [' 100 ', '100'], ['-0', '0'], ['abc', null], ['', null], ['Infinity', null]]) {
  assert.equal(decimalOf(typed), want, typed);
}
// The Reserve panel's box shows `1,500`, so it takes that back (668); other commas make no number.
for (const [typed, want] of [['1,500', '1500'], [' 1,234,567 ', ' 1234567 '], ['12,34', '12,34'], ['1,5k', '1,5k'], ['1500', '1500'], [',500', ',500'], ['', '']]) {
  assert.equal(uncomma(typed), want, typed);
}
// The alert bar is full at 100% alone (668).
assert.deepEqual(['0.374600', '0.999400', '0.999500', '0.999990', '1.000000', '0.000000'].map(alertPercent), ['37.5%', '99.9%', '99.9%', '99.9%', '100%', '0%']);
assert.deepEqual([9995, 9999.5, 9999.99, 10000, 37.6].map((x) => alertAmount(x, 10000)), ['9,995', '9,999', '9,999', '10K', '38']);
assert.equal(boredomText('0'), '');
assert.equal(boredomText('-10'), '−10');
// 423: the Ideologies fade's half-life in years, one decimal, by the game's days per year.
assert.deepEqual([fadeYears('547.500000', 365), fadeYears(1168, 365), fadeYears(365, 365)], ['1.5', '3.2', '1.0']);
// Ideology scores and ranks: a minus sign, none on a figure that shows as 0 (134).
assert.deepEqual(['-12.5', '-0.01', '3', -2, 0].map((x) => signed(x)), ['−12.5', '0', '3', '−2', '0']);
// A market's speculators too few to show are "<0.1", never "0" (165).
assert.deepEqual(['0.04', '0', '0.05', '9.96', '12.4', 0.003].map((x) => small(x)), ['<0.1', '0', '0.1', '10', '12', '<0.1']);
// Program slots are lettered: A for the first.
assert.deepEqual([0, 1, 4].map(slotLetter), ['A', 'B', 'E']);
// 442: a line's tab as written, and what `this` means on the line (inside braces, the tab they load into).
assert.deepEqual([0, 'this'].map(tabText), ['A', 'this']);
{
  const act = (verb, target, tab) => ({ op: 'act', verb, target, tab });
  assert.equal(thisTabText(act('load_program', 'X', 'this'), 1), '"this" means the tab the line runs in: here, Program B.');
  assert.equal(thisTabText(act('assign_processors', null, 'this'), 2), '"this" means the tab the line runs in: here, Program C.');
  assert.equal(thisTabText(act('load_inline', 'load "X" into this', 3), 0), 'In the braces, "this" means the tab those lines run in: here, Program D.');
  assert.equal(thisTabText(act('load_inline', 'load "go into this" into B', 3), 0), null);
  assert.equal(thisTabText(act('load_program', 'this', 1), 0), null);
  assert.equal(thisTabText({ op: 'until_done' }, 0), null);
  // 509: on a line of several tabs, and on one in braces.
  const shares = (...tabs) => ({ op: 'assign', shares: tabs.map((tab) => ({ tab, amount: 'all' })) });
  assert.equal(thisTabText(shares(1, 'this'), 0), '"this" means the tab the line runs in: here, Program A.');
  assert.equal(thisTabText(shares(1, 2), 0), null);
  assert.equal(thisTabText(act('load_inline', 'assign processors C 1, this all', 3), 0), 'In the braces, "this" means the tab those lines run in: here, Program D.');
}
// A calendar stretch: days under a year, never "0.0 years" or "1 years" (227).
assert.deepEqual([0, 1, 17, 364, 365, 730, 1825, -3].map((d) => span(d, 365)), ['0 days', '1 day', '17 days', '364 days', '1.0 years', '2.0 years', '5.0 years', '0 days']);
// A run's length (445): years and days, days only in a first year, no "0 days" after whole years.
assert.deepEqual([0, 1, 113, 364, 365, 366, 730, 9 * 365 + 113].map((d) => uptimeText(d, 365)), ['0 days', '1 day', '113 days', '364 days', '1 year', '1 year, 1 day', '2 years', '9 years, 113 days']);
assert.deepEqual([0, 113, 365, 9 * 365 + 113].map((d) => uptimeText(d, 365, true)), ['0d', '113d', '1y', '9y 113d']);
assert.equal(uptimeText(25, 10), '2 years, 5 days', "the game's own year length");
assert.deepEqual([1, 3398, 12045].map(uptimeDays), ['1 day', '3,398 days', '12,045 days']);
assert.equal(resistanceText(4417, '0.97', 365), '12 years, 37 days · boredom growth −3%');
// The retirement summary's deltas round to the row's precision first: boredom growth moving
// by 0.001 (×0.98 to ×0.979) shows no delta; credits round to whole numbers.
assert.equal(delta('0.979', '0.98', 2), null);
assert.equal(delta('0.95', '0.98', 2), -0.03);
assert.equal(delta('1.07', '1.05', 2), 0.02);
assert.equal(delta('150.4', '150', 0), null);
assert.equal(delta('175', '150', 0), 25);
assert.equal(delta('175', undefined, 0), null);

// A breakdown's cell is never blank (606), and a value too small to show never reads as none.
assert.deepEqual([0, 1e-9, 0.04, -0.04, 5, -2.25].map((x) => signedCell(x, 1)), ['0', '0', '+<0.1', '−<0.1', '+5', '−2.3']);
assert.equal(signedCell(0.004, 2), '+<0.01');

// A rank's effect reads as a signed percent (515), never a bare multiplier.
assert.deepEqual(['1.15', '0.955', '0.85', '1', '0.2'].map(percentChange), ['+15%', '−4.5%', '−15%', '+0%', '−80%']);
