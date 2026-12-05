// 157's browser check against a `vite preview` build (HH_URL): the Ideologies view shows the
// new Nationalist emblem (interceptors) beside the unchanged Humanist and Rationalist ones, in
// both themes, and shoots the cards so the red name and the 2 px edge rule can be judged
// against the darker panel. Shots to SHOTS (default this results folder) and the Drive folder.
//   HH_URL=http://localhost:<port>/ node experiments/results/157_ship_ideology_art_r2/check.mjs
import { copyFileSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const OUT = 'out/157_ship_ideology_art_r2';
const SHOTS = resolve(process.env.SHOTS ?? 'experiments/results/157_ship_ideology_art_r2');
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; shots stay in this folder (CLAUDE.md, Screenshots)
mkdirSync(SHOTS, { recursive: true });
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { waitFor, click, setValue, load, debugMenu, readStory, panel, speed } = d;
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const shot = async (name, clip) => {
  const file = resolve(SHOTS, `157_${name}.png`);
  await capture(b, file, clip ? { clip: { ...clip, scale: 1 } } : {});
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/157_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};

await load(url);
await readStory();
await debugMenu();
await setValue('#scenario', 'everything');
await click('#start-scenario');
await sleep(800);
await readStory();
await speed(0);
await panel('ideologies');
await waitFor(
  `[...document.querySelectorAll('.axis-emblem img')].length === 3 && [...document.querySelectorAll('.axis-emblem img')].every((i) => i.complete && i.naturalWidth > 0)`,
  'the emblems to load',
  5000,
).catch(() => {});
const emblems = await evaluate(
  `[...document.querySelectorAll('[data-testid^="axis-emblem-"]')].map((e) => { const i = e.querySelector('img'); return { axis: e.dataset.testid.replace('axis-emblem-', ''), src: i?.currentSrc ?? null, loaded: !!i && i.complete && i.naturalWidth > 0, nw: i?.naturalWidth, nh: i?.naturalHeight }; })`,
);
console.log('emblems:', JSON.stringify(emblems));
check(
  emblems.length === 3 && emblems.every((e) => e.loaded && e.src.includes(e.axis) && e.nw === 320 && e.nh === 400),
  `each axis shows its 320x400 emblem: ${emblems.map((e) => `${e.axis}=${e.loaded}`).join(', ')}`,
);
// The shipped Nationalist picture is the new one: its top-center pixel is the dark sky, and
// round 1's (the marker) was a light panel. Sampled from the decoded image.
const nat = await evaluate(`(() => {
  const i = document.querySelector('[data-testid="axis-emblem-nationalist"] img');
  const c = document.createElement('canvas'); c.width = 320; c.height = 400;
  const g = c.getContext('2d'); g.drawImage(i, 0, 0);
  const p = (x, y) => [...g.getImageData(x, y, 1, 1).data].slice(0, 3);
  return { top: p(160, 4), plume: p(160, 250) };
})()`);
console.log('nationalist pixels:', JSON.stringify(nat));
check(nat.top.every((v) => v < 60) && nat.plume[0] > 150 && nat.plume[1] < 120, `the Nationalist emblem is the interceptors (dark sky, red plume): ${JSON.stringify(nat)}`);

const cards = async () =>
  evaluate(`(() => { const r = [...document.querySelectorAll('.axis')].map((e) => e.getBoundingClientRect());
    const x = Math.min(...r.map((a) => a.x)) - 8, y = Math.min(...r.map((a) => a.y)) - 8;
    return { x, y, width: Math.max(...r.map((a) => a.right)) - x + 8, height: Math.max(...r.map((a) => a.bottom)) - y + 8 }; })()`);
for (const t of ['light', 'dark']) {
  await evaluate(`document.documentElement.dataset.theme = '${t}'`);
  await sleep(300);
  const style = await evaluate(`(() => { const a = document.querySelector('.axis-tone-nationalist'); const s = getComputedStyle(a.querySelector('.axis-emblem'));
    const n = a.querySelector('.axis-name'); return { edge: s.borderRightColor, edgeW: s.borderRightWidth, card: getComputedStyle(a).borderColor, name: n ? getComputedStyle(n).color : null }; })()`);
  console.log(`${t}:`, JSON.stringify(style));
  await shot(`ideologies_${t}`, await cards());
}

console.log('\n' + results.join('\n'));
await b.close();
process.exit(results.some((r) => r.startsWith('FAIL')) ? 1 : 0);
