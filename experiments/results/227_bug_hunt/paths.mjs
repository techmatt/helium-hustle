// 227's round 4 (paths not yet driven), against a `vite preview` (HH_URL), cheats on:
//   A. scenario cortex: a talent added by a real click and by Enter, taken back by a right
//      click, Respec, the Cortex closed and reopened (its line back to the hint), a Grand
//      Theorem's plaque clicked; a retirement, then the Cortex again;
//   B. First Contact played from Cheats' Play scene, then replayed from Story's Scenes: the
//      replay ends on Story, not on Space.
// Console errors fail it. Shots in out/227_bug_hunt/paths/. Run from web/:
//   HH_URL=http://localhost:54004/ node ../experiments/results/227_bug_hunt/paths.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/227_bug_hunt/paths');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1920, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, readStory, cheats, debugMenu, panel } = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
let n = 0;
const shot = (name) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
const key = async (k, code, vk) => {
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: vk });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk });
  await sleep(200);
};
const mouseAt = async (sel, button = 'left') => {
  const c = await evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: c.x, y: c.y, button, clickCount: 1 });
  await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: c.x, y: c.y, button, clickCount: 1 });
  await sleep(300);
};
const node = (sel) => evaluate(`(() => { const g = document.querySelector(${JSON.stringify(sel)}); return g ? { id: g.dataset.node, rank: Number(g.dataset.rank), pending: g.dataset.pending, state: g.dataset.state } : null; })()`);
const flash = () => evaluate(`document.getElementById('cortex-flash')?.textContent ?? ''`);
const openCortex = async () => {
  await click('[data-takeover-button="cortex"]');
  await waitFor(`!!document.querySelector('[data-takeover="cortex"]')`, 'the Cortex', 5000);
  await sleep(400);
};
try {
  await load();
  await readStory();
  await cheats();
  await setValue('#scenario', 'cortex');
  await click('#start-scenario');
  await sleep(800);
  await readStory();
  // A.
  await openCortex();
  await shot('cortex');
  const avail = await evaluate(`document.querySelector('.cx-node[data-state="buyable"]')?.dataset.node ?? null`);
  check(!!avail, `an available talent: ${avail}`);
  const sel = `.cx-node[data-node="${avail}"]`;
  const before = await node(sel);
  await mouseAt(sel);
  const added = await node(sel);
  check(added.rank === before.rank + 1, `a click adds a rank: ${JSON.stringify(before)} -> ${JSON.stringify(added)}`);
  await evaluate(`document.querySelector(${JSON.stringify(sel)}).focus()`);
  await key('Enter', 'Enter', 13);
  const entered = await node(sel);
  console.log(`Enter on it: ${JSON.stringify(entered)} (a max-rank-1 talent stays)`);
  await shot('added');
  await mouseAt(sel, 'right');
  const taken = await node(sel);
  check(taken.rank < entered.rank || taken.pending !== '', `a right click takes one back or queues it: ${JSON.stringify(taken)}`);
  await shot('right-click');
  await click('#cortex-respec');
  await sleep(300);
  const said = await flash();
  check(/Respec queued/.test(said), `Respec says it is queued: "${said.slice(0, 80)}"`);
  await key('Escape', 'Escape', 27);
  await openCortex();
  const again = await flash();
  check(!/Respec queued/.test(again), `reopened, the line is the hint again: "${again.slice(0, 80)}"`);
  // A plaque (a Theorem) clicked: learned or refused, no error.
  if (await exists('.cx-case [role="button"], .cx-case button')) {
    await click('.cx-case [role="button"], .cx-case button');
    await sleep(300);
    console.log(`plaque: "${(await flash()).slice(0, 100)}"`);
  }
  await shot('reopened');
  await key('Escape', 'Escape', 27);
  // A retirement: the queued respec takes effect.
  await panel('retirement');
  if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
    await click('[data-testid="retire"]');
    await sleep(250);
    await click('[data-testid="retire-confirm"]');
    await sleep(600);
    if (await exists('[data-testid="summary"]')) {
      await shot('summary');
      await click('[data-testid="continue"]');
      await sleep(400);
    }
    await readStory();
    await openCortex();
    const after = await node(sel);
    check(after.rank === 0, `after the retirement the respec has emptied the talent: ${JSON.stringify(after)}`);
    await shot('after-retirement');
    await key('Escape', 'Escape', 27);
  } else console.log('A: Retire refused in scenario cortex');

  // B.
  await debugMenu();
  const has = await evaluate(`[...document.querySelectorAll('#play-scene option')].some((o) => o.value === 'scouts_first')`);
  check(has, 'Play scene lists First Contact');
  if (has) {
    await setValue('#play-scene', 'scouts_first');
    await sleep(400);
    for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
      await click('[data-testid="scene"]');
      await sleep(250);
    }
    await readStory();
    const fromPlay = await exists('[data-takeover="space"]');
    console.log(`after Play scene: Space open ${fromPlay}`);
    if (fromPlay) await key('Escape', 'Escape', 27);
    await panel('story');
    await waitFor(`!!document.querySelector('[data-testid="scene-line"][data-scene="scouts_first"]')`, "Story's Scenes line", 5000);
    await click('[data-testid="scene-line"][data-scene="scouts_first"]');
    await sleep(400);
    for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
      await click('[data-testid="scene"]');
      await sleep(250);
    }
    await readStory();
    await sleep(300);
    const space = await exists('[data-takeover="space"]');
    const story = await exists('[data-panel="story"]');
    await shot('after-replay');
    check(!space && story, `a replay from Story ends on Story (Space open ${space}, Story ${story})`);
  }
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  for (const e of b.errors) {
    console.log(`console: ${e}`);
    failures.push(`console: ${e}`);
  }
  b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
