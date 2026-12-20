// 413's browser check: a program with a failing Build and a succeeding Sell shows red and
// green grips after they run, both clear when the next pass starts from the top, and no
// row changes width. Run from the repo root against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/413_program_line_results/check.mjs
// Its shots and check.json go in out/413_program_line_results/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/413_program_line_results');
mkdirSync(OUT, { recursive: true });
const url = pageUrl('check');
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(OUT, 'profile') });
const d = driver(b, { url });
const { evaluate } = b;
const fails = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) fails.push(what);
};
try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  // A building the player can't buy now (a card not green): the failing Build.
  const cards = await evaluate(`[...document.querySelectorAll('.card.building')].map((c) => ({ id: c.dataset.id, buyable: c.classList.contains('can-buy'), name: c.querySelector('.card-title, .name, h3')?.textContent?.trim() ?? '' }))`);
  console.log('cards', JSON.stringify(cards));
  const target = cards.find((c) => !c.buyable) ?? null;
  check(!!target, `an unaffordable building: ${target?.id}`);
  const p0 = await evaluate(`window.hhDebug.program(0)`);
  console.log('processors', p0?.processors, 'running', p0?.running);
  // The program, written in Text mode: idle first, so the next pass's first step clears both.
  const text = `idle\nbuild ${target.id.replace(/_/g, ' ')}\nsell cloud compute`;
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
  if (!(await d.exists('[data-testid="text-editor"]'))) await d.click('[data-testid="mode-text"]');
  await d.waitFor(`!!document.querySelector('[data-testid="text-editor"]')`, 'its Text mode', 3000);
  await d.setValue('[data-testid="text-editor-area"]', text);
  await sleep(1500);
  const applied = await evaluate(`window.hhDebug.program(0).entries.map((e) => e.op)`);
  check(JSON.stringify(applied) === JSON.stringify(['command', 'build', 'command']), `the program applied: ${JSON.stringify(applied)}`);
  // Back to the main screen: the right column's program.
  await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await sleep(400);
  if (await d.exists('[data-takeover="programs"]')) await d.click('.nav-tile[data-nav="programs"]');
  await sleep(400);
  const ROWS = `.lines:not(.block-lines) > li.line`;
  const state = () =>
    evaluate(`(() => [...document.querySelectorAll(${q(ROWS)})].map((li) => {
      const g = li.querySelector('.grip');
      const r = li.getBoundingClientRect();
      const gr = g.getBoundingClientRect();
      return { result: g.dataset.result ?? null, tip: g.dataset.tip ?? null, color: getComputedStyle(g).color, w: r.width, h: r.height, x: r.x, gw: gr.width, gx: gr.x, current: li.classList.contains('current') };
    }))()`);
  const shotRows = async (name) => {
    const rect = await evaluate(`(() => { const r = document.querySelector('.lines:not(.block-lines)').getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })()`);
    await capture(b, resolve(OUT, `${name}.png`), { clip: { ...rect, scale: 2 } });
  };
  const s0 = await state();
  console.log('before', JSON.stringify(s0));
  check(s0.length === 3 && s0.every((r) => r.result === null), 'no results before any line runs');
  await shotRows('rows-0-none');
  const step = async () => {
    await d.jump(1);
    await sleep(500);
  };
  await step();
  const s1 = await state();
  console.log('day 1', JSON.stringify(s1));
  await step();
  const s2 = await state();
  console.log('day 2', JSON.stringify(s2));
  check(s2[1].result === 'failed' && /^failed: /.test(s2[1].tip ?? ''), `the Build is red: ${s2[1].tip} (${s2[1].color})`);
  await step();
  const s3 = await state();
  console.log('day 3', JSON.stringify(s3));
  check(s3[1].result === 'failed' && s3[2].result === 'success', `after both ran: Build red, Sell green (${s3[1].color}, ${s3[2].color}); tips "${s3[1].tip}" / "${s3[2].tip}"`);
  check(s3[0].current, 'the pointer is back at the top, the pass still shown');
  await shotRows('rows-1-red-green');
  // The grip's hover: the help card shows the reason.
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: s3[1].gx + 7, y: (await evaluate(`document.querySelectorAll(${q(ROWS)})[1].querySelector('.grip').getBoundingClientRect().y`)) + 6 });
  await sleep(900);
  const card = await evaluate(`[...document.querySelectorAll('.help-card, [class*="help-card"], .hc')].map((c) => c.textContent).join(' | ')`);
  check(/failed: /.test(card), `the grip's hover card: "${card}"`);
  await capture(b, resolve(OUT, 'hover.png'));
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await step();
  const s4 = await state();
  console.log('day 4', JSON.stringify(s4));
  check(s4[1].result === null && s4[2].result === null && s4[0].result === 'success', 'the next pass from the top cleared both (idle ran again)');
  await shotRows('rows-2-cleared');
  const same = (a, c) => a.length === c.length && a.every((r, i) => r.w === c[i].w && r.h === c[i].h && r.x === c[i].x && r.gw === c[i].gw && r.gx === c[i].gx);
  check(same(s0, s3) && same(s0, s4) && same(s0, s2), `row and grip boxes unchanged: ${JSON.stringify(s0.map((r) => [r.w, r.h, r.gw]))} vs ${JSON.stringify(s3.map((r) => [r.w, r.h, r.gw]))}`);
  // The Programs view's Blocks mode shows the same tints.
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-blocks"], [data-testid="block-lines"]')`, 'the Programs view', 3000);
  if (!(await d.exists('[data-testid="block-lines"]'))) await d.click('[data-testid="mode-blocks"]');
  await sleep(400);
  await step();
  await step();
  const blocks = await evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] > li .grip')].map((g) => g.dataset.result ?? null)`);
  check(JSON.stringify(blocks) === JSON.stringify(['success', 'failed', 'success']), `Blocks mode: ${JSON.stringify(blocks)}`);
  await capture(b, resolve(OUT, 'blocks.png'));
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify({ s0, s1, s2, s3, s4, blocks }, null, 1));
} catch (e) {
  fails.push(String(e?.stack ?? e));
  console.log('ERROR', e);
} finally {
  await b.close();
}
console.log(fails.length ? `FAILED ${fails.length}` : 'ALL OK');
process.exit(fails.length ? 1 : 0);
