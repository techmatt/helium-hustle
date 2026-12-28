// 514: the Retirement page in a browser, against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/514_retirement_page_pass_and_two_numbers/check.mjs <out folder>
// From a mid-Act 2 start and an early Act 2 run, at 1280, 1920 and 2560 wide, light and dark: a
// screenshot each, whether the banner, This run and the next-base cards fit without scrolling, the
// widest gap between a name and its figure, anything wider than its box, folds, hovers and the
// two-step confirm. Exits 1 on a failure.
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(process.argv[2] ?? 'out/514_shots');
mkdirSync(out, { recursive: true });
const SIZES = [[1280, 720], [1920, 950], [2560, 1300]];
const b = await launch({ width: 1920, height: 950, emulate: true, profileRoot: resolve(out, 'profile') });
const d = driver(b, { url: pageUrl('check'), readyMs: 60000 });
let bad = 0;
const check = (ok, what) => {
  if (!ok) bad++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
};

const measure = () =>
  b.evaluate(`(() => {
    const p = document.querySelector('[data-panel="retirement"]');
    const box = (e) => e.getBoundingClientRect();
    const textBox = (e) => { const r = document.createRange(); r.selectNodeContents(e); return r.getBoundingClientRect(); };
    const gap = (a, c) => { const x = textBox(a), y = textBox(c); return Math.round(Math.max(0, y.left - x.right, x.left - y.right)); };
    const gaps = [];
    for (const r of p.querySelectorAll('.ret-start')) { const s = r.querySelector('strong'); if (s.textContent) gaps.push([gap(r.querySelector('.ret-start-name'), s), r.dataset.start]); }
    for (const r of p.querySelectorAll('.ret-rows > div')) gaps.push([gap(r.children[0], r.children[1]), r.textContent.slice(0, 40)]);
    for (const r of p.querySelectorAll('.run-tile')) gaps.push([gap(r.querySelector('strong'), r.querySelector('.muted')), r.textContent]);
    gaps.sort((x, y) => y[0] - x[0]);
    const mid = document.querySelector('.col-mid');
    const wide = [...p.querySelectorAll('*')].filter((e) => !e.closest('.ret-filler') && box(e).width && box(e).right > box(p).right + 1).map((e) => e.className || e.tagName);
    const cards = [...p.querySelectorAll('[data-testid="next-start"] > .card')];
    return {
      width: Math.round(box(p).width), viewport: mid.clientHeight + box(mid).top, scrollTop: mid.scrollTop,
      cardsBottom: Math.round(Math.max(...cards.map((c) => box(c).bottom))), end: Math.round(box(p).bottom),
      rows: new Set(cards.map((c) => Math.round(box(c).top))).size, cards: cards.map((c) => c.dataset.card + ' ' + Math.round(box(c).width) + 'x' + Math.round(box(c).height)),
      empty: cards.filter((c) => !c.querySelector('.ret-start')).length, worst: gaps[0], wide,
      tiles: new Set([...p.querySelectorAll('.run-tile')].map((c) => Math.round(box(c).top))).size,
    };
  })()`);

try {
  await d.load();
  await d.autoStory();
  await d.setCheats(true);
  for (const start of ['mid_act2', 'act2_start']) {
    await d.namedCheckpoint(start);
    await d.clearModals();
    await d.speed(0);
    await d.clearModals();
    await d.panel('retirement');
    for (const [w, h] of SIZES) {
      await b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
      await sleep(400);
      for (const theme of ['light', 'dark']) {
        await b.evaluate(`document.documentElement.dataset.theme = '${theme}'`);
        await sleep(150);
        await capture(b, resolve(out, `${start}_${w}_${theme}.png`));
      }
      const m = await measure();
      console.log(start, w, JSON.stringify(m));
      check(m.worst[0] <= 60, `${start} ${w}: every name within 60 px of its figure (widest ${m.worst[0]})`);
      check(m.wide.length === 0, `${start} ${w}: nothing wider than the page`);
      check(m.empty === 0, `${start} ${w}: no empty card`);
      if (w === 1920 && start === 'mid_act2') check(m.cardsBottom <= m.viewport, `${start} ${w}: the next-base cards end at ${m.cardsBottom} of ${m.viewport}`);
    }
  }
  // Folds, hovers and the confirm.
  const heads = await b.evaluate(`document.querySelectorAll('[data-panel="retirement"] .fold-head').length`);
  await b.evaluate(`document.querySelectorAll('[data-panel="retirement"] .fold-head').forEach((x) => x.click())`);
  await sleep(200);
  check((await b.evaluate(`document.querySelectorAll('[data-panel="retirement"] .fold-body').length`)) === 0, `all ${heads} sections fold`);
  await capture(b, resolve(out, 'folded.png'));
  await b.evaluate(`document.querySelectorAll('[data-panel="retirement"] .fold-head').forEach((x) => x.click())`);
  await b.send('Emulation.setDeviceMetricsOverride', { width: 1920, height: 950, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
  const at = await b.evaluate(`(() => { const r = document.querySelector('[data-testid="retire"]').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at[0], y: at[1] });
  await sleep(200);
  check(await b.evaluate(`/back online/.test(document.body.innerText)`), 'hovering Retire previews the year it is back online');
  const before = await b.evaluate(`document.querySelector('.ret-banner').getBoundingClientRect().height`);
  await d.click('[data-testid="retire"]');
  await sleep(200);
  check(await b.evaluate(`!!document.querySelector('[data-testid="retire-confirm"]')`), 'the first click asks');
  check(Math.abs((await b.evaluate(`document.querySelector('.ret-banner').getBoundingClientRect().height`)) - before) < 1, 'asking moves nothing');
  for (const theme of ['light', 'dark']) {
    await b.evaluate(`document.documentElement.dataset.theme = '${theme}'`);
    await sleep(150);
    await capture(b, resolve(out, `confirm_${theme}.png`));
  }
  const run = await b.evaluate('window.hhDebug.view().run');
  await d.click('[data-testid="retire-confirm"]');
  await d.clearModals();
  check((await b.evaluate('window.hhDebug.view().run')) === run + 1, 'the second retires');
  check(b.errors.length === 0, `no page errors ${b.errors.join(' | ').slice(0, 300)}`);
} finally {
  b.close();
}
process.exit(bad ? 1 : 0);
