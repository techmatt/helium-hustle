// 204's odd-input round on the saved checkpoints and Set current quest (193-203), against a
// `vite preview` build (HH_URL): Start from mashed, a checkpoint loaded with the autoplayer
// on, a reload mid-scout, Story's act band replaying its scene with Skip intro on. Each step
// checks the page: no console error, where the game is, nothing left running.
//   HH_URL=http://localhost:<port>/ node experiments/results/204_bug_hunt/odd_input.mjs
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('odd');
const OUT = resolve(process.env.HH_OUT ?? 'out/204_bug_hunt/odd');
mkdirSync(OUT, { recursive: true });
const index = JSON.parse(readFileSync(resolve('web/public/checkpoints/index.json'), 'utf8'));
const r3 = index.find((c) => c.named);
const b = await launch({ width: 1280, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const errors = () => b.errors.splice(0);
const state = () =>
  evaluate(`({ quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null, day: Number(document.getElementById('day')?.dataset.day),
    run: document.getElementById('run')?.textContent, notice: document.getElementById('notice')?.textContent ?? '',
    modal: !!document.querySelector('[data-testid="story-modal"]'), scene: !!document.querySelector('[data-testid="scene"]'),
    autoplay: document.getElementById('autoplay')?.dataset.on ?? null, pilot: document.getElementById('accel-status')?.dataset.running ?? null,
    speed: document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null })`);
let shot = 0;
const snap = (name) => capture(b, `${OUT}/${String(++shot).padStart(2, '0')}_${name}.png`);
const settled = async () => {
  await sleep(1500);
  await d.waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the page', 15000);
  await sleep(500);
};
const step = async (name, fn) => {
  try {
    await fn();
  } catch (e) {
    check(false, `${name}: threw ${e.message}`);
    await snap(`${name}_threw`).catch(() => {});
  }
  const errs = errors();
  check(errs.length === 0, `${name}: no console error ${errs.length ? JSON.stringify(errs).slice(0, 400) : ''}`);
};

try {
  await d.load(url);
  await d.readStory();
  await d.cheats();

  // 1. Start from mashed: five clicks in a row, one checkpoint loaded, where it says.
  await step('start_from_mashed', async () => {
    await d.debugMenu();
    await evaluate(`(() => { const b = document.querySelector('.saved-checkpoint[data-checkpoint="${r3.id}"]'); for (let i = 0; i < 5; i++) b.click(); })()`);
    await settled();
    const s = await state();
    await snap('start_from_mashed');
    check(String(s.run).includes(String(r3.run)) && s.day === r3.day, `mashed Start from: run ${r3.run} day ${r3.day} (${s.run}, ${s.day})`);
  });

  // 2. A checkpoint loaded (Set current quest) with the autoplayer on at 10x: it loads,
  // paused, the autoplayer off (it comes back Off after a reload).
  await step('load_with_autoplay_on', async () => {
    await d.readStory();
    await d.click('#autoplay-toggle');
    await d.speed(10);
    await d.autoStory();
    await sleep(1500);
    await d.cheats();
    const c = index.find((x) => x.quest === 'qtrade');
    await d.setValue('#set-quest', c.quest);
    await settled();
    const s = await state();
    await snap('load_with_autoplay_on');
    check(s.quest === c.quest && s.day === c.day, `loaded at ${c.quest} day ${c.day} (${s.quest}, ${s.day})`);
    check(s.autoplay === '0' && s.speed === '0', `autoplayer off and paused after the load (autoplay ${s.autoplay}, speed ${s.speed})`);
  });

  // 3. A reload mid-scout (Set current quest to the chain's last quest): the page comes
  // back answering, nothing shown running, the speeds accepted.
  await step('reload_mid_scout', async () => {
    await d.load(url);
    await d.readStory();
    await d.cheats();
    const q = await evaluate(`[...document.querySelectorAll('#set-quest option')].filter((o) => o.value && !/checkpoint/.test(o.textContent)).at(-1)?.value ?? null`);
    await d.setValue('#set-quest', q);
    await sleep(400);
    const mid = await state();
    check(mid.pilot === '1', `the scout running before the reload (${mid.pilot})`);
    await d.load(url);
    await d.readStory();
    await d.debugMenu();
    const s = await state();
    await snap('reload_mid_scout');
    check(s.pilot === '0', `after the reload nothing shows running (${s.pilot})`);
    await d.speed(3);
    await sleep(1200);
    const t = await state();
    check(t.speed === '3' && t.day > s.day, `the game plays after it (day ${s.day} -> ${t.day}, speed ${t.speed})`);
    await d.speed(0);
  });

  // 4. Set current quest picked twice in a row (a checkpoint quest, then another): one
  // reload, the last pick's quest.
  await step('set_quest_twice', async () => {
    await d.cheats();
    const [a, c] = [index.find((x) => x.quest === 'qfull_load'), index.find((x) => x.quest === 'qa_voice')];
    await evaluate(`(() => { const s = document.getElementById('set-quest'); for (const v of [${JSON.stringify(a.quest)}, ${JSON.stringify(c.quest)}]) { s.value = v; s.dispatchEvent(new Event('change', { bubbles: true })); } })()`);
    await settled();
    await sleep(1500);
    const s = await state();
    await snap('set_quest_twice');
    check(s.quest === c.quest || s.quest === a.quest, `two picks land on one of them (${s.quest} day ${s.day})`);
    if (s.quest !== c.quest) check(false, `the later pick (${c.quest}) wins, as a player expects (got ${s.quest})`);
  });

  // 5. Skip intro on: a new game skips the scene; Story's Act 1 band still replays it.
  await step('story_replays_scene', async () => {
    await d.readStory();
    await d.panel('options');
    await sleep(700);
    if (!(await evaluate(`document.querySelector('[data-testid="skip-intro"]').checked`))) await d.click('[data-testid="skip-intro"]');
    await d.debugMenu();
    await d.click('#new-game');
    await sleep(800);
    const s = await state();
    check(!s.scene && !s.modal, `Skip intro: a new game opens on play (${JSON.stringify(s)})`);
    await d.panel('story');
    const band = await evaluate(`(() => { const b = document.querySelector('[data-panel="story"] [data-testid="act-band"][data-act="1"]'); if (!b) return null; (b.querySelector('button') ?? b).click(); return b.className; })()`);
    await sleep(500);
    const t = await state();
    await snap('story_band');
    check(band !== null && t.scene, `Story's Act 1 band replays the scene (band ${band}, scene ${t.scene})`);
    await d.readStory();
  });
} finally {
  writeFileSync(`${OUT}/results.txt`, results.join('\n') + '\n');
  await b.close();
}
const fails = results.filter((r) => r.startsWith('FAIL'));
console.log(`${results.length - fails.length} pass, ${fails.length} fail`);
process.exit(fails.length ? 1 : 0);
