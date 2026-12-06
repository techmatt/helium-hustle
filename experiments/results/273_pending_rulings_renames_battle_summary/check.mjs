// 273's browser check of the battle summary, against a `vite preview` (HH_URL). Cheats on.
// Into Act 2 by the driver's toAct2() (2.1's saved checkpoint, 2120): four warships by the cheat (which also opens the Space
// screen), the calendar to the arrival's eve, a day on: wave 1 is lost on the Space screen and
// its result banner carries the summary (both sides, the multipliers, a cause). Continue
// through the fall; in the next timeline a strong fleet by the cheat wins wave 1, and its
// banner carries the summary with no cause. Shots go to HH_SHOTS (default
// out/273_pending_rulings_renames_battle_summary/shots). Run from web/:
//   HH_URL=http://localhost:53743/ node ../experiments/results/273_pending_rulings_renames_battle_summary/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check273');
const out = resolve(here, '../../../out/273_pending_rulings_renames_battle_summary');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, load, toAct2 } = driver(b, { url, settle: 700 });
const settle = () => sleep(350);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const clearModals = async () => {
  for (let i = 0; i < 60; i++) {
    if (await exists('[data-testid="arrival-battle"]')) return;
    if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]');
    else if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
const fight = async (name, ships, won) => {
  await evaluate(`window.hhDebug.cheat({ kind: 'warships', count: ${ships} })`);
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  await settle();
  // The calendar's jump to the eve lets the years' big beats (scenes, popups) play first:
  // read them away and step a day until the wave is joined.
  for (let i = 0; i < 40 && !(await exists('[data-testid="arrival-battle"]')); i++) {
    for (let k = 0; k < 20 && (await exists('[data-testid="scene"]')); k++) {
      await click('[data-testid="scene"]');
      await sleep(700);
    }
    await clearModals();
    if (await exists('[data-testid="arrival-battle"]')) break;
    await evaluate(`window.hhDebug.jump(1)`);
    await sleep(900);
  }
  await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, `${name}: the battle`, 15000);
  await evaluate(`document.querySelector('[data-battle-speed="${8}"]')?.click()`);
  await waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, `${name}: the result`, 180000);
  await sleep(800);
  const onSpace = await evaluate(`!!document.querySelector('[data-takeover="space"] [data-testid="arrival-battle"]')`);
  const sum = await text('[data-testid="battle-ending"] [data-testid="battle-summary"]');
  const earth = await text('[data-testid="battle-summary-earth"]');
  const swarm = await text('[data-testid="battle-summary-swarm"]');
  const cause = await text('[data-testid="battle-summary-cause"]');
  check(`${name}: fought on the Space screen`, onSpace);
  check(`${name}: the summary in the result banner`, !!sum, sum ?? '');
  check(`${name}: Earth's strength and multipliers`, !!earth && /Combat strength/.test(earth) && /Ship tech/.test(earth), earth ?? '');
  check(`${name}: the swarm's strength and multipliers`, !!swarm && /Intel (rank|strength)/.test(swarm), swarm ?? '');
  check(`${name}: ${won ? 'no cause' : 'a likely cause'}`, won ? !cause : !!cause, cause ?? '');
  await shot(name);
  await click('[data-testid="battle-ending"] [data-testid="arrival-continue"]');
  await settle();
};

try {
  await load();
  await settle();
  await toAct2();
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  await fight('lost', 4, false);
  await clearModals();
  for (let i = 0; i < 20 && (await exists('[data-testid="scene"]')); i++) {
    await click('[data-testid="scene"]');
    await sleep(900);
  }
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  await fight('won', 60, true);
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.message}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
