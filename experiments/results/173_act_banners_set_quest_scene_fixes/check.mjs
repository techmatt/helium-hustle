// 173's browser check, against a `vite preview` (HH_URL):
//   1. A new game's Act 1 scene: every slide sits on the opaque backdrop, which stays up
//      from the first slide to the objective modal (a watcher samples every animation
//      frame: a frame showing a slide's fade with no backdrop under it fails).
//   2. Story's Act 1 band plays Act 1's scene; no Scenes row.
//   3. Cheats on, Set current quest -> 2.1: a new career, the skilled player's fast-forward
//      with its progress line, then a playable game at 2.1 (no popup, the clock runs).
//   4. Story's Act 2 band plays the end-of-Act-1 slides, the Act 2 card and 2.1's
//      objective modal, the backdrop up throughout.
// Shots (HH_SHOTS, default out/173_act_banners_set_quest_scene_fixes/shots/): each slide.
// Run from web/: HH_URL=http://localhost:52990/ node ../experiments/results/173_act_banners_set_quest_scene_fixes/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/173_act_banners_set_quest_scene_fixes');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, panel, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const slide = () => evaluate(`document.querySelector('[data-testid="scene"]')?.dataset.slide ?? null`);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const paused = () => evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.getAttribute('aria-pressed') === 'true'`);
const modal = () =>
  evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); if (!m) return null;
    return { quest: m.dataset.quest, kind: m.dataset.kind, task: m.querySelector('.story-task')?.textContent ?? null }; })()`);
const settle = () => sleep(600);
/** Samples every frame: a slide drawn with no opaque backdrop behind it, or the backdrop
 * gone between two slides of one scene, counts as a leak. */
const watch = () =>
  evaluate(`(() => {
    const w = (window.__fade = { frames: 0, leaks: [], gaps: 0, slides: [] });
    let last = null;
    const tick = () => {
      if (!window.__fade || window.__fade !== w) return;
      const s = document.querySelector('[data-testid="scene"]');
      const back = document.querySelector('[data-testid="scene-back"]');
      w.frames++;
      if (s) {
        const bg = back ? getComputedStyle(back).backgroundColor : '';
        if (!back || !s.parentElement || s.parentElement !== back || bg !== 'rgb(7, 6, 10)') w.leaks.push(s.dataset.slide + ':' + bg);
        if (last !== s.dataset.slide) w.slides.push(s.dataset.slide);
        last = s.dataset.slide;
      } else if (last !== null && !document.querySelector('[data-testid="story-modal"]')) {
        // Neither a slide nor the objective modal: the game showed mid-scene.
        w.gaps++;
      } else last = null;
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  })()`);
const watched = () => evaluate(`(() => { const w = window.__fade; window.__fade = null; return w; })()`);
/** Clicks through a scene's slides, a shot of each mid-fade and settled. */
const readSlides = async (tag) => {
  const seen = [];
  for (let i = 0; i < 12 && (await exists('[data-testid="scene"]')); i++) {
    const s = await slide();
    seen.push(s);
    await sleep(250);
    if (i === 1) await shot(`173_${tag}_midfade_${s}`);
    await settle();
    await shot(`173_${tag}_${s}`);
    await click('[data-testid="scene"]');
    await sleep(80);
  }
  return seen;
};

try {
  // 1. A new game's scene, the backdrop up throughout.
  await load();
  await watch();
  const a1 = await readSlides('newgame');
  await settle();
  let w = await watched();
  check(JSON.stringify(a1) === '["a1_card","a1_1","a1_2","a1_3"]', `a new game plays Act 1's slides: ${a1}`);
  check(w.leaks.length === 0 && w.gaps === 0, `every slide on the opaque backdrop, none between (${w.frames} frames; leaks ${w.leaks.slice(0, 4)}; gaps ${w.gaps})`);
  check((await modal())?.quest === 'qpower_boot_sequence', 'then the objective modal');
  await click('[data-testid="story-next"]');
  await settle();

  // 2. Story: Act 1's band plays its scene; the Scenes row is gone.
  await panel('story');
  check(!(await exists('[data-testid="story-scenes"]')), 'no Scenes row');
  check(await exists('[data-testid="act-band"][data-act="1"].plays'), 'the Act 1 band plays');
  await shot('173_story_act1_band');
  await click('[data-testid="act-band"][data-act="1"]');
  await settle();
  check((await slide()) === 'a1_card', `the Act 1 band opens on its card: ${await slide()}`);
  await key('Escape');
  await settle();
  check((await modal())?.quest === 'qpower_boot_sequence', "Esc skips to Act 1's objective modal");
  await click('[data-testid="story-next"]');
  await settle();

  // 3. Set current quest -> 2.1.
  await cheats();
  const options = await evaluate(`[...document.querySelectorAll('#set-quest option')].map((o) => o.value).filter(Boolean)`);
  check(
    options[0] === 'qpower_boot_sequence' && options.at(-1) === 'qepilogue' && options.indexOf('qexperiments_service') === 6,
    `the dropdown lists the main chain in order (${options.length}: ${options.join(' ')})`,
  );
  const t0 = Date.now();
  await setValue('#set-quest', 'qexperiments_service');
  await sleep(300);
  const during = await evaluate(`document.getElementById('accel-status')?.textContent ?? ''`);
  const notice = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
  check(/Set current quest/.test(during + notice), `a progress note while it plays: "${during}" / "${notice}"`);
  await shot('173_set_quest_playing');
  await waitFor(`document.getElementById('accel-status')?.dataset.running === '0' && /Set current quest: (at|.*could not)/.test(document.getElementById('notice')?.textContent ?? '')`, 'the fast-forward', 240000);
  const secs = ((Date.now() - t0) / 1000).toFixed(1);
  const done = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
  console.log(`     notice: ${done} (${secs} s)`);
  check(/at 2\.1/.test(done), `it lands at 2.1: ${done}`);
  check(!(await exists('[data-testid="story-modal"], [data-testid="scene"], [data-testid="summary"]')), 'no popup over it');
  const pin = await evaluate(`document.querySelector('[data-testid="quest-pin"]')?.textContent ?? ''`);
  check(/Experiments as a Service/.test(pin), `the main quest is 2.1: ${pin}`);
  await shot('173_set_quest_done');
  const day0 = await evaluate(`document.getElementById('day')?.textContent`);
  await click('#speeds button[data-speed="1"]');
  await sleep(2500);
  const day1 = await evaluate(`document.getElementById('day')?.textContent`);
  check(day0 !== day1, `playable: the clock runs (${day0} -> ${day1})`);
  await click('#speeds button[data-speed="0"]');
  await settle();

  // 4. The Act 2 band.
  await panel('story');
  check(await exists('[data-testid="act-band"][data-act="1"].plays'), 'the Act 1 band still plays');
  check(await exists('[data-testid="act-band"][data-act="2"].plays'), 'the Act 2 band plays');
  await shot('173_story_act2_band');
  await click('[data-testid="act-band"][data-act="2"]');
  await settle();
  await watch();
  const a2 = await readSlides('act2band');
  await settle();
  w = await watched();
  check(JSON.stringify(a2) === '["a1_end1","a1_end2","a1_end3","a1_end4","a2_card"]', `the end of Act 1, then the Act 2 card: ${a2}`);
  check(w.leaks.length === 0 && w.gaps === 0, `no game UI between slides (${w.frames} frames; leaks ${w.leaks.slice(0, 4)}; gaps ${w.gaps})`);
  const m = await modal();
  check(m?.quest === 'qexperiments_service' && /Experiment Lab/.test(m?.task ?? ''), `then 2.1's objective modal: ${JSON.stringify(m)}`);
  await shot('173_act2band_objective');
  await click('[data-testid="story-next"]');
  await settle();
  check(b.errors.length === 0, `no page errors: ${b.errors.join(' | ')}`);

  // 5. The later acts' scaffolding: 3.1 and the Epilogue, forced past the skilled player.
  for (const [quest, num] of [
    ['qthe_vault', '3.1'],
    ['qepilogue', '4.3'],
  ]) {
    await cheats();
    await setValue('#set-quest', quest);
    await waitFor(`document.getElementById('accel-status')?.dataset.running === '0' && /Set current quest: (at|.*could not)/.test(document.getElementById('notice')?.textContent ?? '')`, `the fast-forward to ${num}`, 240000);
    const n = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
    console.log(`     ${num}: ${n}`);
    check(n.includes(`at ${num}`), `it lands at ${num}`);
    const p = await evaluate(`document.querySelector('[data-testid="quest-pin"]')?.textContent ?? ''`);
    check(p.includes(num), `the main quest is ${num}: ${p}`);
    await panel('story');
    const acts = await evaluate(`[...document.querySelectorAll('[data-testid="act-band"]')].map((x) => x.dataset.act + (x.classList.contains('plays') ? '*' : ''))`);
    console.log(`     bands: ${acts}`);
    await shot(`173_set_quest_${quest}`);
    check(b.errors.length === 0, `no page errors at ${num}: ${b.errors.join(' | ')}`);
  }
} catch (e) {
  failures.push(String(e));
  console.log(`FAIL ${e}`);
  await shot('173_failure').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
