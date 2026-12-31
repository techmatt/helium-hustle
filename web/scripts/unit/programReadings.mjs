// A condition's readings, clauses and variables (programEdit.ts). A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import {
  clauseModulo,
  clauseValue,
  comparesNames,
  nameClause,
  namesVariable,
  otherUnit,
  readingEntries,
  readingGroups,
  sameEntry,
  variableNamed,
  withReading,
  yesNoText,
} from '../../src/ui/programEdit.ts';
import { tally } from './setup.mjs';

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
tally.n += 9;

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
      rv({ kind: 'total_processors' }, 'Total processors', 'Capacity'),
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
  assert.deepEqual(entries.map((e) => e.label), ['Energy', 'Credits', 'Free processors', 'Total processors', 'Free land', 'Run day', 'Daily rate', 'Ideology rank', 'Tech level', 'Demand', 'Speculators', 'RESERVE', 'GOOD', 'GOOD demand']);
  assert.deepEqual(entries.find((e) => e.label === 'Tech level').readings.map((o) => o.item), ['Industry', 'Aerospace']);
  const groups = readingGroups(entries);
  assert.deepEqual(groups.map((g) => [g.title, g.items.map((x) => x.entry.label)]), [
    ['Resources', ['Energy', 'Credits']],
    ['Capacity', ['Free processors', 'Total processors', 'Free land']],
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
  tally.n += 6;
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
  // 616: a text variable compares with a text, one in capitals too, or another text variable.
  const texts = [...variables, { name: 'GOAL', kind: 'text', start: { text: 'MAX' } }, { name: 'NEXT', kind: 'text', start: { text: '' } }];
  const goal = withReading(c, v('GOAL'), texts);
  assert.deepEqual(goal, { reading: v('GOAL'), cmp: 'eq', value: '0', ...none, text: 'MAX' });
  assert.equal(comparesNames(goal, texts), 'text');
  assert.deepEqual(withReading(c, v('NEXT'), texts), { ...goal, reading: v('NEXT'), text: '' });
  assert.equal(comparesNames(nameClause(v('GOAL'), 'NEXT'), texts), 'text');
  assert.deepEqual(withReading(goal, c.reading, texts), { reading: c.reading, cmp: 'gt', value: '0', ...none });
  // The lines Blocks shows as text; a saved program's name in capitals is no variable.
  const act = (verb, target, more = {}) => ({ op: 'act', verb, target, ...more });
  for (const e of [{ op: 'command', command: 'promote', target: 'GOOD', count: 1 }, act('fund', 'SHIP'), act('fund', 'ship_cutter', { resource: 'GOOD' }), act('fund', 'ship_cutter', { up_to: 'N1' }), { op: 'set', variable: 'GOOD', value: { number: '1' } }, { op: 'list', name: 'NUMS', entries: ['1.000000'] }, { op: 'lookup', variable: 'GOOD', list: 'GOODS', key: { number: '1.000000' } }, { op: 'buy_land', up_to: 1, var: 'ACRES' }, { op: 'act', verb: 'load_program', tab: 1, var: 'NEXT' }])
    assert.equal(namesVariable(e), true, JSON.stringify(e));
  for (const e of [{ op: 'command', command: 'promote', target: 'he3', count: 1 }, act('fund', 'ship_cutter', { up_to: 3 }), act('load_program', 'MAIN')])
    assert.equal(namesVariable(e), false, JSON.stringify(e));
  tally.n += 27;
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
  tally.n += 11;
}
