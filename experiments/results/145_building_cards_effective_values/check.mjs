// 145's browser check, against a `vite preview` of web/ (HH_URL), at 1440x900:
//   1. A fresh run 1 with Basic Blueprints bought: the Regolith Excavator card's lines,
//      before Regolith Processing (+2 Regolith/day, no ▲, no hover math).
//   2. Every research done (the cheat, Regolith Processing among it): the same card reads
//      +3 with the ▲ and its hover breaks it down; the Smelter's regolith upkeep is unchanged.
//   3. Two Excavators bought: the price's hover shows the per-copy scaling.
// Run from web/:  HH_URL=http://localhost:<port>/ node ../experiments/results/145_building_cards_effective_values/check.mjs <out dir>
import { resolve } from 'node:path';
import { mkdirSync, writeFileSync } from 'node:fs';
import { capture, launch, driver, sleep } from '../../../web/scripts/cdp.mjs';

const url = process.env.HH_URL;
const out = resolve(process.argv[2] ?? '.');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1440, height: 900, emulate: true, profileRoot: resolve(out, 'profiles') });
const d = driver(b, { url });
const ev = b.evaluate;
const results = {};
const card = (id) =>
  ev(`(() => {
    const c = document.querySelector('[data-panel="buildings"] .card.building[data-id="${id}"]');
    if (!c) return null;
    return {
      lines: [...c.querySelectorAll('.effects .flow')].map((l) => ({
        line: l.dataset.line,
        text: l.innerText.trim(),
        marked: !!l.querySelector('.mod-mark'),
        title: l.getAttribute('title'),
      })),
      cost: [...c.querySelectorAll('.cost-item')].map((i) => ({ res: i.dataset.res, text: i.innerText.trim(), title: i.getAttribute('title') })),
    };
  })()`);
const research = async (id) => {
  await d.panel('research');
  await d.click(`[data-testid="research-${id}"]`, id);
  await sleep(300);
};
const shot = async (id, file) => {
  await ev(`document.querySelector('.card.building[data-id="${id}"]').scrollIntoView({ block: 'center' })`);
  await sleep(200);
  await capture(b, `${out}/${file}`);
};
try {
  await d.load();
  await d.readStory();
  await d.speed(0);
  await d.cheats();
  await d.grant('science', 500);
  await d.grant('credits', 5000);
  await d.grant('titanium', 100);
  await d.panel('buildings');
  if ((await d.buildings()).solar_panel.owned < 2) await d.click('[data-testid="buy-solar_panel"]', 'buy solar panel');
  await d.autoStory();
  await d.speed(1);
  await d.waitFor(`!!document.querySelector('.nav-tile[data-nav="research"]')`, 'research nav', 20000);
  await d.speed(0);
  await sleep(500);
  await d.cheats();
  await d.grant('science', 500);
  await research('basic_blueprints');
  await d.panel('buildings');
  await sleep(300);
  results.before = { excavator: await card('excavator'), smelter: await card('smelter') };
  await shot('excavator', '145_excavator_before.png');

  await d.cheats();
  await d.click('#cheat-complete-research', 'complete research');
  await d.panel('buildings');
  await sleep(300);
  results.after = { excavator: await card('excavator'), smelter: await card('smelter') };
  await shot('excavator', '145_excavator_after.png');

  await d.cheats();
  await d.grant('credits', 5000);
  await d.panel('buildings');
  for (let i = 0; i < 2; i++) {
    await d.click('[data-testid="buy-excavator"]', 'buy excavator');
    await sleep(250);
  }
  results.bought = await card('excavator');
  results.errors = b.errors;
} finally {
  writeFileSync(`${out}/results.json`, JSON.stringify(results, null, 2));
  console.log(JSON.stringify(results, null, 2));
  await b.close();
}
