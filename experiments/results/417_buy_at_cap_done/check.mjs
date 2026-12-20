// 417's browser check: `until done:` holding `buy titanium` keeps looping while the line fails
// for want of credits, and ends once Titanium is full (the `buy` is done: green grip, "success:
// already full"), with nothing paid. Run from the repo root against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/417_buy_at_cap_done/check.mjs
// Its shots and check.json go in out/417_buy_at_cap_done/check/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/417_buy_at_cap_done/check');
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
const record = {};
try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  // `until done` opens with Conditional Logic: every programming unlock, as the Cheats menu gives.
  check(await d.cheat({ kind: 'programming_unlocks' }), 'the programming unlocks cheat');
  await d.clearModals();
  const res = (id) => evaluate(`(() => { const r = window.hhDebug.view().resources.find((x) => x.id === ${q(id)}); return r ? { amount: Number(r.amount), cap: r.cap == null ? null : Number(r.cap) } : null; })()`);
  const text = 'until done:\n  buy titanium\nidle';
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
  if (!(await d.exists('[data-testid="text-editor"]'))) await d.click('[data-testid="mode-text"]');
  await d.waitFor(`!!document.querySelector('[data-testid="text-editor"]')`, 'its Text mode', 3000);
  await d.setValue('[data-testid="text-editor-area"]', text);
  await sleep(1500);
  const applied = await evaluate(`window.hhDebug.program(0).entries.map((e) => e.op)`);
  check(JSON.stringify(applied) === JSON.stringify(['until_done', 'command', 'command']), `the program applied: ${JSON.stringify(applied)}`);
  await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await sleep(400);
  if (await d.exists('[data-takeover="programs"]')) await d.click('.nav-tile[data-nav="programs"]');
  await sleep(400);
  const ROWS = `.lines:not(.block-lines) > li.line`;
  const state = async () => {
    const p = await evaluate(`(() => { const p = window.hhDebug.program(0); return { entry: p.entry, outcomes: p.outcomes, looping: p.status?.looping ?? null, results: p.results }; })()`);
    const rows = await evaluate(`(() => [...document.querySelectorAll(${q(ROWS)})].map((li) => { const g = li.querySelector('.grip'); return { result: g?.dataset.result ?? null, tip: g?.dataset.tip ?? null }; }))()`);
    return { ...p, rows, credits: await res('credits'), titanium: await res('titanium') };
  };
  const shotRows = async (name) => {
    const rect = await evaluate(`(() => { const r = document.querySelector('.lines:not(.block-lines)').getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })()`);
    await capture(b, resolve(OUT, `${name}.png`), { clip: { ...rect, scale: 2 } });
  };
  const step = async () => {
    await d.jump(1);
    await sleep(400);
  };
  // Too few credits (a new game holds none), room to store: the buy fails, the block loops.
  const c0 = await res('credits');
  const t0 = await res('titanium');
  console.log('start', JSON.stringify({ c0, t0 }));
  check(c0 && c0.amount < 15, `too few credits for a buy: ${c0?.amount}`);
  check(t0 && t0.cap != null && t0.amount < t0.cap, `titanium below its cap: ${JSON.stringify(t0)}`);
  const loop = [];
  for (let k = 0; k < 6; k++) {
    await step();
    loop.push(await state());
  }
  record.loop = loop;
  console.log('looping', JSON.stringify(loop.map((s) => [s.entry, s.outcomes[1], s.looping, s.rows[1]?.result])));
  check(loop.every((s) => s.entry !== 2) && loop.slice(1).every((s) => s.outcomes[1] === 'failed'), 'short of credits: the buy fails every pass and the idle line is never reached');
  check(loop.some((s) => s.looping === 0), 'the tab says looping: until done (line 1)');
  const red = loop[loop.length - 1].rows[1];
  check(red?.result === 'failed' && /credits/i.test(red?.tip ?? ''), `the buy's grip is red, short of credits: "${red?.tip}"`);
  await shotRows('rows-1-looping');
  // Titanium full: the next buy is done, nothing paid, and the block ends.
  check(await d.grant('titanium', t0.cap), 'granted Titanium to its cap');
  check(await d.grant('credits', 100), 'granted 100 credits (the cap, not the price, now decides)');
  const t1 = await res('titanium');
  const c1 = await res('credits');
  check(t1.amount === t1.cap, `titanium full: ${JSON.stringify(t1)}`);
  const after = [];
  for (let k = 0; k < 3; k++) {
    await step();
    after.push(await state());
  }
  record.after = after;
  console.log('full', JSON.stringify(after.map((s) => [s.entry, s.outcomes, s.rows.map((r) => r.result)])));
  const reached = after.findIndex((s) => s.outcomes[2] === 'ran');
  check(reached >= 0, `the block ended: the idle line ran (${JSON.stringify(after.map((s) => s.entry))})`);
  check(after.some((s) => s.outcomes[1] === 'done'), 'the buy at the cap is done');
  const green = after.find((s) => s.rows[1]?.result === 'success')?.rows[1];
  check(green?.tip === 'success: already full', `the buy's grip is green: "${green?.tip}"`);
  const c2 = await res('credits');
  check(c2.amount >= c1.amount, `no credits paid for titanium: ${c1.amount} -> ${c2.amount} (idle earns)`);
  await shotRows('rows-2-full-ended');
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify(record, null, 1));
} catch (e) {
  fails.push(String(e?.stack ?? e));
  console.log('ERROR', e);
} finally {
  await b.close();
}
console.log(fails.length ? `FAILED ${fails.length}` : 'ALL OK');
process.exit(fails.length ? 1 : 0);
