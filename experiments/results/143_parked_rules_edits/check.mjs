// 143's browser check, against a `vite preview` of web/ (HH_URL): a new game starts at 20
// energy, and the lone Solar Panel's and Data Center's Sell buttons are disabled with the hover
// "Your last Solar Panel can't be sold." (and the Data Center's).
// Run from web/:  HH_URL=http://localhost:<port>/ node ../experiments/results/143_parked_rules_edits/check.mjs <out dir>
import { resolve } from 'node:path';
import { mkdirSync } from 'node:fs';
import { capture, launch, driver, sleep } from '../../../web/scripts/cdp.mjs';

const url = process.env.HH_URL;
const out = resolve(process.argv[2] ?? '.');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(out, 'profiles') });
const d = driver(b, { url });
const ev = b.evaluate;
const results = {};
const sells = () =>
  ev(`(() => Object.fromEntries(['solar_panel', 'data_center'].map((id) => {
    const card = document.querySelector('.card.building[data-id="' + id + '"]');
    return [id, [...(card?.querySelectorAll('button.sell') ?? [])].map((x) => ({ text: x.textContent.trim(), disabled: x.disabled, title: x.title }))];
  })))()`);
try {
  await d.load();
  await d.speed(0);
  results.energy = await ev(`document.querySelector('[data-res="energy"]')?.innerText.replace(/\\s+/g, ' ')`);
  await d.readStory();
  await d.speed(0);
  await d.panel('buildings');
  await sleep(300);
  results.start = await sells();
  await capture(b, `${out}/143_last_solar_panel_unsellable.png`);
  results.errors = b.errors;
} finally {
  console.log(JSON.stringify(results, null, 2));
  b.close();
}
