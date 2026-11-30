// 175's browser check, against a `vite preview` (HH_URL):
//   1. Cheats on, Set current quest -> 2.1 (the skilled player through 1.6, the telescope).
//   2. Story: 1.6's Replay its story ends on its completion, whose payoff is the one paragraph
//      (content/events.json), with no darkness or void in it.
//   3. Story's Act 2 band plays a1_end1 to a1_end4 with content/scenes.json's text, each on
//      its own panel (the shipped first candidates of scene_panels_r2), then the Act 2 card
//      and 2.1's objective modal with the new story.
// Shots (HH_SHOTS, default out/175_act1_ending_transits_and_panels/shots/): the completion
// and each slide.
// Run from web/: HH_URL=http://localhost:50769/ node ../experiments/results/175_act1_ending_transits_and_panels/check.mjs
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, '../../..');
const url = pageUrl('check');
const out = resolve(repo, 'out/175_act1_ending_transits_and_panels');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const events = JSON.parse(readFileSync(resolve(repo, 'content/events.json'), 'utf8'));
const scenes = JSON.parse(readFileSync(resolve(repo, 'content/scenes.json'), 'utf8'));
const payoff = events.find((e) => e.id === 'qdeep_space_telescope').payoff;
const slideText = Object.fromEntries(scenes.find((s) => s.id === 'act2').slides.map((s) => [s.id, s.text ?? null]));

const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, panel, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const norm = (s) => (s ?? '').replace(/\s+/g, ' ').trim();
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const modal = () =>
  evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); if (!m) return null;
    return { quest: m.dataset.quest, kind: m.dataset.kind, text: m.textContent }; })()`);
const settle = () => sleep(700);

try {
  // A new game opens on Act 1's scene: skip it and close its objective modal.
  await load();
  await settle();
  await key('Escape');
  await settle();
  if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
  await settle();

  // 1. Set current quest -> 2.1.
  await cheats();
  await setValue('#set-quest', 'qexperiments_service');
  await waitFor(`document.getElementById('accel-status')?.dataset.running === '0' && /Set current quest: (at|.*could not)/.test(document.getElementById('notice')?.textContent ?? '')`, 'the fast-forward', 240000);
  const done = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
  check(/at 2\.1/.test(done), `Set current quest lands at 2.1: ${done}`);

  // 2. 1.6's replay: its intro, then its completion with the one-paragraph payoff.
  await panel('story');
  await settle();
  const beat = '[data-beat="qdeep_space_telescope"]';
  check(await exists(beat), '1.6 is a finished beat in Story');
  await click(`${beat} [data-testid="story-beat-toggle"]`);
  await settle();
  await click(`${beat} [data-testid="story-replay"]`);
  await settle();
  let completion = null;
  for (let i = 0; i < 10; i++) {
    const m = await modal();
    if (!m) break;
    if (m.kind === 'payoff') {
      completion = m;
      break;
    }
    await click('[data-testid="story-next"]');
    await settle();
  }
  check(completion?.quest === 'qdeep_space_telescope', `the replay reaches 1.6's completion: ${JSON.stringify(completion?.kind)}`);
  const text = norm(completion?.text);
  check(text.includes(norm(payoff)), 'its payoff is the new paragraph');
  check(!/dark|void|spreading/i.test(text), `no darkness in it: "${text.slice(0, 220)}"`);
  await shot('175_telescope_completion');
  // Its last page: closing it ends the replay.
  for (let i = 0; i < 4 && (await exists('[data-testid="story-next"]')); i++) {
    await click('[data-testid="story-next"]');
    await settle();
  }

  // 3. The Act 2 band: the end of Act 1, the Act 2 card, 2.1's objective.
  await click('[data-testid="act-band"][data-act="2"]');
  await settle();
  const seen = [];
  for (let i = 0; i < 8 && (await exists('[data-testid="scene"]')); i++) {
    await settle();
    const s = await evaluate(`(() => { const e = document.querySelector('[data-testid="scene"]');
      const img = e.querySelector('img.scene-art')?.getAttribute('src') ?? null;
      return { id: e.dataset.slide, text: e.textContent, img }; })()`);
    seen.push(s.id);
    if (slideText[s.id]) check(norm(s.text).includes(norm(slideText[s.id])), `${s.id} shows its new text`);
    check(new RegExp(s.id).test(s.img ?? ''), `${s.id} shows its own panel: ${s.img}`);
    await shot(`175_${s.id}`);
    await click('[data-testid="scene"]');
    await sleep(100);
  }
  check(JSON.stringify(seen) === '["a1_end1","a1_end2","a1_end3","a1_end4","a2_card"]', `the slides in order: ${seen}`);
  await settle();
  const m = await modal();
  check(m?.quest === 'qexperiments_service' && /faint dips/.test(m?.text ?? ''), "then 2.1's objective modal with its new story");
  await shot('175_act2_objective');
  check(b.errors.length === 0, `no page errors: ${b.errors.join(' | ')}`);
} catch (e) {
  failures.push(String(e));
  console.log('FAIL', e);
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
