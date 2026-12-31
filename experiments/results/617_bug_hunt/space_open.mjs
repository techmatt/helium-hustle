// 617: the longest frame as Space first opens on a fresh page, with the turning Earth's WebGL and without
// (596 draws the still painting then). Headless Chrome may draw WebGL in software, slower than a player's.
//   HH_URL=http://localhost:<port>/ node experiments/results/617_bug_hunt/space_open.mjs
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, sleep } from '../../../web/scripts/cdp.mjs';

const here = resolve('out/617_bug_hunt/space_open');
mkdirSync(here, { recursive: true });
const b = await launch({ width: 1920, height: 1080, emulate: true, profileRoot: resolve(here, 'profile'), portBase: 9940 });
const d = driver(b, { url: `${process.env.HH_URL}?dev`, settle: 700, readyMs: 60000 });
const { evaluate, send } = b;
let id = null;
for (const gl of [true, false, true, false, true, false]) {
  if (id) await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: id });
  const source = gl ? '0' : `{ const real = HTMLCanvasElement.prototype.getContext; HTMLCanvasElement.prototype.getContext = function (k, ...a) { return k === 'webgl' ? null : real.call(this, k, ...a); }; }`;
  id = (await send('Page.addScriptToEvaluateOnNewDocument', { source })).result?.identifier;
  await d.load();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await sleep(1500);
  await evaluate(`(() => { window.__gap = 0; let t = performance.now(); const f = (n) => { window.__gap = Math.max(window.__gap, n - t); t = n; requestAnimationFrame(f); }; requestAnimationFrame(f); })()`);
  await d.panel('space');
  await sleep(2500);
  console.log(gl ? 'webgl   ' : 'painting', Math.round(await evaluate('window.__gap')), 'ms');
}
await b.close();
