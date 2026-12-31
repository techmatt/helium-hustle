// Program line edits: moves, indents, removals, blocks, and where each line came from (programEdit.ts). A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  aboveText,
  readAbove,
  blockHalfTyped,
  blockLen,
  canIndent,
  indentRow,
  insertLine,
  isVarLine,
  movedLine,
  insertedAt,
  linesKey,
  matchOrigins,
  moveLines,
  originsOf,
  removeLine,

  rowOf,
  setIndent,
  tagged,
  tidy,
  withGaps,
} from '../../src/ui/programEdit.ts';
import { tally } from './setup.mjs';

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
const edit = (got, want, what) => {
  assert.deepEqual(text(got), want, what);
  tally.n++;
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

// 619: a note's kept indent goes once the note itself is moved or indented, and stays when another line is.
{
  const kept = [...lines(['if X', '  b']), { op: 'note', text: '  why' }, ...lines(['c'])];
  const notes = (es) => es.filter((e) => e.op === 'note').map((e) => [e.depth ?? 0, e.text]);
  assert.deepEqual(notes(setIndent(kept, 2, false)), [[0, 'why']], 'un-indent drops the kept indent');
  assert.deepEqual(notes(setIndent(kept, 2, true)), [[1, 'why']], 'indent takes a real level instead');
  assert.deepEqual(notes(moveLines(kept, 2, 3)), [[0, 'why']], 'a move drops it');
  assert.deepEqual(notes(moveLines(kept, 3, 0)), [[0, '  why']], 'another line moving keeps it');
  tally.n += 4;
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
  // 561: a reserve added or changed keeps it too, and the box reads what the line writes.
  const load = [{ op: 'command', command: 'load_pads', count: 1 }];
  assert.deepEqual(matchOrigins(load, [{ ...load[0], above: { percent: 25 } }]), [0]);
  for (const [text, above] of [['100', { n: 100 }], ['25%', { percent: 25 }], ['0', { n: 0 }]]) {
    assert.deepEqual(readAbove(text), above);
    assert.equal(aboveText(above), text);
  }
  assert.deepEqual(readAbove(' 25 % '), { percent: 25 });
  assert.equal(readAbove(''), null);
  for (const text of ['x', '-1', '2.5', '%', 'RESERVE']) assert.equal(readAbove(text), undefined, text);
  assert.equal(aboveText({ percent: 'LOW' }), 'LOW%');
  // 487: `fund AXIS` is a verb's line, `3x fund AXIS` a command's.
  const axis = { op: 'act', verb: 'fund', target: 'AXIS' };
  assert.deepEqual(matchOrigins([axis], [{ op: 'command', command: 'fund', target: 'AXIS', count: 3 }]), [0]);
  assert.deepEqual(matchOrigins([axis], [{ op: 'command', command: 'fund', target: 'OTHER', count: 3 }]), [null]);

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

assert.equal(canIndent(lines(['a', 'b']), 1), false);
assert.equal(canIndent(lines(['a']), 0), false);
// tidy un-indents a line that lost its `if`.
edit(tidy(lines(['a', '  b', 'if X', '  c'])), ['a', 'b', 'if X', '  c'], 'tidy');
// 440: which lines may stand where, against the engine's own table (hh-core's
// tests/else_if.rs reads the same file): `tidy` leaves a program that fits as it is.
for (const { lines: ls, fits } of JSON.parse(readFileSync(new URL('../../../crates/hh-core/src/tests/block_shapes.json', import.meta.url), 'utf8'))) {
  const es = lines(ls);
  assert.equal(JSON.stringify(text(tidy(es))) === JSON.stringify(text(es)), fits, `block shape ${JSON.stringify(ls)}`);
  tally.n++;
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
  tally.n++;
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
tally.n += 4;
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
  tally.n += 3;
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
  // 524: a `var` line goes in after the last at the top, or first; any other line below them all.
  assert.deepEqual(insertLine(['idle', '  x'], 1, 'var VARIABLE = 0'), { lines: ['var VARIABLE = 0', 'idle', '  x'], last: 0 });
  assert.deepEqual(insertLine([''], 0, 'var VARIABLE = 0'), { lines: ['var VARIABLE = 0'], last: 0 });
  const vars = ['var AA = 1', '# note', '', 'var BB = 2', 'idle'];
  assert.deepEqual(insertLine(vars, 4, 'var VARIABLE = 0'), { lines: [...vars.slice(0, 4), 'var VARIABLE = 0', 'idle'], last: 4 });
  assert.deepEqual(insertLine(vars, 0, 'promote'), { lines: [...vars.slice(0, 4), 'promote', 'idle'], last: 4 });
  // A variable named VAR: a line about it is no `var` line.
  assert.deepEqual(insertLine(['var VAR = 1', 'VAR = 2'], 1, 'var VARIABLE = 0').lines, ['var VAR = 1', 'var VARIABLE = 0', 'VAR = 2']);
  // Which lines are `var` lines, against the engine's own table (hh-core's tests/var_lines.rs reads it too).
  for (const row of JSON.parse(readFileSync(new URL('../../../crates/hh-core/src/tests/var_line_words.json', import.meta.url), 'utf8'))) {
    assert.equal(isVarLine(row.line), row.var, `var line ${JSON.stringify(row.line)}`);
    tally.n++;
  }
  assert.deepEqual(insertLine(['forever var AA = 1', 'idle'], 1, 'var VARIABLE = 0').lines, ['forever var AA = 1', 'var VARIABLE = 0', 'idle']);
  // 524: a line's place after others came or went.
  assert.deepEqual([0, 1, 2].map((k) => movedLine(['a', 'b', 'c'], ['v', 'a', 'b', 'c'], k)), [1, 2, 3]);
  assert.deepEqual([1, 2].map((k) => movedLine(['v', 'a', 'b'], ['a', 'b'], k)), [0, 1]);
  assert.deepEqual([0, 1, 2].map((k) => movedLine(['a', 'b', 'c'], ['a', 'x', 'c'], k)), [0, 1, 2]);
  assert.deepEqual(insertLine(['until done:', '  '], 0, 'build solar panel up to 2'), { lines: ['until done:', '  build solar panel up to 2', '  '], last: 1 });
}
tally.n += 16;
