// 535's page check: Stats and Retirement at three widths in both themes, from several starts.
// Each page's cards are read as boxes: the biggest empty rectangle between or beside them (the
// strip under the last card left out), anything past its box's edge, and a sideways scroll.
//   HH_URL=http://localhost:<port>/ node experiments/results/535_stats_page_layout_and_retirement_hovers/check.mjs [--only START] [--shots]
// Starts: mid_act2 (timeline 4's first run, right after a fall), played on two retirements; act2_start;
// the scenario late_unlocks. Shots go to out/535_stats_page_layout_and_retirement_hovers/shots/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/535_stats_page_layout_and_retirement_hovers');
const args = process.argv.slice(2);
const only = args.includes('--only') ? args[args.indexOf('--only') + 1] : null;
const shots = args.includes('--shots');
mkdirSync(resolve(out, 'shots'), { recursive: true });

const SIZES = [[1280, 720], [1920, 1080], [2560, 1270]];
const url = pageUrl('check', 'node check.mjs');
const b = await launch({ width: 2560, height: 1270, emulate: true, profileRoot: resolve(out, 'profile') });
const d = driver(b, { url, readyMs: 60000 });
const problems = [];

/** The page's boxes: every card and heading, its panel's edges; the largest empty rectangle among
 * them above the last card's end; what is cut off. */
const read = () =>
  b.evaluate(`(() => {
    const panel = document.querySelector('.panel[data-panel]');
    const P = panel.getBoundingClientRect();
    const boxes = [...panel.querySelectorAll('.card, .fold-head, h3, h4, .panel-head, .ret-banner, .test-modes, p.muted')]
      .filter((e) => e.offsetParent && !e.parentElement.closest('.card'))
      .map((e) => { const r = e.getBoundingClientRect(); const wide = !e.matches('.card'); return [wide ? P.left : r.left, r.top, wide ? Math.max(r.right, e.closest('.stats-run') ? r.right : P.right) : r.right, r.bottom].map((x) => Math.round(x)); });
    const cards = [...panel.querySelectorAll('.card')].filter((e) => e.offsetParent);
    const end = Math.max(...cards.map((e) => e.getBoundingClientRect().bottom));
    // Empty rectangles: between any two boxes' edges, none inside, wider and taller than a gap.
    const xs = [...new Set([Math.round(P.left), Math.round(P.right), ...boxes.flatMap((x) => [x[0], x[2]])])].sort((a, c) => a - c);
    const ys = [...new Set(boxes.flatMap((x) => [x[1], x[3]]))].filter((y) => y <= end).sort((a, c) => a - c);
    let best = { area: 0 };
    for (let i = 0; i < xs.length; i++) for (let j = i + 1; j < xs.length; j++) {
      const w = xs[j] - xs[i];
      if (w < 60) continue;
      const hit = boxes.filter((r) => r[0] < xs[j] && r[2] > xs[i]).sort((a, c) => a[1] - c[1]);
      let y = ys[0];
      for (const r of [...hit, [0, Math.round(end), 0, 0]]) {
        if (r[1] - y >= 30 && w * (r[1] - y) > best.area) best = { area: w * (r[1] - y), x: xs[i] - Math.round(P.left), y: y - Math.round(P.top), w, h: r[1] - y };
        y = Math.max(y, r[3]);
      }
    }
    const cut = [];
    for (const e of panel.querySelectorAll('td, th, strong, span, p, li, h3, h4, dd, dt, div')) {
      if (!e.offsetParent || !e.textContent.trim()) continue;
      const r = e.getBoundingClientRect();
      const box = (e.closest('.card') ?? panel).getBoundingClientRect();
      if (r.right > box.right + 1 || r.left < box.left - 1) cut.push(e.textContent.trim().slice(0, 40));
      if (getComputedStyle(e).overflowX === 'hidden' && e.scrollWidth > e.clientWidth + 1) cut.push('hidden: ' + e.textContent.trim().slice(0, 40));
    }
    let scroller = panel; while (scroller && scroller.scrollHeight <= scroller.clientHeight + 1) scroller = scroller.parentElement;
    // The emptiest card: how far its content ends above its own end.
    const slack = Math.max(0, ...cards.map((c) => { const range = document.createRange(); range.selectNodeContents(c); return Math.round(c.getBoundingClientRect().bottom - Math.max(...[...range.getClientRects()].filter((r) => r.height > 0 && r.width > 0).map((r) => r.bottom))); }));
    return { width: Math.round(P.width), hole: best, cut: [...new Set(cut)], sideways: panel.scrollWidth > panel.clientWidth + 1 || document.documentElement.scrollWidth > innerWidth + 1, slack, columns: [...panel.querySelectorAll('.packed')].map((x) => [...x.children].map((c) => [...c.children].map((k) => k.dataset.pack))) };
  })()`);

const rows = [];
async function pages(start) {
  for (const id of ['stats', 'retirement']) {
    for (const [w, h] of SIZES) {
      await b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
      await d.panel(id);
      for (const theme of ['light', 'dark']) {
        await b.evaluate(`document.documentElement.dataset.theme = '${theme}'`);
        await sleep(300);
        const r = await read();
        rows.push({ start, id, w, theme, ...r });
        if (theme === 'light') console.log(start, id, w, `panel ${r.width}`, `hole ${r.hole.w ?? 0}x${r.hole.h ?? 0} at ${r.hole.x},${r.hole.y}`, `slack ${r.slack}`, r.sideways ? 'SIDEWAYS' : '', r.cut.length ? `CUT ${JSON.stringify(r.cut)}` : '');
        if (r.sideways || r.cut.length || (r.hole.w ?? 0) * (r.hole.h ?? 0) > 290 * 110) problems.push(`${start} ${id} ${w} ${theme}: ${JSON.stringify({ hole: r.hole, cut: r.cut, sideways: r.sideways })}`);
        if (shots) {
          // The whole page: the window grown to its height.
          const tall = await b.evaluate(`(() => { const p = document.querySelector('.panel[data-panel]'); return Math.ceil(p.scrollHeight + p.getBoundingClientRect().top + p.parentElement.scrollTop + 60); })()`);
          await b.send('Emulation.setDeviceMetricsOverride', { width: w, height: Math.max(h, Math.min(tall, 5000)), deviceScaleFactor: 1, mobile: false });
          await sleep(200);
          await capture(b, resolve(out, 'shots', `${start}_${id}_${w}_${theme}.png`));
          await b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
        }
      }
    }
  }
}

/** The card a hover on `sel` opens, as text. */
const hover = async (sel) => {
  await b.evaluate(`document.querySelector(${JSON.stringify(sel)})?.scrollIntoView({ block: 'center' })`);
  await sleep(150);
  const at = await b.evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)})?.getBoundingClientRect(); return r && [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  if (!at) return null;
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await sleep(200);
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at[0], y: at[1] });
  await sleep(700);
  return b.evaluate(`(() => { const c = document.querySelector('#help-card'); return c && { kind: c.querySelector('[data-help-kind]')?.dataset.helpKind ?? null, text: c.innerText.replace(/\\s+/g, ' ') }; })()`);
};

const text = (sel) => b.evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText ?? null`);

async function check(start) {
  await d.speed(0);
  await d.panel('retirement');
  const names = await b.evaluate(`[...document.querySelectorAll('[data-testid="next-start"] [data-help]')].filter((e) => !e.closest('svg') && e.tabIndex === 0).map((e) => e.dataset.help)`);
  for (const help of names) {
    const c = await hover(`[data-testid="next-start"] [tabindex="0"][data-help="${help}"]`);
    console.log('  hover', help, '->', c ? `${c.kind ?? 'card'}: ${c.text.slice(0, 110)}` : 'NOTHING');
    if (!c || (/^(building|research):/.test(help) && !c.kind)) problems.push(`${start}: ${help} opens no card`);
  }
  await d.panel('stats');
  // Every source of a resource the engine's breakdown lists with a figure to show is on the page.
  const missing = await b.evaluate(`(() => {
    const v = window.hhDebug.view(); const out = [];
    const shows = (x, n) => Math.abs(x) >= 0.5 * 10 ** -n;
    for (const br of v.breakdown) for (const r of br.rows) {
      const n = br.resource === 'boredom' ? 2 : 1;
      if (!shows(r.produced - r.consumed, n) && !shows(r.avg_produced - r.avg_consumed, n)) continue;
      const sel = br.resource === 'boredom' ? '[data-testid="boredom-sources"]' : '.breakdown[data-breakdown="' + br.resource + '"]';
      const row = [...document.querySelectorAll(sel + ' tr[data-source]')].find((t) => t.dataset.source === r.source);
      if (!row || !row.innerText.includes(r.label)) out.push(br.resource + ':' + r.source);
    }
    return out;
  })()`);
  if (missing.length) problems.push(`${start}: sources missing ${missing}`);
  console.log('  sources missing:', missing.length, '\n' + [await text('[data-testid="stats-boredom"]'), await text('[data-testid="stats-runs"]'), await text('[data-testid="stats-modifiers"]')].join('\n---\n'));
  await pages(start);
}

try {
  await d.load();
  if (!only || only === 'mid_act2') {
    await d.namedCheckpoint('mid_act2');
    await d.clearModals({});
    await check('mid_act2_fresh');
    await d.speed(200).catch(() => d.speed(10));
    await b.evaluate(`(() => { const c = document.querySelector('#autoplay-click-through'); if (!c.checked) c.click(); document.querySelector('#autoplay-toggle').click(); })()`);
    for (let i = 0; i < 90; i++) {
      await d.clearModals({}).catch(() => {});
      const [run, day] = await b.evaluate(`(() => { const v = window.hhDebug.view(); return [v.run, v.day]; })()`);
      if (run >= 3 && day > 400) break;
      await sleep(1000);
    }
    await b.evaluate(`document.querySelector('#autoplay-toggle')?.click()`);
    await d.clearModals({}).catch(() => {});
    await d.speed(0);
    // A startup program, so Mind lists one: the running program saved and marked in the Library.
    await d.panel('programs');
    const press = async (id) => {
      const ok = await b.evaluate(`(() => { const e = document.querySelector('[data-testid="${id}"]'); e?.click(); return !!e; })()`);
      if (!ok) problems.push(`no ${id} to press`);
      await sleep(300);
    };
    if (!(await b.evaluate(`!!document.querySelector('[data-testid="loadout-name"]')`))) await press('library-fold');
    await b.evaluate(`(() => { const e = document.querySelector('[data-testid="loadout-name"]'); e.value = 'Opener'; e.dispatchEvent(new Event('input', { bubbles: true })); })()`);
    await sleep(300);
    await press('loadout-save-new');
    const slot = await b.evaluate('window.hhDebug.view().library.length - 1');
    await press(`loadout-menu-${slot}`);
    await press(`loadout-startup-${slot}`);
    if ((await b.evaluate('window.hhDebug.view().startup')) !== slot) problems.push('no startup program set');
    await check('mid_act2_played');
  }
  if (!only || only === 'late_unlocks') {
    await d.startScenario('late_unlocks');
    await d.jump(30).catch(() => {});
    await d.clearModals({}).catch(() => {});
    await check('late_unlocks');
  }
} catch (e) {
  problems.push(String(e.stack ?? e));
}
writeFileSync(resolve(out, 'check.json'), JSON.stringify(rows, null, 1));
console.log(problems.length ? `PROBLEMS\n${problems.join('\n')}` : 'no problems');
await b.close?.();
process.exit(problems.length ? 1 : 0);
