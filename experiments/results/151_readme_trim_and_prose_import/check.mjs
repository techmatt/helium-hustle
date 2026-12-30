// 151's browser check against a `vite preview` build (HH_URL), at 1440x900 (a laptop): in
// the `rich` scenario the Buildings rows' headers (Core and Capacity in one row), each card's
// width, and which cards' bottom rows (costs, hint, Sell 1 / Sell All) or effect lines wrap;
// then a shot of each main panel. Shots in out/151_readme_trim_and_prose_import/.
//   HH_URL=http://localhost:<port>/ node experiments/results/151_readme_trim_and_prose_import/check.mjs [tag]
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const tag = process.argv[2] ?? 'after';
const here = dirname(fileURLToPath(import.meta.url));
const OUT = 'out/151_readme_trim_and_prose_import/browser';
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
mkdirSync(OUT, { recursive: true });
// HH_W: another window width (the card minimum's columns at a wider screen).
const b = await launch({ width: Number(process.env.HH_W ?? 1440), height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { click, setValue, load, debugMenu, readStory, speed, panel } = d;
const shot = async (name, keep = true) => {
  await sleep(300);
  const file = keep ? resolve(here, '../../../out/151_readme_trim_and_prose_import', `151_${name}.png`) : resolve(OUT, `151_${name}.png`);
  await capture(b, file);
  if (!keep) return;
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/151_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
try {
  await load(url);
  await readStory();
  await debugMenu();
  await speed(0);
  await setValue('#scenario', process.env.HH_SCENARIO ?? 'everything');
  await click('#start-scenario');
  await sleep(800);
  await readStory();
  // HH_MINW tries another card minimum without a rebuild.
  if (process.env.HH_MINW)
    await evaluate(`(() => { const s = document.createElement('style'); s.textContent = "[data-panel='buildings'] .cards { grid-template-columns: repeat(auto-fill, minmax(${process.env.HH_MINW}px, 1fr)) !important; }"; document.head.append(s); })()`);
  await panel('buildings');
  await sleep(500);
  const report = await evaluate(`(() => {
    const p = document.querySelector('[data-panel="buildings"]');
    const rows = [...p.querySelectorAll('.fold-head')].map((h) => h.textContent.trim());
    const lineH = (el) => parseFloat(getComputedStyle(el).lineHeight) || 20;
    const probe = p.querySelector('.cards-probe .cards');
    const cols = getComputedStyle(probe).gridTemplateColumns.split(' ').length;
    rows.unshift('probe ' + probe.offsetWidth + ' px, ' + cols + ' columns');
    const cards = [...p.querySelectorAll('.card.building')].map((c) => {
      const row = c.querySelector('.card-cost');
      const kids = row ? [...row.children].filter((k) => k.offsetWidth > 0).map((k) => k.getBoundingClientRect()) : [];
      // A line per run of children that start below the previous line's bottom.
      const tops = new Set();
      let bottom = -Infinity;
      for (const r of kids) if (r.top >= bottom - 1) { tops.add(r.top); bottom = r.bottom; } else bottom = Math.max(bottom, r.bottom);
      const flows = [...c.querySelectorAll('.flow')].filter((f) => f.offsetHeight > lineH(f) * 1.6).map((f) => f.textContent.trim());
      const sells = [...c.querySelectorAll('.sell')].filter((s) => s.offsetHeight > lineH(s) * 1.6).length;
      return { id: c.dataset.id, w: c.offsetWidth, bottomLines: tops.size, wrappedFlows: flows, wrappedSell: sells };
    });
    return { width: p.offsetWidth, rows, cards };
  })()`);
  console.log(`panel ${report.width} px; rows: ${report.rows.join(' | ')}`);
  for (const c of report.cards) {
    const bad = c.bottomLines > 1 || c.wrappedFlows.length || c.wrappedSell;
    console.log(`${bad ? 'WRAP' : 'ok  '} ${c.id} ${c.w}px bottom rows ${c.bottomLines}${c.wrappedSell ? ' sell-wrapped' : ''}${c.wrappedFlows.length ? ' flows: ' + c.wrappedFlows.join(' / ') : ''}`);
  }
  await shot(`buildings_1440_${tag}`, tag === 'after');
  for (const id of ['commands', 'research', 'projects', 'launch_pads', 'programs', 'story', 'stats']) {
    try {
      await panel(id);
    } catch (e) {
      console.log(`no ${id} panel: ${e.message}`);
      continue;
    }
    await sleep(400);
    const over = await evaluate(`(() => {
      const w = document.documentElement.clientWidth;
      const out = [...document.querySelectorAll('[data-panel="${id}"] *')].filter((e) => e.getBoundingClientRect().right > w + 1 && e.offsetWidth > 0).length;
      return { overflowX: document.documentElement.scrollWidth > w, past: out };
    })()`);
    console.log(`${id}: page scrolls sideways ${over.overflowX}, elements past the right edge ${over.past}`);
    await shot(`${id}_1440_${tag}`, false);
  }
  if (b.errors?.length) console.log('page errors:', b.errors);
} finally {
  await b.close();
}
