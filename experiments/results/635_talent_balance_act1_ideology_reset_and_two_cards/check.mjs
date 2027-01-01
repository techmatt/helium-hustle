// 635's browser check against a `vite preview` (HH_URL), after `npm run build`:
//   ships       from the Act 2 start, no card until Cutter-class opens; then Your Own Warships pops up, once, its
//               picture the Ships heading and the Cutter; quest 2.d's goal
//   retirement  no card at 49% of the boredom cap; Retirement pops up at half, and not in the next run
//   early       a player who retires first: no popup, the card in Events, opening with its picture
//   act1        Act 1 ended at rank 9 by the Telescope: every axis at 0 in Act 2's first run, the milestones "??"
// The ships and retirement cards are then opened again from Events, light and dark, at five widths.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/635_talent_balance_act1_ideology_reset_and_two_cards/check.mjs [part...]
// Output: out/635_talent_balance_act1_ideology_reset_and_two_cards/check/. About three minutes.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/635_talent_balance_act1_ideology_reset_and_two_cards/check');
mkdirSync(out, { recursive: true });
const only = process.argv.slice(2);
let failures = 0;
const check = (ok, what) => {
  if (!ok || !what.startsWith('.')) console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

/** Each card: its button, and the names sharp beside it. */
const CARDS = {
  ships_card: ['Projects', ['Ships', 'Cutter']],
  retirement_card: ['Retirement', ['What carries over']],
};

/** What the open popup's picture shows. */
const READ = `(() => {
  const m = document.querySelector('[data-testid="story-modal"]');
  const p = m?.querySelector('[data-testid="card-picture"]');
  if (!p) return null;
  const text = (e) => e.textContent.trim();
  const soft = (e) => !!e.closest('.cardpic-soft');
  const box = p.getBoundingClientRect();
  const names = [...p.querySelectorAll('.cardpic-name')];
  const points = [0.1, 0.3, 0.5, 0.7, 0.9].flatMap((x) => [0.2, 0.5, 0.8].map((y) => document.elementFromPoint(box.left + box.width * x, box.top + box.height * y)));
  const cut = names.concat(...p.querySelectorAll('.nav-tile.active .nav-name')).filter((e) => {
    const r = document.createRange(); r.selectNodeContents(e); const t = r.getBoundingClientRect();
    return t.right > box.right + 0.5 || t.bottom > box.bottom + 0.5 || e.scrollWidth > e.clientWidth + 1;
  }).map(text);
  const sharpText = [...p.querySelectorAll('p, li')].filter((e) => !soft(e)).length;
  return {
    quest: m.dataset.quest,
    title: m.querySelector('h1, h2, h3')?.textContent.trim(),
    body: [...m.querySelectorAll('.story-text p')].map(text),
    sharpTiles: [...p.querySelectorAll('.nav-tile')].filter((e) => !soft(e)).map(text),
    tiles: [...p.querySelectorAll('.nav-tile')].map(text),
    sharp: names.filter((e) => !soft(e)).map(text),
    sharpText,
    art: [...p.querySelectorAll('.card-art')].every((e) => e.complete && e.naturalWidth > 0),
    hit: points.some((e) => e && e !== p && p.contains(e)),
    label: p.getAttribute('role') + ': ' + p.getAttribute('aria-label'),
    cut,
    wide: m.scrollWidth > m.clientWidth,
    clip: (() => { const r = m.getBoundingClientRect(); return { x: r.left, y: r.top, width: r.width, height: r.height, scale: 1 }; })(),
  };
})()`;

async function look(b, id, tag) {
  await sleep(200);
  const r = await b.evaluate(READ);
  if (!r || r.quest !== id) return check(false, `${tag}: no picture (${r?.quest})`);
  const [button, names] = CARDS[id];
  check(r.sharpTiles.join() === button && r.tiles.length >= 5, `.${tag}: the button is ${r.sharpTiles} of ${r.tiles}`);
  check(r.sharp.join() === names.join() && r.sharpText === 0, `.${tag}: sharp ${r.sharp}, ${r.sharpText} lines sharp`);
  check(r.art && !r.hit && !r.wide && r.cut.length === 0, `.${tag}: art ${r.art}, hit ${r.hit}, wide ${r.wide}, cut ${r.cut}`);
  check(r.label === `img: The ${button} button in the list of pages`, `.${tag}: ${r.label}`);
  await capture(b, resolve(out, `${tag}.png`), { clip: r.clip });
  return r;
}

const themed = (b, theme) => b.evaluate(`document.documentElement.dataset.theme = '${theme}'`);

/** The card again from Events, in both themes at five widths. */
async function again(b, d, id) {
  for (const theme of ['light', 'dark'])
    for (const width of [1600, 1280, 570, 535, 420]) {
      await b.send('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: false });
      await themed(b, theme);
      const there = await b.evaluate(`(() => { const e = document.querySelector('[data-event="${id}"]'); if (!e) return false; (e.matches('button') ? e : (e.querySelector('button') ?? e)).click(); return true; })()`);
      check(there, `.${id} is in Events`);
      await look(b, id, `${id}_${theme}_${width}`);
      await sleep(300);
      await d.clearModals();
    }
  await b.send('Emulation.setDeviceMetricsOverride', { width: 1600, height: 950, deviceScaleFactor: 1, mobile: false });
  check(true, `${id} from Events, two themes, five widths (${failures} failed so far)`);
}

/** Popups told, with the card's picture read as it opens. */
function teller(b, theme) {
  const told = [];
  const on = async (kind) => {
    if (kind !== 'story') return;
    const id = await b.evaluate(`document.querySelector('[data-testid="story-modal"]')?.dataset.quest ?? null`);
    told.push(id);
    if (!CARDS[id]) return;
    for (const t of [theme, theme === 'dark' ? 'light' : 'dark']) {
      await themed(b, t);
      const r = await look(b, id, `${id}_fired_${t}`);
      if (t === theme) console.log(`     ${r?.title} | ${r?.body.join(' / ')}`);
    }
  };
  return { told, on };
}

async function part(name, portBase, run) {
  if (only.length && !only.includes(name)) return;
  const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, name), portBase });
  const d = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
  const view = (js) => b.evaluate(`((v) => (${js}))(window.hhDebug.view())`);
  /** A day with boredom as it stands (`heldJump` sets it to 0). */
  const day = async (t) => {
    await d.jump(1);
    await d.clearModals({ on: t.on });
  };
  try {
    await d.load();
    await d.clearModals();
    await run(b, d, view, day);
  } catch (e) {
    check(false, `${name}: ${e.stack}`);
  }
  check(b.errors.length === 0, `${name}: no page errors ${b.errors.join(' | ')}`);
  b.close();
}

const start = async (d) => {
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.heldJump(1);
  await d.clearModals();
};
const listed = (view, id) => view(`v.event_texts.some((e) => e.id === '${id}')`);

await part('ships', 9100, async (b, d, view, day) => {
  await start(d);
  const t = teller(b, 'dark');
  await day(t);
  check(!t.told.includes('ships_card') && !(await listed(view, 'ships_card')), 'ships: no card before a class opens');
  check(await d.cheat({ kind: 'earth_tech_row', upgrade: 'cutter_yards' }), 'ships: Cutter-class opens (cheat)');
  await day(t);
  check(t.told.filter((x) => x === 'ships_card').length === 1, `ships: the card pops up that day (${t.told})`);
  check(await view(`v.side_quests.some((q) => q.id === 'qship_of_your_own' && q.goal === 'Complete a warship in the Ships section of the Projects page.')`), "ships: 2.d's goal");
  check(await d.cheat({ kind: 'earth_tech_row', upgrade: 'hornet_yards' }), 'ships: Hornet-class opens (cheat)');
  await day(t);
  check(t.told.filter((x) => x === 'ships_card').length === 1, 'ships: once');
  await again(b, d, 'ships_card');
});

await part('retirement', 9300, async (b, d, view, day) => {
  await start(d);
  const t = teller(b, 'light');
  const cap = Number(await view('v.boredom.cap'));
  await d.setBoredom(Math.floor(cap * 0.49));
  await day(t);
  check(!t.told.includes('retirement_card') && !(await listed(view, 'retirement_card')), `retirement: no card under half of ${cap}`);
  await d.setBoredom(Math.ceil(cap * 0.5));
  await day(t);
  check(t.told.filter((x) => x === 'retirement_card').length === 1, `retirement: the card pops up at half (${t.told})`);
  await again(b, d, 'retirement_card');
  await d.endRun();
  await d.setBoredom(Math.ceil(cap * 0.6));
  await day(t);
  check(t.told.filter((x) => x === 'retirement_card').length === 1 && !(await listed(view, 'retirement_card')), 'retirement: once a career');
});

await part('early', 9500, async (b, d, view, day) => {
  await start(d);
  const t = teller(b, 'dark');
  await d.retire();
  await d.clearModals({ on: t.on });
  await day(t);
  await day(t);
  check(!t.told.includes('retirement_card'), `early: no popup (${t.told})`);
  check(await listed(view, 'retirement_card'), 'early: the card is in Events');
  const clicked = await b.evaluate(`(() => { const e = document.querySelector('[data-event="retirement_card"]'); if (!e) return false; (e.matches('button') ? e : (e.querySelector('button') ?? e)).click(); return true; })()`);
  check(clicked, 'early: its line opens');
  await look(b, 'retirement_card', 'retirement_card_early');
  await d.clearModals();
  await d.setBoredom(Math.ceil(Number(await view('v.boredom.cap')) * 0.6));
  await day(t);
  check(!t.told.includes('retirement_card'), 'early: nor at half the cap later');
});

await part('act1', 9700, async (b, d, view) => {
  await d.checkpoint('qdeep_space_telescope');
  await d.clearModals();
  const at9 = `(g) => { for (const a of ['nationalist', 'humanist', 'rationalist']) g.run.ideology[a] = '2900.000000'; }`;
  await d.editSave(at9);
  await d.clearModals();
  await d.heldJump(1);
  await d.clearModals();
  console.log(`     Act 1: ${await view(`JSON.stringify(v.ideology.map((i) => [i.axis ?? i.id, i.rank, i.score]))`)}`);
  await d.endRun();
  await d.clearModals();
  const now = await view(`v.ideology.map((i) => [i.rank, Number(i.score)])`);
  check(now.length === 3 && now.every(([r, s]) => r === 0 && s === 0), `act1: every axis starts Act 2 at 0 (${JSON.stringify(now)})`);
  const open = await view(`v.projects.filter((p) => ['power_exchange', 'ai_consciousness', 'research_archive'].includes(p.id) && p.unlocked).map((p) => p.id)`);
  check(open.length === 0, `act1: no rank-5 project open (${open})`);
  await d.panel('ideologies');
  await sleep(300);
  await capture(b, resolve(out, 'act2_first_run_ideologies.png'));
  const text = await b.evaluate(`document.querySelector('.panel[data-panel="ideologies"]')?.innerText ?? ''`);
  check(!/best rank [1-9]/i.test(text), 'act1: no best rank shown');
  console.log(`     Ideologies: ${text.replace(/\s+/g, ' ').slice(0, 600)}`);
  await d.panel('retirement');
  await sleep(300);
  const ret = await b.evaluate(`document.querySelector('.panel[data-panel="retirement"]')?.innerText ?? ''`);
  console.log(`     Retirement: ${ret.replace(/\s+/g, ' ').slice(0, 900)}`);
});

console.log(failures ? `${failures} FAILED` : 'all ok');
process.exit(failures ? 1 : 0);
