// 598's browser check, against a `vite preview` (HH_URL): what a timeline reads after a fall, the
// points 69,800 Insight buys, and why Matt's saved plan "Dreaming" (its order in his play log of
// Dec 30) stops and how picking a half frees it. Shots and what the page said go to
// out/<item>/check. ~40 s. Run from web/, after `npm run build`:
//   HH_URL=http://localhost:51739/ node ../experiments/results/598_timelines_from_2120_and_talent_prices/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/598_timelines_from_2120_and_talent_prices/check');
mkdirSync(out, { recursive: true });

const ORDER = [
  'logic-root', 'logistics-steady', 'logistics-gather', 'logistics-power#0', 'serenity-cap', 'logistics-stock#0',
  'logistics-exchange', 'serenity-dream', 'serenity-sleep#0', 'serenity-introspect', 'serenity-retire', 'serenity-exchange',
  'serenity-x', 'logic-science', 'logic-introspect#0', 'logic-contrib', 'logic-exchange', 'logic-x', 'theorem-serenity-logic',
];
const ids = ORDER.filter((o) => !o.startsWith('theorem'));
const DREAMING = {
  name: 'Dreaming',
  setup: {
    ranks: Object.fromEntries(ids.map((o) => [o.split('#')[0], 1])),
    picks: Object.fromEntries(ids.filter((o) => o.includes('#')).map((o) => [o.split('#')[0], Number(o.split('#')[1])])),
    theorems: ['theorem-serenity-logic'],
    order: ORDER,
  },
};

let failed = false;
const check = (name, ok, note) => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}: ${typeof note === 'string' ? note : JSON.stringify(note)}`);
};
const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check598') });
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const cx = (expr) => evaluate(`((c) => ${expr})(window.hhDebug.view().cortex)`);
const shot = (name) => capture(b, resolve(out, `${name}.png`));

try {
  await d.load();
  await d.setCheats(true);
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.setCheats(true);

  // A fall, played: timeline 1's, then timeline 2's first day.
  const scenes = [];
  await d.toArrival({ on: async () => {} });
  await d.clearModals({
    on: async (kind, info) => {
      if (kind === 'scene') scenes.push(info.text);
      if (kind === 'scene' && info.text.includes('You wake on the Moon')) await shot('earth_falls_last_slide');
      if (kind === 'timeline-summary') await shot('timeline_summary');
    },
  });
  check('Earth Falls ends on the new words', scenes.some((s) => s.includes('You wake on the Moon, decades before the swarm.')), `${scenes.length} slides`);
  check('the new timeline reads 2120', (await text('#day')) === '2120', await text('#day'));
  const tracks = await evaluate(`window.hhDebug.view().earth_tech.tracks.map((t) => [t.id, t.points])`);
  check('the open tracks start at 50,000', tracks.filter((t) => t[1].startsWith('50000')).length === 3, tracks);
  await d.panel('timeline');
  await sleep(400);
  check('80 years to the arrival', /\b80 years until/.test(await text('[data-testid="tl-header"]')), await text('[data-testid="tl-header"]'));
  await shot('timeline_2');
  await d.closeTakeover('timeline');
  await d.panel('earth_lab');
  await sleep(400);
  check('Earth Tech names the start', /50,?000|50k/i.test((await text('[data-testid="et-start"]')) ?? ''), (await text('[data-testid="et-start"]')) ?? 'no line');
  await shot('earth_tech_2');
  await d.closeTakeover('earth_lab');

  // Matt's Insight with the two free points, and Dreaming loaded with points to spare. The page
  // lays its own copy of the Talents library over a loaded game's.
  await evaluate(`localStorage.setItem('hh.talents', ${JSON.stringify(JSON.stringify([DREAMING]))})`);
  const insight = (n) =>
    d.editSave(`(g) => {
      for (const q of ['qartificial_cognition', 'qknow_thyself']) if (!g.career.completed_quests.includes(q)) g.career.completed_quests.push(q);
      g.career.completed_quests.sort();
      if (!g.career.flags.includes('introspect')) g.career.flags.push('introspect');
      g.career.flags.sort();
      g.run.resources.insight = '${n}.000000';
      g.career.talents = ${JSON.stringify([DREAMING])};
    }`);
  await insight(69800);
  check('69,800 Insight and the two free points', (await cx('c.points')) === 11 && (await cx('c.bonus_points')) === 2, `${await cx('c.points')} points, ${await cx('c.bonus_points')} of them free`);
  await insight(1500000); // 16 points and the 2: past the 13 talents before logic-science.
  await d.panel('cortex');
  await d.click('[data-testid="talents-load-0"]', 'load Dreaming');
  await sleep(600);
  const auto = await cx('c.auto');
  check('it stops at the science talent', auto?.wait?.kind === 'choose' && auto.wait.what === 'a science talent', auto);
  check('the chip names the plan', /^Dreaming: \d+ to take$/.test((await text('[data-testid="cortex-plan"]')) ?? ''), (await text('[data-testid="cortex-plan"]')) ?? 'no chip');
  const at = (sel) => evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  const [hx, hy] = await at('[data-testid="cortex-plan"]');
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: hx, y: hy });
  await sleep(700);
  await shot('plan_hover');
  await d.closeTakeover('cortex');
  await sleep(300);
  const line = await text('[data-testid="insight-unspent"]');
  check('the left panel says why', /unspent points?: Dreaming is waiting for you to choose a science talent/.test(line ?? ''), line ?? 'no line');
  await shot('left_panel');
  const free = await cx('c.free');

  await d.panel('cortex');
  await sleep(400);
  await evaluate(`document.querySelector('[data-node="logic-science"] [data-part="0"]').dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }))`);
  await sleep(600);
  const after = await cx('({ free: c.free, auto: c.auto })');
  check('picking a half sets it going', after.auto?.waiting < auto.waiting - 1 && after.free < free - 1, { before: { free, waiting: auto.waiting }, after });
  await shot('after_pick');
  await d.closeTakeover('cortex');
  check('the left panel after', true, (await text('[data-testid="insight-unspent"]')) ?? 'no line (no point free)');
  check('no page errors', b.errors.length === 0, b.errors);
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.stack}`);
  await shot('failed');
}
await b.close();
process.exit(failed ? 1 : 0);
