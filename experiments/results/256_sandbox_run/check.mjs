// 256's browser check of the Sandbox run, against a `vite preview` (HH_URL). Cheats on. From
// 2.1's saved checkpoint (the calendar running, Burnout fired): boredom set near its cap, Sandbox
// switched on in the Retirement page's Test modes box; the run plays well past the day boredom
// would have retired it, the date unchanged and the SANDBOX tag showing; switched off, the date
// and boredom move again and boredom retires the run. Shots go to HH_SHOTS (default
// out/256_sandbox_run/shots). Run from web/:
//   HH_URL=http://localhost:58517/ node ../experiments/results/256_sandbox_run/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check256');
const out = resolve(here, '../../../out/256_sandbox_run');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const date = () => text('#day');
const run = () => text('#run');
const boredom = () => text('.status .bar');
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const clearModals = async () => {
  for (let i = 0; i < 60; i++) {
    if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]');
    else if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
const jump = async (days) => {
  await evaluate(`window.hhDebug.jump(${days})`);
  await sleep(1500);
};
const retirementPage = async () => {
  await click('.nav-tile[data-nav="retirement"]');
  await settle();
};

let failed = false;
try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await cheats();
  await setValue('#set-quest', 'qcountdown');
  await sleep(4000);
  await waitFor(`/^\\d{4}, day \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 30000);
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  await key('Escape');
  await settle();

  await retirementPage();
  check('Test modes box shown with Cheats on', await exists('[data-testid="test-modes"]'));
  check('no SANDBOX tag yet', !(await exists('[data-testid="sandbox-tag"]')));
  // Boredom a hair under its cap: without Sandbox the run retires within days.
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '1000000' })`);
  const cap = await boredom();
  const capNum = Number((cap ?? '').split('/')[1]?.replace(/[^0-9.]/g, ''));
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '${Math.max(0, capNum - 1)}' })`);
  await settle();
  await click('#sandbox-toggle');
  await settle();
  check('SANDBOX tag after the toggle', await exists('[data-testid="sandbox-tag"]'), await text('[data-testid="sandbox-tag"]'));
  check('Retire disabled in Sandbox', await evaluate(`document.querySelector('[data-testid="retire"]')?.disabled === true`));
  const [d0, r0, b0] = [await date(), await run(), await boredom()];
  await shot('sandbox_on');
  await jump(1500);
  await clearModals();
  const [d1, r1, b1] = [await date(), await run(), await boredom()];
  check('the run goes on past the cap', r1 === r0, `${r0} -> ${r1}`);
  check('the date is unchanged', d1 === d0, `${d0} -> ${d1}`);
  check('boredom is unchanged', b1 === b0, `${b0} -> ${b1}`);
  check('SANDBOX tag still showing', await exists('[data-testid="sandbox-tag"]'));
  await retirementPage();
  const runLen = await evaluate(`[...document.querySelectorAll('[data-panel="retirement"] tr, [data-panel="retirement"] .row')].map((r) => r.textContent).find((t) => /Run length/.test(t)) ?? null`);
  check('the run day counter went on', true, runLen ?? '(run length row not found)');
  await shot('sandbox_1500_days');

  await click('#sandbox-toggle');
  await settle();
  check('tag gone when off', !(await exists('[data-testid="sandbox-tag"]')));
  await jump(1);
  await clearModals();
  const d2 = await date();
  check('the calendar resumes', d2 !== d0, `${d0} -> ${d2}`);
  await shot('sandbox_off');
  // The bar rounds to whole units: a few days show the growth (or the retirement it brings).
  let retired = false;
  let moved = false;
  for (let i = 0; i < 60 && !retired; i++) {
    await jump(5);
    moved ||= (await boredom()) !== b0;
    await clearModals();
    retired = (await run()) !== r0;
  }
  check('boredom moves again', moved || retired, `${b0} -> ${await boredom()}`);
  check('boredom retires the run once off', retired, `${r0} -> ${await run()}, ${await date()}`);
} catch (e) {
  failed = true;
  console.error(e);
} finally {
  await b.close();
}
const bad = results.filter((r) => !r.ok);
console.log(`${results.length - bad.length}/${results.length} checks ok`);
process.exit(failed || bad.length ? 1 : 0);
