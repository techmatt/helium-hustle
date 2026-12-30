// 223's browser check and screenshots, against a `vite preview` (HH_URL): the Cortex made real.
// Scenario `cortex` (Act 2, Introspection done, 1,500 Insight, Introspect on the first program),
// cheats on, paused:
//   1. Resources: Insight with its "to next point" meter; the left column's Cortex button.
//   2. The view: 22 free points of 22, the next point's Insight, no Axioms; every node drawn.
//   3. A click buys Logic's first rank (partial), two more fill it and open its children; a
//      right-click takes one back; a locked node's tooltip says why; a split's part is taken.
//   4. Grants (cheat) and the Logic path to its end node: an Axiom; a second end, a Theorem.
//   5. Respec: every point free again. 1280 x 800, light and dark.
// Shots (HH_SHOTS, default out/223_cortex_real/shots/).
// Run from web/: HH_URL=http://localhost:60824/ node ../experiments/results/223_cortex_real/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/223_cortex_real');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/223_cortex_real/shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const settle = () => sleep(500);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const center = (sel) =>
  evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null;
    const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
const hover = async (sel) => {
  const c = await center(sel);
  if (!c) throw new Error(`nothing to hover at ${sel}`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  await sleep(250);
  return c;
};
const press = async (sel, button = 'left') => {
  const c = await hover(sel);
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: c.x, y: c.y, button, clickCount: 1 });
  await sleep(300);
};
const away = async () => {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await sleep(250);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const node = (id) => evaluate(`(() => { const e = document.querySelector('[data-node="${id}"]'); return e ? { state: e.dataset.state, rank: Number(e.dataset.rank), pick: e.dataset.pick } : null; })()`);
const tp = async () => Number(await text('#cortex-tp'));
const clearModals = async () => {
  for (let i = 0; i < 20; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await settle();
  }
};

try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await setValue('#scenario', 'cortex');
  await click('#start-scenario');
  await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the scenario', 10000);
  await settle();
  await clearModals();
  await click('#speeds button[data-speed="0"]');
  await cheats();
  await settle();
  await clearModals();

  // 1. Resources and the button.
  check(await exists('[data-res-meter="insight"]'), 'Insight shows in Resources with its meter');
  const meter = await evaluate(`document.querySelector('[data-res-meter="insight"]')?.textContent ?? ''`);
  check(/to next point/i.test(meter), `the meter reads Insight to the next point: ${meter}`);
  check(await exists('[data-takeover-button="cortex"]'), 'the left column shows the Cortex button');
  await shot('resources_insight');

  // 2. The view.
  await click('[data-takeover-button="cortex"]');
  await waitFor(`!!document.querySelector('[data-testid="cortex"]')`, 'the Cortex view', 3000);
  await settle();
  check((await tp()) === 22, `1,500 Insight earns 22 points, all free: ${await tp()}`);
  check(/free of 22/.test(await text('.cx-bar')), 'the bar says free of 22');
  check((await text('#cortex-axioms')) === '0', 'no Axioms yet');
  const drawn = await evaluate(`document.querySelectorAll('[data-node]').length`);
  check(drawn === 50, `every node drawn: ${drawn}`);
  check((await node('logic-l1'))?.state === 'buyable', 'a core node is buyable');
  check((await node('logic-a'))?.state === 'locked', 'its child is locked');
  check((await node('serenity-gate'))?.state === 'gate-locked', 'a story gate stays locked');
  await shot('cortex_fresh');

  // 3. Buying and taking back.
  await press('[data-node="logic-l1"]');
  check((await node('logic-l1'))?.rank === 1 && (await node('logic-l1'))?.state === 'partial', 'a click buys a rank: partial');
  check((await tp()) === 21, 'one point spent');
  await press('[data-node="logic-l1"]');
  await press('[data-node="logic-l1"]');
  check((await node('logic-l1'))?.state === 'owned' && (await node('logic-a'))?.state === 'buyable', 'full rank opens its children');
  await press('[data-node="logic-a"]');
  await press('[data-node="logic-l1"]', 'right');
  const blocked = await text('#cortex-flash');
  check((await node('logic-l1'))?.rank === 3 && /Can't remove/.test(blocked ?? ''), `a rank holding a child up can't be taken back: ${blocked}`);
  await press('[data-node="logic-a"]', 'right');
  check((await node('logic-a'))?.rank === 0, 'a right-click takes a rank back');
  check((await tp()) === 19, 'its point is free again');
  await hover('[data-node="logic-j"]');
  const tip = await text('[data-testid="cortex-tip"]');
  check(/Locked: needs/.test(tip ?? '') && /placeholder/.test(tip ?? ''), `a locked node's tip says why and shows its placeholder effect: ${tip}`);
  await shot('cortex_tip_locked');
  await away();

  // 4. To the ends: Axioms and a Theorem.
  await click('#cortex-grant-10000');
  await settle();
  const total = Number((await text('.cx-bar'))?.match(/free of (\d+)/)?.[1]);
  check(total > 22, `a grant raises the points: ${total}`);
  for (const id of ['logic-a', 'logic-ab', 'logic-b', 'logic-ba', 'logic-j', 'logic-x']) await press(`[data-node="${id}"]`);
  check((await node('logic-x'))?.state === 'owned' && (await text('#cortex-axioms')) === '1', 'Logic\'s end node: an Axiom');
  for (const id of ['serenity-e', 'serenity-r0', 'serenity-r1', 'serenity-r2']) await press(`[data-node="${id}"]`);
  // The split: its first part, from the part's own hit area when there is one.
  const part = (await exists('[data-node="serenity-t"] [data-part="0"]')) ? '[data-node="serenity-t"] [data-part="0"]' : '[data-node="serenity-t"]';
  await press(part);
  const t = await node('serenity-t');
  check(t?.state === 'owned' && t.pick === '0', `a split takes a part: ${JSON.stringify(t)}`);
  await press('[data-node="serenity-x"]');
  check((await text('#cortex-axioms')) === '2', 'two Axioms');
  await click('[data-theorem="theorem-serenity-logic"]');
  await settle();
  check((await evaluate(`document.querySelector('[data-theorem="theorem-serenity-logic"]').dataset.learned`)) === '1', 'a Grand Theorem learned with two Axioms');
  const yieldText = await text('.cx-bar');
  check(/×1\.\d+ yield/.test(yieldText ?? ''), `Insight yield grows with Logic and the Theorem: ${yieldText?.match(/×[\d.]+ yield/)?.[0]}`);
  await shot('cortex_built');
  await hover('[data-node="serenity-t"]');
  await shot('cortex_tip_split');
  await away();

  // 5. Respec, then 1280 x 800 in both themes.
  await click('#cortex-grant-10000');
  await settle();
  await send('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  await evaluate(`document.documentElement.dataset.theme = 'light'`);
  await settle();
  await shot('cortex_built_1280_light');
  await evaluate(`document.documentElement.dataset.theme = 'dark'`);
  await settle();
  await shot('cortex_built_1280_dark');
  await click('#cortex-respec');
  await settle();
  const after = await text('.cx-bar');
  const [free, of] = [Number(await text('#cortex-tp')), Number(after?.match(/free of (\d+)/)?.[1])];
  check(free === of && (await text('#cortex-axioms')) === '0', `respec frees every point and Axiom: ${free} of ${of}`);
  await key('Escape');
  await settle();
  check(!(await exists('[data-testid="cortex"]')), 'Esc closes the Cortex');
} catch (e) {
  failures.push(String(e));
  console.log('FAIL', e);
  await shot('error').catch(() => {});
} finally {
  await b.close?.();
}
console.log(failures.length ? `${failures.length} failure(s)` : 'all ok');
process.exit(failures.length ? 1 : 0);
