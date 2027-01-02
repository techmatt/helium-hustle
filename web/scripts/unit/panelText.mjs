// content/panels.json against the components that name its rows (panelText.ts). A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { parseSync } from 'vite';
import { fillParts, fillText, rowById } from '../../src/panelText.ts';
import { content, sources } from '../content.mjs';
import { tally } from './setup.mjs';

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
  const files = sources().map((f) => ({ name: f.pathname.split('/').at(-1), text: readFileSync(f, 'utf8') }));
  const src = files.map((f) => f.text).join('\n');
  // The help cards' rows (302) are named by their kind's prefix and the thing's id
  // (`resource_help.${id}`, helpText.ts and HelpCard.tsx).
  // 512, 581: the engine names a program hover's `now.` row and a line's `line.` and `light.` ones
  // (`saidText`), and its own test holds the
  // rows to what it says.
  // 603: an adversary's name, by its id (adversaryLook.tsx).
  // 615: how long each kind of variable lasts, by its kind (helpText.ts); the hover's title is the engine's.
  // 664: what each Chorus Tech pick does, by its id: the engine names them (view/chorus.rs).
  // 666: what a project gives that has no name yet: the engine says it (view/effects.rs).
  // 632: a mode's name and what it is, by its id (Splash.tsx).
  const byPrefix = (id) =>
    (/^mode\.(relaxed|hands_on|programmer|ultraviolet)(_text)?$/.test(id) && src.includes('`mode.${m}`') && src.includes('`mode.${m}_text`')) ||
    (/^chorus\.(pick_|modular_step|silence_ends)/.test(id) && src.includes('saidText([x])')) ||
    id === 'variables.lasts' ||
    id === 'projects.unknown_gift' ||
    (/^variables\.lasts_(run|timeline|forever)$/.test(id) && src.includes('`variables.lasts_${life}`')) ||
    (id.startsWith('adversaries.name_') && src.includes('`adversaries.name_${id}`')) ||
    ['resource_help', 'term_help'].some((p) => id.startsWith(`${p}.`) && src.includes(`\`${p}.\${`)) || (/^(now|line|light)\./.test(id) && src.includes('panelText(s.row, vars)'));
  for (const r of rows) assert.ok(src.includes(`'${r.id}'`) || src.includes(`"${r.id}"`) || byPrefix(r.id), `panels.json ${r.id}: no component names it`);
  // The rows of one prefix stand together, so a screen's are read in one place (530).
  const prefixes = rows.map((r) => r.id.split('.')[0]).filter((p, i, all) => p !== all[i - 1]);
  assert.deepEqual(prefixes.filter((p, i) => prefixes.indexOf(p) !== i), [], 'content/panels.json: a prefix in several places');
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
  for (const f of files) assert.deepEqual(loadReads(f.name, f.text), [], `${f.name}: text read before the engine loads`);
  tally.n += 8 + rows.length;
}
