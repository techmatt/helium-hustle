// 241's screenshots of the reworked Space screen, against a `vite preview` (HH_URL). Cheats
// on. From 2.1's saved checkpoint (the calendar in 2120), the calendar jumped to First
// Contact (2160; one retirement on the way, as qa's Act 2 probe), then on in small steps,
// reading the engine's swarm view (`hhDebug.swarm()`), until:
//   chase: a scout fought (warships at rest on it) while other warships are still under way
//          (two or more scouts here preferred, the fleet split);
//   calm:  no scout here, the fleet built and every ship home in its parking orbit.
// Shots go in HH_SHOTS, default out/241_space_view_rework/shots/ (never the shared screenshots folder:
// docs/rulings/ui.md, Screenshots). Run from web/:
//   HH_URL=http://localhost:57927/ node ../experiments/results/241_space_view_rework/shots.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('shots');
const out = resolve(here, '../../../out/241_space_view_rework');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/241_space_view_rework/shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const settle = () => sleep(350);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
const swarm = () => evaluate(`JSON.stringify(window.hhDebug.swarm())`).then((s) => JSON.parse(s ?? 'null'));
const shot = async (name) => {
  const file = resolve(shots, `${name}.png`);
  await capture(b, file);
  console.log(`shot ${name}`);
};
const clearModals = async (until = () => false) => {
  for (let i = 0; i < 60; i++) {
    if (await until()) return;
    if (await exists('[data-testid="arrival-continue"]')) {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 60000);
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
  // Let the art load and the clock's fraction settle.
  await sleep(1500);
};
const closeSpace = async () => {
  if (await exists('[data-testid="space-view"]')) await key('Escape');
  await settle();
};

const isChase = (sw) =>
  sw &&
  sw.scouts.some((s) => s.ships_here > 0) &&
  sw.ships.some((w) => w.land > sw.day && w.target !== null) &&
  sw.scouts.some((s) => Number(s.hull) < Number(s.max_hull));
const isCalm = (sw) =>
  sw && sw.scouts.length === 0 && sw.ships.length >= 3 && sw.ships.every((w) => w.land <= sw.day && Number(w.at.x) === 0 && Number(w.at.y) === 0);

let failed = false;
try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await cheats();
  await setValue('#set-quest', 'qcountdown');
  await sleep(4000);
  // A stale checkpoint (a config change since `hh-sim checkpoints make`) says so in #notice.
  const notice = (await text('#notice')) ?? '';
  if (/does not load|can't load/.test(notice)) throw new Error(notice);
  await waitFor(`/^(Year \\d|\\d{4}, day \\d)/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
  await clearModals();
  await jump(1);
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);

  // To First Contact, one retirement on the way (a run ending on its own near 2160 would
  // put the wave in a retirement's gap).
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
  await space();
  await shot('first_scout');
  await closeSpace();

  // On in small steps until both moments have come (or the arrival).
  const want = { chase: null, calm: null };
  let best = null;
  for (let i = 0; i < 1600 && !(want.chase && want.calm); i++) {
    const sw = await swarm();
    if (!sw || sw.battle.begun) break;
    if (!want.chase && isChase(sw) && (sw.scouts.length >= 2 || i > 900)) {
      want.chase = sw.day;
      await space();
      await shot('chase');
      await closeSpace();
    } else if (!want.chase && isChase(sw) && !best) best = sw.day;
    if (!want.calm && isCalm(sw)) {
      want.calm = sw.day;
      await space();
      await shot('calm');
      await closeSpace();
    }
    await jump(sw.ships.length === 0 ? 60 : sw.scouts.length > 0 ? 4 : 20);
    await clearModals();
  }
  console.log(`chase on day ${want.chase}, calm on day ${want.calm} (a one-scout chase first seen on day ${best}); now ${await year()}`);
  failed = !(want.chase && want.calm);
} catch (e) {
  console.log(`FAIL ${e}`);
  failed = true;
  await capture(b, resolve(shots, 'failure.png')).catch(() => {});
} finally {
  await b.close();
}
process.exit(failed ? 1 : 0);
