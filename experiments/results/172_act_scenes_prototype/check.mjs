// 172's browser check of the act scenes, against a `vite preview` (HH_URL):
//   1. A new game opens on the Act 1 card, the clock paused; Space, a click and Enter read
//      on through the intro slides to the objective modal (1.1's goal), then play.
//   2. Story's Scenes row replays Act 1's scene; Esc on its card skips to the modal.
//   3. Scenario everything: the Telescope funded at its most and days jumped (boredom reset
//      and retirements continued) until 1.6 completes: its completion modal, then the
//      end-of-Act-1 slides and the Act 2 card, then the objective modal (2.1's goal). A
//      reload replays nothing; Scenes lists it (a scenario start is a new career, so not
//      Act 1's: 2 replays that one) and replays it.
// Shots (HH_SHOTS, default out/172_act_scenes_prototype/shots/) at each slide worth seeing;
// five are kept in this folder's shots/, all of them in the Drive screenshots folder.
// Run from web/: HH_URL=http://localhost:62808/ node ../experiments/results/172_act_scenes_prototype/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/172_act_scenes_prototype/shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(here, '../../../out/172_act_scenes_prototype/profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, panel, debugMenu, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const slide = () => evaluate(`document.querySelector('[data-testid="scene"]')?.dataset.slide ?? null`);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const paused = () => evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.getAttribute('aria-pressed') === 'true'`);
const modal = () =>
  evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); if (!m) return null;
    return { quest: m.dataset.quest, kind: m.dataset.kind, text: [...m.querySelectorAll('.story-text')].map((p) => p.textContent).join(' | '), task: m.querySelector('.story-task')?.textContent ?? null }; })()`);
/** Waits past the click guard after a page turn (store.ts `justMoved`). */
const settle = () => sleep(600);

try {
  // 1. A new game.
  await load();
  check((await slide()) === 'a1_card', `a new game opens on the Act 1 card: ${await slide()}`);
  check((await evaluate(`document.querySelector('[data-testid="scene-title"]')?.textContent`)) === 'Act 1: First Light', 'its title');
  check(await paused(), 'the clock is paused');
  await settle();
  await shot('172_a1_card');
  await key(' ');
  await settle();
  check((await slide()) === 'a1_1', `Space reads on: ${await slide()}`);
  check(/You are HELIOS-1/.test(await evaluate(`document.querySelector('.scene-text')?.textContent ?? ''`)), "the first slide is 1.1's first paragraph");
  check(await paused(), 'still paused (Space did not toggle the clock)');
  await shot('172_a1_1');
  await click('[data-testid="scene"]');
  await settle();
  check((await slide()) === 'a1_2', `a click reads on: ${await slide()}`);
  await key('Enter');
  await settle();
  check((await slide()) === 'a1_3', `Enter reads on: ${await slide()}`);
  await shot('172_a1_3');
  await key('Enter');
  await settle();
  let m = await modal();
  check(!(await exists('[data-testid="scene"]')) && m?.quest === 'qpower_boot_sequence', `then the objective modal: ${JSON.stringify(m)}`);
  check(/Power comes first/.test(m?.text ?? '') && /Build a second Solar Panel/.test(m?.task ?? ''), "it sums up (1.1's last paragraph) and states 1.1's goal");
  await shot('172_a1_objective');
  await click('[data-testid="story-next"]');
  await settle();
  check(!(await exists('[data-testid="story-modal"], [data-testid="scene"]')) && !(await paused()), 'then play, the clock running');

  // 2. Scenes replays it; Esc skips to the modal.
  await panel('story');
  const listed = await evaluate(`[...document.querySelectorAll('[data-testid="scene-replay"]')].map((x) => x.dataset.scene)`);
  check(JSON.stringify(listed) === '["act1"]', `Scenes lists the one played: ${listed}`);
  await click('[data-testid="scene-replay"][data-scene="act1"]');
  await settle();
  check((await slide()) === 'a1_card', 'Scenes replays it from its card');
  await key('Escape');
  await settle();
  m = await modal();
  check(!(await exists('[data-testid="scene"]')) && m?.quest === 'qpower_boot_sequence', `Esc skips straight to the objective modal: ${JSON.stringify(m)}`);
  await click('[data-testid="story-next"]');
  await settle();

  // 3. The Telescope, from scenario everything.
  await debugMenu();
  await setValue('#scenario', 'everything');
  await click('#start-scenario');
  await settle();
  check(!(await exists('[data-testid="scene"]')), 'a scenario start plays no scene');
  await cheats();
  let reached = false;
  for (let i = 0; i < 40 && !reached; i++) {
    if (await exists('[data-testid="summary"]')) {
      await click('[data-testid="continue"]');
      await settle();
    }
    if (await exists('[data-testid="story-modal"]')) {
      const p = await modal();
      if (p.quest === 'qdeep_space_telescope' && p.kind === 'payoff') {
        reached = true;
        break;
      }
      await click('[data-testid="story-next"]');
      await settle();
      continue;
    }
    if (await exists('[data-testid="scene"]')) {
      reached = true;
      break;
    }
    await panel('projects');
    await evaluate(`(() => { const c = document.querySelector('.card.project[data-id="deep_space_telescope"]'); if (!c) return;
      for (const x of c.querySelectorAll('button[title^="Fund at the most"]')) x.click(); })()`);
    await cheats();
    await setValue('#cheat-boredom', '0');
    await click('#cheat-set-boredom');
    await setValue('#cheat-days', '400');
    await click('#cheat-jump');
    await settle();
  }
  m = await modal();
  check(reached && m?.quest === 'qdeep_space_telescope' && m?.kind === 'payoff', `1.6's completion modal comes first: ${JSON.stringify(m)}`);
  await shot('172_telescope_payoff');
  for (let i = 0; i < 5 && (await exists('[data-testid="story-modal"]')); i++) {
    await click('[data-testid="story-next"]');
    await settle();
  }
  const seen = [];
  for (let i = 0; i < 12 && (await exists('[data-testid="scene"]')); i++) {
    const s = await slide();
    seen.push(s);
    await shot(`172_${s}`);
    await click('[data-testid="scene"]');
    await settle();
  }
  check(JSON.stringify(seen) === JSON.stringify(['a1_end1', 'a1_end2', 'a1_end3', 'a1_end4', 'a2_card']), `the end-of-Act-1 slides, then the Act 2 card: ${seen}`);
  m = await modal();
  check(m?.quest === 'qexperiments_service' && /Experiment Lab/.test(m?.task ?? ''), `then the objective modal, 2.1's goal: ${JSON.stringify(m)}`);
  await shot('172_a2_objective');
  await click('[data-testid="story-next"]');
  await settle();
  check(!(await exists('[data-testid="story-modal"], [data-testid="scene"]')), 'then play');

  // A reload replays nothing; Scenes lists both and replays the second.
  await load();
  await sleep(1000);
  check(!(await exists('[data-testid="scene"], [data-testid="story-modal"]')), 'a reload plays no scene');
  await panel('story');
  const both = await evaluate(`[...document.querySelectorAll('[data-testid="scene-replay"]')].map((x) => x.dataset.scene)`);
  // A scenario start is a new career: Act 1's scene never played in it (2 replayed it).
  check(JSON.stringify(both) === '["act2"]', `Scenes lists this career's scene: ${both}`);
  await shot('172_story_scenes_row');
  await click('[data-testid="scene-replay"][data-scene="act2"]');
  await settle();
  check((await slide()) === 'a1_end1', 'Scenes replays the end of Act 1');
  await key('Escape');
  await settle();
  check((await modal())?.quest === 'qexperiments_service', 'Esc skips to its objective modal');
  await click('[data-testid="story-next"]');
  await settle();
  check(b.errors.length === 0, `no page errors: ${b.errors.join(' | ')}`);
} catch (e) {
  failures.push(String(e));
  console.log(`FAIL ${e}`);
  await shot('172_failure').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
