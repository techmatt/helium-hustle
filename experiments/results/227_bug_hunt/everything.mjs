// 227: the debug autopilot's Everything from a new game, its progress line every 10 s until
// it stops (or HH_EVERY_MIN minutes, default 8): where it spends its time, whether it ends.
// Run from web/: HH_URL=http://localhost:54004/ node ../experiments/results/227_bug_hunt/everything.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/227_bug_hunt/everything');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1920, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { load, readStory, cheats } = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const scenario = process.env.HH_EVERY_SCENARIO ?? '';
try {
  await load();
  await readStory();
  if (scenario) {
    await cheats();
    await evaluate(`(() => { const s = document.getElementById('scenario'); s.value = ${JSON.stringify(scenario)}; s.dispatchEvent(new Event('change', { bubbles: true })); document.getElementById('start-scenario').click(); })()`);
    await sleep(1000);
    await readStory();
  }
  console.log('started:', await evaluate(`window.hhDebug.autopilot('end')`));
  const t0 = Date.now();
  while (Date.now() - t0 < Number(process.env.HH_EVERY_MIN ?? 8) * 60000) {
    await sleep(10000);
    const p = await evaluate(`({ running: window.hhDebug.pilot.running, text: window.hhDebug.pilot.text, day: document.getElementById('day')?.textContent, quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null, strip: document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? null })`);
    console.log(`${Math.round((Date.now() - t0) / 1000)} s`, JSON.stringify(p));
    if (!p.running) break;
  }
  await capture(b, resolve(out, 'end.png'));
} finally {
  for (const e of b.errors) console.log(`console: ${e}`);
  b.close();
}
