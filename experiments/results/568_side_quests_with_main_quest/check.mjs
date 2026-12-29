// 568's browser check of the quest box, against a `vite preview` (HH_URL), from the Act 2 start
// checkpoint with a 40-line program, then with the save edited so all nine side quests are open under
// The Base Runs Itself (the tallest main quest), then with the box's other states (no side quest,
// no main quest). At each width, theme and height: the panel scrolled to its bottom, the main quest
// and every cell still in view with nothing drawn over them, the cells' rows, and no count cut.
// Shots go to out/568_side_quests_with_main_quest/shots. Run from web/:
//   HH_URL=http://localhost:50692/ node ../experiments/results/568_side_quests_with_main_quest/check.mjs
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/568_side_quests_with_main_quest');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check568'), settle: 500 });
let n = 0;
let failed = 0;
const check = (name, ok, note = '') => {
  n++;
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const size = async (width, height) => {
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await sleep(200);
};

/** The box and its cells with the panel scrolled to its bottom, as drawn. */
const read = () =>
  evaluate(`(() => {
    const col = document.querySelector('.col-right');
    col.scrollTop = col.scrollHeight;
    const pin = document.querySelector('[data-testid="quest-pin"]');
    const slot = pin?.parentElement;
    const shell = document.querySelector('.right-shell').getBoundingClientRect();
    // In view: every corner's topmost element is the thing itself (or inside it).
    const seen = (e) => {
      const r = e.getBoundingClientRect();
      return [[r.left + 3, r.top + 3], [r.right - 3, r.top + 3], [r.left + 3, r.bottom - 3], [r.right - 3, r.bottom - 3]]
        .every(([x, y]) => e.contains(document.elementFromPoint(x, y)));
    };
    const quest = pin?.querySelector('[data-testid="quest"]');
    const cells = [...(pin?.querySelectorAll('[data-side-quest]') ?? [])].map((e) => {
      const name = e.querySelector('.side-cell-name'), count = e.querySelector('.side-cell-count'), r = e.getBoundingClientRect();
      const fill = e.querySelector('.fill');
      return { id: e.dataset.sideQuest, name: name.textContent, cut: name.scrollWidth > name.clientWidth, count: count?.textContent ?? null,
        countCut: !!count && count.getBoundingClientRect().right > r.right - 1, seen: seen(e), top: Math.round(r.top), h: Math.round(r.height), w: Math.round(r.width),
        fill: fill ? Math.round((fill.getBoundingClientRect().width / r.width) * 100) : null };
    });
    const c = col.getBoundingClientRect();
    const p = pin?.getBoundingClientRect();
    // Scrolled back to its top, how many whole program lines the panel shows.
    col.scrollTop = 0;
    const lines = [...document.querySelectorAll('.col-right ol.lines > li')].filter((l) => { const r = l.getBoundingClientRect(); return r.top >= c.top && r.bottom <= c.bottom; }).length;
    const prog = document.querySelector('[data-testid="programs"]').getBoundingClientRect();
    col.scrollTop = col.scrollHeight;
    return { lines, scrolls: col.scrollHeight > col.clientHeight + 20, scrollTop: Math.round(col.scrollTop), quest: quest ? seen(quest) : null, label: !!pin?.querySelector('.quest-pin-label'), cells,
      rows: new Set(cells.map((x) => x.top)).size, box: p ? Math.round(p.height) : 0, boxScrolls: !!quest && quest.scrollHeight > quest.clientHeight + 1, boxCut: !!slot && slot.scrollHeight > slot.clientHeight + 1,
      below: !p || c.top >= p.bottom, above: p ? Math.round(p.top - shell.top) : 0, room: Math.round(c.height), aligned: !p || (Math.abs(p.left - prog.left) < 1 && Math.abs(p.right - prog.right) < 1),
      divider: cells.length ? getComputedStyle(pin.querySelector('.side-cells')).borderTopWidth : null };
  })()`);

const states = async (name, open, maxRows, sizes) => {
  for (const [w, h] of sizes)
    for (const theme of ['light', 'dark']) {
      await size(w, h);
      await evaluate(`document.documentElement.dataset.theme = '${theme}'`);
      const r = await read();
      const at = `${name} ${w}x${h} ${theme}`;
      check(`${at}: the program scrolls, at its bottom`, r.scrolls && r.scrollTop > 0);
      check(`${at}: main quest's part in view, nothing over it, 10px from the panel's top`, r.quest === true && r.label && r.above === 10);
      check(`${at}: at least 3 whole program lines show at the panel's top`, r.lines >= 3, String(r.lines));
      check(`${at}: ${open} side quests in view`, r.cells.length === open && r.cells.every((x) => x.seen), r.cells.filter((x) => !x.seen).map((x) => x.id).join());
      check(`${at}: at most ${maxRows} rows, two a row`, r.rows <= maxRows && r.rows === Math.ceil(open / 2), `${r.rows} rows, cells ${r.cells[0].w}x${r.cells[0].h}`);
      check(`${at}: no count cut, no number in a name`, r.cells.every((x) => !x.countCut && !/^2\./.test(x.name)), `cut names: ${r.cells.filter((x) => x.cut).map((x) => x.name).join(', ') || 'none'}`);
      check(`${at}: the scroll part starts below the box, lined up with it`, r.below && r.aligned && r.divider === '1px', `box ${r.box}px, ${r.room}px left`);
      check(`${at}: nothing cut from the box${h <= 600 ? "; the main quest's text scrolls in it" : ''}`, !r.boxCut && r.boxScrolls === h <= 600);
      if (theme === 'light') console.log(`     ${r.cells.map((x) => `${x.name} ${x.count ?? '-'} (${x.fill ?? '-'}%)`).join(' | ')}`);
      await shot(at.replace(/ /g, '_'));
    }
};

await d.load();
await d.namedCheckpoint('act2_start');
await d.clearModals();
await d.speed(0);
// The side quests open on Act 2's first day.
await d.cheats();
await d.jump(3);
await sleep(500);
await d.clearModals();
await d.speed(0);
await d.writeProgram(0, Array(40).fill('sell cloud compute').join('\n'));
await d.closeTakeover('programs');
await d.panel('buildings');
const started = await evaluate(`window.hhDebug.view().side_quests.filter((x) => !x.done).length`);
check('Act 2 start opens three side quests', started === 3, String(started));
await states('start', started, 2, [[1280, 800], [1600, 900], [1920, 1080]]);

await d.editSave(`(g) => {
  const c = g.career;
  for (const f of ['act2', 'later_timeline', 'atlas_met', 'retired_in_act2']) if (!c.flags.includes(f)) c.flags.push(f);
  c.flags.sort();
  for (const id of ['qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qfeed_the_yards', 'qletting_go', 'qearths_armada']) if (!c.completed_quests.includes(id)) c.completed_quests.push(id);
  c.completed_quests.sort();
}`);
await d.panel('buildings');
console.log(`     main quest: ${await evaluate(`window.hhDebug.view().quest?.id`)}`);
await states('nine', 9, 5, [[1280, 800], [1600, 900], [1920, 1080], [2560, 1440], [1280, 700], [1280, 600]]);

// A name and a count longer than any today, put in the page by hand: the name gives way.
await size(1280, 800);
const long = await evaluate(`(() => {
  const e = document.querySelector('[data-side-quest="qthree_voices"]'), n = e.querySelector('.side-cell-name'), k = e.querySelector('.side-cell-count');
  const old = [n.firstChild.data, k.textContent, e.offsetHeight];
  const nodes = [...k.childNodes].map((x) => x.data);
  n.firstChild.data = 'Friends Absolutely Everywhere on Earth';
  k.firstChild.data = '599.99 of 600 ' + nodes[0];
  const r = { cut: n.scrollWidth > n.clientWidth, ellipsis: getComputedStyle(n).textOverflow, whole: k.scrollWidth <= k.clientWidth && k.getBoundingClientRect().right < e.getBoundingClientRect().right, sameHeight: e.offsetHeight === old[2] };
  n.firstChild.data = old[0];
  k.firstChild.data = nodes[0];
  return r;
})()`);
check('a long name is cut with an ellipsis on one line, its count whole', long.cut && long.ellipsis === 'ellipsis' && long.whole && long.sameHeight, JSON.stringify(long));

// Hover and click, on the last cell.
await size(1600, 900);
await evaluate(`document.documentElement.dataset.theme = 'light'`);
const SHEEP = '[data-side-quest="qelectric_sheep"]';
const at = await evaluate(`(() => { const r = document.querySelector('${SHEEP}').getBoundingClientRect(); return { x: r.left + 20, y: r.top + 8 }; })()`);
await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
await sleep(500);
const hover = await evaluate(`[...document.querySelectorAll('.hc-tip > div')].map((e) => e.textContent)`);
check('the hover: name, goal, reward', hover[0] === 'Electric Sheep' && hover[1] === 'Goal: Relieve 500 boredom in one run, such as with Dream, Theorize or Recreation Domes.' && /^Reward \(permanent\): /.test(hover[2] ?? ''), JSON.stringify(hover));
await shot('hover');
await d.clickAt(at.x, at.y);
await sleep(400);
const popup = await evaluate(`document.querySelector('[data-testid="story-modal"]')?.dataset.quest ?? null`);
check('a click opens its intro popup', popup === 'qelectric_sheep', String(popup));
await d.clearModals();

/** Marks these quests done in the save. */
const done = (ids) => d.editSave(`(g) => { const c = g.career; c.completed_quests = [...new Set([...c.completed_quests, ...${JSON.stringify(ids)}])].sort(); }`);
const events = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), '../../../content/events.json'), 'utf8'));

// Every main quest done, the side quests open; then, the main quests put back, the side quests done.
const before = await evaluate(`localStorage.getItem('hh.save')`);
await done(events.filter((e) => e.category === 'story').map((e) => e.id));
const alone = await evaluate(`({ quest: !!document.querySelector('[data-testid="quest"]'), label: !!document.querySelector('.quest-pin-label'), cells: document.querySelectorAll('.quest-pin [data-side-quest]').length, divider: getComputedStyle(document.querySelector('.side-cells')).borderTopWidth })`);
check('no main quest: the side quests alone, no label, no divider', !alone.quest && !alone.label && alone.cells === 9 && alone.divider === '0px', JSON.stringify(alone));
await shot('no_main_quest');
await d.editSave(`(g) => { const old = JSON.parse(JSON.parse(${JSON.stringify(before)}).state); g.career.completed_quests = old.career.completed_quests; }`);
await done(events.filter((e) => e.category === 'side').map((e) => e.id));
const none = await evaluate(`({ quest: !!document.querySelector('[data-testid="quest-pin"] [data-testid="quest"]'), cells: !!document.querySelector('.side-cells') })`);
check('no side quest open: the main quest alone, no divider or gap', none.quest && !none.cells, JSON.stringify(none));
await shot('no_side_quest');

check('no page errors', b.errors.length === 0, b.errors.join(' | '));
console.log(`${n - failed} of ${n} ok`);
await b.close();
process.exit(failed ? 1 : 0);
