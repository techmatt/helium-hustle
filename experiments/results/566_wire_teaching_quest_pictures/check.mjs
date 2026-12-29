// 566's browser check, against a `vite preview` (HH_URL), from the Act 2 start checkpoint, cheats on.
//   marker:  the hands-free timeline marker on Achievements and Programs, absent while the
//            Hands-free timelines row is hidden (Act 2 start, which owns Metaprogramming) and
//            there once it shows (Earth's Armada), the run's there throughout;
//   sheep:   a retirement opens Electric Sheep; its intro popup shows its picture, and its Story
//            thumbnail does once the save is edited to mark it done;
//   mains:   each main quest completed by cheat up to The Base Runs Itself; the three teaching
//            quests' pictures in their popups, at the right panel's foot and in Story while active,
//            and as finished beats' thumbnails.
// Shots go to out/566_wire_teaching_quest_pictures/shots. Run from web/:
//   HH_URL=http://localhost:61909/ node ../experiments/results/566_wire_teaching_quest_pictures/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/566_wire_teaching_quest_pictures');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const MAIN = ['qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qfeed_the_yards', 'qletting_go', 'qearths_armada', 'qbase_runs_itself'];
const WANT = { qparallel_processing: 'streams', qletting_go: 'rounds', qbase_runs_itself: 'aerial', qelectric_sheep: 'asleep' };
const SHEEP = 'qelectric_sheep';
const TIMELINES = 'hands_free_timelines';

const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check566'), settle: 700 });
let n = 0;
let failed = 0;
const check = (name, ok, note = '') => {
  n++;
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
/** The picture at `sel` once loaded: its stem, or null. */
const pic = async (sel) => {
  const img = `document.querySelector(${JSON.stringify(sel)})`;
  await d.waitFor(`!!${img} && ${img}.complete && ${img}.naturalWidth > 0`, sel, 4000).catch(() => {});
  return evaluate(`(() => { const i = ${img}; return i && i.naturalWidth > 0 ? i.dataset.picture : null; })()`);
};

const popups = {};
const on = async (kind, detail) => {
  if (kind !== 'story' || !WANT[detail.quest]) return;
  const first = !popups[detail.quest];
  (popups[detail.quest] ??= []).push(await pic('[data-testid="story-modal"] [data-testid="quest-pic-modal"]'));
  if (first) await shot(`popup_${detail.quest}`);
};

/** The marker on both pages against the row, which is `want`: shown or not. */
const marker = async (when, want) => {
  await d.panel('achievements');
  await sleep(300);
  const row = await d.exists(`[data-testid="achievement-row"][data-row="${TIMELINES}"]`);
  check(`${when}: the Hands-free timelines row ${want ? 'shows' : 'is hidden'}`, row === want);
  await shot(`marker_${when.replace(/\W+/g, '_')}`);
  for (const [page, sel] of [['achievements', '[data-panel="achievements"]'], ['programs', '[data-takeover="programs"]']]) {
    await d.panel(page);
    await sleep(300);
    check(`${when}: ${page}: run marker`, await d.exists(`${sel} [data-testid="hands-free-run"]`));
    check(`${when}: ${page}: timeline marker ${want ? 'there' : 'absent'}`, (await d.exists(`${sel} [data-testid="hands-free-timeline"]`)) === want);
  }
  await d.closeTakeover('programs');
};

await d.load();
await d.namedCheckpoint('act2_start');
await d.clearModals({ on });
await d.speed(0);
check('Act 2 start owns Metaprogramming', await evaluate('window.hhDebug.view().meta_open === true'));
// Timeline 1, and with it the Achievements tile, starts on Act 2's first day.
await d.cheats();
await evaluate('window.hhDebug.jump(3)');
await sleep(500);
await d.clearModals({ on });
await d.speed(0);
await marker('Act 2 start', false);

await d.retire();
await d.clearModals({ on });
await d.speed(0);
if (!popups[SHEEP]) {
  check('Electric Sheep open in the right column', await d.exists(`[data-side-quest="${SHEEP}"]`));
  await d.click(`[data-side-quest="${SHEEP}"]`, SHEEP);
  await sleep(500);
  await d.clearModals({ on });
}

for (const id of MAIN) {
  await d.panel('story');
  await sleep(500);
  const active = await evaluate(`document.querySelector('[data-testid="story-beat-active"]')?.dataset.beat ?? null`);
  check(`${id} active`, active === id, String(active));
  if (WANT[id]) {
    const foot = await pic('.col-right > .quest-scene [data-testid="quest-pic-scene"]');
    check(`${id}: right panel's foot`, foot === WANT[id], String(foot));
    const thumb = await pic('[data-testid="story-beat-active"] [data-testid="quest-pic-thumb"]');
    check(`${id}: Story thumbnail, active`, thumb === WANT[id], String(thumb));
    await shot(`active_${id}`);
  }
  if (id === 'qletting_go') await marker('Letting Go', false);
  if (id === 'qearths_armada') await marker("Earth's Armada", true);
  await d.cheats();
  check(`${id} completed`, await d.cheat({ kind: 'complete_quest' }));
  await sleep(600);
  await d.clearModals({ on });
}
for (const [id, stem] of Object.entries(WANT)) {
  const seen = popups[id] ?? [];
  check(`${id}: story modal`, seen.length > 0 && seen.every((x) => x === stem), JSON.stringify(seen));
}

await d.editSave(`(g) => { if (!g.career.completed_quests.includes('${SHEEP}')) g.career.completed_quests.push('${SHEEP}'); }`);
await d.panel('story');
await sleep(600);
for (const [id, stem] of Object.entries(WANT)) {
  const beat = id === SHEEP ? `[data-testid="story-side"][data-side="${id}"]` : `[data-testid="story-beat-done"][data-beat="${id}"]`;
  const thumb = await pic(`${beat} [data-testid="quest-pic-thumb"]`);
  check(`${id}: Story thumbnail, done`, thumb === stem, String(thumb));
}
await evaluate(`document.querySelector('[data-side="${SHEEP}"]')?.scrollIntoView({ block: 'center' })`);
await sleep(300);
await shot('story_done');

const bad = b.errors.filter((e) => !/favicon/.test(e));
check('no page errors', bad.length === 0, bad.slice(0, 3).join(' | '));
await b.close();
console.log(`${n - failed}/${n} ok`);
process.exit(failed ? 1 : 0);
