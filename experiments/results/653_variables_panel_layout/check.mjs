// 653's browser check, against a `vite preview` of this tree's build (from the repo root, ~1 min):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/653_variables_panel_layout/check.mjs
//
// The Variables panel at 1280, 2048 and 2560 wide, in both themes, in Text and Blocks, on three sets of variables:
// six of every type (one named TIMELINE_IDEOLOGY, one holding Blueprint Archive); 14, scrolled; and one with a name of
// the greatest length beside one no program declares. Each reads the layout: lines a name takes, values cut, rows
// sliced, columns out of line or out of the panel. Then the hovers of cut values. Shots: out/653_variables_panel_layout/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/653_variables_panel_layout');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note !== '' && !ok ? `: ${typeof note === 'string' ? note : JSON.stringify(note)}` : ''}`);
};
const b = await launch({ width: 2048, height: 1100, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check653') });

/** What the panel shows, in pixels. */
const LAYOUT = `(() => {
  const panel = document.querySelector('.variables-panel');
  const scroll = panel.querySelector('.variables-scroll');
  const box = (e) => e.getBoundingClientRect();
  const P = box(panel), S = box(scroll), H = box(scroll.querySelector('thead')), F = box(scroll.querySelector('tfoot'));
  const ctx = document.createElement('canvas').getContext('2d');
  // A select's text, its arrow (~20px) and its insets; a box or a text by its own overflow.
  const cut = (e) => {
    if (e.tagName !== 'SELECT') return e.scrollWidth > e.clientWidth;
    const s = getComputedStyle(e);
    ctx.font = s.fontWeight + ' ' + s.fontSize + ' ' + s.fontFamily;
    return ctx.measureText(e.selectedOptions[0].label).width + 24 > box(e).width;
  };
  const rows = [...scroll.querySelectorAll('tr')];
  const cells = (r) => [...r.children];
  const inner = S.left + scroll.clientWidth;
  return {
    panel: Math.round(P.width), heads: cells(rows[0]).map((c) => Math.round(box(c).width)),
    names: [...scroll.querySelectorAll('.variable-name')].map((e) => ({ name: e.textContent, lines: Math.round(box(e).height / parseFloat(getComputedStyle(e).fontSize)), cut: cut(e) })),
    cut: rows.flatMap((r) => [...r.querySelectorAll('select, input, .variable-name, .variable-text')].filter(cut).map((e) => (r.dataset.variable ?? 'add') + ' ' + e.className)),
    out: rows.flatMap((r) => cells(r).filter((c) => box(c).right > inner + 0.5 || box(c).left < S.left - 0.5 || [...c.children].some((k) => box(k).right > box(c).right + 0.5)).map((c) => (r.dataset.variable ?? r.className) + ' ' + c.cellIndex)),
    crooked: rows.flatMap((r) => cells(r).slice(0, r.className === 'variable-add' ? 4 : 6).filter((c, i) => Math.abs(box(c).left - box(rows[0].children[i]).left) > 0.5).map((c) => (r.dataset.variable ?? r.className) + ' ' + c.cellIndex)),
    sizes: [...new Set([...scroll.querySelectorAll('tbody select, tbody input, .variable-text, .variable-name, tfoot select, tfoot input')].map((e) => getComputedStyle(e).fontSize))],
    sideways: [panel, scroll].some((e) => e.scrollWidth > e.clientWidth),
    sliced: [...scroll.querySelectorAll('tbody tr')].filter((r) => box(r).bottom > H.bottom + 0.5 && box(r).top < F.top - 0.5 && (box(r).top < H.bottom - 0.5 || box(r).bottom > F.top + 0.5)).map((r) => r.dataset.variable),
    whole: [...scroll.querySelectorAll('tbody tr')].filter((r) => box(r).top >= H.bottom - 0.5 && box(r).bottom <= F.top + 0.5).length,
    headIn: Math.abs(H.top - S.top) < 1, footIn: Math.abs(F.bottom - S.bottom) < 1,
    top: scroll.scrollTop, scrolls: scroll.scrollHeight > scroll.clientHeight, height: Math.round(P.height),
  };
})()`;
const layout = () => evaluate(LAYOUT);
const size = (width) => send('Emulation.setDeviceMetricsOverride', { width, height: 1100, deviceScaleFactor: 1, mobile: false });
const clip = async (name) => {
  const r = await evaluate(`(() => { const r = document.querySelector('.te-side').getBoundingClientRect(); return { x: r.x - 4, y: r.y - 4, width: r.width + 8, height: Math.min(620, r.height + 8), scale: 1 }; })()`);
  await capture(b, resolve(shots, `${name}.png`), { clip: r });
};
/** Each width, theme and mode in turn. */
const everywhere = async (set, read, modes = ['text', 'blocks']) => {
  for (const mode of modes) {
    await d.click(`[data-testid="mode-${mode}"]`, mode);
    for (const width of [1280, 2048, 2560]) {
      await size(width);
      for (const theme of ['light', 'dark']) {
        await evaluate(`document.documentElement.dataset.theme = ${q(theme)}`);
        await sleep(250);
        const at = `${set}, ${width} ${theme} ${mode}`;
        const l = await layout();
        check(`${at}: no name on two lines`, l.names.every((n) => n.lines < 2), l.names);
        check(`${at}: nothing out of the panel, or sideways`, l.out.length === 0 && !l.sideways, [l.out, l.sideways]);
        check(`${at}: every row in the headings' columns`, l.crooked.length === 0, l.crooked);
        check(`${at}: one text size`, l.sizes.length === 1, l.sizes);
        check(`${at}: no row sliced, headings and add row in place`, l.sliced.length === 0 && l.headIn && l.footIn, l);
        await read(l, at, width);
        if (mode === 'text' || theme === 'light') await clip(`${set}-${width}-${theme}-${mode}`);
        if (theme === 'light' && mode === 'text') console.log(`     ${at}: panel ${l.panel}x${l.height}, columns ${l.heads.join(' ')}, cut ${JSON.stringify(l.cut)}`);
      }
    }
    await evaluate(`document.documentElement.dataset.theme = 'light'`);
  }
};
const tipOf = async (sel) => {
  await d.hover(sel);
  return evaluate(`(() => { const c = document.querySelector('#help-card'); return c && getComputedStyle(c).visibility !== 'hidden' ? c.innerText.trim() : ''; })()`);
};

try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
  await d.completeResearch();

  const six = 'var ACTIVE_GOAL = "max ideology"\ntimeline var TIMELINE_IDEOLOGY = rationalist\nforever var NEXT_PROJECT = blueprint_archive\nvar GOOD = titanium\nvar RESERVE = 3000\nvar PHASE = 1\n\nGOOD = he3\nPHASE = PHASE + 1\nidle';
  await d.writeProgram(0, six);
  await d.jump(3);
  await d.clearModals();
  const rows = await evaluate(`window.hhDebug.view().variables.filter((x) => x.listed).map((x) => x.name + ' ' + x.kind + ' ' + x.start_name)`);
  check('six variables, every type', rows.length === 6, rows);
  await everywhere('six', (l, at, width) => {
    if (width >= 2048) check(`${at}: nothing cut short`, l.cut.length === 0, l.cut);
  });
  const now = await evaluate(`[...document.querySelectorAll('.variable-current')].map((e) => { const s = getComputedStyle(e.querySelector('.variable-text')); const c = (v) => { const k = document.createElement('i'); k.style.color = v; document.body.append(k); const x = getComputedStyle(k).color; k.remove(); return x; }; return [e.closest('tr').dataset.variable, s.fontWeight === '600', s.color === c('var(--muted)')]; })`);
  check('Now is bold where it differs, gray where not', now.every(([n, bold, gray]) => (['GOOD', 'PHASE'].includes(n) ? bold && !gray : !bold && gray)), now);

  // The add row, each type picked: no column moves out, and a pick is whole from 2048 up.
  await size(2048);
  for (const kind of ['project', 'resource', 'ideology', 'text', 'number']) {
    await evaluate(`(() => { const e = document.querySelector('.variable-new-type'); e.value = ${q(kind)}; e.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await sleep(200);
    const l = await layout();
    check(`the add row with a ${kind}`, !l.cut.length && !l.out.length && !l.crooked.length, l);
  }

  // 14, scrolled by the wheel to odd places.
  const many = Array.from({ length: 14 }, (_, i) => `var V${String(i + 1).padStart(2, '0')} = ${i}`).join('\n');
  await d.click('[data-testid="mode-text"]', 'Text');
  await d.writeProgram(0, `${many}\n\nidle`);
  await everywhere('fourteen', (l, at) => check(`${at}: 10 whole rows, and it scrolls`, l.whole === 10 && l.scrolls, l));
  const at = await evaluate(`(() => { const r = document.querySelector('.variables-scroll').getBoundingClientRect(); return [r.x + 20, r.y + 100]; })()`);
  const seen = [];
  for (const by of [7, 15, 31, -9, 47, 300, -35, -300]) {
    await send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: at[0], y: at[1], deltaX: 0, deltaY: by });
    await sleep(900);
    const l = await layout();
    seen.push(l.top);
    check(`scrolled by ${by}: no row sliced, headings and add row in place`, l.sliced.length === 0 && l.whole === 10 && l.headIn && l.footIn, l);
  }
  check('the wheel moved it, to its end and back', new Set(seen).size > 2 && seen.includes(0), seen);
  console.log(`     scrolled to ${seen.join(' ')}`);

  // By keyboard: Tab from the last row in view goes to the next, which comes out from under the add row.
  for (const from of ['V10', 'V12']) {
    await evaluate(`document.querySelector('[data-variable="${from}"] button').focus()`);
    await d.press('Tab');
    await sleep(500);
    const k = await evaluate(`(() => { const r = document.activeElement.closest('tr'); const b = r.getBoundingClientRect(); const s = document.querySelector('.variables-scroll'); return [r.dataset.variable, b.top >= s.querySelector('thead').getBoundingClientRect().bottom - 0.5 && b.bottom <= s.querySelector('tfoot').getBoundingClientRect().top + 0.5]; })()`);
    const l = await layout();
    check(`Tab from ${from} shows the next row whole`, k[0] !== from && k[1] && l.sliced.length === 0, [k, l.sliced]);
  }

  // The longest name, a long text, and a variable no program declares (its value lasts; its line went).
  const long = 'A'.repeat(await evaluate('window.hhDebug.view().variable_name_max'));
  await d.writeProgram(0, 'forever var ORPHAN = blueprint_archive\nidle');
  await d.writeProgram(0, `var ${long} = blueprint_archive\nvar AIM = "a text a good deal longer than the panel has any room to show in one of its rows, or in two of them"\nvar BIG = 1234567.25\nfund ORPHAN\nidle`);
  check('ORPHAN is undeclared', await evaluate(`!!document.querySelector('[data-variable="ORPHAN"][data-undeclared]')`));
  await everywhere('long', () => {});
  await d.click('[data-testid="mode-text"]', 'Text');
  await size(1280);
  await sleep(300);
  const first = async (sel) => (await tipOf(sel)).split('\n')[0];
  const name = await first(`[data-variable="${long}"] td`);
  check("a name's hover starts with it", name === long, name);
  const start = await first(`[data-variable="${long}"] td:nth-child(4)`);
  check("Start's hover has the value whole", start === 'Blueprint Archive', start);
  const big = await first('[data-variable="BIG"] td:nth-child(4)');
  check("a number's too", big === '1234567.25', big);
  const aim = await tipOf('[data-variable="AIM"] td:nth-child(5)');
  check("Now's too", aim.includes('or in two of them'), aim);
  const inset = await evaluate(`['ORPHAN', ${q(long)}].map((n) => [...document.querySelector('[data-variable="' + n + '"]').children].map((c) => c.getBoundingClientRect().left))`);
  check("an undeclared row's columns are the others'", JSON.stringify(inset[0]) === JSON.stringify(inset[1]), inset);
  await capture(b, resolve(shots, 'page-1280.png'));

  // None yet: the hint, then the add row.
  await d.writeProgram(0, 'idle');
  await clip('none-1280');
  const none = await evaluate(`(() => { const s = document.querySelector('.variables-scroll'); return [s.querySelectorAll('tr').length, s.scrollWidth <= s.clientWidth, s.scrollHeight <= s.clientHeight]; })()`);
  check('with none, the add row alone', JSON.stringify(none) === '[1,true,true]', none);
  // It adds one, by Enter in its name box.
  await d.setValue('.variable-new-name', 'KILO');
  await d.click('[data-testid="variable-add"]', 'Add');
  await sleep(400);
  check('Add adds', await evaluate(`!!document.querySelector('[data-variable="KILO"]')`));
  check('no page errors', b.errors.length === 0, b.errors.join('; '));
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await capture(b, resolve(shots, 'failed.png'));
}
await b.close();
console.log(failed ? `FAILED ${failed}` : 'PASSED');
process.exit(failed ? 1 : 0);
