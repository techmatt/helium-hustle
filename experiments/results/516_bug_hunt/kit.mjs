// The built engine in Node, for a hunt's scripts: no browser, no server. HH_WASM names a folder
// holding a copy of web/src/wasm (default: that folder itself), so a script keeps its engine
// while the page's is rebuilt.
//   import { m, start, scenario, view, act, can, day, days, edit, setRank, program, grant } from './kit.mjs'
// Every state is the engine's own JSON string; `act` and `days` return the next one.
import { readFileSync } from 'node:fs';
import { resolve, dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

export const root = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const pkg = resolve(process.env.HH_WASM ?? join(root, 'web', 'src', 'wasm'));
export const m = await import(pathToFileURL(join(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(join(pkg, 'hh_wasm_bg.wasm')) });

export const config = readFileSync(join(root, 'configs', 'baseline.json'), 'utf8');

/** A saved checkpoint's state (web/public/checkpoints: act2_start, mid_act2, telescope_run, a quest's id). */
export const start = (id) => {
  const s = JSON.parse(readFileSync(join(root, 'web', 'public', 'checkpoints', `${id}.json`), 'utf8')).state;
  return typeof s === 'string' ? s : JSON.stringify(s);
};
/** A scenario's state on a seed (scenarios/<name>.json; '' a new game). */
export const scenario = (name, seed = 1) => m.new_game(config, String(seed), name);
export const view = (s) => JSON.parse(m.view(s));
/** Applies an action; throws the engine's reason. */
export const act = (s, action) => m.apply(s, JSON.stringify(action));
/** The state after the action, or the reason it was refused: { s, why }. */
export const can = (s, action) => {
  try {
    return { s: act(s, action), why: null };
  } catch (e) {
    return { s, why: String(e) };
  }
};
export const days = (s, n) => m.advance(s, n);
export const day = (s) => m.advance(s, 1);
/** Changes the state by hand: `f` gets the parsed state. */
export const edit = (s, f) => {
  const g = JSON.parse(s);
  f(g);
  return JSON.stringify(g);
};

/** The score rank `n` starts at (docs/rules/ideology.md: 38.5 × (1.5^n − 1) / 0.5 at two figures). */
export const scoreFor = (n) => {
  if (n === 0) return 0;
  const v = (38.5 * (1.5 ** Math.abs(n) - 1)) / 0.5;
  const p = 10 ** (Math.floor(Math.log10(v)) - 1);
  return Math.sign(n) * Math.floor(v / p + 0.5) * p;
};
/** Ranks set by hand, halfway through each: setRank(s, { nationalist: 3, humanist: -2 }). */
export const setRank = (s, ranks) =>
  edit(s, (g) => {
    for (const [axis, n] of Object.entries(ranks)) {
      const mid = n === 0 ? 0 : (scoreFor(n) + scoreFor(n + Math.sign(n))) / 2;
      g.run.ideology[axis] = mid.toFixed(6);
    }
  });
export const grant = (s, resource, amount) => act(s, { type: 'cheat', cheat: { kind: 'grant', resource, amount: String(amount) } });

/** Program `i` set from text and given processors (null: left as they are); throws on a red line. */
export const program = (s, i, text, processors = null) => {
  const p = JSON.parse(m.parse_program_text(s, text));
  const red = p.lines.map((x, k) => ({ ...x, line: k + 1 })).filter((x) => x.status === 'red');
  if (red.length) throw new Error(`red: ${red.map((x) => `${x.line}: ${x.reason}`).join('; ')}`);
  let next = act(s, { type: 'set_program', program: i, entries: p.entries });
  if (processors !== null) next = act(next, { type: 'set_processors', program: i, processors });
  return next;
};
