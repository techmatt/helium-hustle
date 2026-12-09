// 304's browser check of Act 2's wired pictures, against a `vite preview` (HH_URL).
// From 2.1's saved checkpoint (The Lunar Frontier), cheats on, each main quest of Act 2 in turn:
//   foot:    the right panel's foot shows the active quest's picture, loaded;
//   thumb:   Story's active beat shows it as its thumbnail, and every finished Act 2 beat its own;
//   popups:  Complete quest; every story popup cleared on the way records its picture
//            (each quest's payoff, the next one's intro). First Encounter starts only at
//            Earth's fall after Armada: the To arrival cheat, then 1x until the battle shows.
// The side quests' popups: each open one clicked in the right column (its intro).
// Then the side quests' Story thumbnails (shown once done): the save is patched (on a
// same-origin static file, so the game's own pagehide save can't overwrite it) to mark Know
// Thyself and A Ship of Your Own done. Last, Story's Act 2 and Act 3 bands replay their scenes:
// a1_retire and a2_end2 show their own paintings, a2_wake still a1_3's.
// Shots go to out/304_wire_act2_pictures/shots. Run from web/:
//   HH_URL=http://localhost:57346/ node ../experiments/results/304_wire_act2_pictures/check.mjs
import { mkdirSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check304');
const out = resolve(here, '../../../out/304_wire_act2_pictures');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const events = JSON.parse(readFileSync(resolve(here, '../../../content/events.json'), 'utf8'));
const pictureOf = Object.fromEntries(events.map((e) => [e.id, e.picture ?? null]));
const MAIN = ['qexperiments_service', 'qartificial_cognition', 'qfeed_the_yards', 'qearths_armada', 'qfirst_encounter', 'qsilenced'];
const SIDE = ['qknow_thyself', 'qship_of_your_own'];
const WANT = { qexperiments_service: 'sent', qartificial_cognition: 'study', qfeed_the_yards: 'unload', qearths_armada: 'wake', qfirst_encounter: 'clash', qsilenced: 'listening', qknow_thyself: 'cortex', qship_of_your_own: 'gantry' };

const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url, settle: 700 });
const { waitFor, exists, click, load, cheats, panel, toAct2, clearModals, cheat } = d;
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
for (const [id, stem] of Object.entries(WANT)) check(`${id} content picture`, pictureOf[id] === stem, String(pictureOf[id]));

const loaded = (sel) => `(() => { const i = document.querySelector(${JSON.stringify(sel)}); return !!i && i.complete && i.naturalWidth > 0; })()`;
const pic = (sel) => evaluate(`(() => { const i = document.querySelector(${JSON.stringify(sel)}); return i ? { stem: i.dataset.picture, w: i.naturalWidth } : null; })()`);

/** quest -> the pictures its popups showed (stem, or 'none'). */
const popups = {};
const shotPopups = new Set();
const onModal = async (kind, detail) => {
  if (kind !== 'story') return;
  const sel = '[data-testid="story-modal"] [data-testid="quest-pic-modal"]';
  await waitFor(loaded(sel), 'the popup picture', 3000).catch(() => {});
  const p = await pic(sel);
  (popups[detail.quest] ??= new Set()).add(p && p.w > 0 ? p.stem : 'none');
  if (WANT[detail.quest] && !shotPopups.has(detail.quest)) {
    shotPopups.add(detail.quest);
    await shot(`popup_${detail.quest}`);
  }
};

await load();
await toAct2({ on: onModal });
await cheats();
await panel('story');
await sleep(600);
for (let i = 0; i < MAIN.length; i++) {
  const id = MAIN[i];
  // First Encounter starts at Earth's fall after Armada: to the arrival, its battle lost.
  if (id === 'qfirst_encounter' && !(await exists('[data-testid="story-beat-active"]'))) {
    await cheats();
    check('to the arrival', await cheat({ kind: 'to_arrival' }));
    await clearModals({ on: onModal });
    await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
    await d.speed(1);
    await waitFor(`!!document.querySelector('[data-testid="arrival-continue"], [data-testid="timeline-summary"], [data-testid="story-modal"]')`, 'the arrival', 60000).catch(() => {});
    await clearModals({ on: onModal });
    await d.speed(0);
    await panel('story');
    await sleep(600);
  }
  const active =await evaluate(`document.querySelector('[data-testid="story-beat-active"]')?.dataset.beat ?? null`);
  check(`${id} active`, active === id, String(active));
  const footSel = '.col-right > .quest-scene [data-testid="quest-pic-scene"]';
  await waitFor(loaded(footSel), 'the foot picture', 5000).catch(() => {});
  const foot = await pic(footSel);
  check(`${id} right panel's foot`, foot?.stem === WANT[id] && foot.w > 0, JSON.stringify(foot));
  const thumbSel = '[data-testid="story-beat-active"] [data-testid="quest-pic-thumb"]';
  await waitFor(loaded(thumbSel), 'the thumbnail', 5000).catch(() => {});
  const thumb = await pic(thumbSel);
  check(`${id} Story active thumbnail`, thumb?.stem === WANT[id] && thumb.w > 0, JSON.stringify(thumb));
  await shot(`active_${id}`);
  await cheats();
  check(`${id} complete_quest`, await cheat({ kind: 'complete_quest' }));
  await sleep(800);
  await clearModals({ on: onModal });
  await panel('story');
  await sleep(600);
}
// The side quests' popups: an open one's click in the right column.
for (const id of SIDE) {
  if (!(await exists(`[data-side-quest="${id}"]`))) {
    check(`${id} open in the right column`, false);
    continue;
  }
  await click(`[data-side-quest="${id}"]`, id);
  await sleep(600);
  await clearModals({ on: onModal });
}
for (const id of [...MAIN, ...SIDE]) {
  const seen = [...(popups[id] ?? [])];
  check(`${id} popups show ${WANT[id]}`, seen.length > 0 && seen.every((s) => s === WANT[id]), JSON.stringify(seen));
}
const done = await evaluate(`JSON.stringify([...document.querySelectorAll('[data-testid="story-beat-done"]')].map((n) => [n.dataset.beat, n.querySelector('[data-testid="quest-pic-thumb"]')?.dataset.picture ?? null, n.querySelector('[data-testid="quest-pic-thumb"]')?.naturalWidth ?? 0]))`);
const doneMap = Object.fromEntries(JSON.parse(done).map(([id, s, w]) => [id, w > 0 ? s : null]));
for (const id of MAIN) check(`${id} finished beat's thumbnail`, doneMap[id] === WANT[id], String(doneMap[id]));
await shot('story_act2_done');

// The side quests, marked done in the save.
await evaluate(`window.dispatchEvent(new Event('pagehide'))`);
await sleep(500);
const still = readdirSync(resolve(here, '../../../web/dist/assets')).find((f) => /^cortex-.*\.webp$/.test(f));
await b.send('Page.navigate', { url: new URL(`assets/${still}`, url).href });
await sleep(1500);
const patched = await evaluate(`(() => {
  const save = JSON.parse(localStorage.getItem('hh.save'));
  const st = JSON.parse(save.state);
  const done = st.career.completed_quests;
  for (const id of ${JSON.stringify(SIDE)}) if (!done.includes(id)) done.push(id);
  save.state = JSON.stringify(st);
  localStorage.setItem('hh.save', JSON.stringify(save));
  return 'ok ' + done.length;
})()`);
check('save patched', String(patched).startsWith('ok'), patched);
await load();
await clearModals({ on: onModal });
await panel('story');
await sleep(800);
const sides = await evaluate(`JSON.stringify([...document.querySelectorAll('[data-testid="story-side"]')].map((n) => { const i = n.querySelector('[data-testid="quest-pic-thumb"]'); return [n.dataset.side, i?.dataset.picture ?? null, i?.naturalWidth ?? 0, i ? Math.round(i.getBoundingClientRect().width) + 'x' + Math.round(i.getBoundingClientRect().height) : '']; }))`);
const sideMap = Object.fromEntries(JSON.parse(sides).map(([id, ...r]) => [id, r]));
for (const id of SIDE) check(`${id} Story thumbnail`, sideMap[id]?.[0] === WANT[id] && sideMap[id][1] > 0, JSON.stringify(sideMap[id] ?? null));
await shot('story_sides');

// The scene slides, replayed from Story's act bands.
const slide = () =>
  evaluate(`(() => {
    const s = document.querySelector('[data-testid="scene"]');
    if (!s) return null;
    const img = s.querySelector('img.scene-art');
    return { id: s.dataset.slide, src: img?.getAttribute('src') ?? '', w: img?.naturalWidth ?? 0 };
  })()`);
const readSlides = async (label) => {
  const seen = {};
  for (let i = 0; i < 14; i++) {
    if (!(await slide())) break;
    await waitFor(`(() => { const i = document.querySelector('[data-testid="scene"] img.scene-art'); return !i || (i.complete && i.naturalWidth > 0); })()`, 'the painting', 5000).catch(() => {});
    const t = await slide();
    seen[t.id] = t;
    await shot(`${label}_${t.id}`);
    await evaluate(`document.querySelector('[data-testid="scene"]').click()`);
    await sleep(900);
  }
  return seen;
};
const stemOf = (src) => (src.split('/').pop() ?? '').replace(/-[^-]*\.webp$/, '');
await click('[data-testid="act-band"][data-act="2"]', 'Act 2 band');
await sleep(800);
const a2 = await readSlides('act2');
for (const [id, stem] of [['a1_retire', 'a1_retire'], ['a2_wake', 'a1_3']]) check(`slide ${id} shows ${stem}`, stemOf(a2[id]?.src ?? '') === stem && a2[id].w > 0, JSON.stringify(a2[id] ?? null));
await clearModals();
await panel('story');
await click('[data-testid="act-band"][data-act="3"]', 'Act 3 band');
await sleep(800);
const a3 = await readSlides('act3');
check('slide a2_end2 shows a2_end2', stemOf(a3.a2_end2?.src ?? '') === 'a2_end2' && a3.a2_end2.w > 0, JSON.stringify(a3.a2_end2 ?? null));
await clearModals();

const bad = b.errors.filter((e) => !/favicon/.test(e));
check('no page errors', bad.length === 0, bad.slice(0, 3).join(' | '));
await b.close();
const failed = results.filter((r) => !r.ok).length;
console.log(`${results.length - failed}/${results.length} ok`);
process.exit(failed ? 1 : 0);
