// 275's browser check of the wired new_buildings_art_r1 picks, against a `vite preview` (HH_URL).
// From 2.1's saved checkpoint, the save is patched (on a same-origin static file, so the game's
// own pagehide save can't overwrite it, as 261's check.mjs) to open what the new art belongs to:
// the flag-gated buildings' flags, the placeholder buildings, Proving Grounds Charter, each new
// project's Earth Tech row, and the Programs, Timeline, Earth Tech, Space, Meta, Vault and Dyson
// panels. Then, per view, each picked picture must be on screen, loaded from its own stem:
//   nav:       the eight tiles' <img> (`nav/<id>-<hash>.webp`, not the old .svg);
//   buildings: the ten cards' pictures; projects: the eleven cards' pictures;
//   research:  a chip for each of the eleven items (ResearchChip draws nothing without a glyph),
//              after Complete research;
//   chips:     the five resource chips' glyphs (non-empty), wherever a chip shows them
//              (Insight granted so its row shows);
//   rivals:    the Adversaries card's portrait (the save also gets one rival AI);
//   scenes:    Story's Act 3 band painted with a3_card (Cheats on shows it unreached) and
//              replaying The End of Act 2 (a2_end1, a2_end2, a3_card); Play scene's Drones modal.
// Shots go to out/275_wire_new_buildings_art/shots. Run from web/:
//   HH_URL=http://localhost:62119/ node ../experiments/results/275_wire_new_buildings_art/check.mjs
import { mkdirSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check275');
const out = resolve(here, '../../../out/275_wire_new_buildings_art');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url, settle: 700 });
const { load, toAct2, clearModals, cheats, setValue, panel, cheat, waitFor } = d;
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));

const NAV = ['programs', 'timeline', 'earth_lab', 'space', 'meta', 'vault', 'dyson', 'achievements'];
const BUILDINGS = ['lava_tube_vault', 'mass_driver', 'regolith_electrolysis', 'superconductive_data_center', 'fusion_plant', 'meditation_garden', 'proving_grounds', 'tachyon_condenser', 'neodymium_mine', 'dyson_foundry'];
const PROJECTS = ['artificial_cognition', 'fringe_institute', 'aegis', 'swarm_jammer', 'earth_grid_expansion', 'lunar_laser_uplink', 'broadcast_tower', 'fusion_accord', 'lunar_land_grant', 'philanthropy_foundation', 'starting_science'];
const RESEARCH = ['accelerated_scheduling', 'thought_experiments', 'dream_amplifier', 'proving_grounds_charter', 'recreation_dome_blueprints', 'panel_efficiency', 'deep_core_survey', 'ice_extractor_tuning', 'grid_recalibration', 'momentum_tether', 'rapid_cycling'];
const CHIPS = ['earth_tech_points', 'insight', 'tachyon', 'neodymium', 'dyson_material'];
const FLAGS = ['programming', 'scouts_seen', 'lava_tube_vaults', 'regolith_electrolysis', 'superconductive_data_center', 'fusion_plant', 'mass_driver', 'meditation_garden'];
const PANELS = ['research', 'projects', 'adversaries', 'timeline', 'earth_lab', 'meta', 'vault', 'dyson'];
const TECHS = ['artificial_cognition_tech', 'fringe_institute_charter', 'aegis_program', 'swarm_jammer_design', 'earth_grid_expansion_tech', 'lunar_laser_uplink_tech', 'broadcast_tower_tech', 'fusion_accord_tech', 'lunar_land_grant_tech', 'philanthropy_foundation_tech', 'starting_science_tech'];

/** The ids among `ids` with a loaded <img> from their own stem in the page. */
const pictured = (ids) =>
  evaluate(`(() => {
    const srcs = [...document.querySelectorAll('img')].filter((i) => i.complete && i.naturalWidth > 0).map((i) => i.getAttribute('src') ?? '');
    return ${JSON.stringify(ids)}.filter((id) => srcs.some((s) => s.includes('/' + id + '-') && s.endsWith('.webp')));
  })()`);
const missingOf = (ids, got) => ids.filter((id) => !got.includes(id));

await load();
await toAct2();
await evaluate(`window.dispatchEvent(new Event('pagehide'))`);
await sleep(500);
const still = readdirSync(resolve(here, '../../../web/dist/assets')).find((f) => /^aegis-.*\.webp$/.test(f));
await b.send('Page.navigate', { url: new URL(`assets/${still}`, url).href });
await sleep(1500);
const patched = await evaluate(`(() => {
  const save = JSON.parse(localStorage.getItem('hh.save'));
  const st = JSON.parse(save.state);
  const add = (arr, xs) => { for (const x of xs) if (!arr.includes(x)) arr.push(x); arr.sort(); };
  add(st.career.flags, ${JSON.stringify(FLAGS)});
  add(st.run.enabled_panels, ${JSON.stringify(PANELS)});
  add(st.run.enabled_buildings, ['tachyon_condenser', 'neodymium_mine', 'dyson_foundry']);
  const r = st.run.research;
  if (Array.isArray(r)) add(r, ['proving_grounds_charter']);
  const reached = st.saga.timeline.earth_tech.reached;
  for (const t of ${JSON.stringify(TECHS)}) reached[t] = reached[t] ?? 1;
  const adv = st.career.adversaries;
  adv.rivals = { ...(adv.speculators ?? {}), ...(adv.rivals ?? {}), count: 1 };
  save.state = JSON.stringify(st);
  localStorage.setItem('hh.save', JSON.stringify(save));
  return 'ok research ' + (Array.isArray(r) ? 'list' : typeof r);
})()`);
check('save patched', String(patched).startsWith('ok'), patched);
await load();
await clearModals();

// Nav tiles.
const nav = await evaluate(`(() => {
  const out = {};
  for (const id of ${JSON.stringify(NAV)}) {
    const img = document.querySelector('.nav-tile[data-nav="' + id + '"] img.nav-icon');
    out[id] = img ? (img.naturalWidth > 0 ? img.getAttribute('src') : 'not loaded') : 'no tile';
  }
  return out;
})()`);
for (const id of NAV) check(`nav ${id}`, new RegExp(`/${id}-[\\w-]+\\.webp$`).test(nav[id] ?? ''), nav[id]);
await shot('nav');

// Building cards.
await panel('buildings');
await sleep(800);
let got = await pictured(BUILDINGS, 'buildings');
check('building cards', got.length === BUILDINGS.length, `missing ${missingOf(BUILDINGS, got).join(', ') || 'none'}`);
await shot('buildings');
const chipsSeen = new Set();
const readChips = async () => {
  const seen = await evaluate(`${JSON.stringify(CHIPS)}.filter((id) => [...document.querySelectorAll('svg.chip[data-chip="' + id + '"] g')].some((g) => g.innerHTML.trim().length > 0))`);
  seen.forEach((c) => chipsSeen.add(c));
};
await readChips();

// Project cards.
await panel('projects');
await sleep(800);
got = await pictured(PROJECTS, 'projects');
check('project cards', got.length === PROJECTS.length, `missing ${missingOf(PROJECTS, got).join(', ') || 'none'}`);
await shot('projects');
await readChips();

// Research chips: the open items first, then everything done.
await panel('research');
await sleep(800);
const chipIds = () => evaluate(`${JSON.stringify(RESEARCH)}.filter((id) => !!document.querySelector('svg.chip[data-chip="' + id + '"]'))`);
const before = await chipIds();
await shot('research_open');
await cheat({ kind: 'complete_research' });
await sleep(800);
const after = await chipIds();
got = [...new Set([...before, ...after])];
check('research chips', got.length === RESEARCH.length, `missing ${missingOf(RESEARCH, got).join(', ') || 'none'}`);
await shot('research_done');
await readChips();

// Resource chips: the resources panel (Insight granted, so its row shows), Earth Tech, Meta,
// Vault and Dyson views.
await cheat({ kind: 'grant', resource: 'insight', amount: '5' });
await sleep(800);
await readChips();
for (const p of ['earth_lab', 'meta', 'vault', 'dyson']) {
  await panel(p).catch(() => {});
  await sleep(700);
  await readChips();
}
const chipsGot = [...chipsSeen];
check('resource chips', chipsGot.length === CHIPS.length, `seen ${chipsGot.join(', ')}; missing ${missingOf(CHIPS, chipsGot).join(', ') || 'none'}`);

// The Rival AIs portrait.
await panel('adversaries');
await sleep(800);
const rivals = await evaluate(`(() => {
  const a = document.querySelector('[data-testid="adv-art-rivals"]');
  if (!a) return 'no rivals card';
  const i = a.querySelector('img');
  return a.hasAttribute('data-placeholder') ? 'placeholder' : (i && i.naturalWidth > 0 ? i.getAttribute('src') : 'not loaded');
})()`);
check('rivals portrait', /\/rivals-[\w-]+\.webp$/.test(rivals), rivals);
await shot('adversaries');

// Scenes.
const slide = () =>
  evaluate(`(() => {
    const s = document.querySelector('[data-testid="scene"]');
    if (!s) return null;
    const img = s.querySelector('img.scene-art');
    return { id: s.dataset.slide, src: img?.getAttribute('src') ?? '', w: img?.naturalWidth ?? 0 };
  })()`);
const modalPanel = () =>
  evaluate(`(() => {
    const p = document.querySelector('[data-testid="story-modal"] [data-testid="modal-scene-panel"]');
    return p ? { panel: p.dataset.panel, w: p.naturalWidth } : null;
  })()`);
const play = async (id) => {
  await cheats();
  await setValue('#play-scene', id);
  await sleep(1200);
};
// The End of Act 2 is an act scene (no trigger, so not in Play scene): with Cheats on, Story
// shows Act 3's band before Act 3 is reached, and the band replays the scene.
await clearModals();
await cheats();
await panel('story');
await sleep(800);
const act3 = await evaluate(`!!document.querySelector('[data-testid="act-band"][data-act="3"]')`);
check('act 3 band shown', act3);
const band = await evaluate(`(() => {
  const b = document.querySelector('[data-testid="act-band"][data-act="3"]');
  return b ? { art: b.classList.contains('has-art'), bg: getComputedStyle(b).backgroundImage + ' ' + (b.querySelector('img')?.getAttribute('src') ?? '') } : null;
})()`);
check('act 3 band shows a3_card', !!band && band.art && band.bg.includes('/a3_card-'), JSON.stringify(band));
await shot('story_act3_band');
if (act3) await d.click('[data-testid="act-band"][data-act="3"]', 'Act 3 band');
await sleep(900);
const seen = [];
for (let i = 0; i < 6; i++) {
  await waitFor(`(() => { const i = document.querySelector('[data-testid="scene"] img.scene-art'); return !i || (i.complete && i.naturalWidth > 0); })()`, 'the painting', 5000).catch(() => {});
  const s = await slide();
  if (!s) break;
  seen.push(s.id);
  check(`act3 ${s.id} painting`, s.w > 0 && s.src.includes(`/${s.id}-`), s.src);
  await shot(`act3_${s.id}`);
  await evaluate(`document.querySelector('[data-testid="scene"]').click()`);
  await sleep(900);
}
check('act3 slides', JSON.stringify(seen) === JSON.stringify(['a2_end1', 'a2_end2', 'a3_card']), JSON.stringify(seen));
await clearModals();
await play('swarm_due');
await waitFor(`!!document.querySelector('[data-testid="modal-scene-panel"]')?.naturalWidth`, 'drones painting', 5000).catch(() => {});
const dm = await modalPanel();
check('drones modal painting', dm?.panel === 'drones' && dm.w > 0, JSON.stringify(dm));
await shot('drones_modal');
await clearModals();

const bad = b.errors.filter((e) => !/favicon/.test(e));
check('no page errors', bad.length === 0, bad.slice(0, 3).join(' | '));
b.close();
const failed = results.filter((r) => !r.ok).length;
console.log(`${results.length - failed}/${results.length} ok`);
process.exit(failed ? 1 : 0);
