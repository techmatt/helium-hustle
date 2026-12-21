// 420's browser check: `focus industry, society` typed in Text ticks exactly those two Earth
// Tech tracks (and `+` reads as the comma); hovering `focus <track>` and `pick <part>` in All
// instructions shows the general text, a filter match (`focus industry`) the track's own
// card; Blocks' Focus row has one toggle per track. Run from the repo root against a
// `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/420_focus_multi_general_hovers/check.mjs
// Its check.json and shots go in out/420_focus_multi_general_hovers/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/420_focus_multi_general_hovers');
mkdirSync(OUT, { recursive: true });
const url = pageUrl('check');
const b = await launch({ width: 1280, height: 900, profileRoot: resolve(OUT, 'profile') });
const d = driver(b, { url });
const { evaluate } = b;
const fails = [];
const log = {};
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) fails.push(what);
};
const same = (a, c) => JSON.stringify(a) === JSON.stringify(c);
const AREA = '[data-testid="text-editor-area"]';

/** The ticked tracks, in the view's order. */
const ticked = () => evaluate(`window.hhDebug.view().earth_tech.tracks.filter((t) => t.ticked).map((t) => t.id)`);
const lines = () => evaluate(`window.hhDebug.program(0).entries`);
/** Program A's whole text set to `text`, applied (paused, a draft applies itself). */
const write = async (text) => {
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = ${q(text)}; a.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(900);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(400);
};
const openMode = async (mode) => {
  await d.click(`[data-testid="mode-${mode}"]`);
  await sleep(500);
};
const hover = async (sel) => {
  await evaluate(`document.querySelector(${q(sel)}).dispatchEvent(new MouseEvent('mouseenter'))`);
  await sleep(200);
  return evaluate(`(() => { const c = document.querySelector('[data-testid="instruction-card"]'); return c ? { card: c.dataset.card, title: c.querySelector('.card h3')?.textContent ?? null, text: [...c.querySelectorAll('.card p')].map((p) => p.textContent).join(' | '), hint: c.querySelector('[data-testid="instruction-hint"]')?.textContent ?? null } : null; })()`);
};
const filter = async (text) => {
  await evaluate(`(() => { const f = document.querySelector('[data-testid="instructions-filter"]'); f.value = ${q(text)}; f.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(300);
};

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  // Cheats on: every programming unlock is owned (Bootstrap's lines open).
  await d.cheats();
  await d.setCheats(true);
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await sleep(500);
  if (!(await evaluate(`window.hhDebug.view().verbs.some((x) => x.verb === 'focus')`))) await d.cheat({ kind: 'programming_unlocks' });
  const verb = await evaluate(`window.hhDebug.view().verbs.find((x) => x.verb === 'focus') ?? null`);
  log.verb = verb;
  check(!!verb && verb.multi === true, `the view offers Focus as a multi verb (${JSON.stringify(verb?.targets?.map((t) => t.value))})`);
  await evaluate(`document.querySelector('#notice button')?.click()`);
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
  await openMode('text');
  await d.waitFor(`!!document.querySelector(${q(AREA)})`, 'Text mode', 3000);
  await d.click('[data-testid="text-editor-tab-0"]');
  await sleep(300);
  if ((await evaluate(`window.hhDebug.program(0).processors`)) === 0) await d.click('[data-testid="programs-proc-plus"]');

  // One track first, so the two-track line has something to untick.
  await write('focus aerospace');
  await d.jump(1);
  await sleep(400);
  log.afterOne = await ticked();
  check(same(log.afterOne, ['space']), `focus aerospace ticks Aerospace alone: ${JSON.stringify(log.afterOne)}`);

  // The done-when line.
  await write('focus industry, society');
  log.linesTwo = await lines();
  check(same(log.linesTwo.map((e) => e.target), ['industry,society']), `Text's "focus industry, society" is one line: ${JSON.stringify(log.linesTwo)}`);
  const status = await evaluate(`document.querySelector('[data-testid="text-editor-status"]')?.textContent ?? ''`);
  log.status = status;
  await d.jump(1);
  await sleep(400);
  log.afterTwo = await ticked();
  check(same(log.afterTwo, ['industry', 'society']), `focus industry, society ticks exactly those two: ${JSON.stringify(log.afterTwo)}`);
  await capture(b, resolve(OUT, 'text-focus-two.png'));
  // The Earth Tech view agrees.
  await d.click('.nav-tile[data-nav="earth_lab"]');
  await sleep(600);
  await capture(b, resolve(OUT, 'earth-tech-ticked.png'));
  await d.click('.nav-tile[data-nav="programs"]');
  await sleep(400);

  // `+` reads as the comma, any order; written back with commas in the tracks' order.
  await write('focus society + aerospace');
  log.linesPlus = await lines();
  check(same(log.linesPlus.map((e) => e.target), ['space,society']), `"focus society + aerospace" reads as the two tracks: ${JSON.stringify(log.linesPlus)}`);
  await d.jump(1);
  await sleep(400);
  log.afterPlus = await ticked();
  check(same(log.afterPlus, ['space', 'society']), `it ticks Aerospace and Society: ${JSON.stringify(log.afterPlus)}`);
  await openMode('blocks');
  await openMode('text');
  const back = await evaluate(`document.querySelector(${q(AREA)}).value`);
  log.writtenBack = back;
  check(back.trim() === 'focus aerospace, society', `written back with commas: ${JSON.stringify(back)}`);

  // All instructions: the general hovers.
  const focusCard = await hover('[data-shape="focus <track>"]');
  log.focusCard = focusCard;
  check(focusCard?.card === 'help:focus' && /^Choose which Earth Tech tracks the Earth Tech you direct goes to; every other track is unticked\. Name several with commas: focus industry, society\.$/.test(focusCard.text), `focus <track> shows the general text: ${JSON.stringify(focusCard)}`);
  await capture(b, resolve(OUT, 'hover-focus.png'));
  const pickCard = await hover('[data-shape="pick <part>"]');
  log.pickCard = pickCard;
  check(pickCard?.card === 'help:pick' && /^This line picks one part of a "Pick one" row/.test(pickCard.text), `pick <part> shows the general text: ${JSON.stringify(pickCard)}`);
  await capture(b, resolve(OUT, 'hover-pick.png'));
  log.shapes = {};
  for (const sel of await evaluate(`[...document.querySelectorAll('.ins-item')].map((x) => x.dataset.shape)`)) {
    const c = await hover(`[data-shape=${q(sel)}]`);
    log.shapes[sel] = c ? { card: c.card, title: c.title, text: c.text } : null;
  }
  const general = Object.entries(log.shapes).filter(([, c]) => c?.card?.startsWith('help:'));
  check(general.every(([, c]) => c.title && c.text.length > 20), `every help card has a title and text (${general.map(([s]) => s).join('; ')})`);
  const specific = Object.entries(log.shapes).filter(([s, c]) => /<(track|part|building|research|project|resource|good|ideology|setup|mining)/.test(s) && c?.card && !c.card.startsWith('help:'));
  log.specificShapes = specific.map(([s, c]) => `${s} -> ${c.card}`);
  console.log('shapes still on a thing card:', JSON.stringify(log.specificShapes));
  // A filter match names one: its own card.
  await filter('industry');
  const one = await hover('[data-instruction="focus industry"]');
  log.focusIndustry = one;
  check(one?.card === 'track:industry' && one.title === 'Focus: Industry', `the filled-in "focus industry" keeps its card: ${JSON.stringify(one)}`);
  await capture(b, resolve(OUT, 'hover-focus-industry.png'));
  await filter('');

  // Blocks: one toggle per track on the row's line.
  await openMode('blocks');
  await d.waitFor(`!!document.querySelector('[data-testid="block-lines"] .line-logic[data-verb="focus"] .multi-chip')`, 'the Focus row\'s toggles', 3000);
  const chips = () => evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] .line-logic[data-verb="focus"] .multi-chip')].map((c) => ({ value: c.dataset.value, label: c.textContent.trim(), on: c.getAttribute('aria-pressed') === 'true' }))`);
  const rowH = () => evaluate(`document.querySelector('[data-testid="block-lines"] .line-logic[data-verb="focus"]').closest('li').getBoundingClientRect().height`);
  const c0 = await chips();
  const h0 = await rowH();
  log.chips = c0;
  check(same(c0.filter((c) => c.on).map((c) => c.value), ['space', 'society']) && c0.length >= 3, `Blocks' Focus row: a toggle per track, the named ones on: ${JSON.stringify(c0)}`);
  await capture(b, resolve(OUT, 'blocks-focus.png'));
  await d.click('[data-testid="block-lines"] .line-logic[data-verb="focus"] .multi-chip[data-value="industry"]');
  await sleep(400);
  log.linesChip = await lines();
  check(same(log.linesChip.map((e) => e.target), ['industry,space,society']), `a toggle adds its track, in the tracks' order: ${JSON.stringify(log.linesChip.map((e) => e.target))}`);
  for (const v of ['industry', 'space']) await d.click(`[data-testid="block-lines"] .line-logic[data-verb="focus"] .multi-chip[data-value="${v}"]`);
  await sleep(400);
  check(same((await lines()).map((e) => e.target), ['society']), 'toggles take tracks off');
  await d.click('[data-testid="block-lines"] .line-logic[data-verb="focus"] .multi-chip[data-value="society"]');
  await sleep(400);
  check(same((await lines()).map((e) => e.target), ['society']), 'the last one named stays');
  const h1 = await rowH();
  check(h0 === h1 && h0 < 40, `the row keeps its height (${h0} -> ${h1})`);
  const others = await evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] > li')].map((li) => Math.round(li.getBoundingClientRect().height))`);
  log.rowHeights = { focus: h0, all: others };
  check(b.errors?.length === 0 || b.errors === undefined, `no page errors (${JSON.stringify(b.errors ?? [])})`);
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify(log, null, 1));
} catch (e) {
  fails.push(String(e?.stack ?? e));
  console.log('ERROR', e);
  await capture(b, resolve(OUT, 'error.png')).catch(() => {});
} finally {
  await b.close();
}
console.log(fails.length ? `FAILED ${fails.length}` : 'ALL OK');
process.exit(fails.length ? 1 : 0);
