// Text mode's keys and typing, the instruction panel's list, a line's last result. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { rowsFor } from '../../src/ui/instructionRows.ts';
import { multiValues, toggleMulti, toggleOrdered } from '../../src/ui/multiTarget.ts';
import { backspaceKey, elseIndent, elseLine, enterKey, indentText, insertLine, linesPutIn, numberHalfTyped, withColons } from '../../src/ui/programEdit.ts';
import { tally } from './setup.mjs';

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
// 641: where an `else` lines up; the last line is the one typed.
{
  const at = (text) => elseIndent(text.split('\n'), text.split('\n').length - 1);
  assert.equal(at('if a > 1:\n  idle\n  else:'), '', 'out of its body');
  assert.equal(at('if a > 1:\n  idle\nelse if b > 1:\n  idle\n  else:'), '', "after an else if's body");
  assert.equal(at('if a > 1:\n  if b > 1:\n    idle\n    else:'), '  ', 'the innermost');
  assert.equal(at('if a > 1:\n  if b > 1:\n    idle\n  else:\n    idle\n    else:'), '', 'an inner if that has its else is passed over');
  assert.equal(at('if a > 1:\n  while b > 1:\n    idle\n    else:'), '', 'out of a while');
  assert.equal(at('if a > 1:\n\tidle\n\n\telse:'), '', 'tabs, a blank line between');
  assert.equal(at('while a > 1:\n\tif b > 1:\n\t\tidle\n\t\telse:'), '\t', "the if's own indent");
  for (const stays of [
    'if a > 1:\n  idle\nelse:',
    'if a > 1:\n  if b > 1:\n    idle\n  else:',
    '  else:',
    'while a > 1:\n  idle\n  else:',
    'if a > 1:\n  idle\nidle\n  else:',
    'if a > 1:\n  idle\n# a note\n  else:',
    'if a > 1:\n  idle\nelse:\n  idle\n  else:',
    // 656: between two levels, it is the deeper `if`'s already.
    'if a > 1:\n    if b > 1:\n        idle\n  else:',
    'if a > 1:\n    if b > 1:\n       if c > 1:\n          idle\n else:',
  ])
    assert.equal(at(stays), null, stays);
  assert.deepEqual(['else', '  ELSE:', 'else if a > 1', 'else if T = "a":', 'else :'].map((l) => elseLine(l)?.colon), [false, true, false, true, true]);
  for (const no of ['if a > 1:', '# else:', 'else if T = "a:', 'else if', 'else if:', 'elsewhere', 'idle']) assert.equal(elseLine(no), null, no);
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
    item('fund <project>', { choices: [{ name: 'Cutter', text: 'fund cutter', card: null }], forms: [item('fund <project> <N | max>', { choices: [{ name: 'Cutter', text: 'fund cutter max', card: null }] })] }),
    item('retire'),
  ] }];
  const shown = (q, all) => rowsFor(groups, q, all).flatMap((g) => g.rows.map((r) => (r.form ? '> ' : '') + r.shown));
  assert.deepEqual(shown(''), ['assign processors <tab> <N | all>', 'fund <project>', 'retire']);
  assert.deepEqual(shown('', true), ['assign processors <tab> <N | all>', '> assign processors <tab> N, <tab> all', 'fund <project>', '> fund <project> <N | max>', 'retire']);
  for (const all of [false, true]) {
    assert.deepEqual(shown('processors', all), ['assign processors <tab> <N | all>', '> assign processors <tab> N, <tab> all']);
    assert.deepEqual(shown('cutter', all), ['fund cutter', 'fund cutter max']);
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
  // 560: `prioritize`'s goods stay in the player's order.
  assert.equal(toggleOrdered('titanium', 'he3'), 'titanium,he3');
  assert.equal(toggleOrdered('titanium,he3,circuits', 'titanium'), 'he3,circuits');
  assert.equal(toggleOrdered('titanium', 'titanium'), null);
  assert.equal(toggleOrdered(null, 'he3'), 'he3');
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
tally.n += 8;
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
  tally.n += 10;
}

// 581: the engine's sentence for a line, filled: a sentence in a sentence, a resource by its name,
// a cost as the panels write it, and what there was never reading as what was needed.
{
  const { saidText } = await import('../../src/said.ts');
  const said = (row, vars = {}) => ({ row, vars });
  const needed = said('resources.needed', { need: { cost: '150' }, resource: { resource: { id: 'titanium', name: 'Titanium' } }, had: { had: { had: '149.996', need: '150' } } });
  const failed = said('line.this_pass', { said: { said: said('line.said_failed') } });
  assert.equal(saidText([said('line.because', { said: { said: failed }, why: { said: needed } })]), 'Failed this pass: needed 150 Titanium, had 149.99');
  // 614: what a condition read, never as the number it was held against when it wasn't that.
  const read = (kind, value, against) => saidText([said('line.read_one', { reading: { text: 'energy' }, value: { against: { value: { [kind]: value }, against: { [kind]: against } } } })]);
  assert.equal(read('stock', '26.970000', '80.000000'), 'energy was 26.9');
  assert.equal(read('stock', '79.040000', '79.000000'), 'energy was 79.04');
  assert.equal(read('stock', '80.000000', '80.000000'), 'energy was 80');
  assert.equal(read('stock_percent', '59.960000', '60.000000'), 'energy was 59.9%');
  assert.equal(read('stock_percent', '60.040000', '60.000000'), 'energy was 60.04%');
  assert.equal(read('amount', '-5.001000', '-5.000000'), 'energy was −5.001');
  assert.equal(saidText([said('line.not_yet'), said('line.last_day', { why: { said: needed } })], '. '), 'Not run yet this pass. On the last day: needed 150 Titanium, had 149.99');
}
