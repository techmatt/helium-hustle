// 652's browser check, against a `vite preview` of this tree's build (from the repo root):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/652_weaker_gardens_and_dream_rank/check.mjs
//
// At ranks 0, 9 and −8 on all three axes, with 4 Gardens (and, at rank 9, the +20% Dream talent): the
// Meditation Garden's card, Dream's relief and its breakdown, the Recreation Dome's card, and each
// axis's tool line on the Ideologies page with its formula. Screenshots go to out/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/652_weaker_gardens_and_dream_rank/check');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, got, ...want) => {
  const ok = want.every((w) => got?.includes(w));
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}: ${JSON.stringify(got)}${ok ? '' : ` wants ${JSON.stringify(want)}`}`);
};
const b = await launch({ width: 1440, height: 1000, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check652'), readyMs: 30000 });
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.innerText.trim() ?? null`);
const tipAt = async (sel) => {
  await d.hover(sel);
  return evaluate(`(() => { const c = document.querySelector('#help-card'); return c && getComputedStyle(c).visibility !== 'hidden' ? c.innerText.trim() : null; })()`);
};

// Scores that give the rank on every axis (docs/tables/ideology.md).
const CASES = [
  { rank: 0, score: 0, garden: '−0.25', gardenHow: null, dream: '−2 ', dreamHow: ['−1 base', '4 Meditation Gardens'],
    dome: ['adds 100', 'removes 0.2 '], relief: 'removes 2 ', science: 'makes 0.5 ', steps: null },
  { rank: 9, score: 3000, talent: true, garden: '−0.4', gardenHow: ['−0.25', '1.45', '1.2'], dream: '−3.48', dreamHow: ['4 Meditation Gardens', 'Humanist rank 9', '1.45', '1.2', '−3.48'],
    dome: ['adds 190', 'removes 0.38 '], relief: 'removes 3.48 ', science: 'makes 1.21 ', steps: { nationalist: ['+10%', '+90%'], humanist: ['+5%', '+45%'], rationalist: ['+10%', '+90%'] } },
  { rank: -8, score: -2000, garden: '−0.2', gardenHow: ['−0.25', '0.8'], dream: '−1.6', dreamHow: ['4 Meditation Gardens', 'Humanist rank −8', '0.8', '−1.6'],
    dome: ['adds 60', 'removes 0.12 '], relief: 'removes 1.6 ', science: 'makes 0.26 ', steps: { nationalist: ['−5%', '−40%'], humanist: ['−2.5%', '−20%'], rationalist: ['−5%', '−40%'] } },
];
const TOOL = { nationalist: 'dome', humanist: 'relief', rationalist: 'science' };

try {
  await d.load();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.own({ meditation_garden: 4, recreation_dome: 1 });
  await d.editSave(`(g) => {
    const t = g.saga.timeline;
    t.earth_tech.reached.meditation_garden_build = t.day;
    for (const r of ['dream_protocols', 'thought_experiments', 'recreation_dome_blueprints']) if (!g.run.research.includes(r)) g.run.research.push(r);
    g.run.research.sort();
  }`);
  for (const c of CASES) {
    await d.editSave(`(g) => {
      for (const a of ['humanist', 'nationalist', 'rationalist']) g.run.ideology[a] = '${c.score}.000000';
      g.career.cortex = { ...(g.career.cortex ?? {}), ranks: ${c.talent ? `{ 'serenity-sleep': 1 }` : '{}'}, picks: ${c.talent ? `{ 'serenity-sleep': 0 }` : '{}'} };
    }`);
    const at = `rank ${c.rank}`;
    await d.panel('buildings');
    await sleep(300);
    const item = '.card.building[data-id="meditation_garden"] .effect-item';
    check(`${at}: the Garden's card`, await text(item), c.garden);
    if (c.gardenHow) check(`${at}: its math`, await tipAt(item), ...c.gardenHow);
    await capture(b, resolve(out, `garden_${c.rank}.png`));
    await d.panel('commands');
    await sleep(300);
    const dream = '.card.command[data-id="dream"] [data-testid="command-boredom"]';
    check(`${at}: Dream's card`, `${await text(dream)} `, c.dream);
    check(`${at}: Dream's breakdown`, await tipAt(dream), ...c.dreamHow);
    await capture(b, resolve(out, `dream_${c.rank}.png`));
    await d.panel('ideologies');
    await sleep(300);
    for (const [axis, kind] of Object.entries(TOOL)) {
      const line = `[data-testid="axis-effect-${axis}"] [data-kind="${kind}"]`;
      check(`${at}: ${axis}'s tool line`, await text(line), ...[c[kind]].flat());
      if (c.steps) check(`${at}: ${axis}'s formula`, await tipAt(line), ...c.steps[axis]);
    }
    await capture(b, resolve(out, `ideologies_${c.rank}.png`));
  }
} catch (e) {
  failed = true;
  console.log('FAIL', String(e.stack ?? e));
  await capture(b, resolve(out, 'error.png')).catch(() => {});
}
if (b.errors?.length) check('no page error', JSON.stringify(b.errors), 'none');
await b.close?.();
console.log(failed ? 'FAILED' : 'DONE');
process.exit(failed ? 1 : 0);
