// 158's browser check against a `vite preview` build (HH_URL): the done-when path in the
// page. (1) A new game, cheats on, the autoplayer On (skilled, no ideology) at 10x: run 1
// plays forward (quests done, buildings and research bought), the toolbar's popups cleared
// by the script as Matt would. (2) Scenario `everything` twice, Nationalist then Humanist:
// the ideology changes what it funds (this run's ideology scores and project rates). (3)
// Off saves a named checkpoint; Load reloads the page to that spot (tick, day, actions).
// Shots to SHOTS (default this results folder) and the Drive folder.
//   HH_URL=http://localhost:<port>/ node experiments/results/158_live_autoplayer_toolbar/check.mjs
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const OUT = 'out/158_live_autoplayer_toolbar';
const SHOTS = resolve(process.env.SHOTS ?? 'experiments/results/158_live_autoplayer_toolbar');
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; shots stay in this folder (CLAUDE.md, Screenshots)
const PLAY_S = Number(process.env.PLAY_S ?? 60);
mkdirSync(SHOTS, { recursive: true });
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { click, setValue, load, debugMenu, cheats, readStory, autoStory, speed, waitFor } = d;
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const shot = async (name) => {
  const file = resolve(SHOTS, `158_${name}.png`);
  await capture(b, file, {});
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/158_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
/** The saved game now: where it stands and what it has done. */
const saved = () =>
  evaluate(`(() => {
    const s = JSON.parse(localStorage.getItem('hh.save'));
    const g = JSON.parse(s.state);
    const built = Object.values(g.run.buildings ?? {}).reduce((n, h) => n + (h.count ?? h.owned ?? 0), 0);
    return { tick: g.tick, run: g.career.run_number, day: g.run.day, actions: s.actions.length,
      quests: [...(g.career.completed_quests ?? [])], research: [...(g.run.research ?? [])].length,
      built: g.run.stats.buildings_built + (g.career.lifetime?.buildings_built ?? 0), owned: built,
      ideology: g.run.ideology ?? {}, rates: Object.keys(g.run.project_rates ?? {}), state: s.state };
  })()`);
/** Plays `secs` real seconds, clearing a run summary as it comes (popups: autoStory). */
const play = async (secs) => {
  for (const end = Date.now() + secs * 1000; Date.now() < end; ) {
    await sleep(1000);
    await evaluate(`document.querySelector('[data-testid="continue"]')?.click()`);
    // A resumed run plays at 1x: back to 10x.
    await evaluate(`document.querySelector('#speeds button[data-speed="10"]')?.click()`);
  }
};
const toolbar = () => evaluate(`document.getElementById('autoplay')?.dataset.on ?? null`);

try {
  await load(url);
  await readStory();
  await cheats();
  check((await toolbar()) === '0', 'the toolbar shows in the bottom bar with cheats on, Off');
  // (1) Run 1 from a new game.
  await setValue('#autoplay-player', 'skilled');
  await setValue('#autoplay-ideology', 'none');
  const before = await saved();
  await autoStory();
  await click('#autoplay-toggle');
  check((await toolbar()) === '1', 'On');
  await speed(10);
  await play(PLAY_S);
  const after = await saved();
  console.log(`run 1: tick ${before.tick} -> ${after.tick}, actions ${before.actions} -> ${after.actions}, quests ${after.quests.join(' ')}, built ${after.built}, research ${after.research}`);
  check(after.tick > before.tick + 300, `days played at 10x: ${after.tick - before.tick} ticks in ${PLAY_S} s`);
  check(after.quests.length > before.quests.length, `quests advance: ${after.quests.join(', ')}`);
  check(after.built > 3 && after.research > 0, `buildings (${after.built}) and research (${after.research}) bought`);
  await shot('toolbar_on');
  // (3) Off: a named checkpoint, then Load reloads to it.
  // Paused first, so the autosave right after Off is the spot Off left.
  await speed(0);
  await click('#autoplay-toggle');
  await sleep(500);
  const off = await saved();
  const cps = await evaluate(`JSON.parse(localStorage.getItem('hh.checkpoints') ?? '[]').map((c) => ({ name: c.name, tick: JSON.parse(c.save.state).tick, day: JSON.parse(c.save.state).run.day, actions: c.save.actions.length, humanFrom: c.save.humanFrom, state: c.save.state }))`);
  console.log(`checkpoints: ${JSON.stringify(cps.map(({ state, ...c }) => c))}`);
  check(cps.length === 1 && /^autoplay off · Run \d+ day \d+$/.test(cps[0].name), `Off saved a named checkpoint: ${cps[0]?.name}`);
  check(cps[0]?.tick === off.tick && cps[0]?.actions === off.actions && cps[0]?.state === off.state, 'the checkpoint holds the game where Off left it');
  check(cps[0]?.name.endsWith(`Run ${off.run} day ${off.day}`), 'its name says where');
  check((await toolbar()) === '0', 'Off');
  // Play on by hand a while (the game moves past the checkpoint), then load it.
  await speed(10);
  await sleep(3000);
  await play(1);
  const moved = await saved();
  check(moved.tick > off.tick, `the game moved on past the checkpoint (tick ${moved.tick})`);
  await debugMenu();
  await waitFor(`!!document.querySelector('[data-testid="checkpoints"] .checkpoint-load')`, 'the checkpoints list');
  await shot('checkpoints');
  await evaluate('window.__stale = true');
  await click('[data-testid="checkpoints"] .checkpoint-load');
  await waitFor('!window.__stale', 'the reload', 15000);
  await sleep(1500);
  const back = await saved();
  console.log(`loaded: tick ${back.tick} run ${back.run} day ${back.day} actions ${back.actions}`);
  check(back.tick === cps[0].tick && back.actions === cps[0].actions && back.day === cps[0].day, `the checkpoint reloads to that spot (tick ${back.tick}, day ${back.day})`);
  check(back.state === cps[0].state, 'the same state, byte for byte');
  // (2) The ideology changes what it funds: scenario `everything`, each axis for a while.
  const axes = {};
  for (const axis of ['nationalist', 'humanist']) {
    await debugMenu();
    await setValue('#scenario', 'everything');
    await click('#start-scenario');
    await sleep(800);
    await autoStory();
    await cheats();
    await setValue('#autoplay-player', 'medium');
    await setValue('#autoplay-ideology', axis);
    await click('#autoplay-toggle');
    await speed(10);
    await play(Number(process.env.AXIS_S ?? 25));
    const s = await saved();
    axes[axis] = s;
    console.log(`${axis}: tick ${s.tick} ideology ${JSON.stringify(s.ideology)} rates ${s.rates.join(' ')}`);
    if (axis === 'humanist') await shot('humanist');
    await click('#autoplay-toggle');
    await sleep(300);
  }
  const top = (s) => Object.entries(s.ideology).sort((a, b) => Number(b[1]) - Number(a[1]))[0]?.[0];
  check(top(axes.nationalist) === 'nationalist' && top(axes.humanist) === 'humanist', `each axis leads its own scores: ${top(axes.nationalist)}, ${top(axes.humanist)}`);
  check(JSON.stringify(axes.nationalist.rates) !== JSON.stringify(axes.humanist.rates) || top(axes.nationalist) !== top(axes.humanist), `what it funds differs: [${axes.nationalist.rates}] vs [${axes.humanist.rates}]`);
  const errs = b.errors ?? [];
  check(errs.length === 0, `no page errors${errs.length ? `: ${errs.slice(0, 3).join(' | ')}` : ''}`);
} catch (e) {
  check(false, `the check ran through: ${e.message}`);
} finally {
  writeFileSync(resolve(SHOTS, 'check.txt'), results.join('\n') + '\n');
  await b.close();
}
process.exit(results.every((r) => r.startsWith('PASS')) ? 0 : 1);
