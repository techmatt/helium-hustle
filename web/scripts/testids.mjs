// Test-id check (253): every `data-testid` the browser scripts (qa.mjs, e2e.mjs, their
// shared cdp.mjs and qa's audit.mjs) query names one the page can render, so a renamed id fails here instead
// of silently in a heavy read (250: qa's `space-concern` went stale unnoticed).
// The page's ids are read from web/src as text: `data-testid="x"`, a plain template
// (`data-testid={`buy-${b.id}`}`: any text for each `${...}`), quoted strings inside a
// `data-testid={...}` expression, the same three forms of a `<name>Testid` prop a component
// writes to a `data-testid` whole (ListRow's `menuTestid`), and the `testid="x"` props that
// components pass on (as a prefix too: ProgramTabs appends an index). A script's `[data-testid="x"]` must match one;
// `[data-testid^="x"]` and a script template (`add-${cmd}`) need only their fixed start to.
// Prints each stale id and exits 1 on any.
//   node scripts/testids.mjs   (npm run unit runs it)
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const SCRIPTS = ['qa.mjs', 'qa-long.mjs', 'e2e.mjs', 'cdp.mjs', 'audit.mjs'];
/** Removed ids e2e checks stay gone (`!(await exists(...))`): no Text editor button in the
 * program panel (071), no Completed section in the right panel (112). */
const GONE = new Set(['text-editor-open', 'events-completed']);

const files = (dir) =>
  readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    if (statSync(p).isDirectory()) return n === 'wasm' ? [] : files(p);
    return /\.(tsx?|jsx?)$/.test(n) ? [p] : [];
  });

/** The page's ids: exact names, and templates as anchored regexes. */
const exact = new Set();
const templates = [];
/** The `testid="x"` props' values, and the templates that start with that prop (`${testid}-count`). */
const props = new Set();
const onProp = [];
/** `${...}` holes become `.+`; the rest is matched literally. */
const templateRe = (t) => new RegExp(`^${t.split(/\$\{[^}]*\}/).map((s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('.+')}$`);
for (const f of files(resolve(here, '../src'))) {
  const src = readFileSync(f, 'utf8');
  // `data-testid`, and a prop a component writes to one whole (429: ListRow's `menuTestid`).
  const ID = String.raw`(?:data-testid|(?<![-\w])[a-z]+Testid)`;
  for (const m of src.matchAll(new RegExp(`${ID}="([^"]+)"`, 'g'))) exact.add(m[1]);
  // A template with no fixed text (`${testid}${i}`) says nothing: its props are read below.
  for (const m of src.matchAll(new RegExp(`${ID}=\\{\`([^\`]+)\`\\}`, 'g'))) if (m[1].replace(/\$\{[^}]*\}/g, '')) (m[1].startsWith('${testid}') ? onProp.push(m[1]) : templates.push(templateRe(m[1])));
  for (const m of src.matchAll(new RegExp(`${ID}=\\{([^\`}][^}]*)\\}`, 'g'))) for (const s of m[1].matchAll(/'([^']+)'|"([^"]+)"/g)) exact.add(s[1] ?? s[2]);
  for (const m of src.matchAll(/(?<![-\w])testid="([^"]+)"/g)) {
    exact.add(m[1]);
    props.add(m[1]);
    templates.push(templateRe(`${m[1]}\${i}`));
  }
}
for (const t of onProp) for (const p of props) t.indexOf('${', 1) < 0 ? exact.add(t.replace('${testid}', p)) : templates.push(templateRe(t.replace('${testid}', p)));
const pageHas = (id) => exact.has(id) || templates.some((r) => r.test(id));
/** A fixed start some page id can begin with. */
const pageStarts = (start) =>
  [...exact].some((id) => id.startsWith(start)) ||
  templates.some((r) => {
    const fixed = r.source.slice(1).split('.+')[0].replace(/\\(.)/g, '$1');
    // A template that starts with a hole (`${testid}-count`) could begin with anything: no evidence.
    return fixed !== '' && (fixed.startsWith(start) || start.startsWith(fixed));
  });

const stale = [];
for (const name of SCRIPTS) {
  const lines = readFileSync(resolve(here, name), 'utf8').split('\n');
  lines.forEach((line, i) => {
    // [data-testid="x"], [data-testid^="x"], quotes plain or escaped.
    for (const m of line.matchAll(/data-testid(\^?)=\\?["']([^"'\\]+)\\?["']/g)) {
      const [, prefix, id] = m;
      if (GONE.has(id)) continue;
      const hole = id.indexOf('${');
      const ok = prefix || hole >= 0 ? pageStarts(hole >= 0 ? id.slice(0, hole) : id) : pageHas(id);
      if (!ok) stale.push(`${name}:${i + 1}: data-testid${prefix}="${id}" names no id in web/src`);
    }
  });
}
for (const s of stale) console.error(s);
if (stale.length) process.exit(1);
console.log(`testids: every data-testid ${SCRIPTS.join(', ')} query is in web/src (${exact.size} names, ${templates.length} templates)`);
