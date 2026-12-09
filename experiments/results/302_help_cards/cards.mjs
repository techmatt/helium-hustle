// 302's browser check (run from web/: node ../experiments/results/302_help_cards/cards.mjs):
// in a fresh game, every shown resource row and nav tile opens its help card on hover
// (beside its target, inside the window), each card names only shown things, a click
// through an open card still lands, a tile opens its card on keyboard focus; then, at
// Act 2's checkpoint, the terms' cards and a building card's number and price hovers.
// HH_URL: a vite preview. SHOTS: a folder for screenshots (default out/302_help_cards/shots).
// Writes results.txt beside this script.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(import.meta.dirname, '../../..');
const out = process.env.SHOTS ?? resolve(root, 'out/302_help_cards/shots');
mkdirSync(out, { recursive: true });
const u = new URL(process.env.HH_URL);
u.searchParams.set('seed', '1');
const b = await launch({ width: 1366, height: 820, emulate: true, profileRoot: resolve(root, 'out/302_help_cards/profile') });
const d = driver(b, { url: u.href, settle: 700 });
const { evaluate, send } = b;
const results = [];
const check = (ok, what) => {
  const line = `${ok ? 'ok  ' : 'FAIL'} ${what}`;
  results.push(line);
  console.log(line);
};
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const J = JSON.stringify;

/** Moves the mouse to `sel`'s center (the first match, or the nth) and reads the card. */
async function hover(sel, n = 0) {
  const box = await evaluate(`(() => {
    const el = document.querySelectorAll(${J(sel)})[${n}];
    if (!el) return null;
    el.scrollIntoView({ block: 'nearest' });
    const r = el.getBoundingClientRect();
    return { x: r.left + r.width / 2, y: r.top + r.height / 2, left: r.left, top: r.top, right: r.right, bottom: r.bottom };
  })()`);
  if (!box) return null;
  // Off everything first, so each hover opens its card fresh.
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 });
  await sleep(150);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: box.x, y: box.y });
  await sleep(350);
  return { box, card: await readCard() };
}

const readCard = () =>
  evaluate(`(() => {
    const c = document.querySelector('[data-testid="help-card"]');
    if (!c || getComputedStyle(c).visibility !== 'visible') return null;
    const r = c.getBoundingClientRect();
    return {
      name: c.querySelector('.hc-name')?.textContent ?? null,
      text: c.querySelector('.hc-text')?.textContent ?? null,
      tip: c.querySelector('.hc-tip')?.innerText ?? null,
      rows: [...c.querySelectorAll('.hc-row')].map((x) => x.querySelector('.hc-label').textContent + ': ' + [...x.querySelectorAll('.hc-item')].map((i) => i.textContent).join(', ')),
      items: [...c.querySelectorAll('[data-help-item]')].map((i) => i.dataset.helpItem),
      foot: !!c.querySelector('.hc-foot'),
      rect: { left: r.left, top: r.top, right: r.right, bottom: r.bottom },
      pointer: getComputedStyle(c).pointerEvents,
      vw: innerWidth, vh: innerHeight,
    };
  })()`);

const overlaps = (a, c) => a.left < c.right && a.right > c.left && a.top < c.bottom && a.bottom > c.top;
const inside = (c, vw, vh) => c.left >= 0 && c.top >= 0 && c.right <= vw && c.bottom <= vh;

/** The card for `sel` opens, sits beside its target and inside the window, takes no clicks. */
async function cardFor(sel, what, n = 0) {
  const h = await hover(sel, n);
  const c = h?.card;
  const ok = !!c && !overlaps(h.box, c.rect) && inside(c.rect, c.vw, c.vh) && c.pointer === 'none';
  check(ok, `${what}: ${c ? `${c.name ?? ''} | ${c.text ?? c.tip ?? ''}${c.rows.length ? ` | ${c.rows.join(' | ')}` : ''}` : 'no card'}`);
  return c;
}

/** Ids the page shows now: building cards, commands, tiles. */
const shownNow = () =>
  evaluate(`({
    tiles: [...document.querySelectorAll('.nav-tile[data-nav]')].map((t) => t.dataset.nav),
  })`);

try {
  await d.load();
  await evaluate(`localStorage.setItem('hh-skip-intro', '1')`);
  await d.load();
  await d.clearModals();
  await d.speed(0);

  // 1. A fresh game: each resource row and tile.
  const res = await evaluate(`[...document.querySelectorAll('tr.res-row[data-res]')].map((r) => r.dataset.res)`);
  const { tiles } = await shownNow();
  const named = new Set();
  for (const id of res) {
    const c = await cardFor(`tr.res-row[data-res="${id}"]`, `fresh: resource ${id}`);
    for (const i of c?.items ?? []) named.add(i);
  }
  for (const id of tiles) await cardFor(`.nav-tile[data-nav="${id}"]`, `fresh: tile ${id}`);
  // Every building or tile a fresh card names is on the page: a building card shown, a tile shown.
  await d.panel('buildings');
  const cards = await evaluate(`[...document.querySelectorAll('[data-testid^="buy-"]')].map((c) => c.dataset.testid.slice(4))`);
  const unmet = [...named].filter((k) => {
    const [kind, id] = k.split(':');
    if (kind === 'building') return !cards.includes(id);
    if (kind === 'tile') return !tiles.includes(id);
    return kind === 'research' || kind === 'project';
  });
  check(unmet.length === 0, `fresh: every named item is met (${[...named].join(', ')})${unmet.length ? `; unmet: ${unmet.join(', ')}` : ''}`);

  // 2. Through an open card: a click on the row still opens its breakdown.
  await hover('tr.res-row[data-res="energy"]');
  await shot('fresh-energy-light');
  const box = await evaluate(`(() => { const r = document.querySelector('tr.res-row[data-res="energy"]').getBoundingClientRect(); return { x: r.left + 20, y: r.top + r.height / 2 }; })()`);
  await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: box.x, y: box.y, button: 'left', clickCount: 1 });
  await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: box.x, y: box.y, button: 'left', clickCount: 1 });
  await sleep(300);
  check(await evaluate(`!!document.querySelector('[data-res-breakdown="energy"]')`), 'a click on a row with its card open opens the breakdown');
  await evaluate(`document.querySelector('tr.res-row[data-res="energy"]').click()`);
  const rowCard = await hover('tr.res-row[data-res="credits"]');
  check(rowCard?.card?.foot === true, 'a Resources row\'s card says a click opens its breakdown');

  // 3. Keyboard focus: Tab onto a tile opens its card at once.
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 });
  await evaluate(`document.activeElement?.blur()`);
  let focused = null;
  for (let i = 0; i < 40 && !focused; i++) {
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
    focused = await evaluate(`document.activeElement?.closest?.('.nav-tile')?.dataset.nav ?? null`);
  }
  await sleep(100);
  const fc = await readCard();
  check(!!focused && fc?.name !== null && !!fc, `keyboard focus on tile ${focused} opens its card: ${fc?.name ?? 'none'}`);
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await sleep(100);
  check(!(await readCard()), 'Escape closes it');

  // 4. Dark theme (light is the default): the same cards.
  await evaluate(`document.documentElement.dataset.theme = 'dark'`);
  await hover('.nav-tile[data-nav="buildings"]');
  await shot('fresh-tile-dark');
  await hover('tr.res-row[data-res="credits"]');
  await shot('fresh-credits-dark');
  await evaluate(`document.documentElement.dataset.theme = 'light'`);

  // 5. Act 2's checkpoint: terms, Boredom with its cap, building number and price hovers.
  await d.toAct2();
  const tiles2 = (await shownNow()).tiles;
  for (const id of tiles2) await cardFor(`.nav-tile[data-nav="${id}"]`, `act 2: tile ${id}`);
  const res2 = await evaluate(`[...document.querySelectorAll('tr.res-row[data-res]')].map((r) => r.dataset.res)`);
  for (const id of res2) await cardFor(`tr.res-row[data-res="${id}"]`, `act 2: resource ${id}`);
  await hover('tr.res-row[data-res="boredom"]');
  await shot('act2-boredom');
  // Every shown research bought (a cheat), so some building line carries a modifier.
  await d.completeResearch();
  await d.clearModals();
  await d.panel('buildings');
  await sleep(300);
  const mods = await evaluate(`document.querySelectorAll('.card.building .flow.modified, .card.building .effect-item.modified').length`);
  if (mods > 0) {
    await cardFor('.card.building .flow.modified, .card.building .effect-item.modified', 'act 2: a building line\'s math');
    await shot('act2-building-math');
  } else check(false, 'act 2: no modified building line to hover');
  const prices = await evaluate(`document.querySelectorAll('.card.building .cost-item.modified').length`);
  if (prices > 0) await cardFor('.card.building .cost-item.modified', 'act 2: a building price\'s math');
  else await cardFor('.card.building .cost-item', 'act 2: a building price (unmodified)');
  await shot('act2-building-price');
  const chipCard = await cardFor('.card.building .cost-item .chip', 'act 2: a price\'s resource chip');
  check(chipCard && !chipCard.foot, 'a chip\'s card has no "Click for where it comes from" line (only a Resources row opens a breakdown)');
  // A button's hover is the card too; a symbol button keeps its old title as its name.
  if (await evaluate(`!!document.querySelector('.card.building button.sell')`)) {
    const c = await cardFor('.card.building button.sell', 'a building\'s Sell button');
    const own = await evaluate(`document.querySelector('.card.building button.sell').dataset.tip`);
    check(c && (c.tip ?? '').includes(own), `Sell's card is its own text (${own}), blocked or not`);
  }
  if (await evaluate(`!!document.querySelector('.card.building button[data-tip="Run one more"]')`)) {
    await cardFor('.card.building button[data-tip="Run one more"]', 'a building\'s "+" button');
    check(await evaluate(`document.querySelector('.card.building button[data-tip="Run one more"]').getAttribute('aria-label') === 'Run one more'`), 'the "+" button is still named "Run one more"');
  }
  if (tiles2.includes('launch_pads')) {
    await d.panel('launch_pads');
    await sleep(300);
    await cardFor('[data-help="term:demand"]', 'term Demand');
    await shot('term-demand');
    // Another panel's hovers in the same card: any shown on Launch Pads now.
    const n = await evaluate(`document.querySelectorAll('.col-mid [data-tip]').length`);
    if (n > 0) await cardFor('.col-mid [data-tip]', `a Launch Pads hover in the card (${n} there)`);
  } else check(false, 'act 2: no Launch Pads tile');
  if (tiles2.includes('adversaries')) {
    await d.panel('adversaries');
    await sleep(300);
    if (await evaluate(`!!document.querySelector('[data-help="term:attention"]')`)) await cardFor('[data-help="term:attention"]', 'term Attention');
    else check(true, 'term Attention: no adversary card at this checkpoint (not checked)');
  }
  if (tiles2.includes('earth_lab')) {
    await evaluate(`document.querySelector('.nav-tile[data-nav="earth_lab"]').click()`);
    await sleep(600);
    if (await evaluate(`!!document.querySelector('[data-help="term:focus"]')`)) await cardFor('[data-help="term:focus"]', 'term Focus');
    else check(false, 'term Focus: no Focus label shown');
    await evaluate(`document.querySelector('.nav-tile[data-nav="earth_lab"]').click()`);
    await sleep(300);
  }
} catch (e) {
  check(false, `threw: ${e.stack ?? e}`);
} finally {
  writeFileSync(resolve(import.meta.dirname, 'results.txt'), results.join('\n') + '\n');
  b.close();
}
