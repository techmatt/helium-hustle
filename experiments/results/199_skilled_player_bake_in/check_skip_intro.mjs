// 199's browser check of Options' Misc section (parked edit P1), against a `vite preview`
// (HH_URL):
//   1. With "Skip intro" off (the browser lanes' default, web/scripts/cdp.mjs), a new game
//      opens on the Act 1 scene.
//   2. Options has a Misc section with the checkbox; ticking it and starting a new career
//      starts straight in play: no scene, no story modal, the first quest current.
// The default with nothing stored (on) is the store's (`DEV_SKIPS` in web/src/store.ts) and
// is not checked here: the browser lanes always store a choice.
// Run from web/: HH_URL=http://localhost:61076/ node ../experiments/results/199_skilled_player_bake_in/check_skip_intro.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/199_skilled_player_bake_in');
const shots = resolve(here, '../../../out/199_skilled_player_bake_in/shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile-skip') });
const { evaluate } = b;
const { exists, click, load, panel } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const clearModals = async () => {
  for (let i = 0; i < 20; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(300);
  }
};
const newCareer = async () => {
  await panel('options');
  await evaluate(`[...document.querySelectorAll('button')].find((x) => /Start a new career/.test(x.textContent)).click()`);
  await sleep(300);
  await evaluate(`[...document.querySelectorAll('.confirm button')].find((x) => /Yes/.test(x.textContent)).click()`);
  await sleep(900);
};

try {
  await load();
  check(await exists('[data-testid="scene"]'), 'switch off: a new game opens on the Act 1 scene');
  await clearModals();
  await panel('options');
  check(await exists('[data-testid="misc"]'), 'Options has a Misc section');
  check(await exists('[data-testid="skip-intro"]'), 'with a Skip intro checkbox');
  check((await evaluate(`document.querySelector('[data-testid="skip-intro"]').checked`)) === false, 'unticked here (the browser lanes store it off)');
  await click('[data-testid="skip-intro"]', 'Skip intro');
  check((await evaluate(`localStorage.getItem('hh-skip-intro')`)) === '1', 'ticking it is remembered');
  await capture(b, resolve(shots, '199_options_misc.png'));
  await newCareer();
  const quest = await evaluate(`document.querySelector('[data-testid="quest"]')?.textContent ?? ''`);
  check(!(await exists('[data-testid="scene"], [data-testid="story-modal"]')), 'switch on: a new career starts with no scene and no modal');
  check(/1\.1/.test(quest), `the first quest is current: ${quest.trim().slice(0, 50)}`);
  await capture(b, resolve(shots, '199_skip_intro_new_game.png'));
  await click('[data-testid="skip-intro"]', 'Skip intro off').catch(async () => {
    await panel('options');
    await click('[data-testid="skip-intro"]', 'Skip intro off');
  });
  await newCareer();
  check(await exists('[data-testid="scene"]'), 'switch off again: the scene plays');
  await clearModals();
  check(b.errors.length === 0, `no page errors${b.errors.length ? `: ${b.errors.join('; ')}` : ''}`);
} catch (e) {
  failures.push(String(e));
  console.log(`FAIL ${e}`);
}
await b.close();
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
