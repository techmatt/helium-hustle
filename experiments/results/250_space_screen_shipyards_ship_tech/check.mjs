// 250's browser check of the reworked Space screen, against a `vite preview` (HH_URL). Cheats
// on. From 2.1's saved checkpoint (the calendar in 2120), one retirement near 2153 and on to
// First Contact (as 241's shots.mjs), then in small steps until a ship is under construction:
//   cards:      the card column left of Earth, every dropdown closed, then opened;
//   keel:       a keel's ETA runs out and the fleet grows by one (the done-when);
//   beat:       a key-beat banner across the top (a launch or a scout wave);
//   battle:     warships by the cheat, the calendar to the arrival: wave 1 is fought on the
//               Space screen with the battle strip; then its result banner with Continue.
// Shots go to HH_SHOTS (default out/250_space_screen_shipyards_ship_tech/shots). Run from web/:
//   HH_URL=http://localhost:50077/ node ../experiments/results/250_space_screen_shipyards_ship_tech/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check250');
const out = resolve(here, '../../../out/250_space_screen_shipyards_ship_tech');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const settle = () => sleep(350);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const count = (sel) => evaluate(`document.querySelectorAll(${JSON.stringify(sel)}).length`);
const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
const swarm = () => evaluate(`JSON.stringify(window.hhDebug.swarm())`).then((s) => JSON.parse(s ?? 'null'));
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const clearModals = async (until = () => false) => {
  for (let i = 0; i < 60; i++) {
    if (await until()) return;
    if (await exists('[data-testid="arrival-continue"]')) {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 90000);
      await click('[data-testid="arrival-continue"]');
    } else if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]');
    else if (await exists('[data-testid="scene"]')) await key('Escape');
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
};
const space = async () => {
  await clearModals();
  if (!(await exists('[data-testid="space-view"]'))) await click('.nav-tile[data-nav="space"]');
  await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 5000);
  await sleep(1200);
};
const closeSpace = async () => {
  if (await exists('[data-testid="space-view"]')) await key('Escape');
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
  await waitFor(`/^(Year \\d|\\d{4}, day \\d)/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
  await clearModals();
  await jump(1);
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);

  const contact = async () => /nobody built/.test((await text('[data-testid="scene"]')) ?? '');
  let retired = false;
  let met = false;
  for (let i = 0; i < 400 && !met; i++) {
    const y = await year();
    if (!retired && y >= 2153) {
      retired = true;
      await click('.nav-tile[data-nav="retirement"]');
      await settle();
      if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
        await click('[data-testid="retire"]');
        await settle();
        await click('[data-testid="retire-confirm"]');
        await settle();
        await clearModals();
      }
      continue;
    }
    await jump(y < 2159 ? 200 : 5);
    met = await contact();
    if (!met) await clearModals(contact);
    met = await contact();
  }
  console.log(`First Contact: ${met} in ${await year()}`);
  for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
    await click('[data-testid="scene"]');
    await sleep(900);
  }
  await clearModals();

  // On until a keel is laid and a ship launched (the cards then have every part to show).
  let sw = await swarm();
  for (let i = 0; i < 400 && !(sw && sw.building.length > 0 && sw.ships.length > 0); i++) {
    await jump(30);
    await clearModals();
    sw = await swarm();
  }
  check('a keel under construction', !!sw && sw.building.length > 0, sw ? `${sw.building.length} building, ${sw.ships.length} ships, ${await year()}` : 'no swarm view');
  await space();
  const order = await evaluate(`JSON.stringify([...document.querySelectorAll('[data-testid^="space-card-"]')].map((c) => c.dataset.testid))`);
  check('the cards, top down', /countdown.*concern.*production.*shipyards.*matchup.*scouts/.test(order), order);
  const leftOf = await evaluate(`(() => { const c = document.querySelector('.space-cards').getBoundingClientRect(); const m = document.querySelector('.space-main').getBoundingClientRect(); return c.right <= m.left + 1; })()`);
  check('the cards left of Earth', leftOf);
  check('keel rows with ETAs', (await count('[data-testid="space-keel"]')) === sw.building.length, await text('[data-testid="space-keels"]'));
  await shot('cards');
  // Every dropdown opens and holds a breakdown.
  await evaluate(`document.querySelectorAll('.space-card-more').forEach((d) => { d.open = true; })`);
  await sleep(400);
  const opened = await evaluate(`[...document.querySelectorAll('.space-card-more')].every((d) => d.open && d.querySelector('.space-card-detail').textContent.trim().length > 0)`);
  check('the dropdowns open with their breakdowns', opened, `${await count('.space-card-more')} dropdowns`);
  await shot('cards_open');
  await evaluate(`document.querySelectorAll('.space-card-more').forEach((d) => { d.open = false; })`);

  // The oldest keel completes into the fleet: jump its ETA and the fleet grows.
  sw = await swarm();
  const before = sw.ships.length;
  const k = sw.building[0];
  const eta = k.eta_days ?? 400;
  console.log(`keel ${k.kind} laid day ${k.laid}, ${k.done}/${k.cost}, eta ${eta} days`);
  await closeSpace();
  // The engine's jump stops at a scout wave: step until the day passes the ETA.
  const target = sw.day + eta + 1;
  for (let i = 0; i < 40 && (await swarm()).day < target; i++) {
    await jump(Math.max(1, target - (await swarm()).day));
    await clearModals();
  }
  sw = await swarm();
  const joined = sw.ships.length > before;
  check('a keel completes into the fleet', joined, `fleet ${before} → ${sw.ships.length}; that keel ${sw.building.some((x) => x.laid === k.laid && x.kind === k.kind) ? 'still building' : 'gone'}`);
  check('a key-beat banner shows', (await count('[data-testid="beat"]')) > 0, (await text('[data-testid="beats"]')) ?? 'none');
  await space();
  await shot('beat_and_fleet');
  const pulse = await evaluate(`document.querySelector('.nav-tile[data-nav="space"]')?.classList.contains('nav-pulse') ?? false`);
  console.log(`space tile pulsing: ${pulse} (${sw.scouts.length} scouts here)`);
  check('the Space tile pulses only with scouts here', pulse === sw.scouts.length > 0);
  await closeSpace();

  // The fall: timeline 1's own small fleet against wave 1, on the Space screen; Continue
  // goes on to the fall's scene.
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  await settle();
  await jump(1);
  await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, 'the fall battle', 15000);
  check('the fall battle is fought on the Space screen', await evaluate(`!!document.querySelector('[data-takeover="space"] [data-testid="arrival-battle"]')`));
  await waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, 'the fall result', 120000);
  await sleep(1200);
  const fall = await text('[data-testid="battle-ending"]');
  check('the fall result banner', /Earth falls/.test(fall ?? '') && /the fall/.test(fall ?? ''), fall ?? '');
  await shot('fall');
  await click('[data-testid="battle-ending"] [data-testid="arrival-continue"]');
  await settle();
  await sleep(800);
  const story = (await exists('[data-testid="scene"]')) || (await exists('[data-testid="story-modal"]')) || (await exists('[data-testid="timeline-summary"]'));
  check("Continue goes on to the fall's scene", story && !(await exists('[data-testid="arrival-battle"]')));
  for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
    await click('[data-testid="scene"]');
    await sleep(900);
  }
  await clearModals();

  // The arrival won: a strong fleet by the cheat in the next timeline, the calendar to the
  // arrival's eve.
  // A new timeline's opening scenes come first (a jump stops at a scene's moment).
  const battling = () => exists('[data-testid="arrival-battle"]');
  for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
    await click('[data-testid="scene"]');
    await sleep(900);
  }
  await clearModals();
  await evaluate(`window.hhDebug.cheat({ kind: 'warships', count: 40 })`);
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  await settle();
  for (let i = 0; i < 20 && !(await battling()); i++) {
    await jump(1);
    for (let k = 0; k < 10 && (await exists('[data-testid="scene"]')); k++) {
      await click('[data-testid="scene"]');
      await sleep(900);
    }
    await clearModals(battling);
  }
  await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, 'the arrival battle', 15000);
  const onSpace = await evaluate(`!!document.querySelector('[data-takeover="space"] [data-testid="arrival-battle"]')`);
  check('wave 1 is fought on the Space screen', onSpace);
  check('the battle strip', (await count('[data-testid="battle-strip"] .space-card')) === 4, await text('[data-testid="battle-strip"]'));
  // The diff review's find: closing mid-fight restarted it. No ✕, and Esc keeps the fight.
  const noClose = !(await exists('[data-takeover="space"] .takeover-close'));
  await key('Escape');
  await settle();
  check('the fight cannot be closed mid-battle', noClose && (await exists('[data-takeover="space"] [data-testid="arrival-battle"]')));
  const paused = await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.getAttribute('aria-pressed')`);
  console.log(`speed 0 pressed: ${paused}`);
  await sleep(4000);
  await shot('battle');
  await waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, 'the result', 120000);
  await sleep(1200);
  const result = await text('[data-testid="battle-ending"]');
  check('the result banner with Continue', /Continue/.test(result ?? ''), result ?? '');
  await shot('result');
  await click('[data-testid="battle-ending"] [data-testid="arrival-continue"]');
  await settle();
  check('Continue goes back to the calendar', !(await exists('[data-testid="arrival-battle"]')));
} catch (e) {
  console.log(`FAIL ${e}`);
  failed = true;
  await capture(b, resolve(shots, 'failure.png')).catch(() => {});
} finally {
  await b.close();
}
failed ||= results.some((r) => !r.ok);
console.log(failed ? 'CHECK FAILED' : 'CHECK OK');
process.exit(failed ? 1 : 0);
