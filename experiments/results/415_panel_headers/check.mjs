// 415's browser check: every panel's header is one row (Title · help, chip, controls).
// Programs shows "Programs · Write, save and reuse longer programs." with no strip, Pause or
// Close; Research has its Science chip on its title row; hovering the 1x button names its
// key. Also reads every other panel's and takeover's header row. Run from the repo root
// against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/415_panel_headers/check.mjs
// Its shots and check.json go in out/415_panel_headers/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/415_panel_headers');
mkdirSync(OUT, { recursive: true });
const url = pageUrl('check');
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(OUT, 'profile') });
const d = driver(b, { url });
const { evaluate, send } = b;
const fails = [];
const rows = {};
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) fails.push(what);
};
/** The header row under `root`: its parts' text, and whether they share one line (tops of
 * the title, chip and controls within a few px; the help's first line too). */
const head = (root) =>
  evaluate(`(() => {
    const h = document.querySelector(${q(root)} + ' .panel-head');
    if (!h) return null;
    const t = (sel) => h.querySelector(sel)?.textContent.replace(/\\s+/g, ' ').trim() ?? null;
    const top = (sel) => { const e = h.querySelector(sel); if (!e) return null; const r = e.getClientRects()[0]; return r ? Math.round(r.top + r.height / 2) : null; };
    const mids = ['h2', '.panel-help', '.panel-chip', '.panel-controls'].map(top).filter((x) => x !== null);
    return { title: t('h2'), help: t('.panel-help'), chip: t('.panel-chip'), controls: t('.panel-controls'),
      oneRow: Math.max(...mids) - Math.min(...mids) <= 12, height: Math.round(h.getBoundingClientRect().height) };
  })()`);
const hoverText = async (sel) => {
  const at = await evaluate(`(() => { const r = document.querySelector(${q(sel)}).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await sleep(150);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
  await sleep(700);
  return evaluate(`(() => { const c = document.getElementById('help-card'); return c && getComputedStyle(c).visibility !== 'hidden' ? c.textContent.trim() : null; })()`);
};
try {
  await d.load();
  await d.autoStory();
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();

  // Programs (a takeover): one row, the help line, no strip, Pause or Close.
  await d.panel('programs');
  await sleep(300);
  const p = await head('[data-takeover="programs"]');
  rows.programs = p;
  const line = `${p?.title} ${p?.help}`;
  check(line === 'Programs · Write, save and reuse longer programs.', `Programs header reads "${line}"`);
  check(!!p?.oneRow, `Programs header on one row (${p?.height}px)`);
  const gone = await evaluate(`({ strip: !!document.querySelector('.takeover-strip, [data-testid="takeover-strip"]'), pause: !!document.querySelector('#takeover-pause, .takeover-pause'), close: !!document.querySelector('.takeover-close, [data-takeover-close]'), intro: !!document.querySelector('.takeover-intro') })`);
  check(!gone.strip && !gone.pause && !gone.close && !gone.intro, `no strip, Pause, Close or intro row: ${JSON.stringify(gone)}`);
  await capture(b, resolve(OUT, 'programs.png'), { clip: { x: 0, y: 0, width: 1440, height: 160, scale: 1 } });
  // Esc closes it, as before.
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await sleep(300);
  check(!(await d.exists('[data-takeover="programs"]')), 'Esc closes Programs');
  // The nav tile opens and closes it.
  await d.click('.nav-tile[data-nav="programs"]');
  await sleep(200);
  await d.click('.nav-tile[data-nav="programs"]');
  await sleep(200);
  check(!(await d.exists('[data-takeover="programs"]')), 'the nav tile closes Programs');

  // Research: the Science chip on the title row.
  await d.panel('research');
  await sleep(200);
  const r = await head('[data-panel="research"]');
  rows.research = r;
  check(!!r?.chip && (await d.exists('[data-panel="research"] .panel-chip [data-testid="research-science"] .chip, [data-panel="research"] .panel-chip svg, [data-panel="research"] .panel-chip img')), `Research chip: "${r?.chip}"`);
  check(!!r?.oneRow, `Research header on one row (${r?.height}px): ${r?.title} ${r?.help} [${r?.chip}] ${r?.controls}`);
  await capture(b, resolve(OUT, 'research.png'), { clip: { x: 0, y: 0, width: 1440, height: 200, scale: 1 } });

  // The 1x button names its key on hover.
  const tip1 = await hoverText('#speeds button[data-speed="1"]');
  check(tip1 === '1 day per second (key 1)', `hovering 1x: "${tip1}"`);
  const tip0 = await hoverText('#speeds button[data-speed="0"]');
  check(tip0 === 'Pause (space)', `hovering pause: "${tip0}"`);
  rows.speedTips = await evaluate(`[...document.querySelectorAll('#speeds button')].map((b) => b.dataset.tip)`);

  // Every other panel and takeover the checkpoint opens.
  for (const id of ['buildings', 'commands', 'launch_pads', 'projects', 'adversaries', 'ideologies', 'retirement', 'achievements', 'story', 'stats', 'menu', 'timeline', 'earth_lab', 'space', 'cortex']) {
    if (!(await d.exists(`.nav-tile[data-nav="${id}"]`))) {
      rows[id] = 'no tile';
      continue;
    }
    await d.panel(id);
    await sleep(250);
    const root = (await d.exists(`[data-takeover="${id}"]`)) ? `[data-takeover="${id}"]` : `[data-panel="${id}"]`;
    const h = await head(root);
    rows[id] = h;
    check(!!h?.oneRow, `${id}: ${h?.title} ${h?.help ?? ''}${h?.chip ? ` [${h.chip}]` : ''}${h?.controls ? ` {${h.controls}}` : ''}`);
    if (id === 'menu') check(h?.help === null, 'Menu has no help line');
    if (['timeline', 'earth_lab', 'space', 'cortex'].includes(id)) {
      await capture(b, resolve(OUT, `${id}.png`), { clip: { x: 0, y: 0, width: 1440, height: 200, scale: 1 } });
      await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
      await sleep(250);
    }
  }
  // A later career: Space, the Cortex and Achievements open.
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  for (const id of ['achievements', 'space', 'cortex', 'projects']) {
    if (!(await d.exists(`.nav-tile[data-nav="${id}"]`))) {
      rows[`${id}_t4`] = 'no tile';
      check(false, `${id}: no tile in act2_timeline4`);
      continue;
    }
    await d.panel(id);
    await sleep(300);
    const root = (await d.exists(`[data-takeover="${id}"]`)) ? `[data-takeover="${id}"]` : `[data-panel="${id}"]`;
    const h = await head(root);
    rows[id] = h;
    if (id === 'achievements') rows.achievementsRule = await evaluate(`document.querySelector('[data-testid="achievements-rule"]')?.textContent.replace(/\\s+/g, ' ').trim() ?? null`);
    check(!!h?.oneRow, `${id}: ${h?.title} ${h?.help ?? ''}${h?.chip ? ` [${h.chip}]` : ''}${h?.controls ? ` {${h.controls}}` : ''}`);
    await capture(b, resolve(OUT, `${id}.png`), { clip: { x: 0, y: 0, width: 1440, height: 220, scale: 1 } });
    if (root.startsWith('[data-takeover')) {
      await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
      await sleep(250);
    }
  }
  // At the app's narrowest (1200 px) the busiest header (Projects: two controls) neither
  // overlaps nor squeezes its help line under 200 px.
  await send('Emulation.setDeviceMetricsOverride', { width: 1200, height: 900, deviceScaleFactor: 1, mobile: false });
  await sleep(400);
  for (const id of ['projects', 'research']) {
    await d.panel(id);
    await sleep(300);
    const g = await evaluate(`(() => {
      const h = document.querySelector('[data-panel="${id}"] .panel-head');
      const r = (sel) => h.querySelector(sel)?.getBoundingClientRect();
      const help = r('.panel-help'), ctl = r('.panel-controls'), chip = r('.panel-chip');
      const clash = (a, b) => a && b && a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
      return { helpW: Math.round(help.width), overlap: !!(clash(help, ctl) || clash(help, chip) || clash(chip, ctl)), height: Math.round(h.getBoundingClientRect().height) };
    })()`);
    rows[`${id}_1200`] = g;
    check(!g.overlap && g.helpW >= 199, `${id} at 1200 px: help ${g.helpW}px wide, no overlap, header ${g.height}px`);
    await capture(b, resolve(OUT, `${id}_1200.png`), { clip: { x: 0, y: 0, width: 1200, height: 220, scale: 1 } });
  }
  check(/^\d+\/\d+$/.test(rows.achievements?.chip ?? ''), `Achievements chip earned/total: "${rows.achievements?.chip}"`);
  check(/free talent points?$/.test(rows.cortex?.chip ?? ''), `Cortex chip: "${rows.cortex?.chip}"`);
  check(rows.cortex?.title === 'Cortex', `Cortex title: "${rows.cortex?.title}"`);
  check(/^A row pays its reward with at most /.test(rows.achievementsRule ?? ''), `Achievements rule paragraph: "${rows.achievementsRule}"`);
  const chips = Object.entries(rows).filter(([, h]) => h && typeof h === 'object' && h.chip).map(([k]) => k).sort();
  check(chips.every((k) => ['achievements', 'cortex', 'earth_lab', 'research'].includes(k)), `chips only on the four: ${chips.join(', ')}`);
  check((b.errors ?? []).length === 0, `no page errors: ${JSON.stringify(b.errors ?? [])}`);
} catch (e) {
  check(false, `threw: ${e.stack ?? e}`);
} finally {
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify({ fails, rows }, null, 1));
  await b.close();
}
console.log(fails.length ? `${fails.length} failed` : 'all ok');
process.exit(fails.length ? 1 : 0);
