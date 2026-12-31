// 614's browser check, against a `vite preview` of this tree's build (from the repo root):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/614_energy_reading_matches_the_panel/check.mjs
//
// On a base with 11 Solar Panels, day by day: the note beside a first-in-the-day `if energy` says the energy the
// Resources panel showed at the end of the day before, in Text and in Blocks; two conditions show both, a
// yes-or-no one none; no row changes height for it.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/614_energy_reading_matches_the_panel');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const width = Number(process.env.HH_WIDTH ?? 1600);
const b = await launch({ width, height: 1000, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check614') });

await d.load();
await d.namedCheckpoint('mid_act2');
await d.clearModals();
await d.speed(0);
await d.editSave(`(g) => {
  const b = g.run.buildings;
  b.solar_panel = { ...b.solar_panel, owned: 11, active: 11 };
  g.run.resources.energy = '26.000000';
  g.run.resources.credits = '5000.000000';
  g.run.programs.forEach((p) => { p.entries = []; p.processors = 0; });
  g.run.programs[0].processors = 1;
}`);
await d.clearModals();

/** The energy the Resources panel shows, as it is written there. */
const panel = () => evaluate(`document.querySelector('.res-row[data-res="energy"] td.num').textContent.split('/')[0].trim()`);
const mode = async (m) => {
  await evaluate(`document.querySelector('[data-testid="mode-${m}"]').click()`);
  await sleep(250);
};
const textNotes = () => evaluate(`[...document.querySelectorAll('.te-notes .te-row')].map((n) => n.textContent.trim())`);
const blockRows = () => evaluate(`[...document.querySelectorAll('.block-lines .line')].map((x) => ({ note: x.querySelector('[data-checked]')?.textContent.trim() ?? '', h: x.getBoundingClientRect().height, tip: x.dataset.tip ?? '' }))`);
const value = (note) => note?.match(/energy was (\S+)/)?.[1] ?? null;

// The body is one line, so the \`if\` is checked every other day at most; false, every day.
await d.writeProgram(0, 'if energy < 0:\n  idle\n');
await mode('blocks');
const before = (await blockRows()).map((x) => x.h);
await mode('text');
let same = 0;
const seen = [];
for (let day = 0; day < 8; day++) {
  const shown = await panel();
  await d.jump(1);
  await d.clearModals();
  const text = (await textNotes())[0];
  await mode('blocks');
  const row = (await blockRows())[0];
  if (day === 7) await capture(b, resolve(out, `blocks_${width}.png`));
  await mode('text');
  if (day === 7) await capture(b, resolve(out, `text_${width}.png`));
  seen.push(`panel ${shown}, Text "${text}", Blocks "${row.note}"`);
  if (value(text) === shown && row.note === text && row.tip.includes(`energy was ${shown}`)) same++;
}
check('the note says the energy the panel showed the day before, in both modes', same === 8, `\n      ${seen.join('\n      ')}`);
check('the energy moved over those days', new Set(seen.map((x) => x.split(',')[0])).size > 1);
await mode('blocks');
const after = (await blockRows()).map((x) => x.h);
check('no row changed height', before.join() === after.join(), `${before} | ${after}`);
await mode('text');

const shown = await panel();
await d.writeProgram(0, 'if energy < 0 and credits < 10:\n  idle\n');
await d.jump(1);
await d.clearModals();
const two = (await textNotes())[0];
check('two conditions show both', value(two) === shown && / · credits were \S+$/.test(two), two);
await d.writeProgram(0, 'if programming not researched:\n  idle\n');
await d.jump(1);
await d.clearModals();
const yes = (await textNotes())[0];
check('a yes-or-no one shows its days alone', /^fired \d+\/\d+$/.test(yes), yes);

// Matt's line, with the energy he had.
await d.writeProgram(0, 'if energy < 80:\n  buy ice\nidle\n');
await d.editSave(`(g) => { g.run.resources.energy = '26.000000'; g.run.programs[0].entry = 0; }`);
await d.clearModals();
await d.jump(1);
await d.clearModals();
const fired = await evaluate(`window.hhDebug.view().programs[0].outcomes[0]`);
check('`if energy < 80:` is true at 26 with 11 Solar Panels', fired === 'true', fired);
check('no page errors', b.errors.length === 0, b.errors.join('; '));
await b.close();
console.log(failed ? 'FAILED' : 'PASSED');
process.exit(failed ? 1 : 0);
