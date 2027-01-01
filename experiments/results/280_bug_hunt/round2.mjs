// 280's round 2 against a `vite preview` (HH_URL), at HH_WIDTH (default 1280) in HH_THEME
// (default light). Cheats on, from 2.1's saved checkpoint (2120):
//   A. Over-cap stock (267): every building bought by its card until refused; any card naming
//      "Needs more ... storage" read against its cost line (marked short) and audited.
//   B. The Cortex (266, scenario cortex): every node hovered, its tip audited.
// Each step audited (web/scripts/audit.mjs), shots in out/280_bug_hunt/round2-<width>-<theme>/.
// Run from web/:
//   HH_URL=http://localhost:60126/ node ../experiments/results/280_bug_hunt/round2.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('round2');
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'AB';
const out = resolve(here, `../../../out/280_bug_hunt/round2-${WIDTH}-${THEME}`);
mkdirSync(out, { recursive: true });
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9800 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, click, load, panel, text } = page;
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
let n = 0;
const seenAudit = new Set();
const shot = async (name, { quiet = false } = {}) => {
  if (!quiet) await capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
  for (const f of await evaluate(AUDIT)) {
    const k = `${f.kind}: ${f.what}`;
    if (seenAudit.has(k)) continue;
    seenAudit.add(k);
    console.log(`  audit ${name}: ${k}`);
    failures.push(`audit ${name}: ${f.kind}`);
  }
};

try {
  await load();
  await page.readStory();
  if (THEME !== 'light') {
    await panel('options');
    await click(`#theme [data-theme-pick="${THEME}"]`, `theme ${THEME}`);
  }
  await page.toAct2();
  if (ONLY.includes('A')) {
    // Every resource plenty (a stock may sit over its cap: 267), then buy each card until refused.
    const res = await evaluate(`[...document.querySelectorAll('[data-res]')].map((e) => e.dataset.res)`);
    for (const r of new Set([...res, 'credits', 'regolith', 'ice', 'he3', 'titanium', 'circuits', 'propellant', 'science', 'land'])) {
      await evaluate(`window.hhDebug.cheat({ kind: 'grant', resource: ${JSON.stringify(r)}, amount: '1000000' })`);
    }
    await sleep(300);
    await panel('buildings');
    await shot('buildings-granted');
    const ids = await evaluate(`[...document.querySelectorAll('.card.building[data-id]')].map((c) => c.dataset.id)`);
    const over = [];
    for (const id of ids) {
      for (let i = 0; i < 40; i++) {
        const before = await evaluate(`Number(document.querySelector('.card.building[data-id="${id}"]')?.dataset.owned ?? -1)`);
        await evaluate(`document.querySelector('[data-testid="buy-${id}"]')?.click()`);
        await sleep(60);
        const after = await evaluate(`Number(document.querySelector('.card.building[data-id="${id}"]')?.dataset.owned ?? -1)`);
        if (after === before) break;
      }
      const hint = await text(`.card.building[data-id="${id}"] .buy-hint`);
      if (/storage/.test(hint ?? '')) over.push(`${id}: ${hint}`);
    }
    console.log(`  over-cap cards: ${over.length}\n    ${over.join('\n    ')}`);
    await shot('buildings-bought');
    if (over.length > 0) {
      const id = over[0].split(':')[0];
      const red = await evaluate(`[...document.querySelectorAll('.card.building[data-id="${id}"] .short')].map((e) => e.textContent.trim()).join(' | ')`);
      console.log(`  ${id}: short-marked: ${red}`);
      await evaluate(`document.querySelector('.card.building[data-id="${id}"]').scrollIntoView({ block: 'center' })`);
      await sleep(200);
      await shot(`over-cap-${id}`);
    }
    await panel('research');
    await shot('research-granted');
    const rover = await evaluate(`[...document.querySelectorAll('.buy-hint')].map((e) => e.textContent).filter((t) => /storage/.test(t))`);
    console.log(`  research storage hints: ${JSON.stringify(rover)}`);
  }
  if (ONLY.includes('B')) {
    await page.debugMenu();
    await page.setValue('#scenario', 'cortex');
    await click('#start-scenario', 'Start scenario');
    await sleep(1500);
    await waitFor(READY, 'the scenario', 30000);
    await page.readStory();
    await page.speed(0);
    await panel('cortex');
    await waitFor(`!!document.querySelector('[data-testid="cortex"]')`, 'the Cortex', 5000);
    await sleep(500);
    await shot('cortex');
    // The wheel whole on screen, or reachable by a scroll (280: its foot under the bottom bar at 1280x900).
    const geo = await evaluate(`(() => {
      const svg = document.querySelector('[data-testid="cortex"] svg');
      const r = svg?.getBoundingClientRect();
      const bar = document.querySelector('.status')?.getBoundingClientRect();
      let sc = null;
      for (let e = svg?.parentElement; e; e = e.parentElement) { const cs = getComputedStyle(e); if (/(auto|scroll)/.test(cs.overflowY) && e.scrollHeight > e.clientHeight) { sc = { cls: e.className, sh: e.scrollHeight, ch: e.clientHeight }; break; } }
      return { svg: r && { top: r.top, bottom: r.bottom, h: r.height }, barTop: bar?.top, scroller: sc };
    })()`);
    console.log(`  cortex geometry: ${JSON.stringify(geo)}`);
    const nodes = await evaluate(`[...document.querySelectorAll('[data-testid="cortex"] [data-node]')].map((e) => e.dataset.node)`);
    console.log(`  cortex nodes: ${nodes.length}`);
    let tips = 0;
    for (const id of nodes) {
      const p = await evaluate(`(() => { const e = document.querySelector('[data-testid="cortex"] [data-node="${id}"]'); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
      if (!p || p.x < 0 || p.y < 0 || p.x > WIDTH || p.y > 900) continue;
      await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p.x, y: p.y });
      await sleep(120);
      const tip = await evaluate(`(() => { const t = document.querySelector('[data-testid="cortex-tip"]'); if (!t || t.classList.contains('cx-hidden')) return null; const r = t.getBoundingClientRect(); return { text: t.textContent, l: r.left, t: r.top, r: r.right, b: r.bottom }; })()`);
      if (!tip) continue;
      tips++;
      if (/undefined|NaN|\[object|\{[a-z_]+\}/.test(tip.text)) check(false, `cortex tip ${id}: broken text: ${tip.text.slice(0, 120)}`);
      if (tip.l < 0 || tip.t < 0 || tip.r > WIDTH + 1 || tip.b > 901) check(false, `cortex tip ${id}: off screen ${JSON.stringify(tip)}`);
      await shot(`cortex-tip-${id}`, { quiet: true });
    }
    console.log(`  cortex tips read: ${tips} of ${nodes.length}`);
    check(tips > 0, 'some Cortex tips shown');
  }
} catch (e) {
  failures.push(String(e));
  console.log(`FAIL ${e.message}`);
  await capture(b, resolve(out, 'error.png')).catch(() => {});
} finally {
  for (const e of b.errors) console.log(`  console: ${e}`);
  await b.close();
}
console.log(failures.length ? `RESULT: ${failures.length} FAIL` : 'RESULT: ok');
process.exit(failures.length ? 1 : 0);
