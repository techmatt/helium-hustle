// Unit checks for the client's pure helpers (Node runs the TypeScript directly).
//   node scripts/unit.mjs   (npm run unit)
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { parseSync } from 'vite';
import { andList, boredomText, calendarDateText, compact, dateText, decimalOf, delta, fadeYears, fillRate, held, num, numDown, perDay, signed, slotLetter, small, span, tabText, thisTabText, resistanceText, uptimeDays, uptimeText, percentChange } from '../src/format.ts';
import { inPanelOrder, panelEntries } from '../src/ui/resourceOrder.ts';
import { navSlots } from '../src/ui/navSlots.ts';
import { fillParts, fillText, rowById, setPanelSource } from '../src/panelText.ts';
import { PLACES, RIM_R, SECTOR_DEFS, SIZE, linkPoints, links } from '../src/ui/cortexLayout.ts';
import { clusterPins, headerParts, outcomeText, passesDown, pointAt, recordSource, timelineFromView, valuesOf, waveBonusText } from '../src/ui/timelineData.ts';
import {
  dayTotals,
  etaDays,
  etaText,
  newlyReached,
  nextUpgrade,
  reachedIds,
  slotsOf,
  targetNames,
  toGoText,
  upgradeLabel,
} from '../src/ui/earthTechData.ts';
import { nextNumbered, savedIndex } from '../src/ui/savedFlash.ts';
import { grownSizes, packSections } from '../src/ui/sectionPack.ts';
import { asRecorded } from '../src/ui/battleReplay.ts';
import { sentenceTone } from '../src/ui/effectTone.ts';
import { padState, padsShortOfFuel, shortOfFuelText, tileFlags } from '../src/ui/padState.ts';
import { besideList, placeCard } from '../src/ui/helpPlace.ts';
import { rowsFor } from '../src/ui/instructionRows.ts';
import { multiValues, toggleMulti } from '../src/ui/multiTarget.ts';
import { isSpeed, offeredSpeed, speedsOffered } from '../src/speeds.ts';
import { markAfterChange, markAfterImport, markText, newRunSpeedOf, readAfterRetirement, readMark } from '../src/startupMark.ts';
import { anyScenePages, beatPages, calendarYear, clearTold, completionPages, endsScene, eventPages, newTold, paragraphsOf, replayPages, scenePages, sideQuestPages, tellPages } from '../src/story.ts';
import { act1Quests, content } from './content.mjs';
import { memoryDb } from '../src/savedb.ts';
import {
  MAX_AUTOSAVES,
  autosave,
  backupGameReads,
  clashes,
  freeName,
  importEverything,
  importOne,
  initSaves,
  load,
  overwrite,
  pausedSave,
  markOf,
  mergeByName,
  pointFits,
  readBackupFile,
  readLibrariesFile,
  readSaveFile,
  remove,
  rename,
  restart,
  rolledOff,
  saveAs,
  saveOfPoint,
  savesView,
  sorted,
  wipeEverything,
} from '../src/saves.ts';
import { backspaceKey, enterKey, linesPutIn, withColons, comparesNames, nameClause, namesVariable, withReading, yesNoText, blockHalfTyped, blockLen, canIndent, clauseModulo, clauseValue, variableNamed, indentRow, indentText, insertedAt, insertLine, linesKey, matchOrigins, moveLines, numberHalfTyped, originsOf, otherUnit, readingEntries, reread, readingGroups, removeLine, rowOf, sameEntry, setIndent, tagged, tidy, withGaps } from '../src/ui/programEdit.ts';

// The page's sentences come from the file here, from the engine in the page.
setPanelSource(() => content('panels.json'));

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
  [9e12, '∞'],
];
for (const [n, want] of cases) assert.equal(num(n), want, `num(${n})`);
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
// An event effect's `{rate}` reads as Stats shows boredom growth: 0.199 is +0.2, not a floored 0.19.
assert.equal(fillRate('Current rate: {rate}.', '0.199'), 'Current rate: +0.2/day.');
assert.equal(fillRate('No {rate} here.', null), 'No {rate} here.');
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
assert.equal(boredomText('0'), '');
assert.equal(boredomText('-10'), '−10');
// 423: the Ideologies fade's half-life in years, one decimal, by the game's days per year.
assert.deepEqual([fadeYears('584.000000', 365), fadeYears(1168, 365), fadeYears(365, 365)], ['1.6', '3.2', '1.0']);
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

// Program line edits. A line is written 'if X' (an `if`), 'while X' (a `while`), 'else',
// 'until done:' (374), 'continue', 'break' (463; '! break': one in error, outside a loop), 'x'
// (a command), two spaces a level of depth (311: blocks nest); only `op` and `depth` matter
// to these edits.
const lines = (ls) =>
  ls.map((l) => {
    const t = l.trim();
    const e = /^(if|while) /.test(t)
      ? { op: t.split(' ')[0], name: t }
      : /^else if /.test(t)
        ? { op: 'else_if', name: t.slice('else if '.length) }
        : t === 'else'
        ? { op: 'else' }
        : t === 'until done:'
          ? { op: 'until_done' }
            : t === 'continue'
              ? { op: 'continue' }
              : t === 'break'
                ? { op: 'break' }
                : t === '! break'
                  ? { op: 'unparsed', text: 'break' }
                  : { op: 'command', command: t, count: 1 };
    const depth = (l.length - l.trimStart().length) / 2;
    return depth > 0 ? { ...e, depth } : e;
  });
// 438: an `else if` holds its condition alone, so one made an `if` reads `if X`.
const blockText = (e) => (e.op === 'else_if' ? `else if ${e.name}` : e.name.includes(' ') ? e.name : `${e.op} ${e.name}`);
const text = (es) =>
  es.map((e) => '  '.repeat(e.depth ?? 0) + (e.op === 'if' || e.op === 'while' || e.op === 'else_if' ? blockText(e) : e.op === 'else' ? 'else' : e.op === 'until_done' ? 'until done:' : e.op === 'continue' ? 'continue' : e.op === 'break' ? 'break' : e.op === 'unparsed' ? `! ${e.text}` : e.command));
let edits = 0;
const edit = (got, want, what) => {
  assert.deepEqual(text(got), want, what);
  edits++;
};
// An `if` moves with its body.
edit(moveLines(lines(['a', 'if X', '  b', '  c', 'd']), 1, 4), ['a', 'd', 'if X', '  b', '  c'], 'if moves with body');
// A removed `if` un-indents its body, which can't fall into the block above.
edit(removeLine(lines(['if X', '  b', '  c', 'd']), 0), ['b', 'c', 'd'], 'removed if un-indents body');
edit(removeLine(lines(['if Y', '  a', 'if X', '  b']), 2), ['if Y', '  a', 'b'], 'removed if body stays out of the block above');
// A single line dropped into a body joins it, moving up or down.
edit(moveLines(lines(['if X', '  b', 'c']), 2, 1), ['if X', '  c', '  b'], 'line dropped up into a body');
edit(moveLines(lines(['a', 'if X', '  b']), 0, 2), ['if X', '  b', '  a'], 'line dropped down into a body');
// An `if` dropped inside a body lands after it.
edit(moveLines(lines(['if X', '  b', '  c', 'if Y']), 3, 1), ['if X', '  if Y', '  b', '  c'], 'an if dropped up into a body nests there (311)');
// setIndent: refused under a non-`if`, allowed under an `if` or a body line, never for an `if`.
edit(setIndent(lines(['a', 'b']), 1, true), ['a', 'b'], 'no indent under a command');
edit(setIndent(lines(['if X', 'b']), 1, true), ['if X', '  b'], 'indent under an if');
edit(setIndent(lines(['if X', '  b', 'c']), 2, true), ['if X', '  b', '  c'], 'indent under a body line');
edit(setIndent(lines(['if X', 'if Y']), 1, true), ['if X', '  if Y'], 'an if may nest (311)');
edit(setIndent(lines(['if X', '  b', '  c', 'd']), 1, false), ['if X', '  c', 'b', 'd'], 'un-indent moves out below the block');
// 458: the Talents library suggests a name no setup holds (a count alone came back to one after
// a delete, and Save replaced it), and a save's row is found.
{
  const held = (...names) => names.map((name) => ({ name }));
  assert.equal(nextNumbered([], 'Talents'), 'Talents 1');
  assert.equal(nextNumbered(held('Talents 1', 'Talents 2'), 'Talents'), 'Talents 3');
  assert.equal(nextNumbered(held('Talents 2', 'Talents 3'), 'Talents'), 'Talents 4', 'the first deleted');
  assert.equal(nextNumbered(held('Mine', 'Talents 4'), 'Talents'), 'Talents 3');
  assert.equal(savedIndex(held('A', 'B', 'A'), false, null, 'A'), 0);
}

// Where each line came from (`edit_program`, 140): a list edit carries its lines' tags; a
// count change keeps the line; a rewrite with no tags is matched by instruction.
{
  const old = lines(['a', 'b', 'c']);
  const moved = originsOf(old, moveLines(tagged(old), 2, 0));
  assert.deepEqual(moved.from, [2, 0, 1], 'a move carries origins');
  assert.deepEqual(text(moved.entries), ['c', 'a', 'b']);
  assert.ok(moved.entries.every((e) => Object.getOwnPropertySymbols(e).length === 0), 'tags stripped');
  assert.deepEqual(originsOf(old, removeLine(tagged(old), 1)).from, [0, 2], 'a delete');
  // 446: a count become a variable, or a rank added, keeps the line.
  const fund = [{ op: 'command', command: 'fund_humanists', count: 5 }];
  assert.deepEqual(matchOrigins(fund, [{ ...fund[0], up_to_rank: 3 }]), [0]);
  assert.deepEqual(matchOrigins(fund, [{ ...fund[0], count: 1, var: 'BATCH' }]), [0]);
  // 487: `fund AXIS` is a verb's line, `3x fund AXIS` a command's.
  const axis = { op: 'act', verb: 'fund', target: 'AXIS' };
  assert.deepEqual(matchOrigins([axis], [{ op: 'command', command: 'fund', target: 'AXIS', count: 3 }]), [0]);
  assert.deepEqual(matchOrigins([axis], [{ op: 'command', command: 'fund', target: 'OTHER', count: 3 }]), [null]);
  // 487: a red line read again is the new instruction alone, in its place.
  const red = [...lines(['a']), { op: 'unparsed', text: 'promote GOOD' }];
  const promote = { op: 'command', command: 'promote', target: 'GOOD', count: 1 };
  assert.deepEqual(originsOf(red, reread(tagged(red), [...lines(['z']), promote])), { entries: [...lines(['a']), promote], from: [0, 1] });
  const counted = tagged(old).map((x, j) => (j === 1 ? { ...x, count: 4 } : x));
  assert.deepEqual(originsOf(old, counted).from, [0, 1, 2], 'a count change keeps the line');
  assert.deepEqual(originsOf(old, [...tagged(old), ...lines(['d'])]).from, [0, 1, 2, null], 'a line added');
  assert.deepEqual(originsOf(old, lines(['x', 'a', 'c'])).from, [null, 0, 2], 'a rewrite is matched');
  assert.deepEqual(matchOrigins(old, [{ op: 'command', command: 'b', count: 7 }, ...lines(['c'])]), [1, 2], 'counts aside');
  assert.deepEqual(matchOrigins(lines(['a', 'a']), lines(['a'])), [0], 'of twins, the first is kept');
  assert.deepEqual(matchOrigins(lines(['a']), lines(['a', 'a'])), [null, 0], 'a twin inserted above is the new one');
  assert.deepEqual(matchOrigins(lines(['a', 'a']), lines(['x', 'a'])), [null, 1], 'a line typed over leaves its twin in place (458)');
  assert.deepEqual(matchOrigins(lines(['a', 'a']), lines(['a', 'x'])), [0, null], 'the lower one typed over too');
  const put = insertedAt(lines(['a', 'b']), lines(['a', 'a', 'b']), 1);
  assert.deepEqual(originsOf(lines(['a', 'b']), put).from, [0, null, 1], 'a copy put in below its twin is the new one (458)');
  const block = [{ op: 'while', when: {} }, ...lines(['  a'])];
  assert.equal(blockHalfTyped(block, [{ op: 'unparsed', text: 'while cred' }, block[1]]), true, 'a block line half typed over (458)');
  assert.equal(blockHalfTyped(block, [block[0], { op: 'unparsed', text: 'sel' }]), false, 'a body line is no block');
  assert.equal(blockHalfTyped(block, [{ op: 'unparsed', text: 'while cred' }, ...block]), false, 'a new line above it');
  assert.equal(blockHalfTyped([{ op: 'else' }, block[1]], [{ op: 'unparsed', text: 'else i' }, { op: 'unparsed', text: '  a' }]), true, 'an else too');
  const x3 = { op: 'command', command: 'b', count: 3 };
  assert.deepEqual(matchOrigins([lines(['c'])[0], x3], [lines(['c'])[0], { ...x3, count: 1 }, x3]), [0, null, 1], 'an exact match beats one by instruction');
  assert.deepEqual(matchOrigins(lines(['if X', 'b']), lines(['if X', '  b'])), [0, 1], 'indent aside');
}
// 492: a line's blank lines (`gap`) go with it, and matching lines never looks at them.
{
  const spaced = (ls, gaps) => lines(ls).map((e, i) => (gaps[i] ? { ...e, gap: gaps[i] } : e));
  const gaps = (es) => es.map((e) => e.gap ?? 0);
  const es = spaced(['a', 'if X', '  b', '  c', 'd'], [0, 1, 0, 2, 1]);
  assert.deepEqual(gaps(moveLines(es, 1, 4)), [0, 1, 1, 0, 2], 'a block dragged down takes its blank lines');
  assert.deepEqual(gaps(moveLines(es, 4, 0)), [1, 0, 1, 0, 2], 'a line dragged up too');
  assert.deepEqual(gaps(removeLine(es, 3)), [0, 1, 0, 1], 'a line removed takes its own');
  assert.deepEqual(gaps(removeLine(es, 1)), [0, 0, 2, 1], "a block line removed takes its own, not its body's");
  assert.deepEqual(gaps(setIndent(es, 4, true)), [0, 1, 0, 2, 1], 'an indent leaves them');
  // Blocks' insert reads the text without them: the new line has none, the rest keep theirs.
  const put = withGaps(es, insertedAt(es, lines(['a', 'if X', '  b', '  new', '  c', 'd']), 3));
  assert.deepEqual(gaps(put), [0, 1, 0, 0, 2, 1]);
  assert.deepEqual(originsOf(es, put).from, [0, 1, 2, null, 3, 4]);
  assert.equal(linesKey(es), linesKey(lines(['a', 'if X', '  b', '  c', 'd'])));
  // Of twins with other blank lines, each still pairs with itself.
  assert.deepEqual(matchOrigins(lines(['a', 'a']), spaced(['a', 'a'], [0, 3])), [0, 1]);
  assert.deepEqual(matchOrigins(spaced(['a', 'b'], [0, 1]), spaced(['a', 'x', 'b'], [2, 0, 0])), [0, null, 1]);
  // Past the most weighed at once (4 million pairs), a long program still pairs all but the change.
  const long = Array.from({ length: 3000 }, (_, i) => ({ op: 'command', command: `c${i}`, count: 1 }));
  const at = matchOrigins(long, [...long.slice(0, 1500), ...lines(['new']), ...long.slice(1500)]);
  assert.deepEqual([at[1499], at[1500], at[1501], at[3000]], [1499, null, 1500, 2999]);
}
// 492: colons on block lines, and what Enter and Backspace do; `|` is the caret, `[..]` a selection.
{
  const opens = (l) => /^\s*(if .*\d|else|while .*\d|until done):?\s*$/.test(l);
  const key = (f, marked) => {
    const text = marked.replace(/[|[\]]/g, '');
    const start = marked.search(/[|[]/);
    const end = marked.includes(']') ? marked.indexOf(']') - 1 : start;
    const k = f(text, start, end, opens);
    return k && `${text.slice(0, k.from)}${k.insert}|${text.slice(k.to)}`;
  };
  const enter = (m) => key(enterKey, m);
  assert.equal(enter('if a > 1|'), 'if a > 1\n  |', 'a block line, no colon typed');
  assert.equal(enter('  else:|'), '  else:\n    |');
  assert.equal(enter('if a > 1:  |'), 'if a > 1:  \n  |');
  assert.equal(enter('if a > 1|  \nx'), 'if a > 1\n  |\nx', 'spaces after the caret go');
  assert.equal(enter('  idle|\nx'), '  idle\n  |\nx', 'any other line keeps its indent');
  assert.equal(enter('  if|'), '  if\n  |', 'half typed');
  assert.equal(enter('  if a| > 1'), '  if a\n  |> 1', 'split: no deeper');
  assert.equal(enter('|  idle'), '\n|  idle', "at a line's start it goes down as it is");
  assert.equal(enter('  |idle'), '  \n  |idle');
  assert.equal(enter('  id[le\n  bu]ild'), '  id\n  |ild', 'over a selection');
  const back = (m) => key((t, at) => backspaceKey(t, at), m);
  assert.equal(back('if a > 1:\n  idle\n  |'), 'if a > 1:\n  idle\n|');
  assert.equal(back('if a > 1:\n  |idle'), 'if a > 1:\n|idle');
  assert.equal(back('if a > 1:\n    if b > 1:\n      idle\n\n      |x'), 'if a > 1:\n    if b > 1:\n      idle\n\n    |x', 'the block around it, whatever its width');
  assert.equal(back('    |x'), '  |x');
  assert.equal(back('\t|x'), '|x');
  for (const m of ['|x', 'a|', '  a|', ' | x', 'a\n|x']) assert.equal(back(m), null, m);
  assert.equal(withColons('if a > 1\nif\n  else  \nuntil done:\nidle', (k) => k !== 1), 'if a > 1:\nif\n  else:\nuntil done:\nidle');
}
// 492: the lines a paste put in, over as many or fewer too; typing puts in none.
{
  assert.deepEqual(linesPutIn('a\nb\nc', 'a\nif x\nd\nc'), ['if x', 'd']);
  assert.deepEqual(linesPutIn('a\nb\nc', 'x\ny'), ['x', 'y']);
  assert.deepEqual(linesPutIn('a\nb\nc', 'a\nbx\nc'), []);
  assert.deepEqual(linesPutIn('a\nb\nc', 'a\nc'), []);
  // 493: one whole line pasted with its line break.
  assert.deepEqual(linesPutIn('', 'if x\n'), ['if x']);
  assert.deepEqual(linesPutIn('a\nb', 'a\nif x\nb'), ['if x']);
}
// 461: a number still being typed holds the auto-apply; `|` is the caret.
{
  const typing = (marked, base = '') => numberHalfTyped(marked.replace('|', ''), marked.indexOf('|'), base);
  for (const t of ['1|', '1x|', '1|x idle', '|x idle', 'build solar panel up to 6|', 'build solar panel up to |', 'if credits > 5|', 'if credits > |', 'if credits < |3000', 'if credits > |:', 'if credits > 5|:', 'LOW = 3|', 'idle\nrun smelter 2|', 'fund humanists up to rank -|1', 'if run day % 1|0 < 5'])
    assert.equal(typing(t), true, t);
  for (const t of ['idle|', '12x idle|', '12x |idle', 'build solar panel| up to 6', 'if CAP2| > 5', '# 12|', '1x idle\nidle|', '|', 'set pads helium-3|'])
    assert.equal(typing(t), false, t);
  assert.equal(typing('12x| idle', '12x idle\nsell'), false, 'a line as it stands applied');
  assert.equal(typing('2x idle\nsell\n2x| idle', '2x idle\nsell\n5x idle'), true, 'another line alike does not let it through');
}
// Pads full but short of propellant (140): counted for the yellow Launch Pad card and dot.
{
  const pad = (o = {}) => ({ active: true, paused: false, good: 'he3', ready: false, fueled: false, powered: true, cargo: '80', capacity: '80', cooldown: 0, ...o });
  assert.equal(padState(pad()), 'blocked');
  assert.equal(padState(pad({ fueled: true, powered: false })), 'blocked', '405: short of a launch\'s energy');
  assert.equal(padState(pad({ fueled: true, powered: false, cargo: '79' })), 'loading', 'not full');
  assert.equal(padState(pad({ fueled: true, ready: true })), 'ready');
  assert.equal(padState(pad({ cargo: '79' })), 'loading', 'not full');
  assert.equal(padState(pad({ paused: true })), 'paused');
  // 403: a launched pad returns, empty, for its cooldown: it reads Returning, paused or not.
  assert.equal(padState(pad({ cargo: '0', cooldown: 20 })), 'returning');
  assert.equal(padState(pad({ cargo: '0', cooldown: 3, paused: true })), 'returning');
  assert.equal(padsShortOfFuel([pad(), pad(), pad({ fueled: true, cooldown: 2 }), pad({ active: false })]), 2);
  assert.equal(shortOfFuelText(2), '2 pads full, short of propellant or energy');
  assert.equal(shortOfFuelText(1), '1 pad full, short of propellant or energy');
  // The nav tiles' dots (349: each with its own hover).
  const flags = tileFlags({ pads: [pad({ fueled: true, ready: true }), pad({ good: null })], earth_tech: { waiting: true }, cortex: null });
  assert.deepEqual(flags, { padReady: true, padNoCargo: true, padsNoFuel: 0, etWaiting: true, cortexPoint: false });
  assert.deepEqual(tileFlags({ pads: [], earth_tech: null, cortex: null }), { padReady: false, padNoCargo: false, padsNoFuel: 0, etWaiting: false, cortexPoint: false });
}
// 334: the instruction panel's filter: shapes by their words, things by their names, filled.
{
  const groups = [
    { name: 'Commands', items: [{ label: 'idle', text: 'idle', card: 'command:idle' }] },
    {
      name: 'Build',
      items: [
        { label: 'build <building>', text: 'build data center', card: 'building:data_center', choices: [{ name: 'Data Center', text: 'build data center', card: 'building:data_center' }, { name: 'Solar Panel', text: 'build solar panel', card: 'building:solar_panel' }] },
        { label: 'build <building> up to N', text: 'build data center up to 2', card: 'building:data_center', choices: [{ name: 'Solar Panel', text: 'build solar panel up to 2', card: 'building:solar_panel' }] },
      ],
    },
  ];
  const shown = (q) => rowsFor(groups, q).flatMap((g) => g.rows.map((r) => r.shown));
  assert.deepEqual(shown(''), ['idle', 'build <building>', 'build <building> up to N']);
  assert.deepEqual(shown('solar'), ['build solar panel', 'build solar panel up to 2']);
  assert.deepEqual(shown('build'), ['build <building>', 'build <building> up to N']);
  assert.deepEqual(shown('Solar up'), ['build solar panel up to 2']);
  assert.equal(rowsFor(groups, 'solar')[0].rows[0].card, 'building:solar_panel');
  // A gauge's kind is in its thing's name, not its line: "daily rate" finds the rates.
  const flow = [{ name: 'Control flow', items: [{ label: 'if <reading> <comparison> N', text: 'if credits > 0', card: null, choices: [{ name: 'Daily rate: Energy', text: 'if energy per day > 0', card: null }, { name: 'Credits', text: 'if credits > 0', card: null }] }] }];
  assert.deepEqual(rowsFor(flow, 'daily rate').flatMap((g) => g.rows.map((r) => r.shown)), ['if energy per day > 0']);
}
// 509: an entry's longer forms: under it with "Show all forms", in the filter always.
{
  const item = (label, more = {}) => ({ label, text: label, card: null, ...more });
  const groups = [{ name: 'Metaprogramming', items: [
    item('assign processors <tab> <N | all>', { forms: [item('assign processors <tab> N, <tab> all')] }),
    item('fund <project>', { choices: [{ name: 'Picket', text: 'fund picket', card: null }], forms: [item('fund <project> <N | max>', { choices: [{ name: 'Picket', text: 'fund picket max', card: null }] })] }),
    item('retire'),
  ] }];
  const shown = (q, all) => rowsFor(groups, q, all).flatMap((g) => g.rows.map((r) => (r.form ? '> ' : '') + r.shown));
  assert.deepEqual(shown(''), ['assign processors <tab> <N | all>', 'fund <project>', 'retire']);
  assert.deepEqual(shown('', true), ['assign processors <tab> <N | all>', '> assign processors <tab> N, <tab> all', 'fund <project>', '> fund <project> <N | max>', 'retire']);
  for (const all of [false, true]) {
    assert.deepEqual(shown('processors', all), ['assign processors <tab> <N | all>', '> assign processors <tab> N, <tab> all']);
    assert.deepEqual(shown('picket', all), ['fund picket', 'fund picket max']);
    // Found without its instruction: nothing above it to stand under.
    assert.deepEqual(shown('| max', all), ['fund <project> <N | max>']);
    // Still long, so the columns make room for it.
    assert.equal(rowsFor(groups, '| max', all)[0].rows[0].long, true);
  }
}
// 420: a multi target (`focus industry, society`): toggles keep the choices' order, the last
// one named stays, a value the list lacks is kept.
{
  const order = ['industry', 'space', 'society', 'fringe'];
  assert.deepEqual(multiValues('industry,society'), ['industry', 'society']);
  assert.deepEqual(multiValues(null), []);
  assert.equal(toggleMulti(order, 'society', 'industry'), 'industry,society');
  assert.equal(toggleMulti(order, 'industry,society', 'industry'), 'society');
  assert.equal(toggleMulti(order, 'society', 'society'), null);
  assert.equal(toggleMulti(order, 'gone', 'space'), 'space,gone');
  assert.equal(toggleMulti(order, null, 'fringe'), 'fringe');
}
// 334: the instruction panel's card goes beside the list, never over it, inside the window,
// a tall one near the bottom shifted up.
{
  const list = { left: 900, top: 100, right: 1200, bottom: 760 };
  for (const [row, w, h] of [
    [{ top: 120, bottom: 140 }, 400, 300],
    [{ top: 720, bottom: 740 }, 400, 500],
    [{ top: 400, bottom: 420 }, 400, 900],
  ]) {
    const p = besideList(list, row, w, h, 1280, 768);
    assert.ok(p.left + w <= list.left, `over the list: ${JSON.stringify([row, p])}`);
    assert.ok(p.top >= 0 && (h > 768 - 8 || p.top + h <= 768), `out of the window: ${JSON.stringify([row, p])}`);
  }
  assert.equal(besideList({ left: 10, top: 0, right: 300, bottom: 700 }, { top: 0, bottom: 20 }, 400, 300, 1280, 768).side, 'right');
}
// 302: a help card goes below its target, else above, else beside; never over it, never
// out of the window.
{
  const t = (left, top, w = 40, h = 20) => ({ left, top, right: left + w, bottom: top + h });
  const overlaps = (p, b, w, h) => p.left < b.right && p.left + w > b.left && p.top < b.bottom && p.top + h > b.top;
  const inside = (p, w, h, vw, vh) => p.left >= 0 && p.top >= 0 && p.left + w <= vw && p.top + h <= vh;
  for (const [b, w, h, side] of [
    [t(10, 10), 200, 100, 'below'],
    [t(10, 700), 200, 100, 'above'],
    [t(990, 380), 200, 100, 'below'],
    [t(10, 200, 40, 500), 200, 300, 'right'],
    [t(900, 200, 120, 500), 200, 300, 'left'],
  ]) {
    const p = placeCard(b, w, h, 1024, 768);
    assert.equal(p.side, side, JSON.stringify(b));
    assert.ok(!overlaps(p, b, w, h), `covers its target: ${JSON.stringify([b, p])}`);
    assert.ok(inside(p, w, h, 1024, 768), `out of the window: ${JSON.stringify([b, p])}`);
  }
  edits += 5;
}
assert.equal(canIndent(lines(['a', 'b']), 1), false);
assert.equal(canIndent(lines(['a']), 0), false);
// tidy un-indents a line that lost its `if`.
edit(tidy(lines(['a', '  b', 'if X', '  c'])), ['a', 'b', 'if X', '  c'], 'tidy');
// 440: which lines may stand where, against the engine's own table (hh-core's
// tests/else_if.rs reads the same file): `tidy` leaves a program that fits as it is.
for (const { lines: ls, fits } of JSON.parse(readFileSync(new URL('../../crates/hh-core/src/tests/block_shapes.json', import.meta.url), 'utf8'))) {
  const es = lines(ls);
  assert.equal(JSON.stringify(text(tidy(es))) === JSON.stringify(text(es)), fits, `block shape ${JSON.stringify(ls)}`);
  edits++;
}
// 446: random programs under random edits (drag, indent, un-indent, remove) always hold lines
// the engine takes (`tidy` leaves them), and a drag or an indent loses no line but a chain's.
{
  let seed = 446;
  const rand = (n) => {
    seed = (Math.imul(seed, 1103515245) + 12345) >>> 0;
    return (seed >>> 16) % n;
  };
  const names = (es) => text(es).map((l) => l.trim().replace(/^else if /, 'if ').replace(/^! /, '')).filter((l) => l !== 'else').sort();
  for (let game = 0; game < 400; game++) {
    const made = Array.from({ length: 2 + rand(9) }, (_, i) => '  '.repeat(rand(4)) + [`c${i}`, `c${i}`, `if X${i}`, `else if Y${i}`, 'else', `while Z${i}`, 'until done:', 'break', 'continue'][rand(9)]);
    let es = tidy(lines(made));
    for (let step = 0; step < 12 && es.length > 0; step++) {
      const [i, j, kind] = [rand(es.length), rand(es.length), rand(4)];
      const next = kind === 0 ? moveLines(es, i, j) : kind === 3 ? removeLine(es, i) : setIndent(es, i, kind === 1);
      const what = JSON.stringify({ kind, i, j, from: text(es), to: text(next) });
      assert.deepEqual(text(tidy(next)), text(next), `a program that fits: ${what}`);
      if (kind !== 3) assert.deepEqual(names(next), names(es), `no line lost: ${what}`);
      else assert.ok(next.length < es.length && names(next).length >= names(es).length - 1, `one line removed: ${what}`);
      es = next;
    }
  }
  edits++;
}
// 446: a load is paused, and so is the run after it on "Keep previous", unless a screen holds
// the clock (its Continue resumes the speed before it).
{
  const at = { speed: 10, speedBeforeHold: 10 };
  assert.deepEqual(pausedSave(at), { speed: 0, speedBeforeHold: 0 });
  assert.deepEqual(pausedSave({ ...at, summary: {} }), { speed: 0, speedBeforeHold: 10, summary: {} });
  assert.equal(pausedSave({ ...at, storyPages: [{}] }).speedBeforeHold, 10);
  edits++;
}
// 463: a `break` moved or lifted out of its loop is kept in error, and is a `break` again back in one.
edit(removeLine(lines(['while X', '  a', '  break']), 0), ['a', '! break'], 'a removed while leaves its break in error');
edit(setIndent(lines(['while X', '  a', '  break']), 2, false), ['while X', '  a', '! break'], 'a break un-indented out of its loop');
edit(setIndent(lines(['while X', '  a', '! break']), 2, true), ['while X', '  a', '  break'], 'and back in');
edit(moveLines(lines(['while X', '  if Y', '    break', 'a']), 2, 3), ['while X', '  if Y', 'a', '! break'], 'a break dragged below its loop');
// `else`: moves with its `if`, never alone; keeps its `if` through drags and un-indents.
const ifElse = ['a', 'if X', '  b', 'else', '  c', 'd'];
assert.equal(blockLen(lines(ifElse), 1), 4, 'an if takes its else and its body');
edit(moveLines(lines(ifElse), 1, 5), ['a', 'd', 'if X', '  b', 'else', '  c'], 'if moves with its else');
edit(moveLines(lines(ifElse), 3, 0), ifElse, 'an else never moves alone');
edit(moveLines(lines(ifElse), 5, 3), ['a', 'if X', '  b', '  d', 'else', '  c'], 'a line dropped up onto an else joins the if body');
edit(moveLines(lines(['if Y', 'if X', '  b', 'else', '  c']), 0, 2), ['if X', '  b', '  if Y', 'else', '  c'], 'an if dropped down onto a body line nests in it, the else kept');
edit(setIndent(lines(ifElse), 2, false), ['a', 'if X', 'else', '  c', 'b', 'd'], 'un-indent leaves the if and else blocks');
edit(setIndent(lines(ifElse), 5, true), ['a', 'if X', '  b', 'else', '  c', '  d'], 'indent under an else body');
edit(setIndent(lines(ifElse), 3, true), ifElse, 'an else is never indented');
edit(removeLine(lines(ifElse), 1), ['a', 'b', 'c', 'd'], 'a removed if takes its else');
edit(removeLine(lines(['if A', '  a', 'if X', 'else', '  c']), 2), ['if A', '  a', 'c'], 'a removed if with an empty body takes its else, not handing it to the if above');
edit(removeLine(lines(['if A', 'if X', 'else', '  c']), 1), ['if A', 'c'], 'and under a bare if');
edit(removeLine(lines(ifElse), 3), ['a', 'if X', '  b', 'c', 'd'], 'a removed else un-indents its body');
edit(tidy(lines(['a', 'else', '  c'])), ['a', 'c'], 'an else without its if goes');
assert.equal(blockLen(lines(['if X', '  b', '  c', 'd']), 0), 3);
assert.equal(blockLen(lines(['a', '  b']), 0), 1);
edits += 4;
// 438: `else if`: a chain moves whole; its lines never move or indent alone; removing the
// `if` makes the first `else if` the `if`; a removed `else if` leaves its body to the branch above.
{
  const chain = ['a', 'if X', '  b', 'else if Y', '  c', 'else if Z', 'else', '  d', 'e'];
  assert.equal(blockLen(lines(chain), 1), 7, 'an if takes its whole chain');
  assert.equal(blockLen(lines(chain), 3), 2, 'an else if alone is its line and body');
  edit(moveLines(lines(chain), 1, 8), ['a', 'e', ...chain.slice(1, 8)], 'the chain moves whole');
  edit(moveLines(lines(chain), 3, 0), chain, 'an else if never moves alone');
  edit(moveLines(lines(chain), 8, 3), ['a', 'if X', '  b', '  e', ...chain.slice(3, 8)], 'a line dropped up onto an else if joins the branch above');
  edit(setIndent(lines(chain), 3, true), chain, 'an else if is never indented');
  assert.ok(!canIndent(lines(chain), 5) && canIndent(lines(chain), 8), 'a line below the chain goes into its last body');
  edit(setIndent(lines(chain), 4, false), ['a', ...chain.slice(1, 4), ...chain.slice(5, 8), 'c', 'e'], 'un-indent leaves the whole chain');
  edit(setIndent(lines(chain), 1, true), chain, 'no block above to take the chain');
  edit(setIndent(lines(['if W', ...chain.slice(1)]), 1, true), ['if W', ...chain.slice(1, 8).map((l) => `  ${l}`), 'e'], 'the chain indents whole');
  edit(removeLine(lines(chain), 1), ['a', 'b', 'if Y', '  c', 'else if Z', 'else', '  d', 'e'], 'a removed if hands the chain to its first else if');
  edit(removeLine(lines(chain), 3), ['a', 'if X', '  b', '  c', 'else if Z', 'else', '  d', 'e'], "a removed else if's body joins the branch above");
  edit(removeLine(lines(chain), 6), ['a', 'if X', '  b', 'else if Y', '  c', 'else if Z', 'd', 'e'], 'a removed else un-indents its body');
  edit(removeLine(lines(['if A', '  a', 'if X', 'else if Y', '  c']), 2), ['if A', '  a', 'if Y', '  c'], 'a removed if with an empty body never hands its chain to the if above');
  edit(removeLine(lines(['if X', '  if Z', '    z', 'else if Y', '  c']), 0), ['if Z', '  z', 'if Y', '  c'], 'nor to an if ending its lifted body');
  const inner = ['if W', '  if X', '    b', '  else if Y', '    c', '  else', '    d'];
  edit(setIndent(lines(inner), 3, false), inner, 'an else if never leaves its chain by un-indent');
  edit(setIndent(lines(inner), 5, false), inner, 'nor an else');
  edit(tidy(lines(['a', 'else if Y', '  c', 'else', '  d'])), ['a', 'if Y', '  c', 'else', '  d'], 'an else if without its if becomes one');
  edit(tidy(lines(['if X', 'else', 'else if Y'])), ['if X', 'else', 'if Y'], 'and one after an else');
  edits += 3;
}

// The unit toggle: a resource's percent and amount are one entry of the reading list.
const pct = { kind: 'percent', resource: 'propellant' };
const amt = { kind: 'amount', resource: 'propellant' };
assert.deepEqual(otherUnit(pct), amt);
assert.deepEqual(otherUnit(amt), pct);
assert.deepEqual(otherUnit({ kind: 'free_land' }), { kind: 'free_land' });
assert.ok(sameEntry(pct, amt));
assert.ok(!sameEntry(pct, { kind: 'percent', resource: 'ice' }));
assert.ok(sameEntry({ kind: 'energy_per_day' }, { kind: 'energy_per_day' }));
assert.ok(!sameEntry({ kind: 'energy_per_day' }, { kind: 'run_day' }));
assert.ok(sameEntry({ kind: 'tech_level', track: 'industry' }, { kind: 'tech_level', track: 'industry' }));
assert.ok(!sameEntry({ kind: 'tech_level', track: 'industry' }, { kind: 'tech_level', track: 'space' }));
edits += 9;

// 431: the Reading list under its titles. A per-thing gauge's things are one entry; a run of
// entries under one title is one titled group; an entry that is its title's only one and
// bears its name stands alone, untitled (the list never says "Tech level" twice).
{
  const rv = (reading, label, section, group = null, item = null) => ({ reading, label, value: null, group, item, section });
  const view = {
    readings: [
      rv({ kind: 'percent', resource: 'energy' }, 'Energy', 'Resources'),
      rv({ kind: 'amount', resource: 'credits' }, 'Credits', 'Resources'),
      rv({ kind: 'free_processors' }, 'Free processors', 'Capacity'),
      rv({ kind: 'free_land' }, 'Free land', 'Capacity'),
      rv({ kind: 'run_day' }, 'Run day', 'Run'),
      rv({ kind: 'per_day', resource: 'energy' }, 'Energy per day', 'Daily rate', 'Daily rate', 'Energy'),
      rv({ kind: 'per_day', resource: 'credits' }, 'Credits per day', 'Daily rate', 'Daily rate', 'Credits'),
      rv({ kind: 'ideology_rank', axis: 'humanist' }, 'Humanist rank', 'Ideology rank', 'Ideology rank', 'Humanist'),
      rv({ kind: 'tech_level', track: 'industry' }, 'Industry Tech level', 'Tech level', 'Tech level', 'Industry'),
      rv({ kind: 'tech_level', track: 'space' }, 'Aerospace Tech level', 'Tech level', 'Tech level', 'Aerospace'),
      rv({ kind: 'demand', good: 'he3' }, 'Helium-3 demand', 'Markets', 'Demand', 'Helium-3'),
      rv({ kind: 'speculators', good: 'he3' }, 'Helium-3 speculators', 'Markets', 'Speculators', 'Helium-3'),
      rv({ kind: 'variable', name: 'RESERVE' }, 'RESERVE', 'Variables'),
      rv({ kind: 'variable', name: 'GOOD' }, 'GOOD', 'Variables'),
      rv({ kind: 'demand', good: 'GOOD' }, 'GOOD demand', 'Variables'),
    ],
  };
  const label = () => 'A reading not on offer';
  const entries = readingEntries(view, { kind: 'free_land' }, label);
  assert.deepEqual(entries.map((e) => e.label), ['Energy', 'Credits', 'Free processors', 'Free land', 'Run day', 'Daily rate', 'Ideology rank', 'Tech level', 'Demand', 'Speculators', 'RESERVE', 'GOOD', 'GOOD demand']);
  assert.deepEqual(entries.find((e) => e.label === 'Tech level').readings.map((o) => o.item), ['Industry', 'Aerospace']);
  const groups = readingGroups(entries);
  assert.deepEqual(groups.map((g) => [g.title, g.items.map((x) => x.entry.label)]), [
    ['Resources', ['Energy', 'Credits']],
    ['Capacity', ['Free processors', 'Free land']],
    ['Run', ['Run day']],
    [null, ['Daily rate']],
    [null, ['Ideology rank']],
    [null, ['Tech level']],
    ['Markets', ['Demand', 'Speculators']],
    ['Variables', ['RESERVE', 'GOOD', 'GOOD demand']],
  ]);
  // Each entry keeps its index in the list (the select's value).
  assert.deepEqual(groups.flatMap((g) => g.items.map((x) => x.at)), entries.map((_, i) => i));
  // A line's reading that nothing on offer is goes first, untitled.
  const held = readingEntries(view, { kind: 'year' }, label);
  assert.equal(held[0].label, 'A reading not on offer');
  assert.deepEqual(readingGroups(held)[0], { title: null, items: [{ entry: held[0], at: 0 }] });
  edits += 6;
}

// 472: a clause given a yes-or-no reading, and back: `= 1` or `= 0` alone, then `> 0`.
{
  const none = { modulo: null, modulo_var: null, var: null };
  const c = { reading: { kind: 'amount', resource: 'credits' }, cmp: 'lt', value: '500', var: 'RESERVE' };
  const done = { kind: 'complete', project: 'foundation_grant' };
  const held = { kind: 'researched', research: 'programming' };
  const yes = withReading(c, done);
  assert.deepEqual(yes, { reading: done, cmp: 'eq', value: '1', ...none });
  assert.deepEqual(withReading({ ...yes, value: '0.000000' }, held), { reading: held, cmp: 'eq', value: '0', ...none }, 'a not stays');
  assert.deepEqual(withReading(yes, c.reading), { reading: c.reading, cmp: 'gt', value: '0', ...none });
  assert.deepEqual(withReading(c, { kind: 'free_land' }), { ...c, reading: { kind: 'free_land' }, modulo: null, modulo_var: null });
  assert.equal(yesNoText('Foundation Grant complete', false), 'Foundation Grant not complete');
  assert.equal(yesNoText('Foundation Grant complete', false, true), 'Foundation Grant is not complete');
  assert.equal(yesNoText('Programming researched', true, true), 'Programming is researched');
}

// 487: a variable that holds a name compares with one, by `=`; a resource variable with its stock too.
{
  const none = { modulo: null, modulo_var: null, var: null };
  const variables = [
    { name: 'AXIS', kind: 'ideology', start: { ideology: 'humanist' } },
    { name: 'GOOD', kind: 'resource', start: { resource: 'titanium' } },
    { name: 'OTHER', kind: 'resource', start: { resource: 'he3' } },
    { name: 'RESERVE', kind: 'number', start: '0.000000' },
  ];
  const v = (name) => ({ kind: 'variable', name });
  const c = { reading: { kind: 'amount', resource: 'credits' }, cmp: 'lt', value: '500', var: null };
  const axis = withReading(c, v('AXIS'), variables);
  assert.deepEqual(axis, { reading: v('AXIS'), cmp: 'eq', value: '0', ...none, name: 'humanist' });
  assert.equal(comparesNames(axis, variables), 'ideology');
  assert.deepEqual(withReading(axis, c.reading, variables), { reading: c.reading, cmp: 'gt', value: '0', ...none });
  const stock = withReading(c, v('GOOD'), variables);
  assert.deepEqual(stock, { ...c, reading: v('GOOD'), modulo: null, modulo_var: null });
  assert.equal(comparesNames(stock, variables), null);
  assert.equal(comparesNames(nameClause(v('GOOD'), 'titanium'), variables), 'resource');
  assert.deepEqual(nameClause(v('GOOD'), 'OTHER'), { reading: v('GOOD'), cmp: 'eq', value: '0', ...none, var: 'OTHER', name: null });
  assert.equal(comparesNames(nameClause(v('GOOD'), 'OTHER'), variables), 'resource');
  assert.equal(comparesNames({ ...stock, var: 'RESERVE' }, variables), null);
  assert.deepEqual(otherUnit(v('GOOD')), { kind: 'percent', resource: 'GOOD' });
  assert.deepEqual(otherUnit({ kind: 'percent', resource: 'GOOD' }), v('GOOD'));
  // The lines Blocks shows as text; a saved program's name in capitals is no variable.
  const act = (verb, target, more = {}) => ({ op: 'act', verb, target, ...more });
  for (const e of [{ op: 'command', command: 'promote', target: 'GOOD', count: 1 }, act('fund', 'SHIP'), act('fund', 'ship_picket', { resource: 'GOOD' }), act('fund', 'ship_picket', { up_to: 'N1' }), { op: 'set', variable: 'GOOD', value: { number: '1' } }, { op: 'list', name: 'NUMS', entries: ['1.000000'] }, { op: 'lookup', variable: 'GOOD', list: 'GOODS', key: { number: '1.000000' } }, { op: 'buy_land', up_to: 1, var: 'ACRES' }])
    assert.equal(namesVariable(e), true, JSON.stringify(e));
  for (const e of [{ op: 'command', command: 'promote', target: 'he3', count: 1 }, act('fund', 'ship_picket', { up_to: 3 }), act('load_program', 'MAIN')])
    assert.equal(namesVariable(e), false, JSON.stringify(e));
  edits += 21;
}

// 340: a clause's number and `%` boxes take a variable's name (`credits < RESERVE`, `% CYCLE`).
{
  const names = ['RESERVE', 'CYCLE'];
  const c = { reading: { kind: 'amount', resource: 'credits' }, cmp: 'lt', value: '500.000000' };
  assert.deepEqual(clauseValue(c, 'reserve', names), { ...c, value: '0', var: 'RESERVE' });
  assert.deepEqual(clauseValue({ ...c, value: '0', var: 'RESERVE' }, '700', names), { ...c, value: '700', var: null });
  assert.equal(clauseValue(c, '500.0', names), null, 'the same number written another way is no edit');
  assert.equal(clauseValue(c, 'NOPE', names), null, 'an unknown name is refused');
  assert.equal(clauseValue({ ...c, var: 'RESERVE' }, 'RESERVE', names), null);
  assert.deepEqual(clauseValue({ ...c, value: '0', var: 'RESERVE' }, '0', names), { ...c, value: '0', var: null }, '0 is a number, not the variable');
  const d = { reading: { kind: 'run_day' }, cmp: 'eq', value: '0' };
  assert.deepEqual(clauseModulo(d, 'Cycle', names), { ...d, modulo: 1, modulo_var: 'CYCLE' });
  assert.deepEqual(clauseModulo(d, '4', names), { ...d, modulo: 4, modulo_var: null });
  assert.deepEqual(clauseModulo({ ...d, modulo: 1, modulo_var: 'CYCLE' }, '', names), { ...d, modulo: null, modulo_var: null });
  assert.equal(clauseModulo(d, '0', names), null);
  assert.equal(variableNamed(' reserve ', names), 'RESERVE');
  edits += 11;
}

// The instruction panel's insert, both Programs modes: below the cursor's line with its
// indent; into an if's or else's body; an if or else with an empty body line; an empty
// line filled in place; an empty program.
assert.deepEqual(insertLine([], 0, 'idle'), { lines: ['idle'], last: 0 });
assert.deepEqual(insertLine(['idle'], 0, 'if credits > 0'), { lines: ['idle', 'if credits > 0', '  '], last: 2 });
assert.deepEqual(insertLine(['if credits > 0', '  '], 1, 'idle'), { lines: ['if credits > 0', '  idle'], last: 1 });
assert.deepEqual(insertLine(['if credits > 0', '  idle'], 0, '4x idle'), { lines: ['if credits > 0', '  4x idle', '  idle'], last: 1 });
// 493: a blank line the game wrote with no indent stands in the body around it.
assert.deepEqual(insertLine(['while a > 0:', '  idle', '', '  dream'], 2, 'idle'), { lines: ['while a > 0:', '  idle', '  idle', '  dream'], last: 2 });
assert.deepEqual(insertLine(['if a > 0:', '  idle', '', '', 'else:', '  dream'], 2, 'if b > 0:'), { lines: ['if a > 0:', '  idle', '  if b > 0:', '    ', '', 'else:', '  dream'], last: 3 });
assert.deepEqual(insertLine(['if a > 0:', '  idle', '', 'dream'], 2, 'idle'), { lines: ['if a > 0:', '  idle', 'idle', 'dream'], last: 2 });
assert.deepEqual(insertLine(['if a > 0:', '  idle', '  ', 'dream'], 2, 'idle'), { lines: ['if a > 0:', '  idle', '  idle', 'dream'], last: 2 });
// 493: the body line of a block with no body yet, its indent gone.
assert.deepEqual(insertLine(['if a > 0:', '', 'dream'], 1, 'idle'), { lines: ['if a > 0:', '  idle', 'dream'], last: 1 });
assert.deepEqual(insertLine(['else'], 0, 'idle'), { lines: ['else', '  idle'], last: 1 });
assert.deepEqual(insertLine(['else:'], 0, 'idle'), { lines: ['else:', '  idle'], last: 1 });
assert.deepEqual(insertLine(['  idle'], 0, 'else:'), { lines: ['  idle', 'else:', '  '], last: 2 });
assert.deepEqual(insertLine(['  idle'], 0, 'else'), { lines: ['  idle', 'else', '  '], last: 2 });
// 438: an `else if` comes with its own indent and an empty body line, as an `else`; a line
// added on one goes into its body.
assert.deepEqual(insertLine(['if a > 0', '  idle'], 1, 'else if credits > 0'), { lines: ['if a > 0', '  idle', 'else if credits > 0', '  '], last: 3 });
assert.deepEqual(insertLine(['else if credits > 0'], 0, 'idle'), { lines: ['else if credits > 0', '  idle'], last: 1 });
edits += 8;
// 390: Text mode's Tab / Shift+Tab over selected lines.
{
  const t = 'a\nb\nc\nd';
  const apply = (r) => r && t.slice(0, r.from) + r.insert + t.slice(r.to);
  // Three lines selected, from inside the first to inside the third: all three indent.
  const r = indentText(t, 0, 5, false);
  assert.equal(apply(r), '  a\n  b\n  c\nd', 'Tab indents every selected line');
  assert.deepEqual([r.start, r.end], [0, 11], 'and selects them');
  assert.equal(indentText('  a\n  b\n  c\nd', 0, 11, true).insert, 'a\nb\nc', 'Shift+Tab un-indents them');
  // A selection ending at a line's start leaves that line.
  assert.equal(apply(indentText(t, 0, 4, false)), '  a\n  b\nc\nd', 'not the line the selection ends before');
  assert.equal(indentText(t, 1, 1, false), null, 'no selection: Tab types as before');
  assert.equal(indentText('abc', 0, 2, false), null, 'part of one line: as before');
  assert.equal(apply(indentText(t, 2, 3, false)), 'a\n  b\nc\nd', 'one whole line indents');
  const caret = indentText('x\n    b', 5, 5, true);
  assert.equal(caret.insert, '  b', 'Shift+Tab un-indents the caret line');
  assert.deepEqual([caret.start, caret.end], [3, 3]);
  assert.equal(indentText(' a\nb', 0, 4, true).insert, 'a\nb', 'up to two spaces');
  assert.equal(indentText('a\nb', 0, 3, true), null, 'nothing to un-indent');
  edits += 10;
}

// 311: nested blocks. A while takes its body; an else stands at its if's depth; an indent
// takes a line's whole block a level deeper, an outdent moves it out below the block above.
{
  const nest = ['while W', '  if X', '    a', '  else', '    b', '  c', 'd'];
  assert.equal(blockLen(lines(nest), 0), 6, 'a while takes its body, nested blocks too');
  assert.equal(blockLen(lines(nest), 1), 4, 'a nested if takes its else');
  edit(setIndent(lines(nest), 5, false), ['while W', '  if X', '    a', '  else', '    b', 'c', 'd'], 'outdent from a while body');
  edit(setIndent(lines(nest), 2, false), ['while W', '  if X', '  else', '    b', '  a', '  c', 'd'], 'outdent from a nested if: below its else, a level up');
  edit(setIndent(lines(['while W', '  if Y', '  if X', '    b']), 2, true), ['while W', '  if Y', '    if X', '      b'], 'an if indents with its body');
  edit(setIndent(lines(['while W', '  a', '  if X', '    b']), 2, true), ['while W', '  a', '  if X', '    b'], 'never under a plain line');
  // 390: Tab / Shift+Tab in Blocks: an `if` with a two-line body indents as a group and
  // un-indents back; the selected row follows the line; a refused move leaves all put.
  {
    const start = ['while W', '  a', 'if X', '  b', '  c'];
    const inn = indentRow(lines(start), 2, true);
    edit(inn.entries, ['while W', '  a', '  if X', '    b', '    c'], 'Tab: the if and its body');
    assert.equal(inn.row, 2);
    const out = indentRow(inn.entries, 2, false);
    edit(out.entries, start, 'Shift+Tab undoes it');
    assert.equal(out.row, 2);
    const moved = indentRow(lines(['if X', '  a', '  b']), 1, false);
    edit(moved.entries, ['if X', '  b', 'a'], 'an un-indent moves the line below its block');
    assert.equal(moved.row, 2, 'and the selection with it');
    // 493: a drag's selection too, whether its line moves or another passes over it.
    const dragged = moveLines(tagged(lines(['a', 'b', 'c'])), 0, 2);
    assert.deepEqual([0, 1, 2, -1].map((i) => rowOf(dragged, i)), [2, 0, 1, -1]);
    const refused = indentRow(lines(['a', 'b']), 1, true);
    edit(refused.entries, ['a', 'b'], 'a refused indent does nothing');
    assert.equal(refused.row, 1);
  }
  edit(removeLine(lines(nest), 0), ['if X', '  a', 'else', '  b', 'c', 'd'], 'a removed while lifts its body a level');
  edit(tidy(lines(['while W', '    a'])), ['while W', '  a'], 'tidy: no deeper than one below the block line');
  assert.deepEqual(insertLine(['while credits < 3000', '  idle'], 0, 'if credits > 0'), { lines: ['while credits < 3000', '  if credits > 0', '    ', '  idle'], last: 2 });
  assert.deepEqual(insertLine(['if X', '  if Y', '    a'], 2, '  else'), { lines: ['if X', '  if Y', '    a', '  else', '    '], last: 4 });
  // 374: `until done:` opens a block like a while: a body, no else.
  assert.equal(blockLen(lines(['until done:', '  a', '  b', 'c']), 0), 3, 'an until done takes its body');
  edit(tidy(lines(['until done:', '    a'])), ['until done:', '  a'], 'tidy: one below an until done');
  assert.deepEqual(insertLine(['idle'], 0, 'until done:'), { lines: ['idle', 'until done:', '  '], last: 2 });
  assert.deepEqual(insertLine(['until done:', '  '], 0, 'build solar panel up to 2'), { lines: ['until done:', '  build solar panel up to 2', '  '], last: 1 });
}
edits += 16;

// That every quest picture and every building, project, research, nav and resource row has
// its file under src/assets/ is hh-core's fast-lane test (crates/hh-core/src/tests/art.rs, 362).
// Every Act 1 quest (1.1-1.7: the chain before Act 2's opener, numbered by the engine, 1.2
// Smelting since 288; no side quest since 513: 1.c, Blueprints for Everyone, went in 129, and 288
// moved 1.b and 1.d to Act 2 as 2.a and 2.b) carries one.
const act1 = act1Quests();
assert.equal(act1.length, 7, 'Act 1 has 7 quests');
assert.ok(!content('events.json').some((e) => /^1\./.test(e.beat ?? '')), 'and no side quest');
for (const e of act1) assert.ok(e.picture, `${e.beat ?? e.title} ${e.id} carries a picture`);

// The nav grid's tiles (Matt, 2026-11-26): the open ones packed in content order, no blank
// cells; the utility tiles are nav.json's last rows, so they follow the last open play tile.
{
  const t = (id, visible) => ({ id, visible });
  const ids = (tiles) => navSlots(tiles).map((c) => c.id);
  assert.deepEqual(ids([t('a', true), t('b', false), t('c', true), t('d', false)]), ['a', 'c']);
  assert.deepEqual(ids([t('a', false)]), []);
  const nav = content('nav.json');
  // Read row by row in two columns (Matt, 124): Buildings, Research / Commands, Programs /
  // Launch Pads, Projects / ... / Achievements, Story / Stats, Menu.
  const head = ['buildings', 'research', 'commands', 'programs', 'launch_pads', 'projects'];
  const utility = ['achievements', 'story', 'stats', 'menu'];
  assert.deepEqual(nav.slice(0, 6).map((n) => n.id), head, 'the play tiles lead in their order');
  assert.deepEqual(nav.slice(-4).map((n) => n.id), utility, 'the utility tiles are the last rows');
  const early = nav.map((n) => t(n.id, n.visible.type === 'always'));
  // 337: Achievements opens with Act 2.
  assert.deepEqual(ids(early), ['buildings', 'commands', ...utility.slice(1)], 'a new game packs its open tiles');
}
// 50x and 200x wait for Accelerated Scheduling (amendment #3261); a faster speed drops to 10x.
// 398: the speeds are the view's (`game_speeds`, `slow_speed_max`).
const sv = { game_speeds: [0, 1, 3, 10, 50, 200], slow_speed_max: 10 };
assert.deepEqual(speedsOffered(sv, false), [0, 1, 3, 10]);
assert.deepEqual(speedsOffered(sv, true), [0, 1, 3, 10, 50, 200]);
assert.deepEqual([offeredSpeed(sv, 200, false), offeredSpeed(sv, 50, false), offeredSpeed(sv, 3, false), offeredSpeed(sv, 200, true)], [10, 10, 3, 200]);
assert.deepEqual([isSpeed(sv, 3), isSpeed(sv, 2000), isSpeed(sv, '3')], [true, false, false]);
edits += 4;

// Act scenes (story.ts `scenePages`, docs/rulings/story-ui.md *Act scenes*): a new game opens
// on Act 1's, replacing its first quest's intro; an act boundary plays the next act's after
// the finished quest's completion, alone and last; each once a career, never under the
// autopilot or at a load.
{
  const slide = (id, o = {}) => ({ id, card: false, image: id, title: '', text: `${id} text`, view: null, pan: null, ...o });
  const sc = (id, act, quest) => ({ id, act, name: id, quest, title: quest, summary: ['Where.', 'Now.'], goal: 'Go.', picture: null, slides: [slide(`${id}_card`, { card: true, title: `Act ${act}`, text: '' }), slide(`${id}_1`)] });
  const scenes = [sc('act1', 1, 'q1'), sc('act2', 2, 'q2')];
  const opts = { pilot: false, hideSeen: true, fill: fillRate, scenes };
  const q1 = { id: 'q1', title: 'Q1', goal: 'Do it.', story: ['Begin.'], picture: null, act: 1 };
  const fresh = { run: 1, day: 0, story: [], event_texts: [], project_done: [], quest: q1, completed_quests: [], saga: { ended: 0 } };
  const t = newTold();
  const opening = tellPages(fresh, 'intro', t, opts);
  assert.deepEqual(opening.map((p) => [p.quest, p.kind, p.task]), [['act1', 'slide', undefined], ['act1', 'slide', undefined], ['q1', 'story', 'Go.']], 'a new game: the card, the slides, the objective modal (no intro)');
  assert.equal(opening[2].text, 'Where.\n\nNow.');
  assert.deepEqual([...t.scenes], ['act1']);
  const q2 = { ...q1, id: 'q2', act: 2 };
  const done1 = { id: 'q1', title: 'Q1', summary: '', goal: 'Do it.', reward: '', effect: '', body: '', chain: true, story: ['Begin.'], payoff: ['Paid.'], picture: null };
  const boundary = { ...fresh, day: 9, quest: q2, story: [done1], event_texts: [{ id: 'e', title: 'E', summary: 'e line', goal: '', reward: '', effect: '', body: '', rate: null }], completed_quests: ['q1'] };
  const shift = tellPages(boundary, 'play', t, opts);
  assert.deepEqual(shift.map((p) => [p.quest, p.kind]), [['e', 'story'], ['q1', 'payoff'], ['act2', 'slide'], ['act2', 'slide'], ['q2', 'story']], 'a boundary: the trigger popups, the completion, then the scene alone');
  assert.equal(shift[1].close, 'Continue');
  const again = newTold();
  again.scenes.add('act1');
  assert.deepEqual(tellPages(fresh, 'intro', again, opts).map((p) => p.kind), ['story'], 'a scene already played: the intro as before');
  const pilot = newTold();
  pilot.lastQuest = 'q1';
  pilot.lastAct = 1;
  tellPages(boundary, 'play', pilot, { ...opts, pilot: true });
  assert.deepEqual([...pilot.scenes], [], 'the autopilot plays no scene');
  // ...nor does one play later mid-act, there or after a load (a save from before scenes).
  const q3 = { ...q1, id: 'q3', act: 2 };
  const done2 = { ...done1, id: 'q2', payoff: [] };
  const inAct = { ...boundary, quest: q3, story: [done2], event_texts: [], completed_quests: ['q1', 'q2'] };
  assert.deepEqual(tellPages(inAct, 'play', pilot, opts).map((p) => p.quest), ['q2', 'q3'], 'after the autopilot: no scene mid-act');
  const loaded = newTold();
  tellPages({ ...boundary, story: [], event_texts: [] }, 'load', loaded, opts);
  assert.deepEqual(tellPages(inAct, 'play', loaded, opts).map((p) => p.kind), ['payoff', 'story'], 'after a load: no scene mid-act');
  // One tell finishing the act's last quest and its first: the scene stands in for the
  // first's intro, before its completion.
  const jump = newTold();
  jump.lastQuest = 'q1';
  jump.lastAct = 1;
  const both = tellPages({ ...inAct, story: [done1, done2] }, 'play', jump, opts);
  assert.deepEqual(both.map((p) => [p.quest, p.kind]), [['q1', 'payoff'], ['act2', 'slide'], ['act2', 'slide'], ['q2', 'story'], ['q2', 'payoff'], ['q3', 'story']], 'a jump across: completion, scene, then the rest');
  assert.deepEqual(scenePages(scenes[0]).at(-1).picture, null);
  // 261: an objective's own painting (a scene panel) replaces its quest's picture.
  const painted = scenePages({ ...scenes[1], picture: 'quest_pic', panel: 'countdown' }).at(-1);
  assert.deepEqual([painted.picture, painted.panel], [null, 'countdown'], "an objective's panel replaces its quest's picture");
  assert.deepEqual(scenePages({ ...scenes[1], picture: 'quest_pic', panel: null }).at(-1).picture, 'quest_pic');
  edits += 1;
}

// Big beats (story.ts `beatsDue`, 215): a fall beat at each fall in its span, a modal beat one
// normal modal with its painting, a year beat once a timeline when the calendar hook gives a
// year (`calendarYear`: the engine's `saga.year`, 216; null in Act 1), nothing at a load or
// under the autopilot; a played beat's id is what Story's Scenes lists.
{
  const slide = (id) => ({ id, card: false, image: id, title: '', text: `${id} text`, view: null, pan: null });
  const beat = (id, trigger, slides, modal = false) => ({ id, act: null, trigger, modal, name: id, quest: '', title: '', summary: [], goal: '', picture: null, slides: slides.map(slide) });
  const scenes = [
    beat('forum', { on: 'year', year: 2140, timelines: { from: 1, to: 1 } }, ['f1', 'f2']),
    beat('first_fall', { on: 'fall', falls: { from: 1, to: 1 } }, ['a', 'b']),
    beat('fall_again', { on: 'fall', falls: { from: 2 } }, ['m'], true),
    beat('forum_short', { on: 'year', year: 2140, timelines: { from: 3 } }, ['s']),
  ];
  const fell = (n) => Array.from({ length: n }, () => ({ outcome: 'fell' }));
  const view = (falls, timeline = 1, extra = []) => ({ run: 3, day: 5, story: [], event_texts: [], project_done: [], quest: null, completed_quests: ['q0'], saga: { ended: falls, history: [...fell(falls), ...extra], timeline: { number: timeline } } });
  const opts = (o = {}) => ({ pilot: false, hideSeen: true, fill: fillRate, scenes, ...o });
  const t = newTold();
  assert.deepEqual(tellPages(view(0), 'load', t, opts()), [], 'a load: nothing');
  assert.equal(calendarYear(view(0)), null, 'Act 1: no calendar year');
  assert.equal(calendarYear({ saga: { year: 2140 } }), 2140, "Act 2: the engine's year");
  assert.deepEqual(tellPages(view(0), 'play', t, opts()), [], 'no year: the forum waits');
  // The real hook: the forum comes at 2140 in timeline 1 on its own (216).
  const real = newTold();
  const at = (year) => ({ ...view(0), saga: { ...view(0).saga, year } });
  tellPages(at(2139), 'load', real, opts({ calendar: calendarYear }));
  assert.deepEqual(tellPages(at(2139), 'play', real, opts({ calendar: calendarYear })), [], '2139: not yet');
  assert.deepEqual(tellPages(at(2140), 'play', real, opts({ calendar: calendarYear })).map((p) => p.quest), ['forum', 'forum'], '2140: the forum, on its own');
  const first = tellPages(view(1, 2), 'play', t, opts());
  assert.deepEqual(first.map((p) => [p.quest, p.kind]), [['first_fall', 'slide'], ['first_fall', 'slide']], 'the first fall: its scene, no objective');
  assert.deepEqual(tellPages(view(1, 2), 'play', t, opts()), [], 'once');
  const second = tellPages(view(2, 3), 'play', t, opts());
  assert.deepEqual(second.map((p) => [p.quest, p.kind, p.panel, p.close, p.title]), [['fall_again', 'story', 'm', 'OK', 'fall_again']], 'a later fall: one modal, its painting');
  assert.equal(tellPages(view(3, 4), 'play', t, opts()).length, 1, 'every later fall');
  assert.deepEqual(tellPages(view(3, 4, [{ outcome: 'super' }]), 'play', t, opts()), [], 'a super timeline is no fall');
  assert.ok(t.scenes.has('first_fall') && t.scenes.has('fall_again') && !t.scenes.has('forum'), 'played beats count as played');
  // The calendar hook given a year: the forum in timeline 1 once, the short form each timeline from 3.
  const cal = (y) => opts({ calendar: () => y });
  const y = newTold();
  tellPages(view(0), 'load', y, cal(2139));
  assert.deepEqual(tellPages(view(0), 'play', y, cal(2139)), [], 'before the year');
  assert.deepEqual(tellPages(view(0), 'play', y, cal(2140)).map((p) => p.quest), ['forum', 'forum'], 'the year comes: the forum');
  assert.deepEqual(tellPages(view(0), 'play', y, cal(2141)), [], 'once a timeline');
  assert.deepEqual(tellPages(view(2, 2), 'play', y, cal(2140)).map((p) => p.quest), ['first_fall', 'first_fall', 'fall_again'], 'two falls in one tell: each its beat; timeline 2: not the forum (nor the short form)');
  assert.deepEqual(tellPages(view(2, 3), 'play', y, cal(2140)).map((p) => p.quest), ['forum_short'], 'timeline 3: the short form');
  assert.deepEqual(tellPages(view(3, 4), 'play', y, cal(2140)).map((p) => p.quest), ['fall_again', 'forum_short'], 'and again in timeline 4');
  // Under the autopilot the occasion passes unplayed; a load marks what has come.
  const p = newTold();
  tellPages(view(0), 'load', p, opts());
  assert.deepEqual(tellPages(view(1, 2), 'play', p, opts({ pilot: true })), []);
  assert.ok(!p.scenes.has('first_fall'), 'the autopilot: not played');
  assert.deepEqual(tellPages(view(1, 2), 'play', p, opts()), [], '...nor later');
  const l = newTold();
  assert.deepEqual(tellPages(view(1, 2), 'load', l, cal(2150)), [], 'a load past the year and a fall: nothing');
  assert.deepEqual(tellPages(view(1, 2), 'play', l, cal(2150)), []);
  assert.deepEqual(beatPages(scenes[1]).map((p) => p.slide.id), ['a', 'b']);
  // 478: Pause stands on a big beat's last slide, never on an act scene's (its modal has it).
  const two = beatPages(scenes[1]);
  assert.deepEqual([endsScene(two, scenes), endsScene(two.slice(1), scenes)], [false, true]);
  assert.equal(endsScene([two[1], { quest: 'q', kind: 'story' }], scenes), true, 'another page due after it');
  assert.equal(endsScene([{ quest: 'act9', kind: 'slide' }, { quest: 'q', kind: 'story' }], [{ id: 'act9', trigger: null }]), false);
  assert.deepEqual(anyScenePages(scenes[2]).map((p) => p.kind), ['story']);
  // A kill beat (261, Matt): the first scout destroyed in any timeline, once a career; a
  // timeline whose kill passed unplayed (the autopilot) leaves it to the next.
  const fk = [beat('first_kill', { on: 'scout_kills', kills: { from: 1, to: 1 }, timelines: { from: 1 } }, ['k1', 'k2'])];
  const kv = (timeline, destroyed) => ({ ...view(timeline - 1, timeline), swarm: { waves: 1, destroyed } });
  const k = newTold();
  tellPages(kv(1, 0), 'load', k, opts({ scenes: fk }));
  assert.deepEqual(tellPages(kv(1, 1), 'play', k, opts({ scenes: fk, pilot: true })), [], 'timeline 1: the autopilot kill');
  assert.deepEqual(tellPages(kv(2, 0), 'play', k, opts({ scenes: fk })), []);
  assert.deepEqual(tellPages(kv(2, 1), 'play', k, opts({ scenes: fk })).map((p) => p.quest), ['first_kill', 'first_kill'], "timeline 2's first kill: the beat");
  assert.deepEqual(tellPages(kv(3, 0), 'play', k, opts({ scenes: fk })), []);
  assert.deepEqual(tellPages(kv(3, 1), 'play', k, opts({ scenes: fk })), [], 'once a career');
  // Cheats' Play scene (the id alone) doesn't use it up.
  const c = newTold();
  tellPages(kv(1, 0), 'load', c, opts({ scenes: fk }));
  c.scenes.add('first_kill');
  assert.deepEqual(tellPages(kv(1, 1), 'play', c, opts({ scenes: fk })).map((p) => p.quest), ['first_kill', 'first_kill'], 'after a cheat preview: the real kill still plays it');
  // ATLAS met (306): the beat once a career, when the view first has him; a load with him
  // already met plays nothing.
  const am = [beat('atlas_first', { on: 'atlas_met' }, ['atlas_1', 'atlas_2'])];
  const av = (timeline, met) => ({ ...view(timeline - 1, timeline), atlas: met ? { countdown: 30 } : null });
  const a = newTold();
  tellPages(av(1, false), 'load', a, opts({ scenes: am }));
  assert.deepEqual(tellPages(av(1, false), 'play', a, opts({ scenes: am })), [], 'not met: nothing');
  assert.deepEqual(tellPages(av(1, true), 'play', a, opts({ scenes: am })).map((p) => p.quest), ['atlas_first', 'atlas_first'], 'met: his two slides');
  assert.deepEqual(tellPages(av(2, true), 'play', a, opts({ scenes: am })), [], 'once a career');
  const al = newTold();
  assert.deepEqual(tellPages(av(2, true), 'load', al, opts({ scenes: am })), [], 'a load past it: nothing');
  assert.deepEqual(tellPages(av(2, true), 'play', al, opts({ scenes: am })), []);
  edits += 1;
}

// The story modal's popups (story.ts `tellPages`): each told once per run, a seen event hidden
// with "Hide popups" on, nothing marked seen under the autopilot or at a load.
{
  const ev = (id) => ({ id, title: id, summary: `${id} line`, goal: '', reward: '', effect: 'Rate {rate}.', body: '', rate: '0.199' });
  const view = (run, events, quest = null, done = [], ended = 0) => ({ run, day: 5, story: [], event_texts: events, project_done: done, quest, completed_quests: ['q0'], saga: { ended } });
  const opts = (o = {}) => ({ pilot: false, hideSeen: true, fill: fillRate, ...o });
  const t = newTold();
  const first = tellPages(view(1, [ev('burnout')]), 'play', t, opts());
  assert.equal(first.length, 1);
  assert.equal(first[0].text, 'burnout line');
  assert.equal(first[0].effect, 'Rate +0.2/day.');
  assert.equal(tellPages(view(1, [ev('burnout')]), 'play', t, opts()).length, 0, 'told once a run');
  assert.equal(tellPages(view(2, [ev('burnout')]), 'play', t, opts()).length, 0, 'seen: hidden with Hide popups on');
  assert.equal(tellPages(view(3, [ev('burnout')]), 'play', t, opts({ hideSeen: false })).length, 1, 'seen: shown with it off');
  const quiet = newTold();
  assert.equal(tellPages(view(1, [ev('a')]), 'play', quiet, opts({ pilot: true })).length, 0);
  assert.equal(tellPages(view(1, [ev('b')]), 'load', quiet, opts()).length, 0);
  assert.deepEqual([...quiet.seenPopups], [], 'the autopilot and a load mark nothing seen');
  const q = { id: 'q1', title: 'Q1', summary: '', goal: 'Do it.', reward: '', effect: '', body: '', story: ['Begin.'], picture: null };
  const opened = tellPages(view(1, [], q), 'play', newTold(), opts());
  assert.deepEqual(opened.map((p) => [p.text, p.task]), [['Begin.', 'Do it.']], 'a new quest opens with its task last');
  assert.equal(opened.at(-1).close, undefined, 'a quest intro ends on Begin');
  const epilogue = tellPages(view(1, [], { ...q, id: 'qepilogue' }), 'play', newTold(), opts());
  assert.equal(epilogue.at(-1).close, 'OK', "the Epilogue's intro ends on OK (Matt, 165)");
  // A quest boundary is two modals (139): the finished quest's completion (its payoff if
  // any, then its own reward, if any) and the next quest's intro (its story, its goal
  // last, never a reward).
  const done0 = (payoff, reward = '20 propellant.') => ({ id: 'q0', title: 'Q0', summary: '', goal: 'Did.', reward, effect: '', body: '', chain: true, story: ['Was.'], payoff, picture: null });
  const q2 = { ...q, reward: 'Its own.', story: ['One.', 'Two.\n\nTwo, second paragraph.'] };
  const shift = (payoff, reward) => {
    const tt = newTold();
    tt.lastQuest = 'q0';
    return tellPages({ ...view(1, [], q2), story: [done0(payoff, reward)] }, 'play', tt, opts());
  };
  const rows = (ps) => ps.map((p) => [p.quest, p.kind, p.text, p.task, p.reward]);
  const intro = [
    ['q1', 'story', 'One.', undefined, undefined],
    ['q1', 'story', 'Two.\n\nTwo, second paragraph.', 'Do it.', undefined],
  ];
  const bare = shift([]);
  assert.deepEqual(rows(bare), [['q0', 'payoff', '', undefined, '20 propellant.'], ...intro], 'no payoff: a completion of its title and reward, then the intro');
  assert.deepEqual(paragraphsOf(bare[2].text), ['Two.', 'Two, second paragraph.'], 'a panel keeps its paragraphs');
  assert.deepEqual(rows(shift(['Paid.'])), [['q0', 'payoff', 'Paid.', undefined, '20 propellant.'], ...intro], 'a payoff carries its own reward');
  assert.deepEqual(rows(shift(['Paid.'], '')), [['q0', 'payoff', 'Paid.', undefined, undefined], ...intro], 'no reward: no Reward line (1.6)');
  assert.equal(shift([])[0].close, 'Continue', 'a completion ends on its own button');
  const alone = newTold();
  alone.lastQuest = 'q0';
  assert.equal(tellPages({ ...view(1, []), story: [done0([])] }, 'play', alone, opts()).at(-1).close, 'OK', 'a completion nothing follows closes on OK');
  // A chain quest never shown active (finished at once) gets its intro, then its completion.
  const skipped = tellPages({ ...view(1, [], q2), story: [done0(['Paid.'])] }, 'play', newTold(), opts());
  assert.deepEqual(skipped.map((p) => [p.quest, p.kind, p.task, p.reward]).slice(0, 2), [['q0', 'story', 'Did.', undefined], ['q0', 'payoff', undefined, '20 propellant.']], 'skipped: its intro, then its completion');
  // Replay (Story): the intro, then the completion; a side quest's popup: its goal only.
  assert.deepEqual(rows(replayPages(done0([]))), [['q0', 'story', 'Was.', 'Did.', undefined], ['q0', 'payoff', '', undefined, '20 propellant.']], 'replay: intro, then completion');
  assert.deepEqual(rows(sideQuestPages({ ...q2, story: [] })), [['q1', 'story', '', 'Do it.', undefined]], 'a side quest popup: its goal, no reward');
  const pd0 = { id: 'p0', name: 'P0', day: 4, completion: 1, costs: { credits: '100' } };
  const side = tellPages({ ...view(1, []), story: [{ ...done0([]), id: 's1', chain: false }] }, 'play', newTold(), opts());
  assert.deepEqual(rows(side), [['s1', 'payoff', '', undefined, '20 propellant.']], 'a side completion: no story stand-in');
  // Due together (140): the trigger-based popups first (a side quest, an event, a project),
  // then the boundary last and unbroken: the completion, then the next quest's intro.
  {
    const tt = newTold();
    tt.lastQuest = 'q0';
    const all = tellPages({ ...view(1, [ev('beat')], q2, [pd0]), story: [done0([]), { ...done0([]), id: 's1', chain: false }] }, 'play', tt, opts());
    assert.deepEqual(
      all.map((p) => [p.quest ?? p.title, p.kind]),
      [['s1', 'payoff'], ['beat', 'story'], ['p0', 'payoff'], ['q0', 'payoff'], ['q1', 'story'], ['q1', 'story']],
      'triggers first, then the completion and the intro together',
    );
  }
  // A project completion: its own popup each completion, never at a load or under the pilot.
  const pd = (completion) => ({ id: 'p1', name: 'P1', day: 4, completion, costs: { credits: '100' } });
  const pt = newTold();
  assert.equal(tellPages(view(1, [], null, [pd(1)]), 'load', pt, opts()).length, 0, 'a load tells no project');
  const done2 = tellPages(view(1, [], null, [pd(1), pd(2)]), 'play', pt, opts());
  assert.deepEqual(done2.map((p) => [p.title, p.project?.id]), [['P1', 'p1']], 'the second completion pops up alone');
  assert.equal(tellPages(view(1, [], null, [pd(1), pd(2)]), 'play', pt, opts()).length, 0, 'told once');
  assert.equal(tellPages(view(2, [], null, [pd(1)]), 'play', pt, opts({ pilot: true })).length, 0, 'nothing under the pilot');
  assert.equal(tellPages(view(3, [], null, [pd(1)]), 'play', pt, opts()).length, 1, 'a run project again next run');
  // A new timeline starts again at run 1: its completions and events are new (134).
  assert.equal(tellPages(view(1, [], null, [pd(1)], 1), 'play', pt, opts()).length, 1, 'run 1 of the next timeline');
  assert.equal(tellPages(view(1, [ev('late')], null, [], 1), 'play', pt, opts()).length, 1, 'an event in the next timeline');
  assert.equal(tellPages(view(1, [ev('late')], null, [], 1), 'play', pt, opts()).length, 0, 'told once there too');
  clearTold(t);
  assert.equal(t.seenPopups.size + t.stories.size, 0);
  edits += 29;
}

// One text per purpose (Matt, 141): Burnout's popup is both its story panels, the effect on the
// last; a side quest's payoff (2.h, amendment #4248) heads its completion, its Reward under it.
{
  const burnout = { id: 'boredom_bites', title: 'Burnout', summary: 's', goal: '', reward: '', effect: 'Rate {rate}.', body: '', rate: '0.199', story: ['One.', 'Two.'] };
  const pages = eventPages(burnout, fillRate);
  assert.deepEqual(pages.map((p) => p.text), ['One.', 'Two.']);
  assert.ok(!pages[0].effect && pages[1].effect === 'Rate +0.2/day.');
  const side = { id: 'qbig_launch', title: '2.h', summary: '', goal: 'Do.', reward: 'More pay.', effect: '', body: '', chain: false, story: ['Begin.'], payoff: ['Paid.'], picture: null };
  const done = completionPages(side, 'OK');
  assert.equal(done.length, 1);
  assert.deepEqual([done[0].kind, done[0].text, done[0].reward], ['payoff', 'Paid.', 'More pay.']);
  // Live: a side quest completed this tick pops its completion through tellPages.
  const live = tellPages({ run: 1, day: 5, story: [side], event_texts: [], project_done: [], quest: null, completed_quests: ['qbig_launch'], saga: { ended: 0 } }, 'play', newTold(), { pilot: false, hideSeen: true, fill: fillRate });
  assert.deepEqual(live.map((p) => [p.quest, p.kind, p.text, p.reward]), [['qbig_launch', 'payoff', 'Paid.', 'More pay.']]);
  edits += 6;
}

// The Buildings view's rows (144): sections packed by fit, sizes that only grow.
{
  const rows = (secs, cols) => packSections(secs.map(([cat, size]) => ({ cat, size })), cols).map((r) => r.cats.join('+'));
  // Early run 1 at 3 columns: Core (Data Center, Solar Panel) with Capacity (Storage Depot),
  // then Extraction, Processing and Trade (one each); a section with nothing shown is skipped.
  const early = [['core', 2], ['capacity', 1], ['extraction', 1], ['processing', 1], ['trade', 1], ['science', 0]];
  assert.deepEqual(rows(early, 3), ['core+capacity', 'extraction+processing+trade']);
  // A narrower window splits sooner.
  assert.deepEqual(rows(early, 2), ['core', 'capacity+extraction', 'processing+trade']);
  // An unlock that overflows a row splits it; the earlier row keeps its key.
  assert.deepEqual(rows([['core', 2], ['capacity', 2], ['extraction', 1]], 3), ['core', 'capacity+extraction']);
  assert.equal(packSections([{ cat: 'core', size: 2 }, { cat: 'capacity', size: 2 }], 3)[0].key, 'core');
  // A section wider than a row stands alone; nothing joins its last line.
  assert.deepEqual(rows([['processing', 4], ['trade', 1], ['science', 1]], 3), ['processing', 'trade+science']);
  // Sizes only grow: a building no longer shown still counts for the run.
  const seen = new Map();
  grownSizes(seen, [{ id: 'battery', category: 'capacity' }, { id: 'storage_depot', category: 'capacity' }]);
  assert.equal(grownSizes(seen, [{ id: 'storage_depot', category: 'capacity' }]).get('capacity'), 2);
  edits += 6;
}

// The Timeline view's data from the engine's view (243): a hand-built `View.saga` with a
// chronicle in timeline 1 (an Act 1 run, a gap, a calendar run) and one past timeline.
{
  const dpy = 365;
  const rec = (value, timeline, waves, bonus) => ({ value, timeline, waves, bonus });
  const records = { credits: rec('33700', 2, 2, '1.2'), credit_mult: '1.02', insight: rec('0', 0, 0, '1'), insight_carry: '0.1', insight_start: '0', earth_tech: rec('500', 1, 0, '1'), focus_base: '0.0012', wave_step: '0.1', axes: [{ axis: 'humanist', invested: rec('0', 0, 0, '1'), rank: 0, cross_factor: '1' }] };
  const run = (r, start, end, o = {}) => ({ run: r, start, end, days: 100, credits: '500', he3: '20', shipments: 4, best_launch: '90', peak_energy: '3', buildings: 10, ended: end ? 'retired' : null, ...o });
  const t1 = {
    act1_days: 200,
    runs: [run(1, { day: 0, act1: true }, { day: 100, act1: true }), run(2, { day: 150, act1: true }, { day: 7300 + 365 }), run(3, { day: 7300 + 365 * 6 }, null)],
    samples: [
      { day: 7300, earth_tech: '0', fleet: '0', credits: '0', ideology: { humanist: '10' } },
      { day: 7665, earth_tech: '40', fleet: '0', credits: '900', ideology: { humanist: '50' } },
      { day: 7665 + 730, earth_tech: '60', fleet: '0', credits: '900' },
      { day: 7300 + 365 * 6, earth_tech: '80', fleet: '0', credits: '900', ideology: { humanist: '20' } },
    ],
    pins: [
      { at: { day: 50, act1: true }, kind: 'quest', id: 'q1' },
      { at: { day: 7400 }, kind: 'earth_tech', id: 'e1' },
      { at: { day: 7500 }, kind: 'research', id: 'r1' },
      { at: { day: 7600 }, kind: 'achievement', id: 'a1' },
    ],
  };
  const pastEnd = { number: 1, days: 36500, year: 2200, outcome: 'fell', credits_earned: '33700', battles: [{ wave: 1 }], chronicle: { runs: [run(1, { day: 0 }, { day: 36500 }, { ended: 'fell' })], samples: [], pins: [] } };
  const view = (number, chronicle, history = []) => ({
    day: 12,
    career: { retirements: 2 },
    ideology: [{ axis: 'humanist' }],
    run_stats: { credits_earned: '77', shipments: 1, best_launch: '5', shipped: { he3: '3' } },
    saga: {
      timeline: { number, day: 7300 + 365 * 7, chronicle },
      year: 2127, arrival_year: 2200, start_year: 2100, act2_year: 2120, days_per_year: dpy, retire_years: '5',
      back_online_year: 2132, credits_earned: '950', records, ended: history.length, history,
      pins: { 'quest:q1': { name: 'Quest One', opened: 'a goal' }, 'earth_tech:e1': { name: 'Prefab', opened: 'a thing' } },
      chart_now: { day: 0, earth_tech: '90', fleet: '4', credits: '950', ideology: { humanist: '25' } },
    },
  });
  const d = timelineFromView(view(1, t1));
  assert.equal(timelineFromView({ saga: { timeline: null, year: null } }), null, 'hidden before the reveal');
  assert.equal(headerParts(d, false).join(' · '), '2127 · 73 years to arrival (extrapolated) · 2 retirements · retire now: back online 2132');
  assert.equal(headerParts(d, true).join(' · '), '2127 → 2132 · 68 years to arrival (extrapolated) · 3 retirements · back online 2132');
  assert.equal(headerParts({ ...d, backOnline: null }, false)[3], 'no retirement now');
  // The axis ends at the arrival; past it, playing through the waves, the header says so.
  assert.equal(d.end, 2200);
  assert.equal(headerParts({ ...d, now: 2201.3, backOnline: null }, false).slice(0, 2).join(' · '), '2201 · the swarm arrived in 2200');
  // Act 1's band is 2100-2120, its days spread over it; the calendar runs from 2120.
  assert.deepEqual(d.current.act1, { from: 2100, to: 2120 });
  const segs = d.current.segments;
  assert.deepEqual(segs.map((s) => s.kind), ['run', 'gap', 'run', 'gap', 'run']);
  assert.equal(segs[0].end, 2110, "Act 1's run 1 ends at its day 100 of 200");
  assert.equal(segs[1].years, null, "Act 1's gap: before the calendar");
  assert.equal(segs[3].years, 5);
  assert.equal(segs[2].ended, 'Retired');
  // The current run: open, its figures live, ending now.
  const cur = segs[4];
  assert.ok(cur.current && cur.ended === null);
  assert.deepEqual([cur.end, cur.credits, cur.he3, cur.days], [2127, 77, 3, 12]);
  // A gap's card: Earth Tech and each axis's score at its two ends (the fade).
  assert.deepEqual(segs[3].held.map((h) => [h.label, h.from, h.to]), [['Earth Tech', 40, 80], ['Humanist', 50, 20]]);
  // Pins: milestone kinds only, named from the engine; achievements don't pin.
  assert.deepEqual(d.current.pins.map((p) => [p.kind, p.name, p.act1]), [['quest', 'Quest One', true], ['earth', 'Prefab', false], ['research', 'r1', false]]);
  // The chart: samples, then the live point; ideology null inside a gap.
  assert.equal(d.current.points.length, 5);
  assert.equal(d.current.points[2].ideology, null);
  assert.deepEqual(valuesOf(d.current.points[2], 'ideology', d.axes), [null]);
  assert.deepEqual(valuesOf(d.current.points[4], 'tech', d.axes), [90]);
  assert.equal(pointAt(d.current.points, 2121.2).year, 2121);
  // Before any end nothing passes down; after, the records in plain words.
  assert.deepEqual(d.passesDown, []);
  // 324: each record names its source timeline and wave bonus, in full sentences.
  assert.deepEqual(passesDown(records, 1).map((x) => x.text), [
    'Each arrival wave won in a timeline makes its records count 10% more. Each record below is the timeline whose boosted effect is best.',
    "Your credits record is Timeline 2's 33.7K credits, boosted ×1.2 by its 2 waves won: every new timeline gets ×1.02 credits.",
    "Your Earth Tech record is Timeline 1's 500 Earth Tech made (×1: no waves won): Focus starts at 0.12% in every new timeline.",
  ]);
  // 329: one decimal when the step isn't a whole percent (0.025 read "3% more").
  assert.match(passesDown({ ...records, wave_step: '0.025' }, 1)[0].text, /count 2\.5% more/);
  assert.deepEqual(passesDown(records, 1, { credits: 'c', axis: 'a', earth_tech: 'e' }).map((x) => x.hint), [undefined, 'c', 'e'], '489: how each levels off');
  assert.equal(waveBonusText(rec('1', 3, 2, '1.2')), '×1.2 (2 waves)');
  assert.equal(waveBonusText(rec('1', 3, 1, '1.1')), '×1.1 (1 wave)');
  assert.equal(recordSource(rec('1', 3, 0, '1')), 'Timeline 3, ×1 (no waves)');
  assert.equal(recordSource(rec('0', 0, 0, '1')), 'none yet');
  // A later timeline: no band, the arrival observed, the past one faded with its outcome
  // and the best for Compare.
  const later = timelineFromView(view(2, { runs: [run(1, { day: 0 }, null)], samples: [], pins: [] }, [pastEnd]));
  assert.equal(later.current.act1, null);
  assert.equal(later.arrivalBasis, 'observed');
  assert.equal(later.past[0].outcome, 'fell to wave 1, 2200');
  assert.equal(later.best.number, 1);
  assert.equal(later.past[0].segments[0].ended, 'Earth fell');
  assert.equal(outcomeText({ ...pastEnd, outcome: 'won', battles: [{ wave: 3 }], year: 2201 }), 'won at wave 3, 2201');
  // Pins: crowded ones merge; a cluster's width merges marks that would still overlap.
  const pin = (id, year) => ({ id, kind: 'research', name: id, opened: '', effects: [], year, act1: false });
  const x = (y) => (y - 2100) * 10;
  const m = clusterPins([pin('a', 2100), pin('b', 2101), pin('c', 2110), pin('d', 2111.5), pin('e', 2114)], x, 20);
  assert.deepEqual(m.map((k) => k.pins.length), [2, 2, 1]);
  assert.deepEqual(clusterPins([pin('a', 2100), pin('b', 2101), pin('c', 2103.2)], x, 20, 40).map((k) => k.pins.length), [3]);
  edits += 30;
}
{
  // Earth Tech's data shaping over the engine's view (224): a hand-built `View.earth_tech`,
  // every field of engine.ts's EarthTechUpgradeView and EarthTechTrackView given (tsc doesn't
  // check this file: a field added there is added here by hand).
  const up = (id, threshold, o = {}) => ({
    id, row: 1, threshold, name: id, description: `${id} does a thing.`, placeholder: true,
    reached: false, reached_day: null, held: false, waiting: false, seen_in: null, capstone: false, addon: null, axiom: null,
    known: false, parts: [], effects: [], addon_effects: [], ...o,
  });
  const part = (id, picked = false) => ({ id, name: id, description: '', picked, picked_day: null, seen_in: null, effects: [] });
  const track = (id, points, rate, upgrades, o = {}) => ({
    id, name: id[0].toUpperCase() + id.slice(1), description: '', locked: null, hidden: false, passive: true, points, ticked: false, rate,
    from_passive: '0.5', from_focus: '0', from_funnel: '0', from_proving_grounds: '0', from_project: '0', from_funds: '0',
    lever_text: '', lever_rows: 0, lever: '1', upgrades, ...o,
  });
  // Industry's 1,300 pick waits, and holds up nothing (293): its 1,600 comes at its points.
  const ind = track('industry', '1500', '5', [
    up('a', '200', { reached: true, held: true, reached_day: 400 }),
    up('pick', '1300', { reached: true, waiting: true, parts: [part('x'), part('y')] }),
    up('c', '1600'),
  ], { ticked: true });
  const sp = track('space', '100', '2', [up('d', '150', { seen_in: 1 }), up('e', '500')]);
  const fr = track('fringe', '0', '0', [up('f', '400')], { locked: 'Not open yet', passive: false });
  const v = {
    funnel: 50, funnel_step: 10, passive: '1', own_sources: [], gains: [], gap: null, from_funnel: '6', from_proving_grounds: '2', made: '100',
    targets: ['industry'], waiting: true, tracks: [ind, sp, fr],
  };
  // Next past the waiting pick; ETA at the track's rate.
  assert.equal(nextUpgrade(ind).id, 'c');
  assert.equal(toGoText(ind, 365), '20 days to go');
  assert.equal(nextUpgrade(sp).id, 'd');
  assert.equal(etaDays(sp, nextUpgrade(sp), 2), 25);
  assert.equal(etaDays(sp, nextUpgrade(sp), 0), null);
  assert.equal(toGoText(sp, 365), '25 days to go');
  assert.equal(toGoText(fr, 365), null);
  // An open track gaining nothing (Fringe unticked, 252): not "never at this rate to go".
  assert.equal(toGoText({ ...sp, rate: '0' }, 365), 'not growing now');
  assert.equal(etaText(100, 365), '100 days');
  assert.equal(etaText(730, 365), '2.0 years');
  // Labels: reached by name, seen before muted, else ??.
  assert.deepEqual(upgradeLabel(ind.upgrades[0]), { text: 'a', seen: false, unknown: false });
  assert.equal(upgradeLabel(sp.upgrades[0]).seen, true);
  assert.equal(upgradeLabel(sp.upgrades[1]).text, '??');
  // A calendar day: the start year plus whole years.
  assert.equal(calendarDateText(400, 2100, 365), '2101, day 36');
  // Where the funnel's and Proving Grounds' go: the engine's targets, by name.
  assert.deepEqual(targetNames(v), ['Industry']);
  assert.deepEqual(targetNames({ ...v, targets: ['industry', 'space'] }), ['Industry', 'Space']);
  // Names as prose (368), and the top's totals from the tracks' parts (a locked track's none).
  assert.equal(andList([]), '');
  assert.equal(andList(['Industry']), 'Industry');
  assert.equal(andList(['Industry', 'Fringe']), 'Industry and Fringe');
  assert.equal(andList(['Industry', 'Aerospace', 'Society']), 'Industry, Aerospace and Society');
  const tot = dayTotals([{ ...ind, from_focus: '0.25', from_funnel: '3', from_proving_grounds: '1' }, sp, { ...fr, from_passive: '9' }]);
  assert.deepEqual(tot, { own: 1.25, directed: 4, total: 5.25, funnel: 3, provingGrounds: 1 });
  // The popup's news: nothing on the first look, then what was reached since.
  assert.deepEqual(newlyReached(null, v), []);
  const before = reachedIds(v);
  assert.deepEqual([...before].sort(), ['a', 'pick']);
  const after = { ...v, tracks: [ind, { ...sp, upgrades: [up('d', '150', { reached: true }), sp.upgrades[1]] }, fr] };
  assert.deepEqual(newlyReached(before, after).map((x) => x.u.id), ['d']);
  // The shared rows (268): a track's slots by row, an empty row a null slot.
  const rowed = track('fringe', '0', '0', [up('r1', '1', { row: 1 }), up('r3', '3', { row: 3 })]);
  assert.deepEqual(slotsOf(rowed, 4).map((u) => u && u.id), ['r1', null, 'r3', null]);
  edits += 28;
}

// A rank's effect reads as a signed percent (515), never a bare multiplier.
assert.deepEqual(['1.15', '0.955', '0.85', '1', '0.2'].map(percentChange), ['+15%', '−4.5%', '−15%', '+0%', '−80%']);

// The Cortex's drawing places exactly content's nodes (223): a node added to or renamed in
// content/cortex.json needs its place in cortexLayout.ts.
{
  const tree = content('cortex.json');
  const nodes = tree.filter((r) => r.type === 'node').map((n) => ({ ...n, req: n.req ?? [] }));
  assert.deepEqual([...PLACES.keys()].sort(), nodes.map((n) => n.id).sort());
  // Its grammar (449, 455): a line a joined pair, no two crossing or touching but at a talent they
  // both join, and none within a few units of a talent it doesn't join. No two talents touch,
  // and all sit inside the rim.
  const lines = links(nodes).map((l) => ({ ...l, ps: linkPoints(l.from, l.to) }));
  const pairs = new Set(nodes.flatMap((n) => (n.req.length ? n.req : [null]).map((p) => [p ?? '', n.id].sort().join('|'))));
  assert.equal(lines.length, pairs.size);
  const segs = (ps) => ps.slice(1).map((p, k) => [ps[k], p]);
  /** How near point `p` comes to segment `a`-`b`. */
  const near = (p, [a, b]) => {
    const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1)));
    return Math.hypot(a[0] + t * dx - p[0], a[1] + t * dy - p[1]);
  };
  const side = (a, b, p) => Math.sign((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]));
  const cross = ([a, b], [c, d]) => side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
  const gap = (s, t) => (cross(s, t) ? 0 : Math.min(near(s[0], t), near(s[1], t), near(t[0], s), near(t[1], s)));
  for (const [i, l] of lines.entries()) {
    const name = `${l.from ?? 'core'}>${l.to}`;
    for (const m of lines.slice(i + 1)) {
      const met = [l.from, l.to].filter((x) => x === m.from || x === m.to);
      if (met.length === 0) {
        const g = Math.min(...segs(l.ps).flatMap((s) => segs(m.ps).map((t) => gap(s, t))));
        assert.ok(g > 8, `${name} and ${m.from ?? 'core'}>${m.to} come within ${g.toFixed(1)}`);
      } else {
        const hit = segs(l.ps).some((s) => segs(m.ps).some((t) => cross(s, t)));
        assert.ok(!hit, `${name} crosses ${m.from ?? 'core'}>${m.to}`);
      }
    }
    for (const n of nodes) {
      if (n.id === l.from || n.id === l.to) continue;
      const g = Math.min(...segs(l.ps).map((s) => near(PLACES.get(n.id), s))) - SIZE[n.kind];
      assert.ok(g > 8, `${name} comes within ${g.toFixed(1)} of ${n.id}`);
    }
  }
  for (const [i, n] of nodes.entries()) {
    const [x, y] = PLACES.get(n.id);
    assert.ok(Math.hypot(x, y) + SIZE[n.kind] < RIM_R - 20, `${n.id} is off the wheel`);
    for (const m of nodes.slice(i + 1)) {
      const [u, w] = PLACES.get(m.id);
      const g = Math.hypot(x - u, y - w) - SIZE[n.kind] - SIZE[m.kind];
      assert.ok(g > 12, `${n.id} and ${m.id} are ${g.toFixed(1)} apart`);
    }
  }
  // Knowledge Exchange is one node five times: its glyph is in every sector and nothing else's.
  const glyphs = SECTOR_DEFS.flatMap((sd) => sd.specs.map((sp) => [sp.s, sp.g]));
  assert.deepEqual(glyphs.filter(([s, g]) => s === 'exchange' || g === 'exchange'), SECTOR_DEFS.map(() => ['exchange', 'exchange']));
  edits += 2;
}

// Panel intros and help lines (242): placeholders fill by name, and content/panels.json
// and the components agree: every row's id is named in web/src, every id a component names
// is a row, and a component fills each of its row's vars.
{
  assert.equal(fillText('Adding goes to Program {program}.', { program: 'A' }), 'Adding goes to Program A.');
  assert.deepEqual(fillParts('a {x} b {y}', { x: 1, y: 'z' }), ['a ', 1, ' b ', 'z']);
  assert.deepEqual(fillParts('{x}', { x: 2 }), [2]);
  assert.throws(() => fillText('a {x}', {}), /no value for \{x\}/);
  assert.throws(() => rowById([{ id: 'a.b', place: 'p', text: 't' }], 'a.c'), /no row a\.c/);
  const rows = content('panels.json');
  const src = ['../src/', '../src/ui/']
    .map((d) => new URL(d, import.meta.url))
    .flatMap((d) => readdirSync(d).filter((f) => /\.tsx?$/.test(f)).map((f) => readFileSync(new URL(f, d), 'utf8')))
    .join('\n');
  // The help cards' rows (302) are named by their kind's prefix and the thing's id
  // (`resource_help.${id}`, helpText.ts and HelpCard.tsx).
  // 512: the engine names a program hover's `now.` row (`saidText`), and its own test holds the
  // rows to what it says.
  const byPrefix = (id) =>
    ['resource_help', 'term_help'].some((p) => id.startsWith(`${p}.`) && src.includes(`\`${p}.\${`)) || (id.startsWith('now.') && src.includes('panelText(s.row, vars)'));
  for (const r of rows) assert.ok(src.includes(`'${r.id}'`) || src.includes(`"${r.id}"`) || byPrefix(r.id), `panels.json ${r.id}: no component names it`);
  // What a component names: panelText's first argument, PanelLine's id (a literal or a
  // ternary of literals).
  const named = new Set();
  for (const m of src.matchAll(/panelText\(\s*['"]([^'"]+)['"]|<PanelLine\s+id=(\{[^}]*\}|"[^"]*")/g)) {
    if (m[1]) named.add(m[1]);
    else for (const q of m[2].matchAll(/['"]([^'"]+)['"]/g)) named.add(q[1]);
  }
  assert.ok(named.size > 40, `only ${named.size} panel text uses found`);
  const ids = new Set(rows.map((r) => r.id));
  for (const id of named) assert.ok(ids.has(id), `${id}: not a row of content/panels.json`);
  // 502: no text is read as a module loads (the rows come with the engine, after it): the
  // page would never open. A callback handed to a call counts as run; a getter doesn't.
  const loadReads = (file, text) => {
    const found = [];
    const walk = (n, live, parent) => {
      if (!n || typeof n !== 'object') return;
      if (Array.isArray(n)) return n.forEach((c) => walk(c, live, parent));
      const body = /^(FunctionDeclaration|FunctionExpression|ArrowFunctionExpression|MethodDefinition)$/.test(n.type);
      const runs = live && !(body && parent?.type !== 'CallExpression');
      if (runs && n.type === 'CallExpression' && n.callee.name === 'panelText') found.push(text.slice(n.start, n.end));
      for (const [k, c] of Object.entries(n)) if (c && typeof c === 'object' && k !== 'type') walk(c, runs, n);
    };
    walk(parseSync(file, text).program.body, true, null);
    return found;
  };
  assert.equal(loadReads('a.ts', "const a = [1].map(() => ({ x: panelText('a.b') }));").length, 1);
  assert.equal(loadReads('a.ts', "const a = { get x() { return panelText('a.b'); } }; const f = () => panelText('a.b');").length, 0);
  for (const d of ['../src/', '../src/ui/'].map((x) => new URL(x, import.meta.url))) {
    for (const f of readdirSync(d).filter((x) => /\.tsx?$/.test(x))) {
      assert.deepEqual(loadReads(f, readFileSync(new URL(f, d), 'utf8')), [], `${f}: text read before the engine loads`);
    }
  }
  edits += 8 + rows.length;
}

// 252: an arrival wave the engine's fight left unfinished at its tick limit ends in the replay
// at the record's last tick, lost; a finished one plays as stepped.
{
  const unfinished = { outcome: 'unfinished', ticks: 6000 };
  const frame = (tick, outcome = null) => ({ tick, outcome, ended_at: null });
  assert.equal(asRecorded(frame(5999), unfinished).outcome, null);
  assert.deepEqual(asRecorded(frame(6000), unfinished), { tick: 6000, outcome: 'lost', ended_at: 6000 });
  assert.equal(asRecorded(frame(6400), unfinished).outcome, 'lost');
  assert.equal(asRecorded(frame(9000), { outcome: 'won', ticks: 900 }).outcome, null);
  assert.equal(asRecorded(frame(900, 'won'), { outcome: 'won', ticks: 900 }).outcome, 'won');
  edits += 5;
}

// 341: a project card's merged sentence mixing a gain and a cost takes neither color.
{
  const it = (good, form = 'add') => ({ good, form });
  assert.equal(sentenceTone({ items: [it(true), it(true, 'name')] }), 'pos');
  assert.equal(sentenceTone({ items: [it(false)] }), 'neg');
  assert.equal(sentenceTone({ items: [it(true), it(false)] }), 'mixed');
  assert.equal(sentenceTone({ items: [it(false, 'name'), it(false)] }), 'neg');
  edits += 4;
}

// 396: the Menu's saves (saves.ts): which restart point is the game's, the autosaves that
// roll off, a libraries merge by name, the files' shapes, and the store's bookkeeping over
// `memoryDb` (an autosave never replaces a named save).
{
  const now = { seed: '7', tick: 900, run: 3, ended: 1, timeline: true };
  const p = { state: '{}', actions: 4, tick: 800, seed: '7', run: 3, ended: 1, timeline: true, revision: 1, configHash: 'c', when: '', seenPopups: [], seenScenes: [] };
  assert.equal(pointFits(p, 'run', now), true);
  assert.equal(pointFits({ ...p, run: 2 }, 'run', now), false, "another run's start");
  assert.equal(pointFits({ ...p, run: 1 }, 'timeline', now), true, "the timeline's start is its first run's");
  assert.equal(pointFits({ ...p, ended: 0 }, 'timeline', now), false, "another timeline's");
  assert.equal(pointFits({ ...p, tick: 901 }, 'run', now), false, 'ahead of the game');
  assert.equal(pointFits({ ...p, seed: '8' }, 'run', now), false);
  assert.equal(pointFits({ ...p, timeline: false }, 'timeline', now), false, 'Act 1 point, Act 2 game');
  assert.equal(pointFits(null, 'run', now), false);
  const meta = (id, kind, at, name = id) => ({ id, kind, name, at, revision: 1, configHash: 'c', when: '', size: 1, mark: id });
  const list = [meta('n1', 'named', 1, 'b'), ...[5, 9, 2, 7, 3, 8, 4].map((at) => meta(`a${at}`, 'auto', at)), meta('n2', 'named', 2, 'a')];
  assert.deepEqual(rolledOff(list, 5).sort(), ['a2', 'a3'], 'the oldest autosaves, never a named save');
  assert.deepEqual(rolledOff(list.slice(0, 4), 5), []);
  assert.deepEqual(sorted(list, 'named').map((m) => m.name), ['a', 'b']);
  assert.deepEqual(sorted(list, 'auto').map((m) => m.at), [9, 8, 7, 5, 4, 3, 2]);
  assert.equal(freeName('A', ['B']), 'A');
  assert.equal(freeName('A', ['A', 'A (2)']), 'A (3)');
  const have = [{ name: 'x', v: 1 }, { name: 'y', v: 1 }];
  const inc = [{ name: 'y', v: 2 }, { name: 'z', v: 2 }, { name: 'z', v: 3 }];
  assert.deepEqual(clashes(have, inc), ['y']);
  assert.deepEqual(mergeByName(have, inc, false), [{ name: 'x', v: 1 }, { name: 'y', v: 1 }, { name: 'z', v: 3 }], 'skip: held names stay, new ones join');
  assert.deepEqual(mergeByName(have, inc, true), [{ name: 'x', v: 1 }, { name: 'y', v: 2 }, { name: 'z', v: 3 }], 'overwrite: in place');
  assert.throws(() => readLibrariesFile('nope'), /does not read as JSON/);
  assert.throws(() => readLibrariesFile('{"format":"hh-save/1"}'), /not a libraries file \(it says "hh-save\/1"\)/);
  const lib = readLibrariesFile(JSON.stringify({ format: 'hh-libraries/1', rules_revision: 3, programs: [{ name: 'p', entries: [] }, { entries: [] }], talents: [{ name: 't', setup: {} }, 5] }));
  assert.deepEqual([lib.programs.length, lib.talents.length, lib.rules_revision], [1, 1, 3], 'rows that are no program or setup are dropped');
  const save = { revision: 1, configHash: 'c', state: '{"tick":5}', seed: '7', scenario: null, actions: [{ tick: 1 }, { tick: 2 }, { tick: 3 }], speed: 3 };
  assert.throws(() => readSaveFile(JSON.stringify({ format: 'hh-save/1', meta: meta('n', 'named', 1), body: {} })), /holds no game/);
  const sf = readSaveFile(JSON.stringify({ format: 'hh-save/1', meta: meta('n', 'named', 1), body: { save, points: { run: p, timeline: 'junk' } } }));
  assert.deepEqual([sf.body.points.run.tick, sf.body.points.timeline], [800, null], 'a point that is none reads as missing');
  assert.throws(() => readBackupFile(JSON.stringify({ format: 'hh-backup/1' })), /holds no game/);
  const bf = readBackupFile(JSON.stringify({ format: 'hh-backup/1', at: 4, game: { save }, saves: [{ meta: meta('n', 'named', 1), body: { save } }, { meta: 1 }], libraries: { programs: [1] }, settings: { 'hh.theme': 'dark', bad: 3 } }));
  assert.deepEqual([bf.saves.length, bf.libraries.programs.length, bf.libraries.talents.length, bf.settings], [1, 1, 0, { 'hh.theme': 'dark' }]);
  const back = saveOfPoint({ ...p, actions: 2 }, { ...save, resumeSpeed: 10 });
  assert.deepEqual([back.actions.length, back.speed, back.state, back.resumeSpeed, back.record], [2, 0, '{}', 10, null], "a point loads paused with its game's first actions");
  assert.equal(markOf(save, 'f1'), markOf({ ...save }, 'f1'));
  assert.notEqual(markOf(save, 'f1'), markOf(save, 'f2'), 'another state at the same tick is another moment');
  assert.throws(() => readSaveFile(JSON.stringify({ format: 'hh-save/1', meta: { ...meta('n', 'named', 1), id: undefined }, body: { save } })), /holds no game/, 'a row with no id');
  edits += 31;

  // 435: the startup mark kept beside the library copy (startupMark.ts), and Settings'
  // "Speed after retirement".
  assert.deepEqual([readMark(null, 3), readMark('', 3), readMark('2', 3), readMark('3', 3), readMark('x', 3)], [undefined, null, 2, null, null], 'never stored, none, a slot, a slot gone, junk');
  assert.deepEqual([markText(null), markText(4)], ['', '4']);
  const L = (...names) => names.map((name) => ({ name, entries: [] }));
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('a', 'c'), 2), 1, 'a delete before the mark moves it up');
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('a', 'c'), 1), null, "the mark's own slot deleted clears it");
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('a', 'b'), 1), 1, 'a delete after the mark leaves it');
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('a', 'b'), 2), null, 'the last slot, marked, deleted');
  assert.equal(markAfterChange(L('a', 'b'), L('a', 'x'), 1), 1, 'a rename keeps the slot');
  assert.equal(markAfterChange(L('a', 'b'), L('a', 'b', 'c'), 1), 1, 'a new slot keeps it');
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('z'), 2), null, 'a library without the slot');
  assert.equal(markAfterChange(L('a', 'b'), L('a'), null), null);
  assert.equal(markAfterImport('p', L('p'), [], false, L('a', 'p')), 1, 'the marked program was added');
  assert.equal(markAfterImport('p', L('p'), ['p'], true, L('p', 'a')), 0, 'written over the one held');
  assert.equal(markAfterImport('p', L('p'), ['p'], false, L('p', 'a')), undefined, 'skipped: the mark stays');
  assert.equal(markAfterImport(undefined, L('p'), [], true, L('p')), undefined, 'a file with no mark');
  assert.equal(markAfterImport('q', L('p'), [], true, L('p')), undefined, 'its marked program was not read');
  const marked = readLibrariesFile(JSON.stringify({ format: 'hh-libraries/1', programs: [{ name: 'p', entries: [] }], talents: [], startup: 'p' }));
  assert.equal(marked.startup, 'p');
  assert.equal('startup' in lib, false, 'a file with no mark names none');
  const bk = (libraries) => readBackupFile(JSON.stringify({ format: 'hh-backup/1', at: 4, game: { save }, saves: [], libraries, settings: {} })).libraries;
  assert.deepEqual([bk({ programs: [1, 2], startup: 1 }).startup, bk({ programs: [1], startup: null }).startup, 'startup' in bk({ programs: [1], startup: 5 }), 'startup' in bf.libraries], [1, null, false, false]);
  assert.deepEqual([readAfterRetirement(null), readAfterRetirement('pause'), readAfterRetirement('keep'), readAfterRetirement('200'), readAfterRetirement('junk')], ['pause', 'pause', 'keep', 200, 'pause']);
  {
    const speeds = [0, 1, 3, 10, 50, 200];
    const slow = (x) => offeredSpeed({ game_speeds: speeds, slow_speed_max: 10 }, x, false);
    const fast = (x) => x;
    assert.equal(newRunSpeedOf('pause', 50, speeds, fast), 0, 'Pause, whatever the speed before');
    assert.equal(newRunSpeedOf('keep', 50, speeds, fast), 50, 'Keep previous');
    assert.equal(newRunSpeedOf('keep', 0, speeds, fast), 0, 'paused before: paused after');
    assert.equal(newRunSpeedOf(200, 1, speeds, fast), 200);
    assert.equal(newRunSpeedOf(200, 1, speeds, slow), 10, 'a speed the run does not have falls to the fastest it has');
    assert.equal(newRunSpeedOf(7, 3, speeds, fast), 0, 'no such speed: paused');
  }
  edits += 28;

  // The store's bookkeeping over memoryDb, a stand-in host for the game in play.
  let tick = 5;
  let origin;
  const notices = [];
  const left = [];
  // 429: `leave` fails (storage full) while false; `restores` counts the libraries written.
  let leaveOk = true;
  let restores = 0;
  const host = {
    snapshot: () => ({ ...save, state: `{"tick":${tick}}`, ...(origin ? { origin } : {}) }),
    fingerprint: (st) => `f${JSON.parse(st).tick ?? 'p'}`,
    when: (st) => `day ${JSON.parse(st).tick ?? 0}`,
    points: () => ({ run: p, timeline: null }),
    blocked: () => null,
    unreadable: (sv) => (sv.revision === 99 ? 'too old' : sv.configHash === 'other' ? 'another config' : null),
    settle: () => {},
    resume: () => {},
    leave: (sv, why) => (left.push({ sv, why }), leaveOk),
    reload: (why, notice) => left.push(notice ? { reload: why, notice } : { reload: why }),
    libraries: () => ({ programs: [], talents: [] }),
    settings: () => ({}),
    restore: () => restores++,
    wipe: () => left.push('wiped'),
    revision: () => 1,
    configHash: () => 'c',
    notice: (t) => notices.push(t),
    emit: () => {},
    download: () => {},
  };
  const db = memoryDb();
  const stored = await initSaves(host, async () => db);
  assert.deepEqual(stored, { run: null, timeline: null });
  const idA = await saveAs(' A ');
  assert.equal(savesView.list.length, 1);
  assert.equal(savesView.list[0].name, 'A');
  tick = 6;
  assert.equal(await saveAs('A'), idA, 'a save under a held name replaces it in place');
  assert.equal(savesView.list.length, 1);
  await autosave();
  assert.equal(savesView.list.length, 1, 'the newest save holds this very moment: no autosave');
  for (tick = 7; tick < 15; tick++) await autosave();
  assert.equal(sorted(savesView.list, 'auto').length, MAX_AUTOSAVES);
  assert.equal(sorted(savesView.list, 'named').length, 1, 'autosaves roll off, never a named save');
  await rename(idA, 'B');
  assert.equal(savesView.list.find((m) => m.id === idA).name, 'B');
  // Overwrite writes the row it was pressed on, and a rename can't make two of one name.
  tick = 15;
  const idC = await saveAs('C');
  await rename(idC, 'B');
  assert.equal(savesView.list.find((m) => m.id === idC).name, 'C', 'a held name is refused');
  assert.match(notices.at(-1), /already named "B"/);
  tick = 16;
  assert.equal(await overwrite(idC), idC);
  assert.deepEqual([savesView.list.find((m) => m.id === idC).when, savesView.list.find((m) => m.id === idA).when], ['day 16', 'day 6']);
  await remove(idC);
  // A load: the game in play is autosaved, the loaded game's points written, the page left paused.
  tick = 20;
  await load(idA);
  assert.equal(left.length, 1);
  assert.deepEqual([left[0].sv.speed, JSON.parse(left[0].sv.state).tick, left[0].sv.careerId], [0, 6, undefined]);
  assert.equal(sorted(savesView.list, 'auto')[0].when, 'day 20', 'the game in play, kept before the load');
  assert.equal(JSON.parse(await db.get('points')).run.tick, 800, "the loaded save's own points");
  // 399: a second load asked while the first lands (a double click) is ignored; the page's
  // reload (initSaves again) clears that.
  await load(idA);
  assert.equal(left.length, 1, 'a second load while one lands is ignored');
  await initSaves(host, async () => db);
  // A restart point loads through the same door.
  await restart('timeline');
  assert.equal(left.length, 1);
  assert.match(notices.at(-1), /did not keep this timeline's first day/);
  await restart('run');
  assert.deepEqual([left.length, left[1].sv.state, left[1].sv.speed], [2, '{}', 0]);
  // One the engine can't read is refused, and nothing is left.
  await db.put({ ...savesView.list.find((m) => m.id === idA), id: 'cfg', name: 'cfg', configHash: 'other' }, JSON.stringify({ save: { ...save, configHash: 'other' }, points: { run: null, timeline: null } }));
  await db.put({ ...savesView.list.find((m) => m.id === idA), id: 'old', name: 'old', revision: 99 }, JSON.stringify({ save: { ...save, revision: 99 }, points: { run: null, timeline: null } }));
  await initSaves(host, async () => db);
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(savesView.unreadable.get('old'), 'too old', 'marked older version');
  assert.equal(savesView.unreadable.get('cfg'), 'another config', 'this revision, another config: checked too');
  await db.remove(['cfg']);
  await initSaves(host, async () => db);
  await load('old');
  assert.equal(left.length, 2);
  assert.match(notices.at(-1), /older version this build cannot read/);
  // Import everything: the backup's rows and points replace the store's in one step, the
  // game in play joins the autosaves, and the page leaves for the backup's game, paused.
  const backup = readBackupFile(JSON.stringify({ format: 'hh-backup/1', at: 1, game: { save: { ...save, state: '{"tick":77}' }, points: { run: { ...p, tick: 70 }, timeline: null } }, saves: [{ meta: meta('bk', 'named', 1, 'kept'), body: { save } }], libraries: {}, settings: {} }));
  assert.equal(backupGameReads(backup), true);
  tick = 30;
  await importEverything(backup);
  assert.deepEqual(savesView.list.length && (await db.list()).map((m) => m.name).sort(), ['Autosave', 'kept']);
  assert.equal((await db.list()).find((m) => m.kind === 'auto').when, 'day 30', 'the game in play, kept');
  assert.deepEqual([JSON.parse(left.at(-1).sv.state).tick, left.at(-1).sv.speed, JSON.parse(await db.get('points')).run.tick], [77, 0, 70]);
  await initSaves(host, async () => db);
  // One whose game this build can't read restores the rest and keeps the game in play.
  const oldBackup = { ...backup, game: { save: { ...save, revision: 99 }, points: { run: null, timeline: null } } };
  assert.equal(backupGameReads(oldBackup), false);
  await importEverything(oldBackup);
  assert.deepEqual([left.at(-1), (await db.list()).map((m) => m.name), JSON.parse(await db.get('points')).run.tick], [{ reload: 'a backup restored' }, ['kept'], 800]);
  await initSaves(host, async () => db);
  // 429: a backup whose game storage won't take: the page reloads to the game in play (never
  // plays on, so its old libraries are never copied back over the backup's, written again
  // first), with that game's own points and a notice for after the reload.
  leaveOk = false;
  const restores0 = restores;
  await importEverything(backup);
  assert.deepEqual(
    [left.at(-1), restores - restores0, JSON.parse(await db.get('points')).run.tick, (await db.list()).map((m) => m.name).sort()],
    [{ reload: 'a backup restored, its game not loaded', notice: "The backup's saves, libraries and settings were restored; the game in play goes on, paused." }, 2, 800, ['Autosave', 'kept']],
  );
  leaveOk = true;
  await initSaves(host, async () => db);
  // 399: a game loaded from a listed save and not played since is that save: leaving it
  // writes no autosave (looking through saves never rolls the played game off); played, it does.
  tick = 40;
  const autos = () => sorted(savesView.list, 'auto').length;
  const autos0 = autos();
  origin = { id: 'bk', mark: markOf({ ...save, state: '{"tick":40}' }, 'f40') };
  await load('bk');
  assert.equal(autos(), autos0, 'an unplayed copy of a listed save: no autosave');
  assert.deepEqual(left.at(-1).sv.origin, { id: 'bk', mark: '' }, 'the loaded game names its save');
  await initSaves(host, async () => db);
  tick = 41;
  await load('bk');
  assert.equal(autos(), autos0 + 1, 'played since: autosaved');
  await initSaves(host, async () => db);
  origin = undefined;
  // 399: an imported save's time from a clock ahead is brought to now.
  const future = Date.now() + 1e9;
  const fid = await importOne(JSON.stringify({ format: 'hh-save/1', meta: meta('fut', 'named', future, 'future'), body: { save, points: { run: null, timeline: null } } }));
  assert.ok(savesView.list.find((m) => m.id === fid).at <= Date.now(), 'no save time ahead of now');
  await remove(fid);
  await remove('bk');
  assert.equal(savesView.list.some((m) => m.id === 'bk'), false);
  await wipeEverything();
  assert.deepEqual([left.at(-1), (await db.list()).length, await db.get('points')], ['wiped', 0, null]);
  edits += 32;
}

// 398: the game in play's action list in IndexedDB (src/gameActions.ts), over a durable
// memoryDb; `hh.save` as a JSON round trip of `pack`'s output.
{
  const { CHUNK, assemble, chunksOf, gameActions, gather, isPaged } = await import('../src/gameActions.ts');
  const stamped = (n, from = 0) => Array.from({ length: n }, (_, i) => ({ tick: from + i, action: { type: 'cheat', cheat: { kind: 'grant', resource: 'insight', amount: `${from + i}` } } }));
  const asStored = (packed) => JSON.parse(JSON.stringify({ state: '{}', ...packed }));
  const db = memoryDb(true);
  const ga = gameActions(db);
  // A long list: the first save carries it all as the tail, the store then holds it.
  const list = stamped(CHUNK * 2 + 345);
  let packed = ga.pack(list);
  assert.ok(isPaged(packed) && packed.actionsStored === 0 && packed.actionsTail.length === list.length, 'a new key starts with every action in the tail');
  ga.wrote(true);
  await ga.idle();
  const key = packed.actionsKey;
  assert.deepEqual((await db.chunks(key)).map(([s]) => s), [0, CHUNK, CHUNK * 2], 'chunks keyed by their first position');
  packed = ga.pack(list);
  assert.deepEqual([packed.actionsKey, packed.actionsStored, packed.actionsTail.length], [key, list.length, 0], 'the next save names the stored count, no tail');
  // Appends: the tail is only what the store doesn't hold yet; a write rewrites from the last chunk.
  for (const a of stamped(700, list.length)) list.push(a);
  packed = ga.pack(list);
  assert.deepEqual([packed.actionsStored, packed.actionsTail.length], [CHUNK * 2 + 345, 700]);
  const reread = await gameActions(db).unpack(asStored(packed));
  assert.deepEqual(reread, JSON.parse(JSON.stringify(list)), 'stored count plus tail reassembles the exact list');
  ga.wrote(true);
  await ga.idle();
  assert.deepEqual((await db.chunks(key)).map(([s]) => s), [0, CHUNK, CHUNK * 2, CHUNK * 3]);
  assert.deepEqual(await gameActions(db).unpack(asStored(ga.pack(list))), JSON.parse(JSON.stringify(list)), 'round trip after the append was stored');
  // The store ahead of the save (a write committed, the page closed before the next save):
  // only the first `actionsStored` count, then the tail.
  const behind = { state: '{}', actionsKey: key, actionsStored: 1500, actionsTail: list.slice(1500, 1510) };
  assert.deepEqual(await gameActions(db).unpack(JSON.parse(JSON.stringify(behind))), JSON.parse(JSON.stringify(list.slice(0, 1510))));
  // Missing chunks: refused, never a shorter list.
  await assert.rejects(gameActions(db).unpack({ ...behind, actionsStored: list.length + 1 }), /only 3045 of its 3046 stored actions/);
  await db.dropChunks([key]);
  await db.putChunks(key, chunksOf(list, 0, CHUNK).concat(chunksOf(list, CHUNK * 2, CHUNK * 3)));
  await assert.rejects(gameActions(db).unpack({ ...behind, actionsStored: CHUNK * 3 }), /only 1000 of its 3000/, 'a gap in the chunks');
  assert.throws(() => assemble([[0, '{"a":1}']], 1, []), /do not read as a list/);
  // No IndexedDB: inline; a paged save can't be read there.
  const none = gameActions(memoryDb());
  assert.deepEqual(none.pack(list), { actions: list });
  await assert.rejects(none.unpack(behind), /IndexedDB/);
  // An inline save (written with no IndexedDB) loads as it is; its next save moves to a key.
  const old = stamped(50);
  const ga2 = gameActions(db);
  const oldList = await ga2.unpack(JSON.parse(JSON.stringify({ state: '{}', actions: old })));
  assert.deepEqual(oldList, old, 'an inline save still loads');
  packed = ga2.pack(oldList);
  assert.ok(isPaged(packed) && packed.actionsTail.length === 50 && packed.actionsKey !== key);
  // A page's first landed save drops every other game's chunks; a replaced list gets a new
  // key, and the old one goes once a save naming the new one lands.
  await db.putChunks('stale', [[0, '[]']]);
  ga2.wrote(true);
  await ga2.idle();
  assert.deepEqual((await db.chunkGames()).sort(), [packed.actionsKey]);
  const first = packed.actionsKey;
  const fresh = stamped(3);
  packed = ga2.pack(fresh);
  assert.notEqual(packed.actionsKey, first, 'a list that replaces the game gets a fresh key');
  ga2.wrote(false);
  await ga2.idle();
  assert.deepEqual((await db.chunkGames()).sort(), [first, packed.actionsKey].sort(), 'kept while hh.save still names the old key');
  ga2.pack(fresh);
  ga2.wrote(true);
  await ga2.idle();
  assert.deepEqual(await db.chunkGames(), [packed.actionsKey]);
  // persist (a load): the whole list stored first, nothing in the tail; discard drops it.
  const p2 = await ga2.persist(list);
  assert.deepEqual([p2.actionsStored, p2.actionsTail.length], [list.length, 0]);
  assert.deepEqual(await gameActions(db).unpack(asStored(p2)), JSON.parse(JSON.stringify(list)));
  ga2.discard(p2);
  await ga2.idle();
  assert.deepEqual(await db.chunkGames(), [packed.actionsKey]);
  // Import everything replaces saves and keys, never the game in play's actions; a wipe does.
  await db.replaceAll([], {});
  assert.deepEqual(await db.chunkGames(), [packed.actionsKey]);
  await db.clear();
  assert.deepEqual(await db.chunkGames(), []);
  // A set-aside save's key (`spare`) outlives the first sweep; any other is dropped.
  await db.putChunks('aside', [[0, '[]']]);
  await db.putChunks('stale', [[0, '[]']]);
  const ga3 = gameActions(db, () => ['aside']);
  const kept3 = ga3.pack(stamped(2));
  ga3.wrote(true);
  await ga3.idle();
  assert.deepEqual((await db.chunkGames()).sort(), ['aside', kept3.actionsKey].sort(), 'a set-aside save keeps its chunks');
  // 429: a set-aside save's Export (`gather`): what the chunks hold, each gap named [from, to).
  const all = stamped(CHUNK * 2 + 300);
  const whole = chunksOf(all, 0, all.length);
  const tail3 = stamped(3, all.length);
  const plain = (x) => JSON.parse(JSON.stringify(x));
  assert.deepEqual(plain(gather(whole, all.length, tail3)), plain({ actions: [...all, ...tail3], missing: [] }), 'the whole list, then the tail');
  assert.deepEqual(plain(gather([whole[2], whole[0]], all.length, tail3)), plain({ actions: [...all.slice(0, CHUNK), ...all.slice(CHUNK * 2), ...tail3], missing: [[CHUNK, CHUNK * 2]] }), 'a missing middle chunk, in any order');
  assert.deepEqual(plain(gather(whole, CHUNK * 2 + 100, [])), plain({ actions: all.slice(0, CHUNK * 2 + 100), missing: [] }), 'a chunk past the stored count is cut to it');
  assert.deepEqual(plain(gather(whole.slice(0, 2).concat([[CHUNK * 2, JSON.stringify(all.slice(CHUNK * 2, CHUNK * 2 + 50))]]), all.length, tail3)).missing, [[CHUNK * 2 + 50, all.length]], 'a short last chunk');
  assert.deepEqual(plain(gather([], all.length, tail3)), plain({ actions: tail3, missing: [[0, all.length]] }), 'no chunks at all: the tail alone');
  assert.deepEqual(gather([[0, 'nope'], whole[1]], CHUNK * 2, []).missing, [[0, CHUNK]], 'a chunk that does not read is a gap');
  edits += 37;
}

// 429: Ctrl+S is the letter S, not the key where QWERTY has it (Dvorak's Ctrl+O sits there);
// the key's place counts only for a letter that is not Latin (a Cyrillic layout's S key).
{
  const { isSaveKey, isUndoKey } = await import('../src/ui/saveKey.ts');
  const k = (key, code, mods = {}) => isSaveKey({ key, code, ctrlKey: true, metaKey: false, altKey: false, shiftKey: false, ...mods });
  assert.equal(k('s', 'KeyS'), true, 'QWERTY');
  assert.equal(k('s', 'KeyO'), true, "Dvorak's S (QWERTY's O key)");
  assert.equal(k('o', 'KeyS'), false, "Dvorak's Ctrl+O must not save");
  assert.equal(k('ы', 'KeyS'), true, "a Cyrillic layout's S key");
  assert.equal(k('S', 'KeyS', { shiftKey: true }), false, 'Ctrl+Shift+S is not ours');
  assert.equal(k('s', 'KeyS', { ctrlKey: false, metaKey: true }), true, 'Cmd+S');
  assert.equal(k('s', 'KeyS', { ctrlKey: false }), false, 'a plain S');
  assert.equal(k('s', 'KeyS', { altKey: true }), false);
  const z = { key: 'z', code: 'KeyZ', ctrlKey: true, metaKey: false, altKey: false, shiftKey: false };
  assert.deepEqual([isUndoKey(z), isUndoKey({ ...z, shiftKey: true }), isSaveKey(z)], [true, false, false], '443: Ctrl+Z, not redo');
  edits += 9;
}

// 468: a line's last result this pass, as its row, handle, gutter and Text note say it.
{
  const { NOT_YET, passedText, thisPass } = await import('../src/ui/passText.ts');
  assert.equal(
    thisPass('failed', 'failed: you have 2 pads, and this line needs 3'),
    'Failed this pass: you have 2 pads, and this line needs 3',
  );
  assert.equal(thisPass('success', 'success'), 'Done this pass');
  assert.equal(thisPass('success', "success: waiting (its project isn't open yet)"), "Waiting this pass: its project isn't open yet");
  assert.equal(thisPass('partial', 'partial: sold 1 of 3'), 'Done in part this pass: sold 1 of 3');
  const row = { op: 'if' };
  assert.equal(passedText(row, null), NOT_YET());
  assert.equal(passedText(row, 'true'), 'Last check this pass: true');
  assert.match(passedText({ op: 'if' }, 'false'), /its lines were skipped/);
  assert.doesNotMatch(passedText({ op: 'while' }, 'false'), /skipped/, 'its body may have run');
  assert.equal(passedText({ op: 'until_done' }, 'done'), 'Done this pass');
  assert.equal(passedText({ op: 'until_done' }, 'false'), 'Left this pass', 'a break');
  assert.equal(passedText({ op: 'command' }, 'jumped'), 'Skipped this pass: the program passed over it');
}

// 429: the Adversaries cards keep their places while the pointer is over the panel.
{
  const { heldOrder } = await import('../src/ui/heldOrder.ts');
  const sorted = ['atlas', 'swarm', 'speculators'];
  assert.deepEqual(heldOrder(sorted, null), sorted, 'nothing held: the list is in its own order');
  assert.deepEqual(heldOrder(sorted, ['swarm', 'atlas', 'speculators']), ['swarm', 'atlas', 'speculators'], 'held: a card turning Active moves none');
  assert.deepEqual(heldOrder(['new', ...sorted], ['swarm', 'atlas']), ['swarm', 'atlas', 'new', 'speculators'], 'a new card joins after the held ones');
  assert.deepEqual(heldOrder(['swarm'], ['atlas', 'swarm']), ['swarm'], 'a card gone from the list is dropped');
  edits += 4;
}

// 483: the speculators' sentences, a market's demand hover and a wave's Recent Activity line.
{
  const { bonusTip, crowdText, demandCell, demandPercent, demandTip, keptTip, leaveText, promoteText, speculatorsHere, timesCell, waveLine, waveText } = await import('../src/ui/speculatorText.ts');
  const wave = { size: '215.000000', lands: true, min: 5, credits: '4300.000000', credit_days: 730, per_speculator: '20.000000', mult: '1.000000', split: [] };
  assert.equal(waveText(wave, 365, 730), 'Today it would bring 215 speculators, from the 4,300 credits you earned in the past 2 years.');
  assert.equal(waveText({ ...wave, size: '151.000000', mult: '0.700000' }, 365, 900), 'Today it would bring 151 speculators, from the 4,300 credits you earned in the past 2 years. Your talents make it 30% smaller.');
  assert.equal(waveText({ ...wave, size: '1.000000', lands: false, credits: '20.000000' }, 365, 730), 'Today it would be too small to land: 1 speculator, from the 20 credits you earned in the past 2 years. A wave needs at least 5.');
  assert.equal(waveText({ ...wave, credit_days: 365 }, 365, 365), 'Today it would bring 215 speculators, from the 4,300 credits you earned in the past year.');
  assert.equal(waveText(wave, 365, 729), 'Today it would bring 215 speculators, from the 4,300 credits you earned so far this run.', 'only the run counts');
  const crowd = (speculators, taken) => ({ good: 'titanium', speculators, taken });
  assert.equal(crowdText('Titanium', crowd('47.000000', '0.319728')), '47 speculators cut the price of Titanium by 32%.');
  assert.equal(crowdText('Titanium', crowd('1.000000', '0.009901')), '1 speculator cuts the price of Titanium by 1%.');
  assert.equal(crowdText('Titanium', crowd('0.040000', '0.000400')), '<0.1 speculators cut the price of Titanium by <0.1%.');
  assert.equal(crowdText('Titanium', crowd('0.000000', '0.000000')), 'No speculators are on Titanium.');
  assert.equal(crowdText('Titanium', crowd('15.000000', '0.000000')), '15 speculators are on Titanium, without lowering its price today.');
  const all = { landed: true, countdown: 41, every: 90, markets: [crowd('0.000000', '0.000000')], leave: '0.010000', removed: '0.000000', promote_removed: '0.000000', forecast: null };
  assert.equal(speculatorsHere(all), false);
  assert.equal(speculatorsHere({ ...all, markets: [crowd('0.5', '0.005')] }), true);
  assert.equal(leaveText(all), '1% of the speculators on each market leave every day.');
  assert.equal(leaveText({ ...all, removed: '8.000000' }), '1% of the speculators on each market leave every day. Your working Arbitrage Engines remove 8 more from each market a day.');
  assert.match(leaveText({ ...all, removed: '0.500000' }), / remove 0\.5 more from each market a day\.$/);
  assert.match(leaveText({ ...all, removed: '0.625000' }), / remove 0\.625 more from each market a day\.$/, 'one engine with Speculator Analysis');
  assert.match(leaveText({ ...all, removed: '10.500000' }), / remove 10\.5 more from each market a day\.$/, '21 engines');
  assert.equal(promoteText({ ...all, promote_removed: '0.200000' }), 'Each time you promote a good, your Rhetoric talent drives 0.2 speculators out of its market.');
  // The demand hover: the formula's parts in order, the bound only where it binds.
  const market = { good: 'he3', name: 'Helium-3', demand: '0.318621', tier: 'LOW', speculators: '45.000000', parts: { level: '0.420000', swing: '1.100000', kept: '0.689655', min: '0.050000', max: '1.500000' }, pay: { base: '35.000000', demand: '0.462000', tier: 'MEDIUM', kept: '0.689655', bonus: '1.670000', bonuses: [], unit: '18.623397' } };
  const lines = (m, promotes = true, reads = true) => demandTip(m, promotes, reads).split('\n');
  assert.deepEqual(lines(market), [
    'Demand level 42%',
    '× 1.10 (market swing)',
    '= 46.2%',
    'With the 45 speculators on it, programs read a demand of 31.8%.',
    'Each launch lowers the level, and each Promote raises it.',
    'Every day the level drifts back toward its usual value.',
  ]);
  assert.equal(lines(market, false)[4], 'Each launch lowers the level.', 'Promote not unlocked: not named');
  assert.equal(lines(market, true, false)[3], 'With the 45 speculators on it, demand is 31.8%.', '493: before programs can read it');
  assert.ok(!demandTip({ ...market, speculators: null }, true, true).includes('speculators'), 'before the first wave: no speculators line');
  assert.equal(lines({ ...market, demand: '0.050000' })[3], 'With the 45 speculators on it, programs read a demand of 5% (demand never falls lower).');
  assert.equal(lines({ ...market, pay: { ...market.pay, demand: '1.500000' } })[2], '= 150% (demand never rises higher)');
  assert.equal(keptTip(market), '45 speculators cut the price of Helium-3 by 31%.');
  assert.equal(bonusTip({ ...market, pay: { ...market.pay, bonuses: [{ label: 'Credits record', value: '1.670000', add: false }] } }), '× 1.67 (Credits record)\n= ×1.67');
  assert.equal(demandTip({ ...market, demand: null, parts: null }, true, true), undefined, 'before Market Awareness: no hover');
  assert.equal(demandPercent('0.599600'), '59.9%', 'floored');
  assert.deepEqual([demandCell('0.474900'), timesCell('0.784314'), timesCell('1.400000')], ['×47.4%', '×0.78', '×1.40'], '495, floored (516): the table is shorter than its hovers');
  assert.equal(waveLine('215.000000', '96.750000'), 'A wave of 215 speculators arrived, 97 of them on');
  edits += 20;
}

// 431: a tab's dot is on only for what its panel can show. A research bought (or a project
// completed) before it was looked at is no news, so its marker goes: behind "Hide completed"
// no hover could clear it. A new timeline's run 1 is another run than the last one's run 1.
{
  const { revealedKeys, runKey, trackKeys } = await import('../src/freshKeys.ts');
  const view = (research, projects = [], run = 1, timeline = 4) => ({
    run,
    saga: { timeline: timeline === null ? null : { number: timeline } },
    nav: [{ id: 'research', visible: true }],
    buildings: [],
    commands: [],
    resources: [],
    research,
    projects,
  });
  const card = (id, visible, done) => ({ id, visible, done });
  const baseline = new Set();
  const fresh = new Set();
  let run = trackKeys(view([card('a', true, false)]), true, '', baseline, fresh);
  assert.equal(run, '4:1');
  assert.deepEqual([...fresh], [], 'what a run starts with is not new');
  run = trackKeys(view([card('a', true, false), card('b', true, false)]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], ['research:b'], 'a card revealed mid-run is new');
  run = trackKeys(view([card('a', true, false), card('b', true, true)]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], [], 'bought by a program before it was looked at: no marker left');
  run = trackKeys(view([card('a', true, false), card('b', true, true), card('c', true, true)]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], [], 'revealed already bought: never new');
  run = trackKeys(view([card('a', true, false)], [{ id: 'p', unlocked: true, completed: false }]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], ['project:p']);
  run = trackKeys(view([card('a', true, false)], [{ id: 'p', unlocked: true, completed: true }]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], [], 'a project completed unseen: no marker left');
  // Another timeline's run 1: a new baseline, nothing fresh carried.
  fresh.add('research:a');
  run = trackKeys(view([card('a', true, false)], [], 1, 5), false, run, baseline, fresh);
  assert.equal(run, '5:1');
  assert.deepEqual([...fresh], []);
  assert.equal(runKey(view([], [], 3, null)), '0:3', 'Act 1 has no timeline');
  assert.deepEqual(revealedKeys(view([card('a', false, true)])), ['nav:research'], 'a hidden card is not revealed');
  edits += 11;
}

console.log(`unit ok (${cases.length + 4 + edits + act1.length} checks)`);
