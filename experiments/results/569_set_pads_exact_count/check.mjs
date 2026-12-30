// 569's browser check of `set pads <good> N` and `set pads all N`, against a `vite preview` (HH_URL),
// from the Act 2 start checkpoint with its pads and buildings edited in. Shots go to
// out/569_set_pads_exact_count/shots. Run from web/:
//   HH_URL=http://localhost:52600/ node ../experiments/results/569_set_pads_exact_count/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/569_set_pads_exact_count');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check569'), settle: 500 });
let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));

/** The save as last written (at most once a second). */
const state = async () => {
  await sleep(1500);
  return JSON.parse(await evaluate(`JSON.parse(localStorage.getItem('hh.save')).state`));
};
const pads = async () => (await state()).run.pads.map((p) => `${p.good ?? '-'}:${Number(p.cargo)}`);
const goods = (list) => ['he3', 'titanium', 'circuits', 'propellant', '-'].map((g) => list.filter((p) => p.split(':')[0] === g).length);
const stock = async (id) => Number((await state()).run.resources[id]);
/** Puts these pads in play, `[good, cargo]` each, and the goods in the prompt's priority. */
const setPads = (list) =>
  d.editSave(`(g) => {
    g.run.buildings.launch_pad = { owned: ${list.length}, active: ${list.length}, bonus: 0, free: 0, unpaid: 0 };
    g.run.pads = ${q(list.map(([good, cargo]) => ({ good, paused: false, cargo: cargo.toFixed(6), cooldown: 0 })))};
    g.run.loading_priority = ['he3', 'titanium', 'circuits', 'propellant'];
    for (const p of g.run.programs) { p.entries = []; p.entry = 0; p.step = 0; }
  }`);
const program = async (text) => {
  await d.writeProgram(0, text);
  const red = await evaluate(`window.hhDebug.program(0).entries.filter((e) => e.op === 'unparsed').length`);
  if (red) throw new Error(`red lines in ${text}`);
};
const day = async (n = 1) => {
  await d.jump(n);
  await sleep(300);
};
const row = (i) => `[data-takeover="programs"] .lines > li[data-line="${i}"]`;

await d.load();
await d.setCheats(true);
await d.namedCheckpoint('act2_start');
await d.clearModals();
await d.speed(0);
await d.ownKept();

// Done-when 1: `set pads circuit boards 0`.
await setPads([['circuits', 5], ['he3', 9], ['circuits', 7], ['circuits', 0], [null, 0], ['titanium', 3]]);
await program('set pads circuit boards 0\nidle');
const had = await stock('circuits');
await day();
let now = await pads();
check('set pads circuit boards 0 clears every Circuit Boards pad', now.join(' ') === '-:0 he3:9 -:0 -:0 -:0 titanium:3', now.join(' '));
check('its cargo is back in stock', (await stock('circuits')) >= had + 12, `${had} -> ${await stock('circuits')}`);

// Done-when 1: `set pads all 5` with 6 pads, twice.
await setPads([[null, 0], [null, 0], ['circuits', 5], [null, 0], ['circuits', 8], [null, 0]]);
await program('set pads all 5');
await day();
const first = await pads();
check('set pads all 5 with 6 pads', goods(first).join(', ') === '2, 2, 1, 1, 0', first.join(' '));
check('the fuller Circuit Boards pad stays', first.includes('circuits:8'));
await day(3);
now = await pads();
check('running it again changes nothing', now.join(' ') === first.join(' '), now.join(' '));

// Done-when 2: `until done:` holding only `set pads he3 5` with 3 pads.
await setPads([['titanium', 4], [null, 0], ['he3', 6]]);
await program('until done:\n  set pads he3 5\n9x idle');
await day(2);
now = await pads();
const p = await evaluate(`(() => { const p = window.hhDebug.program(0); return { entry: p.entry, met: p.targets_met[1], why: p.results?.[1]?.why, kind: p.results?.[1]?.kind }; })()`);
check('all 3 pads on Helium-3', now.every((x) => x.startsWith('he3')), now.join(' '));
check('the block ended', p.entry === 2 && p.met === true && p.kind === 'success', JSON.stringify(p));

// The surfaces: the old form red, the panel's entry, and Blocks' row.
await d.writeProgram(0, 'set pads he3 up to 2');
const said = await evaluate(`document.querySelector('[data-takeover="programs"]').textContent.includes('write set pads <good> N, or set pads all N')`);
check('the old form is red and gives the new one', said);
await program('set pads all 5\nset pads he3 5');
const item = await evaluate(`[...document.querySelectorAll('.ins-item')].map((x) => x.textContent.trim()).filter((x) => x.startsWith('set pads'))`);
check("the instruction panel's entry", item.length === 1 && item[0].startsWith('set pads <good | all> N'), item.join(' / '));
await shot('text');
await d.click('[data-testid="mode-blocks"]', 'Blocks');
await sleep(400);
const target = (i) => `${row(i)} select[aria-label="Target"]`;
const shape = (i) =>
  evaluate(`(() => { const l = document.querySelector(${q(row(i))}); const s = l.querySelector('select[aria-label="Target"]');
    return { on: s.selectedOptions[0].textContent, all: [...s.options].map((o) => o.textContent), n: l.querySelector('input[aria-label="Amount"]').value, words: l.textContent.includes('up to') }; })()`);
const a = await shape(0);
const h = await shape(1);
check("Blocks' rows", a.on === 'all' && a.n === '5' && h.on === 'Helium-3' && a.all[0] === 'all' && !a.words, JSON.stringify([a, h]));
await shot('blocks');
await d.setValue(target(1), '');
await sleep(300);
const amount = `${row(1)} input[aria-label="Amount"]`;
await d.setValue(amount, '0');
await evaluate(`document.querySelector(${q(amount)}).dispatchEvent(new Event('change', { bubbles: true }))`);
await sleep(300);
const e = await evaluate(`JSON.stringify(window.hhDebug.program(0).entries[1])`);
check('picking all and 0 in Blocks', /"amount":\{"n":0\}/.test(e) && !/"target":"/.test(e), e);
console.log(failed ? `${failed} FAILED` : 'all ok');
await b.close();
process.exit(failed ? 1 : 0);
