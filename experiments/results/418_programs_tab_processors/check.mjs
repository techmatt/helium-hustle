// 418's browser check: the Programs view's tabs show the right column's ⚙N badge, the
// − / + beside Restart changes the count in both places, the program rows don't move, and
// the Adversaries view lists its Active cards first. Run from the repo root against a
// `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/418_programs_tab_processors/check.mjs
// Its check.json goes in out/418_programs_tab_processors/, its shots in SHOTS (argv[2], or
// that folder).
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/418_programs_tab_processors');
const SHOTS = resolve(process.argv[2] ?? OUT);
mkdirSync(OUT, { recursive: true });
mkdirSync(SHOTS, { recursive: true });
const url = pageUrl('check');
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(OUT, 'profile') });
const d = driver(b, { url });
const { evaluate } = b;
const fails = [];
const log = {};
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) fails.push(what);
};
const same = (a, c) => JSON.stringify(a) === JSON.stringify(c);

/** Both places now: each tab's badge (text, font size; null without one), each control's
 * text and the engine's counts. `prefix`: the Programs view's tab test ids. */
const read = (prefix) =>
  evaluate(`(() => {
    const badge = (t) => { const s = t.querySelector('.prog-count'); return s ? { text: s.textContent.trim(), size: getComputedStyle(s).fontSize, family: getComputedStyle(s).fontFamily } : null; };
    const flat = (e) => e ? e.textContent.replace(/\\s+/g, ' ').trim() : null;
    const v = window.hhDebug.view();
    return {
      view: [...document.querySelectorAll('[data-testid^=${q(prefix).slice(1, -1)}]')].filter((t) => t.getAttribute('role') === 'tab').map((t) => ({ label: flat(t), badge: badge(t) })),
      right: [...document.querySelectorAll('.prog-tabs button')].map(badge),
      viewCtl: flat(document.querySelector('[data-testid="programs-proc-count"]')),
      rightCtl: flat(document.querySelector('[data-testid="proc-count"]')),
      engine: v.programs.map((p) => p.processors),
      free: v.processors_free,
    };
  })()`);
/** The tab row's boxes: Restart and the control on one line. */
const bar = () =>
  evaluate(`(() => {
    const box = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) }; };
    const barEl = document.querySelector('.te-bar');
    return { bar: box(barEl), tabs: box(barEl.querySelector('.te-tabs')), restart: box(barEl.querySelector('.te-restart')), ctl: box(barEl.querySelector('.prog-count-ctl')), scrollW: barEl.scrollWidth, clientW: barEl.clientWidth };
  })()`);
/** The program rows' boxes (Blocks mode). */
const rows = () =>
  evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] > li')].map((li) => { const r = li.getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; })`);
const agree = (r, what) => {
  const want = r.engine.map((n) => (n > 0 ? `⚙${n}` : null));
  check(same(r.view.map((t) => t.badge?.text ?? null), want), `${what}: the Programs tabs' badges are the engine's counts ${JSON.stringify(want)} (${JSON.stringify(r.view.map((t) => t.label))})`);
  check(same(r.right.map((t) => t?.text ?? null), want), `${what}: so are the right column's`);
  check(r.view.every((t, i) => same(t.badge ? [t.badge.size, t.badge.family] : null, r.right[i] ? [r.right[i].size, r.right[i].family] : null)), `${what}: same badge font in both places`);
  check(r.viewCtl !== null && r.viewCtl === r.rightCtl, `${what}: both controls read "${r.viewCtl}" / "${r.rightCtl}"`);
};

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.checkpoint('qtrade');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
  // The "Checkpoint loaded" notice goes with the first action and would move everything up.
  await evaluate(`document.querySelector('#notice button')?.click()`);
  await sleep(300);

  for (const mode of ['blocks', 'text']) {
    const prefix = mode === 'blocks' ? 'blocks-tab-' : 'text-editor-tab-';
    await d.click(`[data-testid="mode-${mode}"]`);
    await d.waitFor(`!!document.querySelector('[data-testid="${prefix}0"]')`, `${mode} mode`, 3000);
    await d.click(`[data-testid="${prefix}0"]`);
    await sleep(300);
    const r0 = await read(prefix);
    console.log(mode, 'start', JSON.stringify(r0));
    agree(r0, `${mode}, as loaded`);
    const rows0 = mode === 'blocks' ? await rows() : null;
    const bar0 = await bar();
    await capture(b, resolve(SHOTS, `${mode}-start.png`));
    // − down to none: the badge goes from both tabs.
    const had = r0.engine[0];
    for (let i = 0; i < had; i++) await d.click('[data-testid="programs-proc-minus"]');
    await sleep(300);
    const r1 = await read(prefix);
    check(r1.engine[0] === 0 && r1.view[0].badge === null && r1.right[0] === null, `${mode}: − ×${had} on the Programs row leaves tab A with none, no badge in either place`);
    check(await evaluate(`document.querySelector('[data-testid="programs-proc-minus"]').disabled`), `${mode}: − is disabled at 0`);
    agree(r1, `${mode}, tab A at 0`);
    await capture(b, resolve(SHOTS, `${mode}-zero.png`));
    // + back, one more than before when one is free.
    const up = Math.min(r1.free, had + 1);
    for (let i = 0; i < up; i++) await d.click('[data-testid="programs-proc-plus"]');
    await sleep(300);
    const r2 = await read(prefix);
    check(r2.engine[0] === up && r2.view[0].badge?.text === `⚙${up}` && r2.right[0]?.text === `⚙${up}`, `${mode}: + ×${up} gives ⚙${up} on both tabs (${r2.view[0].label})`);
    agree(r2, `${mode}, tab A at ${up}`);
    // The right column's own − changes the Programs row too.
    await d.click('[data-testid="proc-minus"]');
    await sleep(300);
    const r3 = await read(prefix);
    check(r3.engine[0] === up - 1, `${mode}: the right column's − takes one off (${r3.engine[0]})`);
    agree(r3, `${mode}, after the right column's −`);
    // Another tab: the control follows the open tab.
    await d.click(`[data-testid="${prefix}1"]`);
    await sleep(300);
    const before = (await read(prefix)).engine[1];
    await d.click('[data-testid="programs-proc-plus"]');
    await sleep(300);
    const r4 = await read(prefix);
    check(r4.engine[1] === before + 1 && r4.engine[0] === r3.engine[0], `${mode}: on tab B, + changes B (${before} -> ${r4.engine[1]}) and not A`);
    agree(r4, `${mode}, tab B`);
    await d.click('[data-testid="programs-proc-minus"]');
    await d.click(`[data-testid="${prefix}0"]`);
    await sleep(300);
    // Back to the starting counts.
    const now = (await read(prefix)).engine[0];
    for (let i = now; i < had; i++) await d.click('[data-testid="programs-proc-plus"]');
    for (let i = now; i > had; i--) await d.click('[data-testid="programs-proc-minus"]');
    await sleep(300);
    const r5 = await read(prefix);
    check(same(r5.engine, r0.engine), `${mode}: counts restored ${JSON.stringify(r5.engine)}`);
    const bar1 = await bar();
    console.log(mode, 'bar', JSON.stringify(bar1));
    check(bar1.restart.h === bar1.ctl.h || Math.abs(bar1.restart.y + bar1.restart.h / 2 - (bar1.ctl.y + bar1.ctl.h / 2)) <= 2, `${mode}: the control sits on Restart's line (${JSON.stringify(bar1.restart)} / ${JSON.stringify(bar1.ctl)})`);
    check(bar1.ctl.x >= bar1.restart.x + bar1.restart.w, `${mode}: the control is right of Restart`);
    check(same(bar0, bar1), `${mode}: the tab row's boxes are as at the start (${JSON.stringify(bar0)})`);
    if (rows0) {
      const rows1 = await rows();
      check(rows0.length > 0 && same(rows0, rows1), `${mode}: ${rows0.length} program rows, boxes unchanged (${JSON.stringify(rows0)} / ${JSON.stringify(rows1)})`);
    }
    log[mode] = { r0, r1, r2, r3, r4, r5, bar: bar1 };
  }

  // A narrow window: the tabs wrap, Restart and the control keep one line, nothing spills.
  await d.click('[data-testid="mode-blocks"]');
  await sleep(300);
  for (const width of [1280, 1100, 900, 760]) {
    await b.send('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: false });
    await sleep(500);
    const n = await bar();
    console.log('narrow', width, JSON.stringify(n));
    check(n.ctl.h <= n.restart.h + 4, `${width}px: the control keeps one line (${n.ctl.h}px beside Restart's ${n.restart.h}px)`);
    check(n.scrollW <= n.clientW + 1, `${width}px: the tab row doesn't spill (${n.scrollW} in ${n.clientW})`);
    await capture(b, resolve(SHOTS, `narrow-${width}.png`));
    log[`narrow${width}`] = n;
  }
  // The page has a least width, so the row is squeezed by a long tab label instead: each tab
  // with lines saved to the Library under a long name ("Program A (LongSourceNameA)").
  for (let i = 0; i < 5; i++) {
    await d.click(`[data-testid="blocks-tab-${i}"]`);
    await sleep(200);
    await d.setValue('[data-testid="loadout-name"]', `LongSourceName${'ABCDE'[i]}`);
    await sleep(100);
    await d.click('[data-testid="loadout-save-new"]');
    await sleep(300);
  }
  await d.click('[data-testid="blocks-tab-0"]');
  await sleep(300);
  const long = await bar();
  const labels = (await read('blocks-tab-')).view.map((t) => t.label);
  console.log('long names', JSON.stringify(labels), JSON.stringify(long));
  // An empty tab can't be saved, so only the tabs with lines take a name: one is enough here.
  check(/\(LongSourceNameA\) ⚙\d+$/.test(labels[0]), `tab A names its source, the badge last: ${JSON.stringify(labels)}`);
  check(long.tabs.h > long.restart.h + 4, `long names: the tabs wrap (${long.tabs.h}px tall)`);
  check(long.ctl.h <= long.restart.h + 4 && long.restart.h <= 30, `long names: Restart (${long.restart.h}px) and the control (${long.ctl.h}px) keep one line`);
  check(long.scrollW <= long.clientW + 1, `long names: the tab row doesn't spill (${long.scrollW} in ${long.clientW})`);
  await capture(b, resolve(SHOTS, 'long-names.png'));
  log.longNames = { labels, bar: long };
  await b.send('Emulation.clearDeviceMetricsOverride');
  await sleep(300);

  // The Adversaries view: Active cards first, each group in the standing order.
  const STANDING = ['adversary-swarm', 'adversary-atlas'];
  const cards = () =>
    evaluate(`[...document.querySelectorAll('[data-panel="adversaries"] .adv-card')].map((c) => ({ id: c.dataset.testid, status: c.querySelector('.adv-status')?.textContent ?? '' }))`);
  const ordered = (list) => {
    const rank = (c) => (STANDING.includes(c.id) ? STANDING.indexOf(c.id) : STANDING.length);
    const firstRest = list.findIndex((c) => c.status !== 'Active');
    const activeFirst = firstRest < 0 || list.slice(firstRest).every((c) => c.status !== 'Active');
    const groups = [list.filter((c) => c.status === 'Active'), list.filter((c) => c.status !== 'Active')];
    return activeFirst && groups.every((g) => g.every((c, i) => i === 0 || rank(g[i - 1]) <= rank(c)));
  };
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  const seenOrders = [];
  let reordered = null;
  const look = async (what) => {
    await d.clearModals();
    if (!(await d.exists('[data-panel="adversaries"]'))) await d.panel('adversaries');
    await sleep(300);
    const list = await cards();
    const key = JSON.stringify(list);
    if (seenOrders.includes(key)) return;
    seenOrders.push(key);
    console.log(`adversaries, ${what}:`, key);
    check(ordered(list), `Adversaries, ${what}: Active first, each group in the standing order (${list.map((c) => `${c.id.replace('adversary-', '')} ${c.status}`).join(', ')})`);
    // An order the old fixed list (swarm, ATLAS, the rest) would not have given.
    const old = [...list].sort((x, y) => (STANDING.includes(x.id) ? STANDING.indexOf(x.id) : 2) - (STANDING.includes(y.id) ? STANDING.indexOf(y.id) : 2));
    if (!reordered && !same(old, list)) {
      reordered = list;
      await capture(b, resolve(SHOTS, 'adversaries-reordered.png'));
    }
  };
  await look('as loaded');
  // Land bought until ATLAS notices (as qa's atlas step does): his card turns Active while
  // the swarm's, with no scout here, stays Away.
  const noticed = () => evaluate(`!!window.hhDebug.view().atlas?.noticed`);
  for (let i = 0; i < 30 && !(await noticed()); i++) {
    await d.grant('credits', 50000000);
    await d.clearModals();
    if (!(await d.exists('[data-panel="buildings"]'))) await d.panel('buildings');
    for (let k = 0; k < 10; k++) {
      await evaluate(`document.querySelector('[data-testid="buy-land"]')?.click()`);
      await sleep(80);
    }
    await d.jump(1);
    await sleep(300);
  }
  check(await noticed(), 'ATLAS has noticed (land bought)');
  await look('ATLAS noticed');
  // Days on: speculators and scouts come and go.
  for (let i = 0; i < 12 && seenOrders.length < 4; i++) {
    await d.heldJump(60);
    await sleep(300);
    await look(`${(i + 1) * 60} days on`);
  }
  check(seenOrders.length > 0, `Adversaries: ${seenOrders.length} distinct card lists read`);
  check(!!reordered, `Adversaries: a list the old fixed order would not give was seen (${JSON.stringify(reordered)})`);
  await capture(b, resolve(SHOTS, 'adversaries-last.png'));
  log.adversaries = { seenOrders: seenOrders.map((s) => JSON.parse(s)), reordered };
  check(b.errors?.length === 0 || b.errors === undefined, `no page errors (${JSON.stringify(b.errors ?? [])})`);
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify(log, null, 1));
} catch (e) {
  fails.push(String(e?.stack ?? e));
  console.log('ERROR', e);
} finally {
  await b.close();
}
console.log(fails.length ? `FAILED ${fails.length}` : 'ALL OK');
process.exit(fails.length ? 1 : 0);
