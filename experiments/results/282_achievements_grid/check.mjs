// 282's browser check of the Achievements grid and auto-research, against a `vite preview`
// (HH_URL). From 2.1's saved checkpoint, the save is patched (on a same-origin static file, so
// the game's own pagehide save can't overwrite it, as 275's check.mjs) to hold five of row 1's
// entries and five of row 3's. Then: the Achievements view shows its rows of six with the row
// rule, row 1 and row 3 paid, row 2 shown (its stage, 2.1, is active), each unearned entry with
// a progress bar or none; the Research panel shows an Auto flag, and ticking it flags the item.
// Shots go to out/282_achievements_grid/shots. Run from web/:
//   HH_URL=http://localhost:58210/ node ../experiments/results/282_achievements_grid/check.mjs
import { mkdirSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check282');
const out = resolve(here, '../../../out/282_achievements_grid');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url, settle: 700 });
const { load, toAct2, panel, waitFor } = d;
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));

const ROW1 = ['strip_mining', 'first_profit', 'top_of_market', 'powerhouse', 'boomtown'];
const ROW3 = ['show_of_force', 'deep_thought', 'railgun', 'shipwright', 'capstone'];

await load();
await toAct2();
await evaluate(`window.dispatchEvent(new Event('pagehide'))`);
await sleep(500);
const still = readdirSync(resolve(here, '../../../web/dist/assets')).find((f) => /\.webp$/.test(f));
await b.send('Page.navigate', { url: new URL(`assets/${still}`, url).href });
await sleep(1500);
const patched = await evaluate(`(() => {
  const save = JSON.parse(localStorage.getItem('hh.save'));
  const st = JSON.parse(save.state);
  const a = st.career.achievements;
  for (const x of ${JSON.stringify([...ROW1, ...ROW3])}) if (!a.includes(x)) a.push(x);
  a.sort();
  if (!st.run.enabled_panels.includes('research')) st.run.enabled_panels.push('research');
  st.run.enabled_panels.sort();
  save.state = JSON.stringify(st);
  localStorage.setItem('hh.save', JSON.stringify(save));
  return 'ok';
})()`);
check('save patched', patched === 'ok', patched);
await load();
await panel('achievements');
await waitFor(`!!document.querySelector('[data-testid="achievement-row"]')`, 'the grid');
const g = await evaluate(`(() => {
  const p = document.querySelector('[data-panel="achievements"]');
  const rows = [...p.querySelectorAll('[data-testid="achievement-row"]')];
  return {
    rows: rows.map((r) => r.dataset.row + ':' + r.querySelectorAll('[data-testid="badge"]').length + (r.classList.contains('is-paid') ? ':paid' : '')),
    rule: p.querySelector('[data-testid="achievements-rule"]')?.textContent ?? '',
    bars: p.querySelectorAll('.badge-progress').length,
    hidden: p.querySelector('[data-testid="achievements-hidden"]')?.textContent ?? '',
    earned: p.querySelectorAll('.badge.is-earned').length,
  };
})()`);
check('rows of six, rows 1 and 3 paid, row 2 shown', g.rows.includes('row1:6:paid') && g.rows.includes('row3:6:paid') && g.rows.includes('row2:6') && g.rows.every((r) => r.split(':')[1] === '6'), g.rows.join(' '));
check('the one-missing rule shown', /at most one entry missing/.test(g.rule), g.rule.slice(0, 90));
check('progress on unearned entries', g.bars > 0, `${g.bars} bars`);
check('earned entries marked', g.earned === 10, `${g.earned} earned`);
check('later rows said to open', /more row/.test(g.hidden), g.hidden);
await shot('achievements');
await panel('research');
await sleep(500);
const flag = await evaluate(`(() => {
  const box = document.querySelector('[data-testid^="auto-"] input');
  if (!box) return null;
  const id = box.closest('[data-testid^="auto-"]').dataset.testid.slice(5);
  box.click();
  return id;
})()`);
check('research shows an Auto flag once row 3 pays', !!flag, flag ?? 'none');
await sleep(800);
const on = flag && (await evaluate(`document.querySelector('[data-testid="auto-${flag}"] input')?.checked ?? false`));
check('ticking it flags the item', !!on);
await shot('research_auto');
const bad = results.filter((r) => !r.ok).length;
console.log(`${results.length - bad}/${results.length} ok; page errors: ${b.errors.length}`);
for (const e of b.errors) console.log('  ' + e);
await b.close();
process.exit(bad || b.errors.length ? 1 : 0);
