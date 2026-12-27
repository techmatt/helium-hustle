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
//                                               a JSON array of {at, id, place, vars?}: `at` as
//                                               `list` prints it (`<file>:<line>#<k>`), `vars` the
//                                               placeholders' names in order (its own names if left out).
//
// A moved string's text is copied by this script, never retyped: a literal becomes
// `panelText('<id>', { ... })` and a JSX run `<PanelLine id="<id>" vars={{ ... }} />`. Each
// file still needs its import. A module-level string would read the rows before the engine has
// loaded, so an object's field becomes a getter and a constant a function, called where it is
// used in its file (an exported one's other files are named, to fix by hand).

import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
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

/** The fewest words listed (`--min N`). */
let min = 3;

/** Every candidate of one file: `{line, kind, parts, start, end, attr}`, `parts` strings and
 * `[start, end]` source ranges in turn. */
function candidates(file, src) {
  const { program, errors } = parseSync(file, src);
  if (errors.length) throw new Error(`${file}: ${errors[0].message}`);
  const out = [];
  let depth = 0;
  const add = (kind, start, end, parts, attr = false, parent = null) => {
    if (words(parts.map((p) => (typeof p === 'string' ? p : ' ')).join('')).length < min) return false;
    out.push({ line: src.slice(0, start).split('\n').length, kind, parts, start, end, attr, top: depth ? null : parent });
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
      if (i <= j) add('jsx', kids[i].start, kids[j].end, kids.slice(i, j + 1).map((k) => k.part));
    }
    for (const k of Object.keys(n)) if (k !== 'type' && k !== 'start' && k !== 'end') visit(n[k], n);
  };
  visit(program.body, null);
  const at = new Map();
  for (const c of out) {
    const k = (at.get(c.line) ?? 0) + 1;
    at.set(c.line, k);
    c.at = `${file}:${c.line}#${k}`;
    c.names = unique(c.parts.filter((p) => typeof p !== 'string').map(([a, b]) => nameOf(src.slice(a, b))));
  }
  return out;
}

/** A candidate's text with its placeholders. */
function textOf(c, names = c.names) {
  let i = 0;
  return c.parts.map((p) => (typeof p === 'string' ? p : `{${names[i++]}}`)).join('');
}

const quoted = (s) => `'${s.replace(/\\/g, '\\\\').replace(/'/g, "\\'")}'`;

function move(spec) {
  const byFile = new Map();
  for (const m of spec) byFile.set(m.at.split(':')[0], [...(byFile.get(m.at.split(':')[0]) ?? []), m]);
  let panels = readFileSync(PANELS, 'utf8');
  const have = new Map(JSON.parse(panels).map((r) => [r.id, r]));
  const rows = [];
  const written = [];
  for (const [file, moves] of byFile) {
    const url = new URL(file, SRC);
    const src = readFileSync(url, 'utf8');
    const all = candidates(file, src);
    const edits = moves.map((m) => {
      const c = all.find((x) => x.at === m.at);
      if (!c) throw new Error(`${m.at}: nothing there`);
      const names = m.vars ?? c.names;
      if (names.length !== c.names.length) throw new Error(`${m.at}: ${c.names.length} values, ${names.length} names`);
      // A space at either end stays in the code.
      const whole = textOf(c, names);
      const text = whole.trim();
      const pre = whole.slice(0, whole.length - whole.trimStart().length);
      const post = whole.slice(whole.trimEnd().length);
      if (c.top && !['Property', 'VariableDeclarator'].includes(c.top.type)) throw new Error(`${m.at}: at module level, in a ${c.top.type}`);
      const old = have.get(m.id);
      if (old && old.text !== text) throw new Error(`${m.id}: already a row, with other text`);
      if (!old) {
        const row = { id: m.id, place: m.place, text, ...(names.length ? { vars: [...new Set(names)] } : {}) };
        have.set(m.id, row);
        rows.push(row);
      }
      return { ...c, id: m.id, names, pre, post };
    });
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
    written.push([url, text]);
  }
  const add = rows.map((r) => `  ${JSON.stringify(r).replace(/","/g, '", "').replace(/":"/g, '": "').replace('"vars":[', '"vars": [')}`);
  if (add.length) panels = `${panels.trimEnd().replace(/\n\]$/, '')},\n${add.join(',\n')}\n]\n`;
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
      console.log(`${c.at} ${c.kind} ${textOf(c).replace(/\n/g, '\\n')}`);
      n++;
    }
  console.log(`${n} strings`);
} else if (cmd === 'move' && args.length === 1) move(JSON.parse(readFileSync(args[0], 'utf8')));
else console.log('usage: node scripts/ui-text.mjs list [--min N] [FILE...] | move [--min N] SPEC (see the head of this file)');
