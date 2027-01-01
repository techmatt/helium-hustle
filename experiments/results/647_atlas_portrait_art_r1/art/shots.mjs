// 647: every candidate in the game's own cards, for compose.py. Against a `vite preview` of a static
// build (HH_URL), in a mid-Act 2 career where ATLAS is acting: his card in the Adversaries view and his
// system card opened from Events, light and dark, one pixel to one, his portrait slot filled with each
// draw at the speculators' 384 px. Also the speculators' own two cards, for comparison.
//   HH_URL=http://localhost:<port>/ node experiments/results/647_atlas_portrait_art_r1/art/shots.mjs
// Writes out/647_atlas_portrait_art_r1/shots/<key>_<card|system>_<dark|light>.png; `current` is the slot as it is now.
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, '../../../..');
const work = resolve(repo, 'out/647_atlas_portrait_art_r1');
const out = resolve(work, 'shots');
mkdirSync(out, { recursive: true });
const keys = Object.keys(JSON.parse(readFileSync(resolve(here, 'captions.json'), 'utf8')).options).filter((k) => k !== 'current');
const art = Object.fromEntries(keys.map((k) => [k, `data:image/webp;base64,${readFileSync(resolve(work, 'webp', `${k}.webp`)).toString('base64')}`]));

const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(work, 'profile'), portBase: 9500 });
const d = driver(b, { url: pageUrl('shots'), settle: 500, readyMs: 60000 });

/** Puts a draw in the one ATLAS slot inside `root`, as Portrait does once a file ships; null: the slot as built. */
const fill = (root, key) =>
  b.evaluate(`(async () => {
    const slot = document.querySelector(${JSON.stringify(`${root} [data-testid="adv-art-atlas"]`)});
    slot.__was ??= slot.innerHTML;
    if (${key === null}) { slot.innerHTML = slot.__was; slot.dataset.placeholder = ''; return true; }
    delete slot.dataset.placeholder;
    slot.innerHTML = '<img alt="">';
    slot.firstChild.src = ${JSON.stringify(key === null ? '' : art[key])};
    await slot.firstChild.decode();
    return slot.firstChild.getBoundingClientRect().width;
  })()`);
const clipOf = (sel, height) =>
  b.evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: r.left, y: r.top, width: r.width, height: Math.min(r.height, ${height}), scale: 1 }; })()`);
const theme = (t) => b.evaluate(`document.documentElement.dataset.theme = '${t}'`);

try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.grant('land', 400);
  for (let i = 0; i < 7; i++) {
    await d.heldJump(60);
    await d.clearModals();
  }
  await d.editSave(`(g) => { for (const id of ['atlas_card', 'speculators_arrive']) g.run.events[id] = g.run.day; }`);
  await d.clearModals();
  await d.panel('adversaries');
  await sleep(400);
  const CARD = (id) => `.adv-card:has([data-testid="adv-art-${id}"])`;
  for (const t of ['dark', 'light']) {
    await theme(t);
    for (const key of [null, ...keys]) {
      await b.evaluate(`document.querySelector(${JSON.stringify(CARD('atlas'))}).scrollIntoView({ block: 'start' })`);
      await fill('.adv-card', key);
      await sleep(80);
      await capture(b, resolve(out, `${key ?? 'current'}_card_${t}.png`), { clip: await clipOf(CARD('atlas'), 200) });
    }
    await fill('.adv-card', null);
    await b.evaluate(`document.querySelector(${JSON.stringify(CARD('speculators'))}).scrollIntoView({ block: 'center' })`);
    await sleep(100);
    await capture(b, resolve(out, `speculators_card_${t}.png`), { clip: await clipOf(CARD('speculators'), 200) });
    for (const [id, list] of [['speculators_arrive', ['speculators']], ['atlas_card', [null, ...keys]]]) {
      await b.evaluate(`(() => { const e = document.querySelector('[data-event="${id}"]'); (e.matches('button') ? e : (e.querySelector('button') ?? e)).click(); })()`);
      await sleep(600);
      for (const key of list) {
        if (key !== 'speculators') await fill('[data-testid="story-modal"]', key);
        await sleep(80);
        await capture(b, resolve(out, `${key ?? 'current'}_system_${t}.png`), { clip: await clipOf('[data-testid="story-modal"]', 2000) });
      }
      await d.clearModals();
    }
  }
  if (b.errors.length) throw new Error(`page errors: ${b.errors.join(' | ')}`);
  console.log(`shots: ${keys.length + 2} looks -> ${out}`);
} finally {
  b.close();
}
process.exit(0);
