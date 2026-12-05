// 160's browser check against a `vite preview` build (HH_URL): the done-when path. From
// scenario `everything` (cheats on), the save is given 1 speculator fund at 1,000 pressure
// (155's patch), then reloaded: the Speculators card and the left column's tracker show the
// shipped portrait (no placeholder) and the speculators' gold (name, Active status, pressure
// fill, tracker count), in the dark theme and then the light one. Shots to this folder and
// the Drive folder.
//   HH_URL=http://localhost:<port>/ node experiments/results/160_ship_speculator_art_and_palette/check.mjs
import { copyFileSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const OUT = 'out/160_ship_speculator_art_and_palette';
const SHOTS = resolve('experiments/results/160_ship_speculator_art_and_palette');
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; shots stay in this folder (CLAUDE.md, Screenshots)
mkdirSync(SHOTS, { recursive: true });
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { click, setValue, load, debugMenu, readStory, autoStory, speed, exists } = d;
let fails = 0;
const check = (ok, what) => {
  if (!ok) fails++;
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const shot = async (name, clip) => {
  const file = resolve(SHOTS, `160_${name}.png`);
  await capture(b, file, clip ? { clip: { ...clip, scale: 1 } } : {});
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/160_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
const rect = (sel) => evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)})?.getBoundingClientRect(); return r ? { x: r.x, y: r.y, width: r.width, height: r.height } : null; })()`);
const color = (sel, prop = 'color') => evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); return e ? getComputedStyle(e)[${JSON.stringify(prop)}] : null; })()`);
const CARD = '[data-testid="adversary-speculators"]';
const ROW = '[data-testid="adversary-tracker"] [data-adversary="speculators"]';
// The --adv-speculators text token per theme, as computed rgb.
const GOLD = { dark: 'rgb(242, 193, 78)', light: 'rgb(138, 98, 0)' };

try {
  await load(url);
  await readStory();
  await debugMenu();
  await setValue('#scenario', 'everything');
  await click('#start-scenario');
  await sleep(800);
  await autoStory();
  await speed(0);
  await sleep(600);
  const patched = await evaluate(`(() => {
    const save = JSON.parse(localStorage.getItem('hh.save'));
    const st = JSON.parse(save.state);
    st.career.adversaries = { speculators: { pressure: '1000', count: 1 } };
    save.state = JSON.stringify(st);
    localStorage.setItem('hh.save', JSON.stringify(save));
    window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }));
    return JSON.parse(JSON.parse(localStorage.getItem('hh.save')).state).career.adversaries.speculators.count === 1;
  })()`);
  check(patched, 'the save took the patch');
  await load(url);
  await autoStory();
  await speed(0);
  await sleep(600);
  await click(ROW);
  await sleep(400);
  for (const theme of ['dark', 'light']) {
    await evaluate(`document.documentElement.dataset.theme = ${JSON.stringify(theme)}`);
    await sleep(300);
    const img = await evaluate(`document.querySelector('${CARD} .adv-art img')?.getAttribute('src') ?? null`);
    check(!!img && /speculators/.test(img) && !(await exists(`${CARD} [data-placeholder]`)), `${theme}: the card shows the portrait: ${img}`);
    const rowImg = await evaluate(`document.querySelector('${ROW} .adv-row-icon img')?.getAttribute('src') ?? null`);
    check(!!rowImg && /speculators/.test(rowImg), `${theme}: the tracker shows the portrait: ${rowImg}`);
    const name = await color(`${CARD} .adv-name`);
    const status = await color(`${CARD} .adv-status.adv-active`);
    const count = await color(`${ROW} .adv-row-count`);
    check(name === GOLD[theme] && status === GOLD[theme] && count === GOLD[theme], `${theme}: name, Active status and tracker count in --adv-speculators: ${name}, ${status}, ${count}`);
    const fill = await color(`${CARD} .adv-pressure .bar .fill`, 'backgroundColor');
    check(!!fill && fill !== 'rgba(0, 0, 0, 0)', `${theme}: the pressure fill takes the gold mix: ${fill}`);
    const c = await rect(CARD);
    await shot(`card_${theme}`, c && { x: c.x - 8, y: c.y - 8, width: c.width + 16, height: c.height + 16 });
    await evaluate(`document.querySelector('[data-testid="adversary-tracker"]')?.scrollIntoView({ block: 'center' })`);
    await sleep(200);
    const t = await rect('[data-testid="adversary-tracker"]');
    console.log(`tracker at ${JSON.stringify(t)}`);
    await shot(`tracker_${theme}`, t && { x: t.x - 8, y: t.y - 8, width: t.width + 16, height: t.height + 16 });
  }
} finally {
  await b.close();
}
console.log(fails ? `${fails} failed` : 'all passed');
process.exit(fails ? 1 : 0);
