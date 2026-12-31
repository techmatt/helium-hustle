// 603's browser check against a `vite preview` (HH_URL): the seven system cards' pictures.
//   events  each card opened from Events in a mid-Act 2 career, light and dark, at 1600, 1280, 570, 535 and 420 px:
//           its picture's button, neighbors, what is sharp and what is blurred, nothing in it to
//           focus or click, one label, nothing cut or spilling, and the same a second later
//   act1    Speculators and Political Currents as they fire in Act 1, with that game's own buttons
// When Fringe's, Earth Tech's, The Cortex's, the Space page's and ATLAS's fire is 594's check.mjs.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/603_system_cards_show_where/check.mjs [part...]
// Output: out/603_system_cards_show_where/check/. About three minutes.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/603_system_cards_show_where/check');
mkdirSync(out, { recursive: true });
const only = process.argv.slice(2);
let failures = 0;
const check = (ok, what) => {
  if (!ok || !what.startsWith('.')) console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

/** Each card: its button, and the names sharp beside it. */
const CARDS = {
  speculators_arrive: ['Adversaries', ['Speculators']],
  atlas_card: ['Adversaries', ['ATLAS']],
  ideology_unlock: ['Ideologies', ['Nationalist', 'Humanist', 'Rationalist']],
  earth_tech_card: ['Earth Tech', ['Industry', 'Aerospace', 'Society']],
  fringe_research: ['Earth Tech', ['Fringe']],
  cortex_card: ['Cortex', []],
  space_card: ['Space', []],
};

/** What the open popup's picture shows. */
const READ = `(() => {
  const m = document.querySelector('[data-testid="story-modal"]');
  const p = m?.querySelector('[data-testid="card-picture"]');
  if (!p) return null;
  const text = (e) => e.textContent.trim();
  const soft = (e) => !!e.closest('.cardpic-soft');
  const box = p.getBoundingClientRect();
  const names = [...p.querySelectorAll('.adv-name, .ideo-col-name, .et-name')];
  const points = [0.1, 0.3, 0.5, 0.7, 0.9].flatMap((x) => [0.2, 0.5, 0.8].map((y) => document.elementFromPoint(box.left + box.width * x, box.top + box.height * y)));
  const cut = names.concat(...p.querySelectorAll('.nav-tile.active .nav-name')).filter((e) => {
    const r = document.createRange(); r.selectNodeContents(e); const t = r.getBoundingClientRect();
    return !soft(e) && (t.right > box.right + 0.5 || e.scrollWidth > e.clientWidth + 1 || t.right > (e.closest('.ideo-col, .adv-body, .et-label, .nav-tile').getBoundingClientRect().right + 0.5));
  }).map(text);
  return {
    quest: m.dataset.quest,
    active: [...p.querySelectorAll('.nav-tile.active')].map(text),
    tiles: [...p.querySelectorAll('.nav-tile')].map(text),
    sharpTiles: [...p.querySelectorAll('.nav-tile')].filter((e) => !soft(e)).map(text),
    sharp: names.filter((e) => !soft(e)).map(text),
    blurred: names.filter(soft).map(text),
    chip: [...p.querySelectorAll('.adv-status')].every(soft),
    portrait: p.querySelector('.adv-art img')?.getAttribute('src') ?? null,
    hit: points.some((e) => e && e !== p && p.contains(e)),
    label: p.getAttribute('role') + ': ' + p.getAttribute('aria-label'),
    focusable: (() => { const b = p.querySelector('button'); b.focus(); return document.activeElement === b; })(),
    cut,
    first: p.compareDocumentPosition(m.querySelector('.story-text')) === Node.DOCUMENT_POSITION_FOLLOWING,
    wide: m.scrollWidth > m.clientWidth,
    html: p.outerHTML,
    clip: (() => { const r = m.getBoundingClientRect(); return { x: r.left, y: r.top, width: r.width, height: r.height, scale: 1 }; })(),
  };
})()`;

async function look(b, id, nav, tag) {
  await sleep(150);
  const r = await b.evaluate(READ);
  if (!r || r.quest !== id) return check(false, `${tag}: no picture (${r?.quest})`);
  const [button, names] = CARDS[id];
  check(r.active.join() === button && r.sharpTiles.join() === button, `.${tag}: the button is ${r.sharpTiles}`);
  const real = nav.filter((x) => r.tiles.includes(x) || x === button);
  check(r.tiles.length >= 6 && r.tiles.filter((x) => x !== button).join() === real.filter((x) => x !== button).join(), `.${tag}: the neighbors ${r.tiles} of ${nav}`);
  check(r.sharp.join() === names.join(), `.${tag}: sharp ${r.sharp}, blurred ${r.blurred}`);
  check(r.chip && !r.hit && !r.focusable && r.first && !r.wide, `.${tag}: a picture over the text (chip ${r.chip}, hit ${r.hit}, focus ${r.focusable}, first ${r.first}, wide ${r.wide})`);
  check(r.cut.length === 0, `.${tag}: names cut: ${r.cut}`);
  check(r.label === `img: The ${button} button in the list of pages`, `.${tag}: ${r.label}`);
  check(!!r.portrait === (button === 'Adversaries'), `.${tag}: portrait ${r.portrait}`);
  await capture(b, resolve(out, `${tag}.png`), { clip: r.clip });
  await sleep(900);
  const again = await b.evaluate(READ);
  check(again?.html === r.html, `.${tag}: the same a second later`);
  console.log(`     ${tag}: ${r.tiles.join(' | ')}; blurred ${r.blurred.join(', ') || 'no name'}`);
}

const navNames = (b) => b.evaluate(`window.hhDebug.view().nav.filter((t) => t.visible).map((t) => t.name)`);

async function part(name, portBase, run) {
  if (only.length && !only.includes(name)) return;
  const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, name), portBase });
  const d = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
  try {
    await d.load();
    await d.clearModals();
    await run(b, d);
  } catch (e) {
    check(false, `${name}: ${e.stack}`);
  }
  check(b.errors.length === 0, `${name}: no page errors ${b.errors.join(' | ')}`);
  b.close();
}

await part('events', 9100, async (b, d) => {
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  // Every card fired this run, so Events lists them all.
  await d.editSave(`(g) => { for (const id of ${JSON.stringify(Object.keys(CARDS))}) g.run.events[id] = g.run.day; }`);
  await d.clearModals();
  const nav = await navNames(b);
  for (const theme of ['light', 'dark']) {
    for (const width of [1600, 1280, 570, 535, 420]) {
      await b.send('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: false });
      await b.evaluate(`document.documentElement.dataset.theme = '${theme}'`);
      for (const id of Object.keys(CARDS)) {
        const there = await b.evaluate(`(() => { const e = document.querySelector('[data-event="${id}"]'); if (!e) return false; (e.matches('button') ? e : (e.querySelector('button') ?? e)).click(); return true; })()`);
        check(there, `.${id} is in Events`);
        await look(b, id, nav, `${id}_${theme}_${width}`);
        await sleep(500);
        await d.clearModals();
      }
    }
  }
  check(true, `seven cards from Events, two themes, five widths (${failures} failed)`);
});

await part('act1', 9700, async (b, d) => {
  const fired = [];
  const on = async (kind) => {
    if (kind !== 'story') return;
    const id = await b.evaluate(`document.querySelector('[data-testid="story-modal"]')?.dataset.quest ?? null`);
    if (!CARDS[id] || fired.includes(id)) return;
    fired.push(id);
    await look(b, id, await navNames(b), `${id}_fired`);
  };
  await d.checkpoint('qa_voice');
  await d.clearModals();
  await d.completeResearch();
  await d.jump(1);
  await d.clearModals({ on });
  await d.editSave(`(g) => {
    g.career.seen_events = g.career.seen_events.filter((x) => x !== 'speculators_arrive');
    delete g.run.events.speculators_arrive;
    g.run.waves.landed = Math.max(1, g.run.waves.landed);
    g.run.markets.he3.speculators = '40.000000';
  }`);
  await d.jump(1);
  await d.clearModals({ on });
  check(fired.join() === 'ideology_unlock,speculators_arrive', `fired: ${fired}`);
});

console.log(failures ? `${failures} FAILED` : 'all ok');
process.exit(failures ? 1 : 0);
