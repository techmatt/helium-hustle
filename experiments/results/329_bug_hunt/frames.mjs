// 329: where the time goes in two slow first moments 322 deferred: a page's first switch
// to Blocks mode (~450 ms, later ones ~20 ms) and the arrival battle's first frames (a
// ~250 ms frame). Chrome's long-animation-frame entries (LoAF) split each long frame into
// script, style and layout, and paint; each script names its source.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/329_bug_hunt/frames.mjs
// HH_ONLY: B (Blocks), F (the battle); default BF. Output: out/329_bug_hunt/frames/log.txt.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('frames');
const ONLY = process.env.HH_ONLY ?? 'BF';
const out = resolve(here, '../../../out/329_bug_hunt/frames');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1280, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9780 });
const { evaluate } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { click, load, panel, setValue, clearModals, heldJump, exists } = page;
const lines = [];
const say = (s) => {
  console.log(s);
  lines.push(s);
};
const loafOn = () =>
  evaluate(`(() => { window.__loaf = []; window.__obs?.disconnect();
    window.__obs = new PerformanceObserver((l) => { for (const e of l.getEntries()) window.__loaf.push({ startTime: e.startTime, duration: e.duration,
      blockingDuration: e.blockingDuration, renderStart: e.renderStart, styleAndLayoutStart: e.styleAndLayoutStart,
      scripts: [...e.scripts].map((s) => ({ duration: s.duration, forcedStyleAndLayoutDuration: s.forcedStyleAndLayoutDuration, invokerType: s.invokerType,
        invoker: s.invoker, sourceURL: s.sourceURL, sourceCharPosition: s.sourceCharPosition, sourceFunctionName: s.sourceFunctionName })) }); });
    window.__obs.observe({ type: 'long-animation-frame' }); })()`);
const loafOff = async (what) => {
  await sleep(300);
  const es = await evaluate(`(() => { window.__obs?.disconnect(); return window.__loaf ?? []; })()`);
  for (const e of es) {
    const style = e.renderStart && e.styleAndLayoutStart ? Math.round(e.startTime + e.duration - e.styleAndLayoutStart) : 0;
    const render = e.renderStart ? Math.round(e.styleAndLayoutStart - e.renderStart) : 0;
    say(`${what}: frame ${Math.round(e.duration)} ms (blocking ${Math.round(e.blockingDuration)}), render callbacks ${render} ms, style+layout+paint ${style} ms`);
    for (const s of e.scripts ?? []) {
      say(`   script ${Math.round(s.duration)} ms (forced style/layout ${Math.round(s.forcedStyleAndLayoutDuration)}), ${s.invokerType} ${s.invoker} @ ${String(s.sourceURL).split('/').pop()}:${s.sourceCharPosition} ${s.sourceFunctionName}`);
    }
  }
  if (es.length === 0) say(`${what}: no frame over 50 ms`);
};
const PROG = ['while credits < 1000000', '  if energy < 1%', '    while science < 5', '      sell cloud compute', '  else', '    sell cloud compute', 'build solar panel'];

try {
  if (ONLY.includes('G')) {
    // Every non-ASCII character in web/src's sources (and content's), each laid out once in
    // a fresh page in the UI font, timed: a system-font search shows as a slow one.
    const { readdirSync, readFileSync } = await import('node:fs');
    const files = (d) => readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(resolve(d, e.name)) : [resolve(d, e.name)]));
    const srcs = [...files(resolve(here, '../../../web/src')).filter((f) => /\.(tsx?|css)$/.test(f) && !/wasm/.test(f)), ...files(resolve(here, '../../../content')).filter((f) => /\.json$/.test(f))];
    const set = new Set();
    for (const f of srcs) for (const ch of readFileSync(f, 'utf8')) if (ch.codePointAt(0) > 126 && !/\s/.test(ch)) set.add(ch);
    const chars = [...set].join('');
    say(`${set.size} characters from ${srcs.length} files`);
    await load();
    await sleep(1000);
    const res = await evaluate(`(() => { const out = [];
      for (const ch of ${JSON.stringify(chars)}) { const s = document.createElement('span'); s.textContent = ch;
        const t0 = performance.now(); document.body.appendChild(s); void s.offsetWidth; out.push([ch, ch.codePointAt(0).toString(16), Math.round(performance.now() - t0)]); s.remove(); }
      return out; })()`);
    const slow = res.filter((x) => x[2] >= 20);
    say(`first layouts over 20 ms: ${JSON.stringify(slow)}`);
    say(`all: ${JSON.stringify(res.map((x) => x[0] + x[2]).join(' '))}`);
  }
  if (ONLY.includes('B')) {
    await load();
    await page.readStory();
    await page.toAct2({});
    await panel('programs');
    await sleep(500);
    await click('[data-testid="mode-text"]', 'text mode');
    await sleep(400);
    await setValue('[data-testid="text-editor-area"]', PROG.join('\n') + '\n');
    await sleep(600);
    // HH_GLYPHS: each character laid out alone first, timed (a fallback font search shows
    // as one slow one), before the switch.
    if (process.env.HH_GLYPHS) {
      const res = await evaluate(`(() => { const out = []; const host = document.querySelector('[data-panel="programs"]') ?? document.body;
        for (const ch of ${JSON.stringify(process.env.HH_GLYPHS)}) { const s = document.createElement('span'); s.textContent = ch; s.className = 'blk-name';
          const t0 = performance.now(); host.appendChild(s); void s.offsetWidth; out.push([ch, Math.round(performance.now() - t0)]); s.remove(); }
        return out; })()`);
      say(`glyphs laid out first: ${JSON.stringify(res)}`);
    }
    for (let i = 0; i < 3; i++) {
      await loafOn();
      const t = await evaluate(`new Promise((res) => { const t0 = performance.now(); document.querySelector('[data-testid="mode-blocks"]').click();
        requestAnimationFrame(() => requestAnimationFrame(() => res(Math.round(performance.now() - t0)))); })`);
      say(`switch ${i + 1} to Blocks: ${t} ms`);
      if (i === 0) {
        const chars = await evaluate(`[...new Set([...(document.querySelector('[data-panel="programs"]') ?? document.body).innerText].filter((c) => c.charCodeAt(0) > 126))].join('')`);
        say(`non-ASCII characters in Blocks mode: ${JSON.stringify(chars)}`);
      }
      await loafOff(`blocks ${i + 1}`);
      await click('[data-testid="mode-text"]', 'text mode');
      await sleep(400);
    }
  }
  if (ONLY.includes('F')) {
    await load();
    await page.readStory();
    await page.toAct2({});
    if (process.env.HH_GLYPHS) {
      const res = await evaluate(`(() => { const out = [];
        for (const ch of ${JSON.stringify(process.env.HH_GLYPHS)}) { const s = document.createElement('span'); s.textContent = ch;
          const t0 = performance.now(); document.body.appendChild(s); void s.offsetWidth; out.push([ch, Math.round(performance.now() - t0)]); s.remove(); }
        return out; })()`);
      say(`glyphs laid out first: ${JSON.stringify(res)}`);
    }
    await loafOn();
    await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
    for (let i = 0; i < 8 && !(await exists('[data-testid="arrival-battle"]')); i++) {
      await clearModals({ until: () => exists('[data-testid="arrival-battle"]') });
      if (!(await exists('[data-testid="arrival-battle"]'))) await heldJump(1);
    }
    await sleep(2000);
    await loafOff('battle open');
    const chars = await evaluate(`[...new Set([...(document.querySelector('[data-testid="arrival-battle"]')?.innerText ?? '')].filter((c) => c.charCodeAt(0) > 126))].join('')`);
    say(`non-ASCII characters in the battle: ${JSON.stringify(chars)}`);
  }
} finally {
  writeFileSync(resolve(out, 'log.txt'), lines.join('\n') + '\n');
  await b.close();
}
