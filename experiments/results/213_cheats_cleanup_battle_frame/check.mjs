// 213's browser check, against a `vite preview` (HH_URL):
//   1. Cheats on: none of the removed controls (grant, set boredom, complete all research,
//      the autopilot row, jump ahead) show; Set current quest and the Space battle stay;
//      window.hhDebug grants (the scripts' route to those cheats).
//   2. A battle played from Cheats (the Act 2 fleet, seed 1, to the end at 4x): the field
//      canvas's size and Earth's size on it, sampled from the join to the ending, never
//      change (the frame holds; the ships move).
// Shots (HH_SHOTS, default out/213_cheats_cleanup_battle_frame/shots/). Run from web/:
//   HH_URL=http://localhost:55912/ node ../experiments/results/213_cheats_cleanup_battle_frame/check.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/213_cheats_cleanup_battle_frame');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/213_cheats_cleanup_battle_frame/shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, load, cheats, grant } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const clearModals = async () => {
  for (let i = 0; i < 20; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(400);
  }
};
const setNum = (ctl, v) =>
  evaluate(`(() => { const el = document.querySelector('[data-ctl="${ctl}"]'); el.value = ${JSON.stringify(String(v))}; el.dispatchEvent(new Event('change', { bubbles: true })); })()`);
const ending = `!!document.querySelector('[data-testid="battle-ending"]')`;
/** The frame now: the canvas's CSS and backing size, and Earth's drawn radius in canvas
 * pixels (its halo included): scanned from the field's center right, left, up and down,
 * the least of the four (a shot or a burst crossing one scan line lengthens only that one). */
const sample = () =>
  evaluate(`(() => {
    const c = document.querySelector('[data-testid="battle-canvas"]');
    const ctx = c.getContext('2d');
    const cx = Math.floor(c.width / 2), cy = Math.floor(c.height / 2);
    const lit = (x, y) => { const p = ctx.getImageData(x, y, 1, 1).data; return Math.max(p[0], p[2]) > 30; };
    const reach = (dx, dy) => { let r = 0; while (r < cy && lit(cx + dx * r, cy + dy * r)) r++; return r; };
    const r = Math.min(reach(1, 0), reach(-1, 0), reach(0, 1), reach(0, -1));
    return { w: c.clientWidth, h: c.clientHeight, bw: c.width, bh: c.height, earth: r,
      wave: document.querySelector('[data-testid="battle-wave"]')?.textContent ?? '' };
  })()`);

try {
  await load();
  await sleep(500);
  await clearModals();
  await cheats();
  const removed = ['#cheat-grant', '#cheat-amount', '#cheat-resource', '#cheat-boredom', '#cheat-set-boredom', '#cheat-complete-research', '#accel-milestone', '#accel-quest', '#accel-end', '#accel-stop', '#accel-status', '#cheat-days', '#cheat-jump'];
  const left = await evaluate(`${JSON.stringify(removed)}.filter((s) => document.querySelector(s))`);
  check(left.length === 0, `none of the removed controls show (${left.join(', ') || 'none'})`);
  const said = await text('[data-testid="cheats"]');
  check(!/Grant|Set boredom|Complete all research|Autopilot|Next milestone|boost|Jump ahead|cheat building is on/.test(said), 'no removed label or note in the Cheats menu');
  check((await exists('#open-battle')) && (await exists('#set-quest')), 'the Space battle and Set current quest stay');
  const c0 = await evaluate(`Number(document.querySelector('tr.res-row[data-res="credits"]')?.dataset.amount ?? NaN)`);
  await grant('credits', '7');
  const c1 = await evaluate(`Number(document.querySelector('tr.res-row[data-res="credits"]')?.dataset.amount ?? NaN)`);
  check(c1 - c0 >= 7, `window.hhDebug grants (credits ${c0} -> ${c1})`);
  await shot('cheats_menu');

  await click('#open-battle');
  await waitFor(`!!document.querySelector('[data-testid="battle"]')`, 'the battle view', 3000);
  await click('[data-preset="act2"]');
  await setNum('seed', 1);
  await click('[data-testid="buildup-arrival"]');
  await sleep(600);
  await click('[data-testid="buildup-pause"]');
  await sleep(300);
  await click('[data-testid="battle-join"]');
  // From the battle's first drawn frame (the canvas keeps the build-up's picture until then).
  await waitFor(`document.querySelector('[data-testid="battle"]').dataset.phase === 'battle'`, 'the join', 3000);
  await evaluate('new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))');
  const samples = [];
  const t0 = Date.now();
  // The join itself, closely (a grow on joining would show here), then the whole battle.
  for (let i = 0; i < 12; i++) {
    samples.push({ t: Date.now() - t0, ...(await sample()) });
    await sleep(100);
  }
  await shot('battle_start');
  await click('[data-battle-speed="4"]');
  let midShot = false;
  while (!(await evaluate(ending)) && Date.now() - t0 < 240000) {
    const s = await sample();
    samples.push({ t: Date.now() - t0, ...s });
    if (!midShot && /^Wave 3 /.test(s.wave)) {
      await click('[data-battle-speed="1"]');
      await sleep(2500);
      await shot('battle_mid_wave3');
      await click('[data-battle-speed="4"]');
      midShot = true;
    }
    await sleep(500);
  }
  samples.push({ t: Date.now() - t0, ...(await sample()) });
  await click('[data-battle-speed="1"]');
  await sleep(1500);
  await shot('battle_end');
  writeFileSync(resolve(here, 'frame_samples.json'), JSON.stringify(samples, null, 1));
  const sizes = new Set(samples.map((s) => `${s.w}x${s.h}`));
  const earth = samples.map((s) => s.earth);
  const lo = Math.min(...earth), hi = Math.max(...earth);
  check(await evaluate(ending), `the battle played to its end: ${(await text('[data-testid="battle-ending"]'))?.slice(0, 60)}`);
  check(sizes.size === 1, `one canvas size over ${samples.length} samples, ${Math.round((Date.now() - t0) / 1000)} s (${[...sizes].join(', ')})`);
  check(hi - lo <= 1, `Earth's drawn radius holds (${lo} to ${hi} px): the frame doesn't zoom`);
  await key('Escape');
} catch (e) {
  failures.push(String(e));
  console.log('FAIL', e);
} finally {
  if (b.errors?.length) console.log('page errors:', b.errors);
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
