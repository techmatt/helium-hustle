// Edits to a program's line list that keep its shape one the engine accepts (311: blocks
// nest. A line's `depth` is at most one more than the block line above it (`if`, `else if`,
// `else`, `while`, `until done`), else no deeper than the line above; an `else` stands at its `if`'s depth, after
// that `if` or its body, one per `if`; 438: `else if` lines between them, a chain; 463: a
// `break` only in a `while` or `until done`). The
// engine still checks every `set_program`: these
// only build the list a drag or a button meant.
// Pure (type imports only), so scripts/unit.mjs runs them under Node; the store call that
// sends an edit is in programStore.ts.

import type { Above, Clause, Entry, Reading, ReadingView, VariableKind, VariableView, View } from '../engine';

/** A typed name of one of `names` (the program variables), any case: that name; else null. */
export function variableNamed(text: string, names: string[]): string | null {
  const up = text.trim().toUpperCase();
  return names.find((n) => n === up) ?? null;
}

/** (487) Whether `id`, where a line names a thing, is a program variable: the engine takes any name
 * in capitals there as one (`variables::is_name`), and no thing's id is. */
export function isVariable(id: string | null | undefined): boolean {
  return !!id && /^[A-Z][A-Z0-9_]+$/.test(id);
}

/** (561) A Load Pads line's reserve as the line writes it (`100`, `25%`). */
export function aboveText(above: Above): string {
  return 'percent' in above ? `${above.percent}%` : String(above.n);
}

/** (561) The reserve `text` types: a whole number, a percent sign after it or not. `null`: empty, no
 * reserve; `undefined`: neither. */
export function readAbove(text: string): Above | null | undefined {
  const t = text.trim();
  if (t === '') return null;
  const m = /^(\d{1,9})\s*(%?)$/.exec(t);
  if (!m) return undefined;
  return m[2] ? { percent: Number(m[1]) } : { n: Number(m[1]) };
}

/** (487) Whether a line other than an `if` or `while` names a program variable, (524) declares one, or
 * (496) writes a list: said as the Text mode writes it. */
export function namesVariable(e: Entry): boolean {
  if (e.op === 'var' || e.op === 'set' || e.op === 'list' || e.op === 'lookup' || e.var) return true;
  if (e.op === 'command') return isVariable(e.target) || (e.above != null && isVariable(aboveText(e.above)?.replace('%', '')));
  // 560: any of the goods it names.
  if (e.op === 'act' && e.verb === 'prioritize') return (e.target ?? '').split(',').some(isVariable);
  if (e.op !== 'act' || (e.verb !== 'fund' && e.verb !== 'set_pads' && e.verb !== 'set_mass_driver')) return false;
  return isVariable(e.target) || isVariable(e.resource) || typeof e.up_to === 'string';
}

type Held = Pick<VariableView, 'name' | 'kind' | 'start'> & Partial<Pick<VariableView, 'current'>>;

/** (487) The variable a clause's reading is, alone. */
export function readingVariable<V extends Held>(r: Reading, variables: V[]): V | undefined {
  return r.kind === 'variable' ? variables.find((x) => x.name === r.name) : undefined;
}

/** (487) The type of name a clause compares (`GOOD = titanium`, `AXIS = OTHER`), null when it
 * compares numbers. A resource variable does either: alone it is also its stock. */
export function comparesNames(c: Clause, variables: Held[]): VariableKind | null {
  if (c.text != null) return 'text';
  const kind = readingVariable(c.reading, variables)?.kind;
  if (!kind || kind === 'number') return null;
  const right = variables.find((x) => x.name === c.var)?.kind;
  return kind !== 'resource' || c.name || right === 'resource' ? kind : null;
}

/** (487) `<variable> = <name>`: `right` an id, or another variable. */
export function nameClause(reading: Reading, right: string): Clause {
  const names = isVariable(right) ? { var: right, name: null } : { var: null, name: right };
  return { reading, cmp: 'eq', value: '0', modulo: null, modulo_var: null, ...names };
}

/** (616) `<variable> = "<text>"`. */
export function textClause(reading: Reading, text: string): Clause {
  return { reading, cmp: 'eq', value: '0', modulo: null, modulo_var: null, var: null, text };
}

/** (487) The id a variable that holds a name starts at (616: a text's own), (527) or holds now where its
 * start isn't known. */
export function startId(x: Held): string {
  const value = x.start ?? x.current ?? '';
  return typeof value === 'string' ? '' : Object.values(value)[0];
}

/** A clause's number box: a number (`500`, `-2.5`) or a variable's name (`RESERVE`, the
 * clause's `var`, its `value` then 0). Null: refused, or the same value written another way. */
export function clauseValue(c: Clause, text: string, names: string[]): Clause | null {
  const named = variableNamed(text, names);
  if (named) return named === c.var ? null : { ...c, value: '0', var: named };
  if (!/^-?\d{1,12}(\.\d{1,6})?$/.test(text)) return null;
  if (!c.var && Number(text) === Number(c.value)) return null;
  return { ...c, value: text, var: null };
}

/** The readings a `% N` may go on (293). */
export function takesModulo(r: Reading): boolean {
  return r.kind === 'run_day' || r.kind === 'run_number' || r.kind === 'timeline';
}

/** (472) A reading that is true or false: its clause has no comparison ([`yesNo`]). */
export function isYesNo(r: Reading): boolean {
  return r.kind === 'researched' || r.kind === 'complete';
}

/** (472) A yes-or-no reading's clause: it is so, or it isn't. */
export function yesNo(reading: Reading, is: boolean): Clause {
  return { reading, cmp: 'eq', value: is ? '1' : '0', modulo: null, modulo_var: null, var: null };
}

/** A clause given another reading: its comparison, number and `% N` stay where the new one takes
 * them. (472) To and from a yes-or-no reading they start over: it is so, or `> 0`; (487) so do they
 * from a comparison of names, and a variable that holds one starts compared with its start value. */
export function withReading(c: Clause, reading: Reading, variables: Held[] = []): Clause {
  if (isYesNo(reading)) return yesNo(reading, !isYesNo(c.reading) || Number(c.value) !== 0);
  const held = readingVariable(reading, variables);
  if (held?.kind === 'text') return textClause(reading, startId(held));
  if (held && (held.kind === 'ideology' || held.kind === 'project')) return nameClause(reading, startId(held));
  if (isYesNo(c.reading) || comparesNames(c, variables)) return { ...yesNo(reading, false), cmp: 'gt' };
  const keeps = takesModulo(reading);
  return { ...c, reading, modulo: keeps ? c.modulo ?? null : null, modulo_var: keeps ? c.modulo_var ?? null : null };
}

/** (472) A yes-or-no reading's words with its answer: `label` as it is ("Foundation Grant
 * complete"), or with `not` before its last word; `now`: as it stands ("Foundation Grant is
 * not complete"). */
export function yesNoText(label: string, is: boolean, now = false): string {
  const at = label.lastIndexOf(' ');
  return `${label.slice(0, at)}${now ? ' is' : ''}${is ? '' : ' not'}${label.slice(at)}`;
}

/** A clause's `%` box: a whole number from 1, a variable's name (`CYCLE`, the clause's
 * `modulo_var`, its `modulo` then 1, as the text form writes it) or empty (none). Null: refused. */
export function clauseModulo(c: Clause, text: string, names: string[]): Clause | null {
  if (text === '') return { ...c, modulo: null, modulo_var: null };
  const named = variableNamed(text, names);
  if (named) return { ...c, modulo: 1, modulo_var: named };
  if (/^\d{1,6}$/.test(text) && Number(text) >= 1) return { ...c, modulo: Number(text), modulo_var: null };
  return null;
}

/** (492) A line without the blank lines above it: what it does. */
function ungapped(e: Entry): Entry {
  const { gap: _, ...rest } = e;
  return rest as Entry;
}

const lineKeys = new WeakMap<Entry[], string>();

/** (492) A program's lines as one string, their blank lines aside: two that match play alike.
 * Kept per list, as a view's lines are asked for many times a draw. */
export function linesKey(es: Entry[]): string {
  let key = lineKeys.get(es);
  if (key === undefined) lineKeys.set(es, (key = JSON.stringify(es.map(ungapped))));
  return key;
}

/** A line's depth: 0 at the top level. */
export function depthOf(e: Entry | undefined): number {
  return e?.depth ?? 0;
}

/** The line at `depth` (the key left out at 0, as the engine writes it). */
function atDepth(e: Entry, depth: number): Entry {
  const { depth: _, ...rest } = e;
  return depth > 0 ? ({ ...rest, depth } as Entry) : (rest as Entry);
}

/** (619) A note's text as the indent the lines above can't hold yet (`lead`, spaces) and its words. */
export function noteParts(text: string): { lead: string; words: string } {
  const words = text.trimStart();
  return { lead: text.slice(0, text.length - words.length), words };
}

/** A note's kept indent; '' on any other line. */
export function noteLead(e: Entry | undefined): string {
  return e?.op === 'note' ? noteParts(e.text).lead : '';
}

/** A line the player moves or indents: a note then takes its new place's depth, its kept indent dropped. */
function unled(e: Entry): Entry {
  return e.op === 'note' && noteLead(e) ? { ...e, text: noteParts(e.text).words } : e;
}

/** An `if`, `else if`, `else`, `while` or `until done`: the lines below it one deeper are its body. */
function opensBlock(e: Entry | undefined): boolean {
  return e?.op === 'if' || e?.op === 'else_if' || e?.op === 'else' || e?.op === 'while' || e?.op === 'until_done';
}

/** (438) An `else` or `else if`: it stands at its `if`'s depth and moves only with its chain. */
export function chainLine(e: Entry | undefined): boolean {
  return e?.op === 'else' || e?.op === 'else_if';
}

type Kind = 'plain' | 'if' | 'else_if' | 'else' | 'while' | 'until_done';

/** What the lines above leave open (hh-core `programs::Block`, a second copy of its rule:
 * hh-core's `tests/block_shapes.json` holds both to one table): along the open chain, the
 * kind of the last line at each depth. */
type Chain = Kind[];

function kindOf(e: Entry): Kind {
  return opensBlock(e) ? (e.op as Kind) : 'plain';
}

/** The deepest the next line may sit. */
function deepest(c: Chain): number {
  if (c.length === 0) return 0;
  return c[c.length - 1] === 'plain' ? c.length - 1 : c.length;
}

function after(c: Chain, e: Entry): Chain {
  return [...c.slice(0, Math.min(depthOf(e), deepest(c))), kindOf(e)];
}

/** The chain open above line `i`. */
function chainAt(es: Entry[], i: number): Chain {
  let c: Chain = [];
  for (let j = 0; j < i && j < es.length; j++) c = after(c, es[j]);
  return c;
}

/** Lines `i` moves with: a block line takes its body (lines below it deeper), an `if` every
 * later branch of its chain (438: its `else if` lines, its `else`) with their bodies too. */
export function blockLen(es: Entry[], i: number): number {
  const e = es[i];
  if (!opensBlock(e)) return 1;
  const d = depthOf(e);
  let n = 1;
  while (es[i + n] && depthOf(es[i + n]) > d) n++;
  if (e.op !== 'if') return n;
  while (chainLine(es[i + n]) && depthOf(es[i + n]) === d) {
    const last = es[i + n].op === 'else';
    n++;
    while (es[i + n] && depthOf(es[i + n]) > d) n++;
    if (last) break;
  }
  return n;
}

/** The first line of the block holding line `i`, chain and all: its `if` for an `else` or
 * `else if`. */
function blockStart(es: Entry[], i: number): number {
  if (!chainLine(es[i])) return i;
  const d = depthOf(es[i]);
  let h = i - 1;
  while (h > 0 && (depthOf(es[h]) > d || (depthOf(es[h]) === d && es[h].op === 'else_if'))) h--;
  return h;
}

/** Whether a line at `i` may go one deeper: not an `else` or `else if` (it stands at its
 * `if`'s depth), and the line above opens a block or sits as deep. */
export function canIndent(es: Entry[], i: number): boolean {
  const e = es[i];
  return !!e && !chainLine(e) && depthOf(e) + 1 <= deepest(chainAt(es, i));
}

/** (463) A `while` or `until done` holds a line at `depth` below chain `c`. */
function inLoop(c: Chain, depth: number): boolean {
  return c.slice(0, depth).some((k) => k === 'while' || k === 'until_done');
}

/** (463) A `break` with no loop left around it is kept as a line that doesn't read, its error
 * shown on it as Text mode shows it; back in a loop, it is a `break` again. */
function placeBreak(e: Entry, looped: boolean): Entry {
  if (e.op === 'break' && !looped) return { ...e, op: 'unparsed', text: 'break' };
  if (e.op === 'unparsed' && looped && /^break$/i.test(e.text)) {
    const { text: _, ...rest } = e;
    return { ...rest, op: 'break' };
  }
  return e;
}

/** Each line at the most its place allows; an `else` that lost its `if` goes (its body
 * moves up a level as the depth rule takes it), and (438) an `else if` that lost its
 * becomes an `if`; (463) a `break` outside a loop stays, in error ([`placeBreak`]). */
export function tidy(es: Entry[]): Entry[] {
  const out: Entry[] = [];
  let c: Chain = [];
  for (const e of es) {
    const d = Math.min(depthOf(e), deepest(c));
    const chained = c[d] === 'if' || c[d] === 'else_if';
    if (e.op === 'else' && !chained) continue;
    const placed = placeBreak(d !== depthOf(e) ? atDepth(e, d) : e, inLoop(c, d));
    const kept: Entry = placed.op === 'else_if' && !chained ? { ...placed, op: 'if' } : placed;
    out.push(kept);
    c = after(c, kept);
  }
  return out;
}

/** Without line `i`: a block line's body moves up a level first, so it can't fall into the
 * body of a block above (an `if` removed takes its `else` line, and that body moves up too).
 * 438: an `if` with an `else if` after it gives up only its own body, and that `else if`
 * becomes the `if`; an `else if` removed leaves its body to the branch above. */
export function removeLine(es: Entry[], i: number): Entry[] {
  const d = depthOf(es[i]);
  if (es[i]?.op === 'else_if') return tidy(es.filter((_, j) => j !== i));
  let body = i + 1;
  while (es[body] && depthOf(es[body]) > d) body++;
  if (es[i]?.op === 'if' && es[body]?.op === 'else_if' && depthOf(es[body]) === d) {
    // Made the `if` here, not left to `tidy`: an `if` above, or one ending the lifted body,
    // would take the chain as its own.
    const head = (e: Entry, j: number): Entry => (j === body && e.op === 'else_if' ? { ...e, op: 'if' } : e);
    return tidy(es.map((e, j) => (j > i && j < body ? atDepth(e, depthOf(e) - 1) : head(e, j))).filter((_, j) => j !== i));
  }
  const end = i + blockLen(es, i);
  const own = es[i]?.op === 'if' ? es.findIndex((e, j) => j > i && j < end && e.op === 'else' && depthOf(e) === d) : -1;
  return tidy(es.map((e, j) => (j > i && j < end && j !== own ? atDepth(e, depthOf(e) - 1) : e)).filter((_, j) => j !== i && j !== own));
}

/** Line `from` (with its block) dropped on line `to`: it lands after `to` moving down, as
 * deep as that place allows (into the body of a block line above); before it moving up, at
 * that line's depth (dropped on an `else`, into its `if`'s body, so the `else` keeps its
 * `if`). An `else` moves only with its `if`, and (438) an `else if` likewise. */
export function moveLines(es: Entry[], from: number, to: number): Entry[] {
  if (chainLine(es[from])) return es;
  const len = blockLen(es, from);
  if (to >= from && to < from + len) return es;
  const moved = es.slice(from, from + len).map((e, j) => (j === 0 ? unled(e) : e));
  const rest = [...es.slice(0, from), ...es.slice(from + len)];
  const at = to > from ? to - len + 1 : to;
  const room = deepest(chainAt(rest, at));
  const here = rest[at];
  const want = to > from || !here ? room : chainLine(here) ? depthOf(here) + 1 : depthOf(here);
  const shift = Math.min(want, room) - depthOf(moved[0]);
  rest.splice(at, 0, ...moved.map((e) => atDepth(e, depthOf(e) + shift)));
  return tidy(rest);
}

/** Indents line `i` (with its block) into the block above it, or moves it out below the
 * block that holds it (an `if` body's line below the `else`'s body too), a level up; a note
 * with a kept indent only loses that. An `else` or `else if` line goes neither way alone. */
export function setIndent(es: Entry[], i: number, indent: boolean): Entry[] {
  // An `else` or `else if` stays with its chain (Blocks' Shift+Tab comes here unasked).
  if (chainLine(es[i])) return es;
  const len = blockLen(es, i);
  if (indent) {
    if (!canIndent(es, i)) return es;
    return tidy(es.map((e, j) => (j >= i && j < i + len ? atDepth(j === i ? unled(e) : e, depthOf(e) + 1) : e)));
  }
  if (noteLead(es[i])) return tidy(es.map((e, j) => (j === i ? unled(e) : e)));
  const d = depthOf(es[i]);
  if (d === 0) return es;
  // The block line holding it: the first line above less deep.
  let h = i - 1;
  while (h > 0 && depthOf(es[h]) >= d) h--;
  const start = blockStart(es, h);
  const end = start + blockLen(es, start);
  const moved = es.slice(i, i + len).map((e) => atDepth(e, depthOf(e) - 1));
  const next = [...es.slice(0, i), ...es.slice(i + len)];
  next.splice(end - len, 0, ...moved);
  return tidy(next);
}

/** (390) [`setIndent`] for the Blocks mode's Tab and Shift+Tab: the lines and the row line
 * `i` landed on (an un-indent moves it below its block), so the selection follows it. A move
 * the nesting rules refuse leaves both as they were. */
export function indentRow(es: Entry[], i: number, indent: boolean): { entries: Entry[]; row: number } {
  const entries = setIndent(tagged(es), i, indent);
  return { entries, row: rowOf(entries, i) };
}

/** (493) The row old line `i` is on in `next`, an edit of tagged lines (gone: `i`). */
export function rowOf(next: Entry[], i: number): number {
  const row = next.findIndex((e) => (e as Tagged)[ORIGIN] === i);
  return row < 0 ? i : row;
}

/** (390) The Text mode's Tab and Shift+Tab over the selection `start`..`end` of `text`:
 * every line it touches (not the last when the selection ends at that line's start) gains
 * two spaces, or loses up to two leading ones. Returns the replaced span of whole lines
 * (`from`..`to`), its new text and the selection to set over it; null when Tab should
 * type as before (no selection, or one inside a single line) or nothing changes. */
export function indentText(
  text: string,
  start: number,
  end: number,
  outdent: boolean,
): { from: number; to: number; insert: string; start: number; end: number } | null {
  const from = text.lastIndexOf('\n', start - 1) + 1;
  const nl = text.indexOf('\n', end > start && text[end - 1] === '\n' ? end - 1 : end);
  const to = nl < 0 ? text.length : nl;
  const whole = start === from && end >= to && end > start;
  if (!outdent && !whole && !text.slice(start, end).includes('\n')) return null;
  const lines = text.slice(from, to).split('\n');
  const cut = lines.map((l) => (outdent ? (l.match(/^ {1,2}/)?.[0].length ?? 0) : 0));
  const out = lines.map((l, k) => (outdent ? l.slice(cut[k]) : `  ${l}`));
  const insert = out.join('\n');
  if (insert === text.slice(from, to)) return null;
  // The caret alone (Shift+Tab with nothing selected) stays where it was on its text.
  if (start === end) {
    const at = Math.max(from, start - cut[0]);
    return { from, to, insert, start: at, end: at };
  }
  // Otherwise the whole lines, and a line break the selection took after them.
  const span = from + insert.length;
  return { from, to, insert, start: from, end: end > to ? span + 1 : span };
}

// ---- colons and indents in Text (492) ---------------------------------------------------

/** Whether a text line starts with a word that opens a block (an `if`, `else`, `while` or `until`). */
export function blockWord(line: string): boolean {
  return /^\s*(if|else|while|until)\b/i.test(line);
}

/** `text` with a colon at the end of each of its lines `at` that starts with a block word and has
 * none yet; `reads`: the engine takes that line as it stands. */
export function withColons(text: string, reads: (line: number) => boolean): string {
  return text
    .split('\n')
    .map((l, k) => (blockWord(l) && !/:\s*$/.test(l) && reads(k) ? l.replace(/\s*$/, ':') : l))
    .join('\n');
}

/** The lines an edit from `was` to `now` put in at once (a paste, a drop): those between what stayed
 * at the start and at the end, when they are several or (493) one whole line more; else none (typing). */
export function linesPutIn(was: string, now: string): string[] {
  const [a, b] = [was, now].map((t) => t.split('\n'));
  const least = Math.min(a.length, b.length);
  let start = 0;
  while (start < least && a[start] === b[start]) start++;
  let end = 0;
  while (end < least - start && a[a.length - 1 - end] === b[b.length - 1 - end]) end++;
  const put = b.slice(start, b.length - end);
  return put.length > 1 || (put.length === 1 && b.length > a.length) ? put : [];
}

/** The Text mode's Enter over the selection `start`..`end`: the span it replaces and what goes in.
 * The new line keeps the indent of the one it ends, one level deeper at the end of a line that
 * `opens` a block; text split off goes on at that indent. */
export function enterKey(text: string, start: number, end: number, opens: (line: string) => boolean): { from: number; to: number; insert: string } {
  const from = text.lastIndexOf('\n', start - 1) + 1;
  const left = text.slice(from, start);
  const lead = /^[ \t]*/.exec(left)?.[0] ?? '';
  // At the line's start or in its indent: the whole line goes down as it is.
  if (lead === left) return { from: start, to: end, insert: `\n${lead}` };
  const nl = text.indexOf('\n', end);
  const right = text.slice(end, nl < 0 ? text.length : nl);
  const last = right.trim() === '';
  const to = end + (right.length - right.trimStart().length);
  return { from: start, to, insert: `\n${lead}${last && opens(left) ? '  ' : ''}` };
}

/** A text line's indent: a tab counts two spaces, as the engine reads it. */
function leadWidth(line: string): number {
  return [...(/^[ \t]*/.exec(line)?.[0] ?? '')].reduce((n, c) => n + (c === '\t' ? 2 : 1), 0);
}

/** (641) Whether a text line is a whole `else` or `else if <condition>`, and whether its closing colon is
 * typed; null for any other, a colon inside a quoted text closing none. */
export function elseLine(line: string): { colon: boolean } | null {
  const m = /^\s*else(\s+if\b\s*[^\s:].*?)?\s*(:?)\s*$/i.exec(line);
  if (!m) return null;
  const quotes = m[1]?.match(/["\u201c\u201d]/g)?.length ?? 0;
  return quotes % 2 === 0 ? { colon: m[2] === ':' } : null;
}

/** (641) The indent of the `if` or `else if` that line `at`, an `else` or `else if`, belongs to: the nearest
 * above it less indented with nothing since that closed it. Null: the line stands at one it can follow
 * already, or there is none; (656) an indent between two levels is the deeper's, as the engine reads it
 * (`program_text::Levels`). A note closes a block as any line does, as in the engine. */
export function elseIndent(lines: string[], at: number): string | null {
  const now = leadWidth(lines[at]);
  // The least indent between: a block line at it or deeper is closed.
  let least = Infinity;
  // The line with that indent: with `now` over the next one's out, line `at` is read at its level.
  let level = '';
  const opens = (line: string) => /^\s*(else\s+)?if\b/i.test(line);
  for (let k = at - 1; k >= 0 && least > 0; k--) {
    const line = lines[k];
    const width = leadWidth(line);
    if (line.trim() === '' || width >= least) continue;
    if (width < now && least > now && opens(level)) return null;
    [least, level] = [width, line];
    if (width > now || !opens(line)) continue;
    return width === now ? null : line.slice(0, line.search(/[^ \t]/));
  }
  return null;
}

/** The Text mode's Backspace at `at`, the start of an indented line's text: that indent, and the
 * one a level back to put in its place (the block's around it: the nearest line above less
 * indented); null anywhere else. */
export function backspaceKey(text: string, at: number): { from: number; to: number; insert: string } | null {
  const from = text.lastIndexOf('\n', at - 1) + 1;
  const lead = text.slice(from, at);
  const next = text[at];
  if (lead === '' || /[^ \t]/.test(lead) || next === ' ' || next === '\t') return null;
  const width = leadWidth;
  const now = width(lead);
  const above = text.slice(0, Math.max(0, from - 1)).split('\n').reverse();
  const outer = from === 0 ? undefined : above.find((l) => l.trim() !== '' && width(l) < now);
  return { from, to: at, insert: ' '.repeat(outer === undefined ? Math.max(0, now - 2) : width(outer)) };
}

function sameReading(a: Reading, b: Reading): boolean {
  return JSON.stringify(Object.entries(a).sort()) === JSON.stringify(Object.entries(b).sort());
}

/** Whether two readings are one entry of the reading list: the same reading, or a
 * resource's percent and amount (the unit toggle switches between them; (487) a resource
 * variable's amount is the variable alone). */
export function sameEntry(a: Reading, b: Reading): boolean {
  const res = (r: Reading) => (r.kind === 'amount' || r.kind === 'percent' ? r.resource : r.kind === 'variable' ? r.name : null);
  const ra = res(a);
  return ra !== null ? ra === res(b) : sameReading(a, b);
}

/** A capped reading in the other unit: a percent as an amount, an amount as a percent. */
export function otherUnit(r: Reading): Reading {
  if (r.kind === 'percent') return isVariable(r.resource) ? { kind: 'variable', name: r.resource } : { kind: 'amount', resource: r.resource };
  if (r.kind === 'amount') return { kind: 'percent', resource: r.resource };
  if (r.kind === 'variable') return { kind: 'percent', resource: r.name };
  return r;
}

/** One entry of the Reading list: a reading, or a per-thing gauge's things (its `group`),
 * under its title (`section`; null: a line's reading that nothing on offer is). */
export interface ReadingEntry {
  label: string;
  group: string | null;
  section: string | null;
  readings: ReadingView[];
}

/** The Reading list's entries: each reading on offer its own, but a per-thing gauge's
 * things one entry (295: its group, as the view names it), with the clause's reading first
 * when nothing on offer is it (a line can hold a reading not shown yet). 431: each carries
 * the title the engine lists it under. */
export function readingEntries(v: Pick<View, 'readings'>, r: Reading, labelOf: (r: Reading) => string): ReadingEntry[] {
  const out: ReadingEntry[] = [];
  for (const o of v.readings) {
    const g = o.group ? out.find((en) => en.group === o.group) : undefined;
    if (g) g.readings.push(o);
    else out.push({ label: o.group ?? o.label, group: o.group, section: o.section, readings: [o] });
  }
  if (!out.some((en) => en.readings.some((o) => sameEntry(o.reading, r)))) {
    out.unshift({ label: labelOf(r), group: null, section: null, readings: [{ reading: r, label: labelOf(r), value: null, group: null, item: null, section: '' }] });
  }
  return out;
}

/** (431) The Reading list under its titles, in the entries' order: a run of entries sharing
 * a title is one titled group. An entry that is its title's only one and bears its name (a
 * per-thing gauge: "Daily rate", "Tech level") stands alone, untitled, as does an entry with
 * no title: the list never says a name twice. Each entry keeps its index in `entries`. */
export function readingGroups(entries: ReadingEntry[]): { title: string | null; items: { entry: ReadingEntry; at: number }[] }[] {
  const out: { title: string | null; items: { entry: ReadingEntry; at: number }[] }[] = [];
  entries.forEach((entry, at) => {
    const last = out[out.length - 1];
    if (entry.section && last && last.title === entry.section) last.items.push({ entry, at });
    else out.push({ title: entry.section, items: [{ entry, at }] });
  });
  for (const g of out) if (g.items.length === 1 && g.items[0].entry.label === g.title) g.title = null;
  return out;
}

// ---- where each line came from (`edit_program`, 140) ----------------------------------

/** An entry's old line, carried through a list edit: every edit here copies an entry with a
 * spread, which keeps it; JSON (what the engine gets) drops it. */
const ORIGIN: unique symbol = Symbol('origin');
type Tagged = Entry & { [ORIGIN]?: number };

/** The lines tagged with their indices, for an edit to carry ([`originsOf`]). */
export function tagged(es: Entry[]): Entry[] {
  return es.map((e, i) => ({ ...e, [ORIGIN]: i }) as Tagged);
}

/** (458) `next`, `old` with one line put in at `row`, each other line tagged with the one it was
 * (an insert rebuilds every line through the text form): of two equal lines the new one is known. */
export function insertedAt(old: Entry[], next: Entry[], row: number): Entry[] {
  if (next.length !== old.length + 1) return next;
  return next.map((e, j) => (j === row ? e : ({ ...e, [ORIGIN]: j < row ? j : j - 1 } as Tagged)));
}

/** (492) `next`, tagged with where its lines came from in `old`, each with that line's blank lines
 * (none on a new one): an insert in Blocks, which shows none, leaves them where they are. */
export function withGaps(old: Entry[], next: Entry[]): Entry[] {
  return next.map((e) => {
    const k = (e as Tagged)[ORIGIN];
    return { ...e, gap: k === undefined ? undefined : old[k].gap };
  });
}

/** Per line of an edit's result, the old line it came from (`null`: new), each old line at
 * most once; the tags stripped. An edit that rebuilt every line (an insert through the
 * text form) carries none: then the lines are matched ([`matchOrigins`]). */
export function originsOf(old: Entry[], next: Entry[]): { entries: Entry[]; from: (number | null)[] } {
  const seen = new Set<number>();
  const from = next.map((e) => {
    const k = (e as Tagged)[ORIGIN];
    if (k === undefined || seen.has(k)) return null;
    seen.add(k);
    return k;
  });
  const entries = next.map((e) => {
    const { [ORIGIN]: _, ...rest } = e as Tagged;
    return rest as Entry;
  });
  if (old.length > 0 && from.every((k) => k === null)) return { entries, from: matchOrigins(old, entries) };
  return { entries, from };
}

/** A line's instruction, its count (446: a number or a variable), its `up to rank` or `above`, its blank
 * lines and its depth aside: one of those changed, or a line moved in or out of a body, is the same line, as
 * `edit_program` has it. */
function lineKey(e: Entry): string {
  const { depth: _, gap: _gap, ...rest } = e;
  // (487) `fund AXIS` is a verb's line and `3x fund AXIS` a command's: one instruction.
  if (rest.op === 'act' && rest.verb === 'fund' && rest.target && isVariable(rest.target) && !rest.resource && !rest.amount && !rest.up_to) {
    return lineKey({ op: 'command', command: 'fund', target: rest.target, count: 1 });
  }
  return JSON.stringify(rest.op === 'command' ? { ...rest, count: 0, var: undefined, up_to_rank: undefined, above: undefined } : rest);
}

/** The old line each new line came from, for a rewrite that names none (the text editor, an
 * insert through the text form): the best run of lines in order with the same instruction
 * (counts and indent aside) are kept, the rest new. A line unchanged outright outweighs one
 * matched by instruction alone, and of two equal new lines the earlier is the new one (a
 * line inserted above its twin leaves the pointer on the twin). (458) With as many lines as
 * before, a line was typed over, not put in: those unchanged at the end and the start pair in
 * place first, so typing over a line never hands its twin's place to another. */
export function matchOrigins(old: Entry[], next: Entry[]): (number | null)[] {
  const [was, now] = [old, next].map((es) => es.map((e) => JSON.stringify(ungapped(e))));
  if (old.length === next.length) {
    const same = (i: number) => was[i] === now[i];
    let end = old.length;
    while (end > 0 && same(end - 1)) end--;
    let start = 0;
    while (start < end && same(start)) start++;
    const middle = matchRun(old.slice(start, end), next.slice(start, end));
    return next.map((_, j) => {
      if (j < start || j >= end) return j;
      const k = middle[j - start];
      return k === null ? null : k + start;
    });
  }
  if (was.length * now.length <= MOST_PAIRS) return matchRun(old, next);
  // (492) Too long to weigh whole: the lines unchanged at the end and the start pair first (there a
  // twin may take the other's place).
  let end = 0;
  while (end < was.length && end < now.length && was[was.length - 1 - end] === now[now.length - 1 - end]) end++;
  const [m, n] = [was.length - end, now.length - end];
  let start = 0;
  while (start < m && start < n && was[start] === now[start]) start++;
  const middle = matchRun(old.slice(start, m), next.slice(start, n));
  return next.map((_, j) => {
    if (j < start) return j;
    if (j >= n) return j - n + m;
    const k = middle[j - start];
    return k === null ? null : k + start;
  });
}

/** (492) The most pairs of lines weighed at once (2,000 lines against 2,000): past it a rewrite's
 * lines are new. */
export const MOST_PAIRS = 4_000_000;

/** The heaviest run of [`matchOrigins`]. */
function matchRun(old: Entry[], next: Entry[]): (number | null)[] {
  if (old.length * next.length > MOST_PAIRS) return next.map(() => null);
  const a = old.map(lineKey);
  const b = next.map(lineKey);
  const [was, now] = [old, next].map((es) => es.map((e) => JSON.stringify(ungapped(e))));
  const w = (i: number, j: number) => (a[i] !== b[j] ? 0 : was[i] === now[j] ? 2 : 1);
  // best[i][j]: the heaviest common run of old[i..] and next[j..].
  const best = Array.from({ length: a.length + 1 }, () => new Uint32Array(b.length + 1));
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      const pair = w(i, j) > 0 ? best[i + 1][j + 1] + w(i, j) : 0;
      best[i][j] = Math.max(pair, best[i + 1][j], best[i][j + 1]);
    }
  }
  const from: (number | null)[] = new Array(b.length).fill(null);
  for (let i = 0, j = 0; i < a.length && j < b.length; ) {
    // Skipping the new line first on a tie: it is the inserted one.
    if (best[i][j + 1] === best[i][j]) j++;
    else if (w(i, j) > 0 && best[i][j] === best[i + 1][j + 1] + w(i, j)) from[j++] = i++;
    else i++;
  }
  return from;
}

/** (458) Whether a block line of `old` (`if`, `else if`, `else`, `while`, `until done`) is being typed
 * over in `next`: it doesn't read yet, no line added or taken. Applied so, its body would lose
 * the block, and the program its place in it. */
export function blockHalfTyped(old: Entry[], next: Entry[]): boolean {
  return old.length === next.length && old.some((e, k) => opensBlock(e) && next[k].op === 'unparsed');
}

/** (461) Whether a number of `text` is being typed at `caret`: the caret touches one (a repeat
 * count's `x` included), or stands where one goes and none is there yet, on a line `text` holds
 * more often than `base` (the text as applied) does. Applied so, "1x" on the way to "12x" would run as 1. */
export function numberHalfTyped(text: string, caret: number, base: string): boolean {
  const from = text.lastIndexOf('\n', caret - 1) + 1;
  const end = text.indexOf('\n', caret);
  const line = text.slice(from, end < 0 ? text.length : end);
  const times = (all: string) => all.split('\n').filter((l) => l === line).length;
  if (/^\s*#/.test(line) || times(text) <= times(base)) return false;
  const [left, right] = [line.slice(0, caret - from), line.slice(caret - from)];
  // Digits just before the caret, or just after it, no part of a word (`CAP2`, `helium-3`).
  if (/(?<![\w.]|\w-)[\d.,]*\d[.,]?$/.test(left)) return true;
  if (/(?<![\w.]|\w-)$/.test(left) && /^[\d.,]*\d/.test(right)) return true;
  // Just past a repeat count's `x`.
  if (/^\s*\d+ ?[x×*]$/i.test(left)) return true;
  // The place of a number deleted, or not typed yet: a count's, an `up to`'s, a comparison's.
  if (/^\s*$/.test(left) && /^ ?[x×*] /i.test(right)) return true;
  return /(\bup to( rank)?|[<>=≤≥]) ?$/i.test(left) && /^ ?(%|:|and\b|or\b|$)/i.test(right);
}

/** (524) Whether a text line declares a variable, as hh-core's `var_text` reads it
 * (`var_line_words.json` holds both to one table): a line about a
 * variable named VAR (`VAR = 3`, `VAR x idle`) doesn't; (527) `timeline var` and `forever var` do. */
export function isVarLine(line: string): boolean {
  return /^\s*[vV][aA][rR](\s*$|\s+(?!\s|=)(?![x×*][^=]*$))/.test(line) || /^\s*(timeline|forever)\s+var(\s|$)/i.test(line);
}

/** (524) Where line `at` of `was` stands in `now`, the lines after a change in one place: moved with
 * the lines around it, kept inside the change. */
export function movedLine(was: string[], now: string[], at: number): number {
  let top = 0;
  while (top < was.length && top < now.length && was[top] === now[top]) top++;
  let end = 0;
  while (end < was.length - top && end < now.length - top && was[was.length - 1 - end] === now[now.length - 1 - end]) end++;
  if (at < top) return at;
  return at >= was.length - end ? at + now.length - was.length : Math.max(0, Math.min(at, now.length - 1));
}

/** (524) The last of the `var` lines at the top of a program's text (blank lines and notes may sit
 * among them), -1 when it has none. */
function lastVarLine(lines: string[]): number {
  let last = -1;
  for (let k = 0; k < lines.length; k++) {
    if (isVarLine(lines[k])) last = k;
    else if (!/^\s*(#|$)/.test(lines[k])) break;
  }
  return last;
}

/** An instruction's line (`line`, as the instruction panel lists it) put into a program's
 * text lines: below line `cursor` with its indent (one deeper under a block
 * line: `opensBlock`), or on line `cursor` when that is empty, (493) there never less indented than
 * the body around it (hh-core's `indent_at`): the next line with words, one deeper than an `else`, or the
 * block line just above. A block line gets an empty body line under it; an `else` comes with its own indent (the
 * panel's, hh-core `else_indent`: its `if`'s). (524) A `var` line goes after the program's last one, or
 * first, and any other below them all. Returns the lines and the new cursor line
 * (the body line for a block). Both Programs modes add through it. */
export function insertLine(lines: string[], cursor: number, line: string): { lines: string[]; last: number } {
  const out = lines.length === 0 ? [''] : [...lines];
  const top = lastVarLine(out);
  if (isVarLine(line)) {
    const empty = out.every((l) => l.trim() === '');
    out.splice(top + 1, empty ? 1 : 0, line.trim());
    return { lines: out, last: top + 1 };
  }
  const at = Math.max(0, top, Math.min(cursor, out.length - 1));
  const here = out[at] ?? '';
  const lead = (s: string) => /^[ \t]*/.exec(s)?.[0] ?? '';
  // 438: an `else if` comes with its indent too, and opens a body as an `else` does.
  const isElse = /^\s*else(\s+if\s.*)?\s*:?\s*$/i.test(line);
  const opensBody = (s: string) => /^\s*(if\s|while\s|else\s+if\s|else\s*:?\s*$|until\s+done\s*:?\s*$)/i.test(s);
  const opens = opensBody(here);
  const above = here.trim() === '' ? out.slice(0, at).filter((l) => l.trim() !== '').pop() : undefined;
  const below = here.trim() === '' ? out.slice(at + 1).find((l) => l.trim() !== '') : undefined;
  const body = below === undefined ? '' : lead(below) + (/^\s*else\b/i.test(below) ? '  ' : '');
  const wide = (s: string) => s.replace(/\t/g, '  ').length;
  const opened = above !== undefined && opensBody(above) ? `${lead(above)}  ` : '';
  const around = [opened, body].reduce((most, s) => (wide(s) > wide(most) ? s : most), lead(here));
  const indent = isElse ? lead(line) : opens ? `${lead(here)}  ` : around;
  const text = line.trim();
  const block = /^(if|while)\s/i.test(text) || /^until\s+done\s*:?$/i.test(text) || isElse;
  const added = block ? [indent + text, `${indent}  `] : [indent + text];
  const blank = here.trim() === '';
  const first = blank ? at : at + 1;
  out.splice(first, blank ? 1 : 0, ...added);
  return { lines: out, last: first + added.length - 1 };
}
