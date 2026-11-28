// 144's browser check, against a `vite preview` of web/ (HH_URL), at 1920x1080:
//   1. A fresh run 1 with Basic Blueprints bought (Data Center, Solar Panel, Storage Depot,
//      Regolith Excavator, Smelter, and the Launch Pad that comes with them): the rows.
//   2. The same at 1440 and 1000 px wide: narrower windows split sooner.
//   3. Every research done (the cheat; Battery, Refinery, Fabricator, Research Lab, Ice
//      Extractor, Electrolysis, Recreation Dome...): Capacity overflows Core's row and splits
//      off, fading in.
//   4. A Battery built, then sold: the rows stay put. A shared header folds every section
//      under it, and the fold holds while a resize re-packs the rows.
// Run from web/:  HH_URL=http://localhost:<port>/ node ../experiments/results/144_buildings_section_packing/check.mjs <out dir>
import { resolve } from 'node:path';
import { mkdirSync, writeFileSync } from 'node:fs';
import { capture, launch, driver, sleep } from '../../../web/scripts/cdp.mjs';

const url = process.env.HH_URL;
const out = resolve(process.argv[2] ?? '.');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1920, height: 1080, emulate: true, profileRoot: resolve(out, 'profiles') });
const d = driver(b, { url });
const ev = b.evaluate;
const results = {};
const width = async (w, h = 1080) => {
  await b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
  await sleep(400);
};
const rows = () =>
  ev(`[...document.querySelectorAll('[data-panel="buildings"] .building-row')].map((r) => ({
    header: r.querySelector('.fold-head').innerText.replace(/^[▼▶]\\s*/, '').trim(),
    cards: [...r.querySelectorAll('.card.building')].map((c) => c.dataset.id),
    fading: r.classList.contains('row-in'),
    headPx: Math.round(r.querySelector('.fold-head').getBoundingClientRect().height),
    cardPx: [...r.querySelectorAll('.card.building')].map((c) => Math.round(c.getBoundingClientRect().height)),
  }))`);
const research = async (id) => {
  await d.panel('research');
  await d.click(`[data-testid="research-${id}"]`, id);
  await sleep(300);
};
try {
  await d.load();
  await d.readStory();
  await d.speed(0);
  await d.cheats();
  await d.grant('science', 500);
  await d.grant('credits', 5000);
  await d.grant('titanium', 100);
  await d.grant('circuits', 50);
  // A second Solar Panel completes 1.1, which opens Research.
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
  results.early1920 = await rows();
  await capture(b, `${out}/144_early_1920.png`);
  await width(1440, 900);
  results.early1440 = await rows();
  await capture(b, `${out}/144_early_1440.png`);
  await width(1000, 900);
  results.early1000 = await rows();
  await width(1920);
  results.back1920 = await rows();

  // Every research done (the cheat): Advanced Blueprints and the rest unlock their buildings.
  await d.cheats();
  await d.click('#cheat-complete-research', 'complete research');
  await d.panel('buildings');
  // Read straight after the unlock: the split-off row is still fading in.
  results.advanced = await rows();
  await sleep(600);
  await capture(b, `${out}/144_advanced_1920.png`);

  await d.click('[data-testid="buy-battery"]', 'buy battery');
  await sleep(300);
  results.batteryOwned = (await d.buildings()).battery?.owned;
  await d.click('[data-id="battery"] .sell', 'sell battery');
  await sleep(700);
  results.afterSell = await rows();
  results.batteryAfter = (await d.buildings()).battery?.owned;

  // Fold the shared row's header: every section under it folds.
  const shared = results.afterSell.findIndex((r) => r.header.includes('·'));
  await ev(`document.querySelectorAll('[data-panel="buildings"] .building-row')[${shared}].querySelector('.fold-head').click()`);
  await sleep(200);
  results.folded = await ev(`(() => { const r = document.querySelectorAll('[data-panel="buildings"] .building-row')[${shared}]; return { header: r.querySelector('.fold-head').innerText.trim(), cards: r.querySelectorAll('.card.building').length }; })()`);
  // The fold holds while the rows re-pack: narrower (Trade and Science split), then back.
  await width(1000, 900);
  results.foldedNarrow = (await rows()).map((r) => [r.header, r.cards.length]);
  await width(1920);
  results.foldedBack = (await rows()).map((r) => [r.header, r.cards.length]);
  results.errors = b.errors;
} finally {
  writeFileSync(`${out}/results.json`, JSON.stringify(results, null, 2));
  console.log(JSON.stringify(results, null, 2));
  await b.close();
}
