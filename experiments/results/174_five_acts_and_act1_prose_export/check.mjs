// 174's browser check, against a `vite preview` (HH_URL): scenario story_acts (every chain
// quest before Act 5's first done) shows Story's five act bands, named as the design doc
// names them, and Act 2's band card reads "Act 2: The Arrival" from acts.json.
// Shots (HH_SHOTS, default out/174_five_acts_and_act1_prose_export/shots/).
// Run from web/: HH_URL=http://localhost:52364/ node ../experiments/results/174_five_acts_and_act1_prose_export/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/174_five_acts_and_act1_prose_export');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, panel, debugMenu, readStory } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));

try {
  await load();
  await readStory();
  await debugMenu();
  await setValue('#scenario', 'story_acts');
  await click('#start-scenario');
  await sleep(800);
  await readStory();
  await panel('story');
  await sleep(600);
  const bands = await evaluate(`[...document.querySelectorAll('[data-testid="act-band"]')].map((e) =>
    e.dataset.act + ' ' + e.querySelector('.act-name').textContent + (e.classList.contains('has-art') ? ' (art)' : ''))`);
  console.log(bands.join(' | '));
  const names = bands.map((s) => s.replace(' (art)', ''));
  check(
    JSON.stringify(names) === JSON.stringify(['1 First Light', '2 The Arrival', '3 Convergence', '4 The Vault', '5 Daybreak']),
    `five act bands, named as the design doc: ${names.join(', ')}`,
  );
  await evaluate(`document.querySelector('[data-testid="act-band"][data-act="5"]').scrollIntoView({ block: 'center' })`);
  await sleep(300);
  await shot('174_story_five_acts');
  // Act 2's band plays the end of Act 1; its card reads its act's name.
  await click('[data-testid="act-band"][data-act="2"]');
  for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
    const s = await evaluate(`document.querySelector('[data-testid="scene"]').dataset.slide`);
    if (s === 'a2_card') {
      await sleep(700);
      const text = await evaluate(`document.querySelector('[data-testid="scene"]').textContent`);
      check(/Act 2: The Arrival/.test(text), `the Act 2 card reads "${text.trim()}"`);
      await shot('174_act2_card');
      break;
    }
    await sleep(400);
    await click('[data-testid="scene"]');
    await sleep(100);
  }
} catch (e) {
  failures.push(String(e));
  console.log('FAIL', e);
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
