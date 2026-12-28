// Player-facing text still written in web/src, and the tool that moves it to
// content/panels.json (502).
//
//   node scripts/ui-text.mjs list [FILE...]     every sentence literal, template and JSX run of
//                                               three words or more: `<file>:<line>#<k> <kind> <text>`,
//                                               `{name}` a filled value (all of web/src with no FILE)
//   node scripts/ui-text.mjs list --min 2 ...   the short ones too, of N words or more (523); a
//                                               `move` of one takes the same `--min N`, which its
//                                               `at` was counted with
//   node scripts/ui-text.mjs move SPEC          move those a spec names, all or nothing. SPEC is
//                                               a JSON array of {at, id, place, vars?, trim?, text?}:
//                                               `at` as `list` prints it (`<file>:<line>#<k>`), `vars`
//                                               the placeholders' names in order (its own names if left
//                                               out), `trim` ("start", "end" or "both") the elements at
//                                               a JSX run's ends left in the code (a checkbox, an icon),
//                                               `text` the string as `list` prints it: found by it in the
//                                               file when an edit has moved its line
//
// A moved string's text is copied by this script, never retyped: a literal becomes
// `panelText('<id>', { ... })` and a JSX run `<PanelLine id="<id>" vars={{ ... }} />`, its
// import added; a new row goes after the last of its prefix. Every problem in a spec is listed, and
// nothing is written while there is one. A module-level string would read the rows before the engine has
// loaded, so an object's field becomes a getter and a constant a function, called where it is
// used in its file (an exported one's other files are named, to fix by hand).

import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { posix } from 'node:path';
import { parseSync } from 'vite';

const SRC = new URL('../src/', import.meta.url);
const PANELS = new URL('../../content/panels.json', import.meta.url);
/** Developer text, drawing code and generated code: not listed unless named. */
const SKIP = /^(wasm|assets)\/|^(engine|autoplay|checkpoints|debugHook|playlog|reloadLog|main)\.tsx?$|^ui\/(Autoplay|cortexGlyphs|cortexCss|cortexDecor|battleDraw)\.tsx?$|^ui\/flock\//;
/** JSX attributes that hold no text a player reads. */
const QUIET = /^(class|className|id|d|key|style|viewBox|transform|points|fill|stroke.*|data-(?!tip).*|type|role|href|rel|for|name)$/;

const files = (dir = SRC, pre = '') =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? files(new URL(`${e.name}/`, dir), `${pre}${e.name}/`) : /\.tsx?$/.test(e.name) ? [pre + e.name] : [],
  );

const words = (t) => t.replace(/\{\w+\}/g, 'x').match(/[A-Za-z][A-Za-z'’]+/g) ?? [];

/** JSX text as React and Preact read it: lines trimmed, blank ones dropped, joined by a space. */
function jsxText(raw) {
  const lines = raw.replace(/\r/g, '').split('\n');
  return lines
    .map((l, i) => {
      let t = l.replace(/\t/g, ' ');
      if (i > 0) t = t.trimStart();
      if (i < lines.length - 1) t = t.trimEnd();
      return t;
    })
    .filter(Boolean)
    .join(' ')
    .replace(/&nbsp;/g, '\u00a0')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&apos;|&#39;/g, "'");
}

/** A placeholder's name from its expression: the last name in it that isn't a call or a method. */
function nameOf(src) {
  const names = [...src.replace(/'[^']*'|"[^"]*"|`[^`]*`/g, '').matchAll(/([A-Za-z_]\w*)(\s*\()?/g)].filter((m) => !m[2]).map((m) => m[1]);
  const last = names.filter((n) => !/^(v|s|x|a|b|n|t|e|r|p|g|class|span|strong|tip|id|null|undefined|true|false)$/.test(n)).pop() ?? names.pop() ?? 'value';
  return last.replace(/([a-z])([A-Z])/g, '$1_$2').toLowerCase();
}

function unique(names) {
  const seen = new Map();
  return names.map((n) => {
    const k = (seen.get(n) ?? 0) + 1;
    seen.set(n, k);
    return k === 1 ? n : `${n}_${k}`;
  });
}

const namesOf = (parts, src) => unique(parts.filter((p) => typeof p !== 'string').map(([a, b]) => nameOf(src.slice(a, b))));

/** The fewest words listed (`--min N`). */
let min = 3;

/** Every candidate of one file: `{line, kind, parts, start, end, attr}`, `parts` strings and
 * `[start, end]` source ranges in turn. */
function candidates(file, src) {
  const { program, errors } = parseSync(file, src);
  if (errors.length) throw new Error(`${file}: ${errors[0].message}`);
  const out = [];
  let depth = 0;
  const add = (kind, start, end, parts, attr = false, parent = null, kids = null) => {
    if (words(parts.map((p) => (typeof p === 'string' ? p : ' ')).join('')).length < min) return false;
    out.push({ line: src.slice(0, start).split('\n').length, kind, parts, start, end, attr, top: depth ? null : parent, kids });
    return true;
  };
  const visit = (n, parent) => {
    const fn = /Function/.test(n?.type ?? '');
    if (fn) depth++;
    walk(n, parent);
    if (fn) depth--;
  };
  const walk = (n, parent) => {
    if (!n || typeof n !== 'object') return;
    if (Array.isArray(n)) return n.forEach((x) => visit(x, parent));
    if (typeof n.type !== 'string') return;
    if (/^(Import|Export(All|Named)Declaration$|TS(TypeAlias|Interface|LiteralType|TypeAnnotation))/.test(n.type) && !n.declaration) return;
    if (n.type === 'ThrowStatement') return;
    if (n.type === 'JSXAttribute' && QUIET.test(n.name.name ?? '')) return;
    if (n.type === 'Property' && !n.computed) {
      visit(n.value, n);
      return;
    }
    if (n.type === 'Literal' && typeof n.value === 'string') add('str', n.start, n.end, [n.value], parent?.type === 'JSXAttribute', parent);
    else if (n.type === 'TemplateLiteral') {
      const parts = [];
      n.quasis.forEach((q, i) => {
        if (q.value.cooked) parts.push(q.value.cooked);
        if (n.expressions[i]) parts.push([n.expressions[i].start, n.expressions[i].end]);
      });
      add('tpl', n.start, n.end, parts, false, parent);
    } else if (n.type === 'JSXElement' || n.type === 'JSXFragment') {
      const kids = n.children
        .map((c) => {
          if (c.type === 'JSXText') return { start: c.start, end: c.end, part: jsxText(c.value), text: true };
          if (c.type === 'JSXExpressionContainer') {
            if (c.expression.type === 'JSXEmptyExpression') return { start: c.start, end: c.end, part: '' };
            if (c.expression.type === 'Literal' && typeof c.expression.value === 'string') return { start: c.start, end: c.end, part: c.expression.value, text: true };
            return { start: c.start, end: c.end, part: [c.expression.start, c.expression.end] };
          }
          return { start: c.start, end: c.end, part: [c.start, c.end] };
        })
        .filter((k) => k.part !== '');
      // The run: from the first child to the last, less values at either end no space joins on.
      let i = 0;
      let j = kids.length - 1;
      const isText = (k) => k && typeof k.part === 'string';
      while (i <= j && !isText(kids[i]) && !(isText(kids[i + 1]) && /^[\s,.;:%’']/.test(kids[i + 1].part))) i++;
      while (j >= i && !isText(kids[j]) && !(isText(kids[j - 1]) && /[\s(]$/.test(kids[j - 1].part))) j--;
      const run = kids.slice(i, j + 1);
      if (run.length) add('jsx', run[0].start, run.at(-1).end, run.map((k) => k.part), false, null, run);
    }
    for (const k of Object.keys(n)) if (k !== 'type' && k !== 'start' && k !== 'end') visit(n[k], n);
  };
  visit(program.body, null);
  const at = new Map();
  for (const c of out) {
    const k = (at.get(c.line) ?? 0) + 1;
    at.set(c.line, k);
    c.at = `${file}:${c.line}#${k}`;
    c.names = namesOf(c.parts, src);
  }
  return out;
}

/** A candidate's text with its placeholders. */
function textOf(c, names = c.names) {
  let i = 0;
  return c.parts.map((p) => (typeof p === 'string' ? p : `{${names[i++]}}`)).join('');
}

/** A candidate as `list` prints it. */
const listed = (c) => textOf(c).replace(/\n/g, '\\n');

/** A JSX run less the elements and values at its start, its end or both; null when there is none to cut. */
function trimmed(c, trim, src) {
  const kids = [...(c.kids ?? [])];
  const isText = (k) => typeof k.part === 'string';
  if (trim !== 'end') while (kids.length && !isText(kids[0])) kids.shift();
  if (trim !== 'start') while (kids.length && !isText(kids.at(-1))) kids.pop();
  if (!kids.length || kids.length === c.kids?.length) return null;
  const parts = kids.map((k) => k.part);
  return { ...c, kids, parts, start: kids[0].start, end: kids.at(-1).end, names: namesOf(parts, src) };
}

/** Where a moved string's call or component comes from, under src/. */
const HOMES = { panelText: 'panelText', PanelLine: 'ui/common' };

/** `text` with `name` (of HOMES) imported, unless it is there already or declared in the file. */
function withImport(file, text, name) {
  const { program, errors } = parseSync(file, text);
  if (errors.length) throw new Error(`${file}, as edited: ${errors[0].message}`);
  const imports = program.body.filter((n) => n.type === 'ImportDeclaration');
  const values = imports.filter((n) => n.importKind !== 'type');
  const declared = program.body
    .map((n) => n.declaration ?? n)
    .flatMap((n) => (n.type === 'VariableDeclaration' ? n.declarations.map((d) => d.id?.name) : [n.id?.name]));
  const taken = values.flatMap((n) => n.specifiers.filter((s) => s.importKind !== 'type').map((s) => s.local.name));
  if ([...declared, ...taken].includes(name)) return text;
  let from = posix.relative(posix.dirname(file), HOMES[name]);
  if (!from.startsWith('.')) from = `./${from}`;
  const same = values.find((n) => n.source.value.replace(/\.tsx?$/, '') === from && n.specifiers.at(-1)?.type === 'ImportSpecifier');
  if (same) {
    const at = same.specifiers.at(-1).end;
    return `${text.slice(0, at)}, ${name}${text.slice(at)}`;
  }
  // A module the unit checks load in Node names its imports' endings.
  if (name === 'panelText' && values.some((n) => /^\.\.?\/.*\.ts$/.test(n.source.value))) from += '.ts';
  const line = `import { ${name} } from '${from}';`;
  if (!imports.length) return `${text.slice(0, program.body[0].start)}${line}\n\n${text.slice(program.body[0].start)}`;
  const at = imports.at(-1).end;
  return `${text.slice(0, at)}\n${line}${text.slice(at)}`;
}

/** content/panels.json with `rows` in it, each after the last row of its prefix (at the end for a new one). */
function withRows(panels, rows) {
  const lines = panels.split('\n').filter((l) => l.startsWith('  {')).map((l) => l.replace(/,$/, ''));
  const prefix = (id) => id.slice(0, id.indexOf('.') + 1);
  for (const r of rows) {
    const last = lines.findLastIndex((l) => l.startsWith(`  {"id": "${prefix(r.id)}`));
    const line = `  ${JSON.stringify(r).replace(/","/g, '", "').replace(/":"/g, '": "').replace('"vars":[', '"vars": [')}`;
    lines.splice(last < 0 ? lines.length : last + 1, 0, line);
  }
  return `[\n${lines.join(',\n')}\n]\n`;
}

const quoted = (s) => `'${s.replace(/\\/g, '\\\\').replace(/'/g, "\\'")}'`;

function move(spec) {
  const byFile = new Map();
  for (const m of spec) byFile.set(m.at.split(':')[0], [...(byFile.get(m.at.split(':')[0]) ?? []), m]);
  let panels = readFileSync(PANELS, 'utf8');
  const have = new Map(JSON.parse(panels).map((r) => [r.id, r]));
  const rows = [];
  const written = [];
  const problems = [];
  const wrong = (why) => {
    problems.push(why);
    return null;
  };
  for (const [file, moves] of byFile) {
    const url = new URL(file, SRC);
    const src = readFileSync(url, 'utf8');
    const all = candidates(file, src);
    const taken = new Set();
    const edit = (m) => {
      let c = all.find((x) => x.at === m.at);
      if (m.text !== undefined && (!c || listed(c) !== m.text)) {
        const same = all.filter((x) => listed(x) === m.text);
        if (same.length !== 1) return wrong(`${m.at}: its text is ${same.length ? `in ${same.length} places` : 'not'} in the file`);
        c = same[0];
      }
      if (!c) return wrong(`${m.at}: nothing there`);
      if (taken.has(c.at)) return wrong(`${m.at}: given twice`);
      taken.add(c.at);
      if (m.trim) {
        if (!['start', 'end', 'both'].includes(m.trim)) return wrong(`${m.at}: trim is "start", "end" or "both"`);
        c = trimmed(c, m.trim, src);
        if (!c) return wrong(`${m.at}: nothing to trim there`);
      }
      const names = m.vars ?? c.names;
      if (names.length !== c.names.length) return wrong(`${m.at}: ${c.names.length} values, ${names.length} names`);
      // A space at either end stays in the code.
      const whole = textOf(c, names);
      const text = whole.trim();
      const pre = whole.slice(0, whole.length - whole.trimStart().length);
      const post = whole.slice(whole.trimEnd().length);
      if (c.top && !['Property', 'VariableDeclarator'].includes(c.top.type)) return wrong(`${m.at}: at module level, in a ${c.top.type}`);
      const old = have.get(m.id);
      if (old && old.text !== text) return wrong(`${m.id}: already a row, with other text`);
      if (!old) {
        const row = { id: m.id, place: m.place, text, ...(names.length ? { vars: [...new Set(names)] } : {}) };
        have.set(m.id, row);
        rows.push(row);
      }
      return { ...c, id: m.id, names, pre, post };
    };
    const edits = moves.map(edit).filter(Boolean);
    if (problems.length) continue;
    // Source range [a, b) with every edit inside it made, the outermost first.
    const render = (a, b, skip = null) => {
      const inside = edits.filter((e) => e !== skip && e.start >= a && e.end <= b);
      const top = inside.filter((e) => !inside.some((o) => o !== e && o.start <= e.start && o.end >= e.end)).sort((x, y) => x.start - y.start);
      let s = '';
      let at = a;
      for (const e of top) {
        const from = e.top?.type === 'Property' ? e.top.start : e.start;
        const values = e.parts.filter((p) => typeof p !== 'string').map(([x, y]) => render(x, y, e));
        const pairs = [...new Map(e.names.map((n, i) => [n, values[i]]))].map(([n, v]) => (n === v ? n : `${n}: ${v}`));
        const vars = pairs.length ? `{ ${pairs.join(', ')} }` : '';
        const gap = (g) => (g ? `{${quoted(g)}}` : '');
        const call = `panelText(${quoted(e.id)}${vars ? `, ${vars}` : ''})`;
        let code = e.kind === 'jsx' ? `${gap(e.pre)}<PanelLine id="${e.id}"${vars ? ` vars={${vars}}` : ''} />${gap(e.post)}` : e.pre || e.post ? `\`${e.pre}\${${call}}${e.post}\`` : call;
        if (e.top?.type === 'Property') {
          const key = src.slice(e.top.key.start, e.top.key.end);
          code = `get ${key}() {\n    return ${code};\n  }`;
        } else if (e.top) code = `() => ${code}`;
        s += src.slice(at, from) + (e.attr ? `{${code}}` : code);
        at = e.end;
      }
      return s + src.slice(at, b);
    };
    let text = render(0, src.length);
    for (const e of edits.filter((x) => x.top?.type === 'VariableDeclarator')) {
      const name = e.top.id.name;
      text = text.replace(new RegExp(`(?<![\\w.'])${name}\\b(?!\\w|\\s*=[^=]|:)`, 'g'), `${name}()`);
      console.log(`${file}: ${name} is a function now`);
    }
    if (edits.some((e) => e.kind !== 'jsx')) text = withImport(file, text, 'panelText');
    if (edits.some((e) => e.kind === 'jsx')) text = withImport(file, text, 'PanelLine');
    written.push([url, text]);
  }
  if (problems.length) {
    console.log(`${problems.join('\n')}\n${problems.length} problems: nothing written`);
    process.exitCode = 1;
    return;
  }
  panels = withRows(panels, rows);
  const back = JSON.parse(panels);
  for (const r of rows) if (back.find((x) => x.id === r.id)?.text !== r.text) throw new Error(`${r.id}: text changed on the way`);
  writeFileSync(PANELS, panels);
  for (const [url, text] of written) writeFileSync(url, text);
  console.log(`${rows.length} rows added, ${written.length} files changed`);
}

const [cmd, ...args] = process.argv.slice(2);
const flag = args.indexOf('--min');
if (flag >= 0) min = Number(args.splice(flag, 2)[1]);
if (cmd === 'list') {
  let n = 0;
  for (const f of args.length ? args : files().filter((x) => !SKIP.test(x)))
    for (const c of candidates(f, readFileSync(new URL(f, SRC), 'utf8'))) {
      console.log(`${c.at} ${c.kind} ${listed(c)}`);
      n++;
    }
  console.log(`${n} strings`);
} else if (cmd === 'move' && args.length === 1) move(JSON.parse(readFileSync(args[0], 'utf8')));
else console.log('usage: node scripts/ui-text.mjs list [--min N] [FILE...] | move [--min N] SPEC (see the head of this file)');
