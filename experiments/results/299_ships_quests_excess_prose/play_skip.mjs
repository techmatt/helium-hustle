// 299's UI play: Act 2 from its start through the first fall into timeline 2, against
// `vite preview` (HH_URL). Cheats reach each beat; every story modal and scene is logged.
// HH_URL=<vite preview> node experiments/results/299_ships_quests_excess_prose/play_skip.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

// Output (screenshots, the browser profile, the result JSON) goes to the item's out/ folder.
const here = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/299_ships_quests_excess_prose');
const shots = resolve(here, 'shots_skip');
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
  // Feed the Yards stays open: Armada never starts in timeline 1.
  // Timeline 1 falls with Armada unfinished (no fleet of note).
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
  say('popups at the fall:', pages.slice(pf).map((p) => p.quest ?? 'scene').join(', '));
  check('timeline 2 with Feed the Yards (and Armada) unfinished', (await year()) < 2150 && (await quest()) === 'qfeed_the_yards', `year ${await year()} quest ${await quest()}`);
  // Timeline 2: a strong fleet beats wave 1 with Armada unfinished.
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
  check('no popups for skipped Armada or Feed the Yards', !after.includes('qearths_armada') && !after.includes('qfeed_the_yards'));
  check('First Encounter completes as usual', pages.slice(pw).some((p) => p.quest === 'qfirst_encounter' && p.kind === 'payoff'));
  await shot('skip_silenced');
} catch (e) {
  say('ERROR', String(e?.stack ?? e));
  await shot('error');
} finally {
  say('page errors:', JSON.stringify(b.errors ?? []));
  writeFileSync(resolve(here, 'play_skip_result.json'), JSON.stringify({ bars, pages, log }, null, 1));
  b.close();
}
