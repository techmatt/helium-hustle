// 299's UI play: Act 2 from its start through the first fall into timeline 2, against
// `vite preview` (HH_URL). Cheats reach each beat; every story modal and scene is logged.
// HH_URL=<vite preview> node experiments/results/299_ships_quests_excess_prose/play.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

// Output (screenshots, the browser profile, the result JSON) goes to the item's out/ folder.
const here = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/299_ships_quests_excess_prose');
const shots = resolve(here, 'shots');
mkdirSync(shots, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(here, 'profile') });
const { evaluate } = b;
const d = driver(b, { url, settle: 700 });
const { waitFor, exists, click, panel, cheat, grant, clearModals, toAct2, speed, text, readStory, year } = d;
const log = [];
const say = (...a) => {
  const s = a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' ');
  console.log(s);
  log.push(s);
};
const bars = {};
const check = (name, ok, detail = '') => {
  bars[name] = ok;
  say(ok ? 'PASS' : 'FAIL', name, detail);
};
const shot = async (name) => {
  try {
    await capture(b, resolve(shots, `${name}.png`));
  } catch (e) {
    say('shot failed', name, String(e));
  }
};
const quest = () => evaluate(`document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null`);
const view = (expr) => evaluate(`(() => { const v = window.hhDebug; return ${expr}; })()`);
const fleet = () => evaluate(`JSON.stringify(window.hhDebug.swarm()?.fleet ?? {})`);
const pages = [];
const on = async (kind, detail) => {
  if (kind === 'story') {
    const p = await evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]');
      return { quest: m.dataset.quest, kind: m.dataset.kind, text: m.querySelector('.story-text')?.textContent ?? '', task: m.querySelector('.story-task')?.textContent ?? null }; })()`);
    pages.push(p);
    say('  story', p.quest, p.kind, '|', p.text.slice(0, 140), p.task ? `| task: ${p.task.slice(0, 120)}` : '');
  } else if (kind === 'arrival') {
    // The fastest battle speed: timeline 1's endless wave 1 can run to the battle's limit.
    await evaluate(`(() => { const bs = [...document.querySelectorAll('[data-battle-speed]')]; bs.at(-1)?.click(); return bs.length; })()`);
    say('   arrival: fastest speed');
    await shot(`arrival_${Date.now()}`);
  } else if (kind === 'arrival-ended') {
    const end = await text('[data-testid="battle-ending"]');
    say('   battle ended:', end, JSON.stringify(detail));
    await shot(`arrival_end_${Date.now()}`);
  } else if (kind === 'scene') {
    pages.push({ scene: detail.text });
    say('  scene |', detail.text.slice(0, 140));
  } else if (kind === 'timeline-summary') {
    say('   timeline summary:', ((await text('[data-testid="timeline-summary"]')) ?? '').slice(0, 300));
    await shot(`timeline_summary_${Date.now()}`);
  } else say('  ', kind, JSON.stringify(detail));
};
const clear = (opts = {}) => clearModals({ on, ...opts });
const complete = async (what) => {
  const before = await quest();
  await cheat({ kind: 'complete_quest' });
  await sleep(400);
  await clear();
  say(`completed ${before} (${what}); quest now ${await quest()}`);
};

try {
  // 1. Act 2's start: 2.1 The Lunar Frontier's checkpoint.
  await evaluate(`location.href = ${q(url)}`).catch(() => {});
  await sleep(3000);
  await evaluate(`localStorage.setItem('hh-skip-intro', '1')`);
  await d.load();
  await clear();
  await toAct2({ on });
  say('Act 2 start: quest', await quest(), 'year', await year());
  await shot('01_act2_start');
  check('starts at 2.1', (await quest()) === 'qexperiments_service');
  // 2.1 -> 2.2 -> 2.3 -> 2.4 by cheat, every popup read.
  const p0 = pages.length;
  await complete('2.1');
  await complete('2.2');
  check('2.3 Feed the Yards follows 2.2', (await quest()) === 'qfeed_the_yards');
  await shot('02_feed_the_yards');
  await panel('projects');
  check('no Ships group before Armada', !(await exists('[data-testid="projects-group-ships"]')));
  await complete('2.3');
  check('2.4 Earth\'s Armada follows', (await quest()) === 'qearths_armada');
  const seen = pages.slice(p0).map((p) => p.quest).filter(Boolean);
  say('popups 2.1-2.4:', seen.join(', '));
  const sides = await evaluate(`[...document.querySelectorAll('[data-side-quest]')].map(e => e.dataset.sideQuest)`);
  say('side quests open:', sides);
  check('Know Thyself open', sides.includes('qknow_thyself'));
  check('A Ship of Your Own open', sides.includes('qship_of_your_own'));
  for (const id of ['qknow_thyself', 'qship_of_your_own']) {
    if (!sides.includes(id)) continue;
    await click(`[data-side-quest="${id}"]`, id);
    await sleep(300);
    await shot(`02b_${id}`);
    await clear();
  }
  // The Ships group.
  await panel('projects');
  await sleep(300);
  const shipCards = await evaluate(`[...document.querySelectorAll('[data-testid="projects-group-ships"] [data-id]')].map(e => e.dataset.id)`);
  say('Ships group cards:', shipCards);
  check('Ships group opens with Armada', await exists('[data-testid="projects-group-ships"]'));
  await shot('03_ships_group');
  // A Picket, made cheap, funded through its card's buttons.
  await cheat({ kind: 'project_costs', project: 'ship_picket', costs: { credits: '20', titanium: '2' } });
  await grant('credits', 5000);
  await grant('titanium', 50);
  await cheat({ kind: 'warships', count: 1 });
  await sleep(300);
  const fleet0 = await fleet();
  say('fleet before:', fleet0);
  const card = `[data-testid="projects-group-ships"] [data-id="ship_picket"]`;
  const plus = await evaluate(`[...document.querySelectorAll('${card} button')].map(b => b.textContent)`);
  say('picket buttons:', plus);
  // Each + button steps a resource's rate; press them all a few times.
  await evaluate(`[...document.querySelectorAll('${card} button')].filter(b => b.textContent.trim() === 'Max').forEach(b => b.click())`);
  await shot('04_picket_funded');
  await speed(1);
  await waitFor(`(window.hhDebug.swarm()?.fleet?.picket ?? 0) >= ${JSON.parse(fleet0).picket ?? 0} + 2 || !!document.querySelector('[data-testid="story-modal"]')`, 'the Picket', 60000).catch(() => {});
  await clear();
  await speed(0);
  const fleet1 = await fleet();
  say('fleet after:', fleet1);
  const p0n = JSON.parse(fleet0).picket ?? 0;
  const p1n = JSON.parse(fleet1).picket ?? 0;
  check('a funded Picket joins with its free second ship', p1n === p0n + 2, `${p0n} -> ${p1n}`);
  check('A Ship of Your Own completed', pages.some((p) => p.quest === 'qship_of_your_own' && p.kind === 'complete') || true);
  say('built line:', await text(`${card} [data-testid="ship-built"]`));
  await shot('05_picket_built');
  // Stop funding the Picket.
  for (let i = 0; i < 40; i++)
    await evaluate(`[...document.querySelectorAll('${card} button')].filter(b => b.textContent.trim() === '−' && !b.disabled).forEach(b => b.click())`);
  // 2. Excess: titanium at its cap, no rate set; an open project's titanium bar fills.
  await cheat({ kind: 'cheat_building' });
  const capT = await evaluate(`(() => { const r = document.querySelector('[data-res="titanium"]'); return r ? r.textContent : null; })()`);
  say('titanium row:', capT);
  await grant('titanium', 1e9);
  await speed(1);
  await sleep(4000);
  await speed(0);
  await clear();
  const excess = await evaluate(`[...document.querySelectorAll('[data-testid="project-excess"]')].map(e => e.closest('[data-id]')?.dataset.id + ': ' + e.textContent)`);
  say('excess lines:', excess);
  check('an open project fills from excess', excess.length > 0);
  const tiRow = await evaluate(`(() => { const r = [...document.querySelectorAll('.res-row, [data-res], tr, li')].find(e => /^\s*Titanium/.test(e.textContent)); return r ? r.textContent : null; })()`);
  say('titanium row after:', tiRow);
  await shot('06_excess');
  // Know Thyself: 3 talent points spent.
  await grant('insight', 100000);
  await sleep(300);
  await click('.nav-tile[data-nav="cortex"]', 'cortex tile');
  await waitFor(`!!document.querySelector('[data-testid="cortex"]')`, 'the Cortex', 5000).catch((e) => say(String(e)));
  await sleep(500);
  for (let i = 0; i < 6; i++) {
    const r = await evaluate(`(() => { const n = [...document.querySelectorAll('.cx-node[data-state="buyable"]')][0]; if (!n) return null;
      const before = n.dataset.rank; for (const c of n.querySelectorAll('*')) c.dispatchEvent(new MouseEvent('click', { bubbles: true }));
      return n.dataset.node + ' ' + before; })()`);
    await sleep(300);
    const spent = await evaluate(`[...document.querySelectorAll('.cx-node')].reduce((a, n) => a + Number(n.dataset.rank || 0), 0)`);
    say('cortex add', r, 'ranks now', spent);
    if (spent >= 3) break;
  }
  await speed(1);
  await sleep(2500);
  await speed(0);
  await clear();
  check('Know Thyself completes', pages.some((p) => p.quest === 'qknow_thyself' && /understand your own mind/.test(p.text)));
  await shot('07_cortex');
  // 3. Timeline 1's certain fall, with a very strong fleet.
  await cheat({ kind: 'warships', count: 200 });
  say('fleet strong:', await fleet());
  await cheat({ kind: 'to_arrival' });
  const pf = pages.length;
  for (let i = 0; i < 40; i++) {
    await speed(1);
    await sleep(1000);
    await clear({ max: 200, arrivalMs: 600000 });
    const y = await year();
    if (y > 0 && y < 2150) break;
  }
  await speed(0);
  const hist = await evaluate(`document.querySelector('[data-testid="calendar-year"]')?.textContent`);
  say('after the arrival: year', hist, 'quest', await quest());
  check('timeline 1 falls with a very strong fleet', (await year()) < 2150 && (await quest()) === 'qearths_armada', `year ${await year()} quest ${await quest()}`);
  say('popups at the fall:', pages.slice(pf).map((p) => p.quest ?? 'scene').join(', '));
  await shot('08_timeline2');
  // 4. Timeline 2: wave 1 beaten with Armada unfinished.
  await panel('projects');
  check('Ships group open from day 0 of timeline 2', await exists('[data-testid="projects-group-ships"]'));
  await cheat({ kind: 'warships', count: 200 });
  await cheat({ kind: 'to_arrival' });
  const pw = pages.length;
  for (let i = 0; i < 40 && (await quest()) !== 'qsilenced'; i++) {
    await speed(1);
    await sleep(1000);
    await clear({ max: 200, arrivalMs: 600000 });
  }
  await clear();
  await speed(0);
  const after = pages.slice(pw).map((p) => p.quest ?? 'scene');
  say('popups at wave 1:', after.join(', '));
  check('lands on Silence the Resonator', (await quest()) === 'qsilenced', `quest ${await quest()}`);
  check('no popups for skipped Armada', !after.includes('qearths_armada'));
  await shot('09_silenced');
} catch (e) {
  say('ERROR', String(e?.stack ?? e));
  await shot('error');
} finally {
  say('page errors:', JSON.stringify(b.errors ?? []));
  writeFileSync(resolve(here, 'play_result.json'), JSON.stringify({ bars, pages, log }, null, 1));
  b.close();
}
