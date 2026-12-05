// 261's browser check of the wired first-contact art, against a `vite preview` (HH_URL).
// From 2.1's saved checkpoint, cheats on:
//   countdown: Act 2's band in Story replays its scene; its objective modal (The Countdown)
//              shows the `countdown` panel;
//   scenes:    Cheats' Play scene plays First Contact (sc_1..sc_4), The First Kill (fk_1,
//              fk_2), More Scouts and The Scouts Return (modals): each slide's painting loads;
//   field:     the warships cheat, then the save patched (on a same-origin static file, so
//              the game's own pagehide save can't overwrite it) to add an AEGIS to the fleet
//              (the cheat never draws one); the Space screen draws it.
// Shots go to out/261_wire_first_contact_art/shots. Run from web/:
//   HH_URL=http://localhost:55249/ node ../experiments/results/261_wire_first_contact_art/check.mjs
import { mkdirSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check261');
const out = resolve(here, '../../../out/261_wire_first_contact_art');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url, settle: 700 });
const { waitFor, exists, click, setValue, load, cheats, panel, toAct2, clearModals, cheat } = d;
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
};
/** The open scene slide: its id and whether its painting loaded from its own stem. */
const slide = () =>
  evaluate(`(() => {
    const s = document.querySelector('[data-testid="scene"]');
    if (!s) return null;
    const img = s.querySelector('img.scene-art');
    return { id: s.dataset.slide, src: img?.getAttribute('src') ?? '', w: img?.naturalWidth ?? 0, complete: !!img?.complete };
  })()`);
/** Reads every slide of the open scene, checking each painting, then returns. */
const readSlides = async (label) => {
  const seen = [];
  for (let i = 0; i < 12; i++) {
    const s = await slide();
    if (!s) break;
    await waitFor(`(() => { const i = document.querySelector('[data-testid="scene"] img.scene-art'); return !i || (i.complete && i.naturalWidth > 0); })()`, 'the painting', 5000).catch(() => {});
    const t = await slide();
    seen.push(t.id);
    check(`${label} ${t.id} painting`, t.w > 0 && t.src.includes(`/${t.id}-`), t.src);
    await shot(`${label}_${t.id}`);
    await evaluate(`document.querySelector('[data-testid="scene"]').click()`);
    await sleep(900);
  }
  return seen;
};
const modalPanel = () =>
  evaluate(`(() => {
    const m = document.querySelector('[data-testid="story-modal"]');
    if (!m) return null;
    const p = m.querySelector('[data-testid="modal-scene-panel"]');
    return { title: m.querySelector('h2')?.textContent ?? '', panel: p?.dataset.panel ?? null, w: p?.naturalWidth ?? 0, pic: !!m.querySelector('[data-testid="quest-pic-modal"]') };
  })()`);

await load();
await toAct2();
await cheats();
await panel('story');
await click('[data-testid="act-band"][data-act="2"]', 'Act 2 band');
await sleep(800);
await readSlides('act2');
await sleep(600);
const cd = await modalPanel();
check('countdown modal painting', cd?.panel === 'countdown' && cd.w > 0 && !cd.pic, JSON.stringify(cd));
await shot('countdown_modal');
await clearModals();

const play = async (id) => {
  await cheats();
  await setValue('#play-scene', id);
  await sleep(900);
};
await play('scouts_first');
check('first contact slides', JSON.stringify(await readSlides('first_contact')) === JSON.stringify(['sc_1', 'sc_2', 'sc_3', 'sc_4']));
await clearModals();
await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
await play('scout_first_kill');
check('first kill slides', JSON.stringify(await readSlides('first_kill')) === JSON.stringify(['fk_1', 'fk_2']));
await clearModals();
for (const [id, stem] of [['scouts_wave', 'sc_wave'], ['scouts_return', 'sc_return']]) {
  await play(id);
  await waitFor(`!!document.querySelector('[data-testid="modal-scene-panel"]')?.naturalWidth`, `${id} painting`, 5000).catch(() => {});
  const m = await modalPanel();
  check(`${id} modal painting`, m?.panel === stem && m.w > 0, JSON.stringify(m));
  await shot(`modal_${id}`);
  await clearModals();
}

// The field: warships, then an AEGIS and a scout of each kind written into the save.
check('warships cheat', await cheat({ kind: 'warships', count: 6 }));
await sleep(1500);
await evaluate(`window.dispatchEvent(new Event('pagehide'))`);
await sleep(500);
// A static file of the build (an unknown path would serve the game, which saves on leaving).
const still = readdirSync(resolve(here, '../../../web/dist/assets')).find((f) => /^aegis-.*\.webp$/.test(f));
await b.send('Page.navigate', { url: new URL(`assets/${still}`, url).href });
await sleep(1500);
const patched = await evaluate(`(() => {
  const save = JSON.parse(localStorage.getItem('hh.save'));
  const st = JSON.parse(save.state);
  const sw = st.saga.timeline.swarm;
  if (!sw.ships.length) return 'no ships';
  const aegis = { ...sw.ships[0], kind: 'aegis' };
  sw.ships.unshift(aegis);
  save.state = JSON.stringify(st);
  localStorage.setItem('hh.save', JSON.stringify(save));
  return 'ok ' + sw.ships.map((s) => s.kind).join(',') + ' scouts ' + (sw.scouts ?? []).map((s) => s.kind).join(',');
})()`);
check('save patched', String(patched).startsWith('ok'), patched);
await load();
await clearModals();
if (!(await exists('[data-testid="space-view"]'))) await click('.nav-tile[data-nav="space"]', 'Space');
await sleep(2500);
const kinds = await evaluate(`JSON.stringify((window.hhDebug.swarm()?.ships ?? []).map((s) => s.kind))`);
check('aegis in the fleet view', kinds.includes('aegis'), kinds);
await shot('space_field');
// The crystal scouts: on to First Contact (2160), its scene ending on the Space screen.
await click('[data-testid="space-close"], .takeover-close', 'close Space').catch(() => {});
check('first contact reached', await d.toFirstContact());
await clearModals();
await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
await clearModals();
if (!(await exists('[data-testid="space-view"]'))) await click('.nav-tile[data-nav="space"]', 'Space');
await sleep(2500);
const scouts = await evaluate(`JSON.stringify((window.hhDebug.swarm()?.scouts ?? []).map((s) => s.kind))`);
check('scouts in the field', scouts.includes('scout') || scouts.includes('surveyor'), scouts);
await shot('space_scouts');
const bad = b.errors.filter((e) => !/favicon/.test(e));
check('no page errors', bad.length === 0, bad.slice(0, 3).join(' | '));
await b.close();
const failed = results.filter((r) => !r.ok).length;
console.log(`${results.length - failed}/${results.length} ok`);
process.exit(failed ? 1 : 0);
