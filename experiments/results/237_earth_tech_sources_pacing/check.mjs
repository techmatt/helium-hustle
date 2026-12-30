// 237's browser check (done-when 2), against a `vite preview` (HH_URL): Focus and the
// Rationalist multiplier live on the Earth Tech view. Cheats on, paused. 1.6's checkpoint,
// its quest completed and a day played (the calendar starts; 224's check's route), then the
// save patched to Nationalist rank 3, Humanist 2 and Rationalist 4 (`run.ideology`, the
// StorageEvent trick of 155's check), reloaded; Space ticked; the tiles read and shot.
// Run from web/: HH_URL=http://localhost:57763/ node ../experiments/results/237_earth_tech_sources_pacing/check.mjs
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/237_earth_tech_sources_pacing');
const shots = resolve(here, '../../../out/237_earth_tech_sources_pacing/shots');
const shared = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = async (name) => {
  const file = resolve(shots, `${name}.png`);
  await capture(b, file);
  if (shared && existsSync(dirname(shared))) copyFileSync(file, `${shared}/237_${name}.png`);
};
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const clearModals = async () => {
  for (let i = 0; i < 30; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
const jump = async (days) => {
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
  await evaluate(`window.hhDebug.jump(${days})`);
  await settle();
  await clearModals();
};
const openEarthTech = async () => {
  if (!(await exists('[data-takeover="earth_lab"]'))) await click('.nav-tile[data-nav="earth_lab"]');
  await waitFor(`!!document.querySelector('[data-takeover="earth_lab"] [data-view="earth-tech"]')`, 'the Earth Tech view', 3000);
  await settle();
};

try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await cheats();
  const label = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === 'qdeep_space_telescope')?.textContent ?? ''`);
  console.log(`1.6 in Set current quest: ${label}`);
  if (/checkpoint/.test(label) && !/stale/.test(label)) {
    await setValue('#set-quest', 'qdeep_space_telescope');
    await sleep(4000);
    await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
    await settle();
    await clearModals();
    await evaluate(`window.hhDebug.cheat({ kind: 'complete_quest' })`);
  } else {
    await setValue('#set-quest', 'qcountdown');
    await sleep(1000);
    await waitFor(`document.getElementById('pilot-status')?.dataset.running !== '1'`, 'the scout to 1.7', 600000);
  }
  await settle();
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  await jump(1);
  await waitFor(`!!document.querySelector('[data-testid="calendar-strip"]')`, 'the calendar', 10000);
  // Ranks by save patch: scores 300 (rank 3), 150 (rank 2), 500 (rank 4).
  await sleep(1500);
  const patched = await evaluate(`(() => {
    const save = JSON.parse(localStorage.getItem('hh.save'));
    const st = JSON.parse(save.state);
    st.run.ideology = { nationalist: '300', humanist: '150', rationalist: '500' };
    save.state = JSON.stringify(st);
    localStorage.setItem('hh.save', JSON.stringify(save));
    window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }));
    return JSON.parse(JSON.parse(localStorage.getItem('hh.save')).state).run.ideology.rationalist === '500';
  })()`);
  check(patched, 'the save took the ranks');
  await load(url);
  await settle();
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  await openEarthTech();
  check(/nothing checked/.test((await text('[data-tile="focus"]')) ?? ''), `nothing checked: Focus redirects nothing: ${await text('[data-tile="focus"]')}`);
  await click('[data-testid="et-emblem-space"]').catch(async () => {
    await evaluate(`document.querySelector('[data-category="space"] .et-emblem')?.click()`);
  });
  await settle();
  const focus = await text('[data-testid="et-focus"]');
  const mult = await text('[data-testid="et-active-mult"]');
  console.log(`Focus tile: ${focus}; multiplier: ${mult}`);
  check(/^9%/.test(focus ?? '') && !/0\.000\/day/.test(focus ?? ''), `Focus 9% (3 + 2 + 4 ranks), a live rate: ${focus}`);
  check(/×1\.1 Rationalist/.test(mult ?? ''), `the Rationalist multiplier ×1.1 (rank 4): ${mult}`);
  await shot('earth_tech_focus');
  await evaluate(`document.querySelector('[data-testid="et-breakdown"] summary, [data-testid="et-breakdown"] .section-head, [data-testid="et-breakdown"] button')?.click()`);
  await settle();
  await evaluate(`document.querySelector('[data-testid="et-breakdown"]')?.scrollIntoView()`);
  await settle();
  await shot('earth_tech_breakdown');
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
