// 514: a save made on revision 215 loads and plays on, Lasting science complete or not, and the
// Retirement page with much to list. Against a `vite preview`:
//   HH_URL=... node experiments/results/514_retirement_page_pass_and_two_numbers/saves.mjs <a revision 215 mid_act2.json> <out folder>
// (the checkpoint before this item: `git show 6eefe786:web/public/checkpoints/mid_act2.json`).
// "Complete" is that save with the project in the career's `forever` book, as completing it leaves it.
import { mkdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const old = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const out = resolve(process.argv[3] ?? 'out/514_shots');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1920, height: 950, emulate: true, profileRoot: resolve(out, 'profile') });
const d = driver(b, { url: pageUrl('saves'), readyMs: 60000 });
let bad = 0;
const check = (ok, what) => {
  if (!ok) bad++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
};
/** The page reloaded onto the old save, its state changed by `patch`. */
const loadOld = async (patch) => {
  const state = JSON.parse(old.state);
  patch(state);
  const save = { revision: old.rules_revision, configHash: old.config_hash, state: JSON.stringify(state), seed: old.seed, scenario: null, actions: [], speed: 0 };
  await b.evaluate(`(() => { localStorage.setItem('hh.save', ${JSON.stringify(JSON.stringify(save))}); window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' })); window.__stale = true; })()`);
  await b.send('Page.reload');
  for (let i = 0; i < 100; i++) {
    await sleep(200);
    if (await b.evaluate(`!window.__stale && !!window.hhDebug?.view()`).catch(() => false)) break;
  }
  await sleep(500);
  await d.clearModals();
};
const view = (expr) => b.evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const playOn = async () => {
  const day = await view('v.day');
  await d.speed(10);
  await sleep(2500);
  await d.clearModals();
  await d.speed(0);
  return (await view('v.day')) - day;
};
const own = () => view(`v.earth_tech.own_sources.map((x) => x.name + ' ' + x.per_day)`);
const kept = () => b.evaluate(`localStorage.getItem('hh.save.aside')`);

try {
  await d.load();
  await d.autoStory();
  await loadOld(() => {});
  check((await view('v.saga.timeline?.number ?? null')) === 4 && !(await kept()), 'the old save loads, its timeline 4');
  check((await playOn()) > 5, 'and plays on');
  check(!(await own()).some((x) => /Lasting/.test(x)), `not complete: ${await own()}`);
  const cost = await view(`v.projects.find((p) => p.id === 'deep_space_telescope')?.costs.credits ?? null`);
  check(Number(cost) === 20000, `the Telescope asks for ${cost} credits`);
  await d.panel('projects');
  await sleep(300);
  console.log('card:', await b.evaluate(`[...document.querySelectorAll('.card.project')].find((c) => /Deep Space Telescope/.test(c.textContent))?.innerText.replace(/\\s+/g, ' ') ?? null`));

  await loadOld((s) => {
    s.career.forever_projects.completions.starting_science = 1;
    // Telescope half paid at the old price; much for the next base to start with.
    s.career.projects.progress.deep_space_telescope = { credits: '6000.000000' };
    for (const p of ['foundation_grant', 'blueprint_archive', 'lunar_land_grant']) s.career.projects.completions[p] = 1;
    s.career.best_run_credits = '114903.000000';
    s.career.researched = [...new Set([...s.career.researched, 'basic_blueprints', 'advanced_blueprints', 'propellant_synthesis'])].sort();
    Object.assign(s.run.ideology, Object.fromEntries(Object.keys(s.run.ideology).map((k, i) => [k, ['120.000000', '-40.000000', '25.000000'][i % 3]])));
  });
  check(!(await kept()), 'the old save with it complete loads');
  const s0 = Number(await view(`v.resources.find((x) => x.id === 'science').amount`));
  check((await playOn()) > 5, 'and plays on');
  // 2 a day × the save's own +10% Earth Tech growth (Second Wave Broken), as the scientists' 30 reads 33.
  check((await own()).some((x) => Math.abs(Number(/^Lasting research (.*)$/.exec(x)?.[1]) - 2.2) < 1e-5), `complete: ${await own()}`);
  const s1 = Number(await view(`v.resources.find((x) => x.id === 'science').amount`));
  check(s0 === s1, `no science a day from it (${s0}, then ${s1})`);
  await d.writeProgram(0, 'sell cloud compute');
  await d.saveProgram('Opening');
  await d.click('[data-testid^="loadout-menu-"]', 'its menu');
  await d.click('[data-testid^="loadout-startup-"]', 'Startup');
  await d.panel('retirement');
  check(await b.evaluate(`/The program Opening on Program A/.test(document.querySelector('[data-card="mind"]').innerText)`), 'Mind names the startup program');
  for (const [w, h] of [[1280, 720], [1920, 950], [2560, 1300]]) {
    await b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
    await sleep(400);
    for (const theme of ['light', 'dark']) {
      await b.evaluate(`document.documentElement.dataset.theme = '${theme}'`);
      await sleep(150);
      await capture(b, resolve(out, `rich_${w}_${theme}.png`));
    }
  }
  await b.evaluate(`document.querySelector('.col-mid').scrollTop = 9999`);
  await capture(b, resolve(out, 'rich_end.png'));
  await d.panel('earth_lab');
  await sleep(300);
  check(await b.evaluate(`/Lasting research/.test(document.body.innerText)`), 'Earth Tech names Lasting research among the sources');
  check(b.errors.length === 0, `no page errors ${b.errors.join(' | ').slice(0, 300)}`);
} finally {
  b.close();
}
process.exit(bad ? 1 : 0);
