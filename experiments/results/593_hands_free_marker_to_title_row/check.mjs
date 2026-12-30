// 593's browser check of the Programs view's title line and tab row, against a `vite preview`
// (HH_URL): five tabs named as in Matt's game (FirstTimelineC, FirstTimeline-Resources, three
// inline), the hands-free marker with the run's mark alone, both marks, and both ended, at four
// window widths (at 640, under the page's own 1200 px floor, the view itself squeezed to 380 px),
// in Text and Blocks and both themes. HH_LABEL=main reads the build before 593
// (the marker in the tab row): it measures and checks nothing. One JSON of every measure and the
// shots go to out/<item>/<label>. ~40 s. Run from web/, after `npm run build`:
//   HH_URL=http://localhost:55002/ node ../experiments/results/593_hands_free_marker_to_title_row/check.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const label = process.env.HH_LABEL ?? 'new';
const main = label === 'main';
const out = resolve(root, 'out/593_hands_free_marker_to_title_row', label);
mkdirSync(out, { recursive: true });

let failed = false;
const check = (name, ok, note = '') => {
  if (main) return;
  if (!ok) failed = true;
  if (!ok) console.log(`FAIL ${name}: ${note}`);
};
const b = await launch({ width: 2048, height: 1100, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check593'), settle: 400 });
const size = (width) => send('Emulation.setDeviceMetricsOverride', { width, height: 1100, deviceScaleFactor: 1, mobile: false });

/** Five tabs' lines and processors, the last three inline, and what ended the run and the timeline
 * (`hand`, or null). `edited`: a line fewer in each, so the two named tabs show unsaved edits. */
const setUp = (hand, edited = false) =>
  d.editSave(`(g) => {
    const lines = (g.run.programs.find((p) => p.entries.length) ?? g.run.programs[0]).entries;
    while (g.run.programs.length < 5) g.run.programs.push(structuredClone(g.run.programs[0]));
    g.run.programs.slice(0, 5).forEach((p, i) => {
      p.entries = ${edited} ? lines.slice(0, -1) : lines;
      p.processors = 2;
      if (i > 1) { delete p.source; p.inline = true; }
    });
    const hand = ${JSON.stringify(hand)};
    if (hand) g.run.hand = g.saga.timeline.hand = hand;
    else { delete g.run.hand; delete g.saga.timeline.hand; }
  }`);
/** Tabs A and B saved to the Library through the page (it keeps the Library itself), so named. */
const nameTabs = async () => {
  await d.panel('programs');
  for (const [i, name] of ['FirstTimelineC', 'FirstTimeline-Resources'].entries()) {
    await d.programTab(i);
    await d.saveProgram(name);
  }
  await d.closeTakeover('programs');
};

const measure = () =>
  evaluate(`(() => {
    const v = document.querySelector('[data-takeover="programs"]');
    const box = (e) => { const r = e.getBoundingClientRect(); return { l: r.left, r: r.right, t: r.top, b: r.bottom }; };
    const bar = v.querySelector('.te-bar');
    const parts = [...bar.children].flatMap((c) => (c.matches('.te-tabs') ? [...c.children] : [c])).map((e) => ({ name: e.textContent.trim().slice(0, 40), ...box(e) }));
    const head = v.querySelector('.panel-head');
    const heads = ['h2', '.panel-help', '.hands-free-marker'].map((s) => head.querySelector(s)).filter(Boolean).map((e) => ({ name: e.textContent.trim(), ...box(e) }));
    const over = (list) => list.flatMap((x, i) => list.slice(i + 1).filter((y) => Math.min(x.r, y.r) - Math.max(x.l, y.l) > 0.5 && Math.min(x.b, y.b) - Math.max(x.t, y.t) > 0.5).map((y) => x.name + ' / ' + y.name));
    const tops = new Set([...v.querySelectorAll('.te-tabs button')].map((e) => Math.round(box(e).t)));
    const oneLine = Math.max(...parts.map((p) => p.b - p.t));
    const help = head.querySelector('.panel-help');
    const m = v.querySelector('.hands-free-marker');
    return {
      tabs: v.querySelectorAll('.te-tabs button').length,
      rows: Math.max(tops.size, Math.round((box(bar).b - box(bar).t) / oneLine)), names: parts.map((p) => p.name).join(' | '),
      barHeight: box(bar).b - box(bar).t,
      headHeight: box(v.querySelector('.takeover-head')).b - box(v.querySelector('.takeover-head')).t,
      marker: m?.textContent, markerFont: m && getComputedStyle(m).fontSize,
      colors: [...v.querySelectorAll('.hands-free')].map((e) => getComputedStyle(e).color),
      tips: [...v.querySelectorAll('.hands-free')].map((e) => e.dataset.tip ?? e.title),
      inHead: !!head.querySelector('.hands-free-marker'), inBar: !!bar.querySelector('.hands-free-marker'),
      gapRight: m && Math.round(box(v).r - box(m).r), helpWidth: Math.round(box(help).r - box(help).l), helpCut: help.scrollWidth > help.clientWidth + 1,
      overlaps: [...over(parts), ...over(heads)],
      past: [...parts, ...heads].filter((p) => p.r > box(v).r + 0.5).map((p) => p.name),
    };
  })()`);

const all = [];
let named = false;
const sweep = async (state, marks) => {
  await d.panel('achievements');
  const page = await evaluate(`(() => { const m = document.querySelector('[data-panel="achievements"] .hands-free-marker'); const c = getComputedStyle(m); const r = m.getBoundingClientRect(); return { state: 'achievements page, ${state}', text: m.textContent, box: [r.width, r.height].map(Math.round), margin: c.margin, font: c.fontSize }; })()`);
  all.push(page);
  await d.panel('programs');
  for (const width of [2048, 1600, 1280, 640]) {
    await size(width);
    await evaluate(`document.querySelector('[data-takeover="programs"]').style.maxWidth = '${width === 640 ? '380px' : ''}'`);
    for (const mode of ['text', 'blocks']) {
      await d.click(`[data-testid="mode-${mode}"]`);
      for (const theme of ['light', 'dark']) {
        await evaluate(`document.documentElement.dataset.theme = '${theme}'`);
        await sleep(120);
        const x = await measure();
        const at = `${state} ${width} ${mode} ${theme}`;
        all.push({ at, ...x });
        check(`${at}: the two named tabs`, /FirstTimelineC.*FirstTimeline-Resources.*inline.*inline.*inline/.test(x.names), x.names);
        if (!named) console.log(`tab row: ${x.names}`);
        named = true;
        check(`${at}: five tabs`, x.tabs === 5, x.tabs);
        check(`${at}: the marker's marks`, x.colors.length === marks && [...x.marker.matchAll(/[✓✗]/g)].every(([m]) => m === (state === 'ended' ? '✗' : '✓')), x.marker);
        check(`${at}: the marker at the title line's right end`, x.inHead && !x.inBar && x.gapRight <= 14, x.gapRight);
        if (width >= 1280) check(`${at}: nothing overlaps or runs past the edge`, !x.overlaps.length && !x.past.length, [...x.overlaps, ...x.past].join(' | '));
        else check(`${at}: the title line's parts keep apart, the marker whole`, !x.overlaps.some((o) => /Hands-free/.test(o)) && !x.past.some((p) => /Hands-free/.test(p)), [...x.overlaps, ...x.past].join(' | '));
        if (width === 640) check(`${at}: the description gives way`, x.helpCut, x.helpWidth);
        check(`${at}: the title line is 41 px tall, as on main`, x.headHeight === 41, x.headHeight);
        // Main's rows there (HH_LABEL=main): 4, and 3 in Blocks with the run's mark alone.
        if (width === 1280) check(`${at}: no more rows than on main`, x.rows <= (mode === 'blocks' && marks === 1 ? 3 : 4), x.rows);
        if (width === 2048) check(`${at}: the tab row is one row`, x.rows === 1, x.rows);
        if (theme === 'light' || width === 2048) await capture(b, resolve(out, `${at.replaceAll(' ', '-')}.png`), { clip: { x: 0, y: 0, width, height: 260, scale: 1 } });
      }
    }
  }
  await evaluate(`document.documentElement.dataset.theme = 'light'`);
  await size(2048);
  await d.closeTakeover('programs');
};

try {
  await size(2048);
  await d.load();
  // The run's mark alone: timeline 1, before the Hands-free timelines row shows (566).
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.speed(0);
  await d.cheats();
  await d.jump(3);
  await d.clearModals();
  await setUp(null);
  await nameTabs();
  await sweep('run-only', 1);
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
  await d.jump(3);
  await d.clearModals();
  await setUp(null);
  await nameTabs();
  await sweep('both', 2);
  await setUp({ what: 'building', run: 9, day: 1234 }, true);
  await sweep('ended', 2);
  check('no page errors', b.errors.length === 0, b.errors.slice(0, 3).join(' | '));
} finally {
  await b.close();
}
writeFileSync(resolve(out, 'measures.json'), JSON.stringify(all, null, 1));
for (const x of all) console.log(x.at ? `${x.at}: rows ${x.rows}, bar ${x.barHeight}, title ${x.headHeight}, help ${x.helpWidth}${x.helpCut ? ' cut' : ''}, right ${x.gapRight}, ${x.marker}${x.overlaps.length + x.past.length ? ` OVER ${[...x.overlaps, ...x.past].join(' | ')}` : ''}` : JSON.stringify(x));
console.log(failed ? 'FAILED' : main ? 'measured' : 'all ok');
process.exit(failed ? 1 : 0);
