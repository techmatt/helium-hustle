// 667's browser check against a `vite preview` (HH_URL), from "Mid-Act 2" with cheats:
//   A. the Projects page's Max: a light ship 75 credits and 15 of its good, an ordinary project 40 and 15;
//   B. a timeline's first Hornet opens the scene with the fleet's strength before and after; the second opens
//      nothing, shows in Events, and a click there opens its popup;
//   C. a heavy's popup and AEGIS's larger one, each at 1600 and 1280 wide, light and dark; still with reduced motion;
//   D. a program loaded into the tab shown goes to its top in Text, Blocks and Compact;
//   E. a run started without the startup program: the red notice, the flash, the reload, its ends.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/667_funding_limits_and_ship_popup/check.mjs
// Output: out/667_funding_limits_and_ship_popup/check/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/667_funding_limits_and_ship_popup/check');
mkdirSync(out, { recursive: true });
const log = [];
let failures = 0;
const say = (s) => {
  console.log(s);
  log.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const page = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const { evaluate, send } = b;
const { clearModals, speed, panel, exists, view } = page;
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const act = (a) => evaluate(`window.hhDebug.act(${JSON.stringify(a)})`);
const cheat = (c) => act({ type: 'cheat', cheat: c });
const words = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText ?? ''`);
const theme = (t) => evaluate(`document.documentElement.dataset.theme = ${JSON.stringify(t)}`);
const size = (width, height) => send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
const MODAL = '[data-testid="story-modal"]';
const project = (id, what) => view(`v.projects.find((p) => p.id === ${JSON.stringify(id)}).${what}`);

/** Pays for one `id` in a day, at a token price, and plays that day. */
const build = async (id) => {
  const costs = Object.fromEntries(Object.keys(await project(id, 'costs')).map((r) => [r, '1.000000']));
  await cheat({ kind: 'project_costs', project: id, costs });
  for (const r of Object.keys(costs)) {
    await cheat({ kind: 'grant', resource: r, amount: '5' });
    await act({ type: 'set_project_rate', project: id, resource: r, rate: '1.000000' });
  }
  const n = await project(id, 'completions');
  for (let i = 0; i < 4 && (await project(id, 'completions')) === n; i++) await page.heldJump(1);
  await speed(0);
  for (const r of Object.keys(costs)) await act({ type: 'set_project_rate', project: id, resource: r, rate: '0.000000' }).catch(() => {});
  await sleep(400);
};
const looks = async (name) => {
  for (const [w, h] of [[1600, 950], [1280, 720]]) {
    await size(w, h);
    for (const t of ['light', 'dark']) {
      await theme(t);
      await sleep(900);
      await shot(`${name}-${w}-${t}`);
      const fit = await evaluate(`(() => { const m = document.querySelector('${MODAL}'); return [m.scrollHeight, m.clientHeight, m.scrollWidth, m.clientWidth]; })()`);
      check(fit[0] <= fit[1] && fit[2] <= fit[3], `${name} ${w} ${t}: nothing scrolls (${fit})`);
    }
  }
  await size(1600, 950);
  await theme('light');
};

try {
  await page.load();
  await page.namedCheckpoint('mid_act2');
  await sleep(500);
  await clearModals();
  await speed(0);
  for (const u of ['tender_yards', 'hornet_yards', 'cutter_yards', 'dreadnought_yards', 'aegis_program']) await cheat({ kind: 'earth_tech_row', upgrade: u });
  await sleep(300);
  await clearModals();

  // A
  say(JSON.stringify(await view(`v.projects.map((p) => [p.id, p.max_rates])`)));
  const hornet = await project('ship_hornet', 'max_rates');
  check(Number(hornet.credits) === 75 && Number(hornet.circuits) === 15, `a Hornet's most a day: ${JSON.stringify(hornet)}`);
  const plain = await view(`v.projects.filter((p) => !p.ship && !p.locked && p.max_rates.credits).map((p) => [p.id, p.max_rates])`);
  say(JSON.stringify(plain));
  check(plain.some(([, m]) => Number(m.credits) === 40 && Object.entries(m).every(([r, x]) => r === 'credits' || Number(x) === (r === 'energy' ? 50 : 15))), 'an ordinary project: 40 and 15');
  await panel('projects');
  await sleep(300);
  const pressed = await evaluate(`(() => {
    const card = document.querySelector('.card.project[data-id="ship_hornet"]');
    if (!card) return null;
    card.scrollIntoView({ block: 'center' });
    const all = [...card.querySelectorAll('button')].filter((x) => x.innerText.trim() === 'Max' && !x.disabled);
    all.forEach((x) => x.click());
    return all.length;
  })()`);
  await sleep(300);
  const rates = await project('ship_hornet', 'rates');
  check(Number(rates.credits) === 75 && Number(rates.circuits) === 15, `${pressed} Max buttons pressed on the Hornet: ${JSON.stringify(rates)}`);
  await shot('projects');

  // B
  await build('ship_hornet');
  check(await exists(`${MODAL} [data-testid="ship-scene"][data-ship="hornet"]`), 'the first Hornet opens the scene');
  say(await words(MODAL));
  const one = await view(`v.project_done.filter((p) => p.id === 'ship_hornet').at(-1).ship`);
  const strength = await words('[data-testid="ship-done-strength"]');
  check(Number(one.after) > Number(one.before) && /→/.test(strength), `strength before and after: ${strength} (${one.before}, ${one.after})`);
  check(Math.abs(Number(await view('v.swarm.fleet_strength')) - Number(one.after)) < 0.01, "the Space screen's strength is the one after");
  check((await view('v.swarm.fleet_strength')) === one.after && (await words('[data-testid="ship-done-fleet"]')) === String(one.ships), 'and the ships');
  await sleep(1500);
  const frame = () => evaluate(`document.querySelector('[data-testid="ship-scene"]').toDataURL().length + ':' + document.querySelector('[data-testid="ship-scene"]').toDataURL().slice(20000, 60000)`);
  const a1 = await frame();
  await sleep(500);
  check((await frame()) !== a1, 'the scene moves');
  await looks('hornet');
  await send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
  await sleep(2500);
  const s1 = await frame();
  await sleep(800);
  check((await frame()) === s1, 'reduced motion: it stands still');
  await shot('hornet-still');
  await send('Emulation.setEmulatedMedia', { features: [] });
  await clearModals();
  await build('ship_hornet');
  check(!(await exists(MODAL)), 'the second Hornet opens nothing');
  check((await project('ship_hornet', 'completions')) === 2, 'it is built');
  const lines = await evaluate(`[...document.querySelectorAll('[data-testid="events-list"] button.event-item')].map((e) => e.innerText)`);
  say(JSON.stringify(lines.slice(0, 4)));
  check(/^Hornet/.test(lines[0] ?? ''), 'it is the top line of Events');
  await evaluate(`document.querySelector('[data-testid="events-list"] button.event-item').click()`);
  await sleep(400);
  check(/number 2/.test(await words('[data-testid="ship-done-count"]')), `its click opens its popup: ${await words('[data-testid="ship-done-count"]')}`);
  await shot('hornet-second');
  await clearModals();

  // C
  for (const id of ['ship_tender', 'ship_cutter', 'ship_dreadnought', 'aegis']) {
    await build(id);
    check(await exists(`${MODAL} [data-testid="ship-scene"]`), `${id} opens its scene`);
    await sleep(1200);
    if (id === 'ship_dreadnought' || id === 'aegis') await looks(id);
    else await shot(id);
    await clearModals();
  }

  // D
  const long = Array.from({ length: 60 }, (_, i) => `${i + 2}x idle`).join('\n');
  await page.writeProgram(0, long);
  await sleep(600);
  await act({ type: 'save_loadout', program: 0, slot: null, name: 'Long' });
  const slot = await view(`v.library.findIndex((l) => l.name === 'Long')`);
  check(slot >= 0 && (await view('v.programs[0].entries.length')) > 50, `a long program saved in slot ${slot}`);
  const AREA = 'textarea.te-area';
  const scrolled = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.scrollTop ?? -1`);
  const down = (sel) => evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); e.scrollTop = 500; return e.scrollTop; })()`);
  const load = () => act({ type: 'load_loadout', loadout: slot, program: 0 });
  for (const [name, mode, sel] of [['Text', 'mode-text', AREA], ['Blocks', 'mode-blocks', '.block-main']]) {
    await page.click(`[data-testid="${mode}"]`, name);
    await sleep(500);
    const at = await down(sel);
    await sleep(200);
    check((await scrolled(sel)) === at && at > 0, `${name}: scrolled to ${at}, and it stays`);
    await load();
    await sleep(500);
    check((await scrolled(sel)) === 0, `${name}: a load goes to the top`);
  }
  await panel('projects');
  await sleep(500);
  if (await exists('[data-testid="prog-compact"]')) await page.click('[data-testid="prog-compact"]', 'Compact');
  await sleep(300);
  const win = '[data-testid="prog-window"].is-compact';
  const atC = await down(win);
  await load();
  await sleep(500);
  check(atC > 0 && (await scrolled(win)) === 0, `Compact: from ${atC} to the top`);

  // E
  const NOTICE = '[data-testid="startup-notice"]';
  const retire = async () => {
    await act({ type: 'retire' });
    await sleep(300);
  };
  const flash = () => evaluate(`document.querySelectorAll('.startup-flash').length`);
  await act({ type: 'set_startup', loadout: slot });
  await retire();
  await clearModals();
  await sleep(300);
  check(!(await exists(NOTICE)) && (await flash()) === 0, 'the startup program loaded: nothing shows');
  await act({ type: 'set_program', program: 0, entries: (await view('v.programs[0].entries')).slice(0, 3) });
  await retire();
  check((await flash()) === 0, 'no flash behind the summary');
  await clearModals();
  await sleep(200);
  check((await flash()) >= 1, "then Program A's tab flashes");
  await shot('startup-flash');
  say(await words(NOTICE));
  check(/Your startup program, Long, didn't load: Program A has unsaved edits\./.test(await words(NOTICE)), 'the red notice names it and why');
  const seenAt = () => evaluate(`(() => { const r = document.querySelector('${NOTICE}').getBoundingClientRect(); return document.querySelector('${NOTICE}').contains(document.elementFromPoint(r.left + 20, r.top + r.height / 2)); })()`);
  check(await seenAt(), 'it is in view over the panel scrolled down');
  await sleep(2600);
  check((await flash()) === 0, 'the flash is brief');
  for (const t of ['light', 'dark']) {
    await theme(t);
    await sleep(200);
    await shot(`startup-${t}`);
  }
  await page.load();
  await clearModals();
  await sleep(500);
  check(await exists(NOTICE), 'a reload keeps it');
  await page.click('[data-testid="startup-notice-close"]', 'its ×');
  await sleep(200);
  check(!(await exists(NOTICE)), 'closed');
  await retire();
  await clearModals();
  await sleep(200);
  check((await exists(NOTICE)) && (await evaluate(`document.querySelectorAll('${NOTICE}').length`)) === 1, 'the next such run: one notice again');
  await act({ type: 'save_loadout', program: 0, slot: null, name: 'Mine' });
  await sleep(300);
  check(!(await exists(NOTICE)), 'saved, no longer held: it goes');
} catch (e) {
  check(false, String(e?.stack ?? e));
  await shot('failed').catch(() => {});
}
say(`page errors: ${JSON.stringify(b.errors).slice(0, 600)}`);
writeFileSync(resolve(out, 'log.txt'), log.join('\n') + '\n');
await b.close();
process.exit(failures ? 1 : 0);
