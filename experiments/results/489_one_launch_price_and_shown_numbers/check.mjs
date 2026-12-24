// The done-when bars in the built game (489): each good's Markets row against a real launch, in
// Act 1 and Act 2; Sell Cloud Compute's card against what its next run pays; the Retirement
// panel's "Your next base will start with…" against the run it starts.
//   npm run build (in web/), then: npx vite preview --port 51812 --strictPort
//   HH_URL=http://localhost:51812/ node experiments/results/489_one_launch_price_and_shown_numbers/check.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

// `act1` or `act2` alone as its argument plays that half (the two side by side halve the wait).
const half = process.argv[2] ?? null;
const OUT = `out/489_one_launch_price_and_shown_numbers/browser${half ? `-${half}` : ''}`;
mkdirSync(OUT, { recursive: true });
const url = pageUrl('check', 'node experiments/results/489_one_launch_price_and_shown_numbers/check.mjs');
const b = await launch({ width: 1280, height: 900, emulate: true, profileRoot: `${OUT}/profile` });
const d = driver(b, { url });
const lines = [];
let bad = 0;
const check = (ok, what) => {
  if (!ok) bad++;
  lines.push(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  console.log(lines.at(-1));
};
const view = (expr) => b.evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const credits = () => view(`Number(v.resources.find((r) => r.id === 'credits').amount)`);
const near = (a, c, tol) => Math.abs(a - c) <= tol;
/** The Markets row of `good` as the page shows it. */
const row = (good) =>
  b.evaluate(`(() => {
    const tr = document.querySelector('.pay-table tr[data-good=${q(good)}]');
    const t = (k) => tr.querySelector('[data-pay=' + k + ']')?.innerText.trim() ?? null;
    return { base: t('base'), demand: t('demand'), kept: t('kept'), bonus: t('bonus'), unit: t('unit'), exact: Number(tr.querySelector('[data-pay=unit]').dataset.exact),
      tips: ['demand', 'kept', 'bonus'].map((k) => tr.querySelector('[data-pay=' + k + '] [data-tip]')?.dataset.tip ?? null) };
  })()`);
const n = (s) => Number(String(s).replace(/[^\d.]/g, ''));

/** Loads pad 0 with each good and launches it: the row against the credits it paid. */
async function launches(when) {
  await d.writeProgram(0, '9x load pads');
  await d.panel('launch_pads');
  const goods = await view('v.pad_goods');
  for (const good of goods) {
    await d.grant('energy', 500);
    await b.evaluate(`(() => { const s = document.querySelector('[data-pad="0"] select'); s.value = ${q(good)}; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    for (let i = 0; i < 90 && !(await view('v.pads[0].ready')); i++) {
      for (const [res, x] of [[good, 200], ['propellant', 200], ['energy', 500]]) await d.grant(res, x);
      await d.setBoredom(0);
      await d.jump(4);
      await d.clearModals();
    }
    await d.panel('launch_pads');
    const [r, cargo, had] = [await row(good), Number(await view('v.pads[0].cargo')), await credits()];
    if (good === goods[0]) await capture(b, `${OUT}/${when}-pads.png`);
    await d.click('[data-testid="launch-0"]', `launch ${good}`);
    await sleep(200);
    const paid = (await credits()) - had;
    check(paid > 0 && near(paid, r.exact * cargo, cargo * 2e-6), `${when} ${good}: a launch of ${cargo} paid ${paid.toFixed(4)}, the row's ${r.exact} a unit`);
    const demand = await view(`v.markets.find((m) => m.good === ${q(good)}).demand`);
    if (demand === null) check(/^[A-Z]/i.test(r.demand) && !/\d/.test(r.demand), `${when} ${good}: before Market Awareness the demand column is a tier: ${r.demand}`);
    else {
      const product = n(r.base) * (n(r.demand.split('%')[0]) / 100) * (r.kept === null ? 1 : n(r.kept)) * n(r.bonus);
      check(near(product, r.exact, r.exact * 0.0015), `${when} ${good}: ${r.base} × ${r.demand} × ${r.kept ?? '-'} × ${r.bonus} = ${product.toFixed(3)}, shown ${r.unit}`);
    }
  }
  lines.push(`     hovers: ${JSON.stringify((await row(goods[0])).tips)}`);
  return (await row(goods[0])).tips;
}

/** Sell Cloud Compute's card against the credits one run of it brings. */
async function cloud(when) {
  await d.panel('commands');
  const card = await b.evaluate(`(() => { const f = document.querySelector('.card.command[data-id="cloud_compute"] [data-flow="credits"]'); return { text: f.innerText.trim(), tip: f.dataset.tip ?? null }; })()`);
  const shown = await view(`Number(v.commands.find((c) => c.id === 'cloud_compute').pays.value)`);
  await capture(b, `${OUT}/${when}-commands.png`);
  await d.writeProgram(0, 'sell cloud compute');
  await d.grant('energy', 500);
  await d.jump(1);
  await d.clearModals();
  const got = await view(`(() => { const p = v.programs[0]; const r = v.breakdown.find((x) => x.resource === 'credits').rows.map((x) => [x.source, Number(x.produced)]); return { procs: p.processors, rows: r }; })()`);
  const made = got.rows.find(([s]) => s === 'program:0');
  check(made && near(made[1] / got.procs, shown, 1e-5), `${when} Sell Cloud Compute: the card "${card.text}" (${shown}), a day of it on ${got.procs} processors made ${made?.[1]} (${JSON.stringify(got.rows)})`);
  lines.push(`     its hover: ${JSON.stringify(card.tip)}`);
}

/** The Retirement panel's list against the run a retirement starts. */
async function nextStart(when) {
  await d.panel('retirement');
  await sleep(200);
  const rows = await b.evaluate(`[...document.querySelectorAll('[data-testid="next-start"] tr')].map((tr) => ({ key: tr.dataset.start, amount: tr.dataset.amount, text: tr.innerText.replace(/\\s+/g, ' ').trim() }))`);
  lines.push(...rows.map((r) => `     ${r.text}`));
  await capture(b, `${OUT}/${when}-retirement.png`);
  await d.click('[data-testid="retire"]', 'retire');
  await d.click('[data-testid="retire-confirm"]', 'yes');
  await sleep(500);
  const now = await view(`({
    resource: Object.fromEntries(v.resources.map((r) => [r.id, Number(r.amount)])),
    building: Object.fromEntries(v.buildings.map((x) => [x.id, x.owned])),
    research: v.research.filter((x) => x.done).map((x) => x.name),
    ideology: Object.fromEntries(v.ideology.map((a) => [a.axis, a.score])), processors: v.processors, day: v.day })`);
  for (const [kind, id, amount] of rows.map((r) => [...r.key.split(/:(.*)/s).slice(0, 2), r.amount])) {
    if (kind === 'resource' || kind === 'building') {
      const real = id === 'processors' ? now.processors : now[kind][id];
      check(near(real, n(amount), 0.06 + real * 0.005), `${when} next base ${id}: listed ${amount}, the new run has ${real}`);
    }
  }
  const listed = rows.filter((r) => r.key.startsWith('research:')).flatMap((r) => r.text);
  for (const name of now.research) check(listed.some((t) => t.includes(name)), `${when} next base research: ${name} is listed`);
  for (const [id, x] of Object.entries(now.resource))
    if (x > 0 && id !== 'boredom') check(rows.some((r) => r.key === `resource:${id}`), `${when} next base: ${id} (${x}) is listed`);
  for (const [id, x] of Object.entries(now.building)) if (x > 0) check(rows.some((r) => r.key === `building:${id}`), `${when} next base: ${id} (${x}) is listed`);
  await d.clearModals();
}

try {
  await d.load();
  await d.cheats();
  if (half !== 'act2') {
    await d.checkpoint('qdeep_space_telescope');
    await d.speed(0);
    await d.clearModals();
    await launches('act1');
    await cloud('act1');
  }
  if (half !== 'act1') await act2();
  check(b.errors.length === 0, `no page errors: ${b.errors.join(' | ').slice(0, 300)}`);
} catch (e) {
  check(false, String(e?.stack ?? e).slice(0, 600));
  await capture(b, `${OUT}/failed.png`).catch(() => {});
} finally {
  b.close();
}
writeFileSync(`${OUT}/check.txt`, lines.join('\n') + '\n');
console.log(bad ? `${bad} FAILED` : 'all ok');
process.exitCode = bad ? 1 : 0;

async function act2() {
  await d.namedCheckpoint('act2_timeline4');
  await d.speed(0);
  await d.clearModals();
  await d.heldJump(400);
  await d.clearModals();
  await d.speed(0);
  if (!(await view('v.pads.length'))) {
    await d.completeResearch();
    for (const [res, x] of [['credits', 20000], ['land', 50], ['titanium', 200], ['circuits', 200], ['regolith', 500]]) await d.grant(res, x);
    await d.panel('buildings');
    await d.click('.card.building[data-id="launch_pad"]', 'a Launch Pad');
    await sleep(200);
  }
  await d.completeResearch();
  await launches('act2');
  await cloud('act2');
  await d.panel('buildings');
  lines.push(`     land: ${JSON.stringify(await b.evaluate(`(() => { const o = document.querySelector('[data-testid="land-offer"]'); return [o.innerText, o.dataset.tip ?? null]; })()`))}`);
  await nextStart('act2');
  await d.panel('stats');
  await capture(b, `${OUT}/act2-stats.png`);
}
