// 204's round on the debug checkpoints, Skip intro and the live autoplayer's players (193-203),
// against a `vite preview` build (HH_URL). Each step checks the page: no console error, the
// quest, run and day the checkpoint's index promises, the notice not a failure, a shot.
//   HH_URL=http://localhost:<port>/ node experiments/results/204_bug_hunt/probe.mjs
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('probe');
const OUT = resolve(process.env.HH_OUT ?? 'out/204_bug_hunt/probe');
mkdirSync(OUT, { recursive: true });
const index = { checkpoints: JSON.parse(readFileSync(resolve('web/public/checkpoints/index.json'), 'utf8')) };
const b = await launch({ width: 1280, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const errors = () => b.errors.splice(0);
const rawKey = async (k, code, vk) => {
  await b.send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: vk, text: k === 'Enter' ? '\r' : undefined });
  await b.send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk });
  await sleep(150);
};
const state = () =>
  evaluate(`({ quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null,
    day: Number(document.getElementById('day')?.dataset.day), run: document.getElementById('run')?.textContent,
    notice: document.getElementById('notice')?.textContent ?? '', modal: !!document.querySelector('[data-testid="story-modal"]'),
    modalQuest: document.querySelector('[data-testid="story-modal"]')?.dataset.quest ?? null,
    scene: !!document.querySelector('[data-testid="scene"]'), summary: !!document.querySelector('[data-testid="summary"]'),
    speed: document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null })`);
let shot = 0;
const snap = async (name) => capture(b, `${OUT}/${String(++shot).padStart(2, '0')}_${name}.png`);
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
  // 1. A first visit: the harness (cdp.mjs) presets Skip intro off, so the scene plays.
  await step('first_visit', async () => {
    await d.load(url);
    const s = await state();
    check(s.scene, `first visit, Skip intro off (the harness's): the scene (${JSON.stringify(s)})`);
    await snap('first_visit');
    // Real keys: Enter through the slides (0.6 s apart, past the just-moved guard), then
    // Enter on the objective modal reads on (qa: its button lacks the focus after a scene).
    for (let i = 0; i < 10 && (await d.exists('[data-testid="scene"]')); i++) {
      await sleep(600);
      await rawKey('Enter', 'Enter', 13);
    }
    const m0 = await evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); return m ? m.dataset.quest + '/' + m.dataset.kind + '/' + (m.querySelector('.story-text')?.textContent ?? '').slice(0, 20) : null; })()`);
    const focused = await evaluate(`document.activeElement === document.querySelector('[data-testid="story-next"]')`);
    check(m0 !== null, `after the slides by Enter, the objective modal (${m0})`);
    check(focused, `the objective modal's button has the focus after the scene (${await evaluate('document.activeElement?.className')})`);
    await sleep(600);
    await rawKey('Enter', 'Enter', 13);
    const m1 = await evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); return m ? m.dataset.quest + '/' + m.dataset.kind + '/' + (m.querySelector('.story-text')?.textContent ?? '').slice(0, 20) : null; })()`);
    check(m1 !== m0, `Enter on the objective modal reads on (${m0} -> ${m1})`);
    await d.readStory();
  });

  // 2. Skip intro on (the shipped default), then a new game from the debug menu: straight
  // into play, no scene and no intro; it stays on over a reload.
  await step('skip_intro_on', async () => {
    await d.panel('options');
    await sleep(700); // the page-wide guard after a modal's button (row 117-125)
    await d.click('[data-testid="skip-intro"]');
    const on = await evaluate(`document.querySelector('[data-testid="skip-intro"]').checked`);
    check(on === true, 'Skip intro checked');
    await d.debugMenu();
    await d.click('#new-game');
    await sleep(800);
    const s = await state();
    check(!s.scene && !s.modal, `new game, Skip intro on: no scene, no intro (${JSON.stringify(s)})`);
    await snap('skip_intro_on');
    await d.load(url);
    await d.panel('options');
    const still = await evaluate(`document.querySelector('[data-testid="skip-intro"]')?.checked`);
    check(still === true, `Skip intro stays on over a reload (${still})`);
  });

  // 3. Every Act 1 checkpoint through Set current quest: the quest, run and day of its index row.
  await d.load(url);
  await d.readStory();
  await d.cheats();
  for (const c of index.checkpoints.filter((x) => !x.named)) {
    await step(`set_quest_${c.id}`, async () => {
      await d.debugMenu();
      const marked = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === ${JSON.stringify(c.quest)})?.textContent ?? null`);
      check(/checkpoint/.test(marked ?? '') && !/stale/.test(marked ?? ''), `${c.quest}'s option marked checkpoint, not stale: ${marked}`);
      await evaluate('window.__stale = true');
      await d.setValue('#set-quest', c.quest);
      await d.waitFor('!window.__stale', 'the reload', 10000);
      await d.waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the page', 10000);
      await sleep(800);
      const s = await state();
      await snap(`quest_${c.id}`);
      check(s.quest === c.quest, `${c.id}: the current quest is ${c.quest} (${s.quest})`);
      check(s.day === c.day, `${c.id}: day ${c.day} (${s.day})`);
      check(String(s.run).includes(String(c.run)), `${c.id}: run ${c.run} (${s.run})`);
      check(s.speed === '0', `${c.id}: paused (${s.speed})`);
      // What opens on load: a popup for the quest itself is fine; one for an older quest is not.
      check(!s.modal || s.modalQuest === c.quest, `${c.id}: no popup from an earlier quest (${s.modalQuest})`);
      check(!s.scene, `${c.id}: no scene on load`);
      await d.readStory();
      await d.speed(10);
      await sleep(1500);
      await d.readStory();
      const t = await state();
      check(t.day > c.day || t.summary || t.modal, `${c.id}: it plays on (day ${c.day} -> ${t.day})`);
      await d.speed(0);
    });
  }

  // 4. The named checkpoints (Start from): the overrides show on the project's card.
  for (const c of index.checkpoints.filter((x) => x.named)) {
    await step(`start_from_${c.id}`, async () => {
      await d.debugMenu();
      await evaluate('window.__stale = true');
      await d.click(`.saved-checkpoint[data-checkpoint="${c.id}"]`);
      await d.waitFor('!window.__stale', 'the reload', 10000);
      await d.waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the page', 10000);
      await sleep(800);
      const s = await state();
      await snap(`start_${c.id}`);
      check(String(s.run).includes(String(c.run)) && s.day === c.day, `${c.id}: run ${c.run} day ${c.day} (${s.run}, ${s.day})`);
      await d.readStory();
      await d.panel('projects');
      await snap(`start_${c.id}_projects`);
    });
  }

  // 4b. Set current quest to a quest with no checkpoint (Act 2's first): while its scout
  // plays, speeds, the accelerators and Autoplay On are refused; Stop ends it, said so.
  await step('scout_locked', async () => {
    await d.debugMenu();
    // The chain's last quest: its scout plays longest (2.1's ends within 300 ms).
    const q = await evaluate(`[...document.querySelectorAll('#set-quest option')].filter((o) => o.value && !/checkpoint/.test(o.textContent)).at(-1)?.value ?? null`);
    check(!!q, `a quest with no checkpoint to set (${q})`);
    if (!q) return;
    await d.setValue('#set-quest', q);
    await sleep(300);
    const running = await evaluate(`document.getElementById('accel-status')?.dataset.running`);
    check(running === '1', `the scout shows as running (${running})`);
    await evaluate(`document.querySelector('#speeds button[data-speed="10"]').click()`);
    await evaluate(`document.getElementById('accel-milestone')?.click()`);
    await evaluate(`document.getElementById('autoplay-toggle')?.click()`);
    await sleep(300);
    const s = await state();
    const on = await evaluate(`document.getElementById('autoplay')?.dataset.on`);
    check(s.speed === '0' && on === '0', `speed, Next milestone and Autoplay On refused during the scout (speed ${s.speed}, autoplay ${on}, notice ${s.notice})`);
    await snap('scout_locked');
    await d.click('#accel-stop');
    await d.waitFor(`document.getElementById('accel-status')?.dataset.running === '0'`, 'the scout stopped', 10000);
    const n = (await state()).notice;
    check(/stopped/.test(n), `Stop during the scout says so (${n})`);
  });

  // 5. The live autoplayer's players from a fresh game, each with each ideology, 10x for 6 s.
  for (const player of ['casual', 'medium', 'skilled']) {
    for (const ideology of ['none', 'humanist']) {
      await step(`autoplay_${player}_${ideology}`, async () => {
        await d.debugMenu();
        await d.click('#new-game');
        await sleep(600);
        await d.readStory();
        await d.setValue('#autoplay-player', player);
        await d.setValue('#autoplay-ideology', ideology);
        await d.click('#autoplay-toggle');
        await d.speed(10);
        await d.autoStory();
        await sleep(6000);
        const s = await state();
        const owned = await evaluate(`(() => { let n = 0; for (const c of document.querySelectorAll('.card.building')) n += Number(c.dataset.owned || 0); return n; })()`);
        await snap(`autoplay_${player}_${ideology}`);
        check(s.day > 50, `${player}/${ideology}: days played (${s.day})`);
        check(!/fail|error|can't|cannot/i.test(s.notice), `${player}/${ideology}: notice (${s.notice})`);
        await d.panel('buildings');
        const owned2 = await evaluate(`(() => { let n = 0; for (const c of document.querySelectorAll('.card.building')) n += Number(c.dataset.owned || 0); return n; })()`);
        check(owned2 > 0, `${player}/${ideology}: it built something (${owned}/${owned2} copies)`);
        await d.click('#autoplay-toggle');
        await d.speed(0);
        await d.load(url);
      });
    }
  }
} finally {
  writeFileSync(`${OUT}/results.txt`, results.join('\n') + '\n');
  await b.close();
}
const fails = results.filter((r) => r.startsWith('FAIL'));
console.log(`${results.length - fails.length} pass, ${fails.length} fail`);
process.exit(fails.length ? 1 : 0);
