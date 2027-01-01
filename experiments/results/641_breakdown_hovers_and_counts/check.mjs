// 641's browser checks, against a `vite preview` of this tree's build (from the repo root), a part a browser:
//
//   HH_URL=http://localhost:PORT/ node experiments/results/641_breakdown_hovers_and_counts/check.mjs <part>
//
//   rows    a breakdown's hovers and counts, in Stats and in the Resources list, real pointer
//   widths  a dozen of every building, three off (HH_COUNT=120: that many, a quarter off): no row wraps because of its count, at 1280, 1920 and 2560
//   text    an `else` lines itself up in Text mode, typed with real keys
//   splash  the splash at 1280 x 720 and 2560 x 1330: screenshots, lights as painted and turned down
//   grant   the Foundation Grant's card, and funded at its price
// Screenshots go to out/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const PART = process.argv[2];
const out = resolve(root, 'out/641_breakdown_hovers_and_counts/check');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${typeof note === 'string' ? note : JSON.stringify(note)}`}`);
};
const COUNT = Number(process.env.HH_COUNT ?? 12);
const PORTS = { rows: 9300, widths: 9800, text: 10300, splash: 10800, grant: 11300 };
const b = await launch({ width: 1280, height: 900, emulate: true, profileRoot: resolve(out, `profile-${PART}`), portBase: PORTS[PART], splash: PART === 'splash' });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check641'), readyMs: 30000 });
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const size = (w, h) => b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
const view = (path) => evaluate(`window.hhDebug.view().${path}`);
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.textContent.replace(/\\s+/g, ' ').trim() ?? null`);
const act = (a) => evaluate(`window.hhDebug.act(${q(a)})`);
const BUILDINGS = ['solar_panel', 'battery', 'fuel_cell', 'fusion_plant', 'excavator', 'ice_extractor', 'smelter', 'refinery', 'fabricator', 'electrolysis', 'regolith_electrolysis', 'research_lab', 'data_center', 'superconductive_data_center', 'arbitrage_engine', 'proving_grounds', 'meditation_garden', 'recreation_dome', 'launch_pad', 'storage_depot', 'mass_driver', 'lava_tube_vault'];

const start = async () => {
  await d.load();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
};
/** Opens resource `id` in the Resources list. */
const openRow = async (id) => {
  if (!(await evaluate(`!!document.querySelector('[data-res-breakdown="${id}"]')`))) await d.click(`tr.res-row[data-res="${id}"]`);
  await sleep(200);
};
/** The card a real pointer over `sel` opens: its target's key and its title; null for none. */
const cardAt = async (sel) => {
  await d.hover(sel);
  return evaluate(`(() => {
    const c = document.querySelector('#help-card');
    if (!c || getComputedStyle(c).visibility === 'hidden' || !c.textContent.trim()) return null;
    const t = document.querySelector('[aria-describedby="help-card"]');
    return { key: t?.dataset.help ?? 'tip', title: (c.querySelector('.hc-name, h3, .hc-tip-head') ?? c).textContent.trim().slice(0, 70), buttons: c.querySelectorAll('button').length };
  })()`);
};
const cell = (box, source) => `${box} tr[data-source="${source}"] td:first-child`;

const parts = {
  async rows() {
    await start();
    await d.editSave(`(g) => { g.run.programs.forEach((p, i) => { p.entries = []; p.processors = i === 0 ? 2 : 0; }); }`);
    await d.completeResearch();
    await d.own({ ...Object.fromEntries(BUILDINGS.map((id) => [id, 4])), solar_panel: 60, storage_depot: 20, battery: 20, data_center: 6 });
    await d.cheats();
    for (const id of ['energy', 'regolith', 'titanium', 'circuits', 'propellant', 'he3', 'ice']) await d.grant(id, 3000);
    await act({ type: 'set_active', building: 'fabricator', active: 3 });
    await d.writeProgram(0, 'set pads titanium 2\ndream\nsell cloud compute\nload pads\nlaunch pads');
    await evaluate(`document.querySelector('[data-testid="takeover-close"]')?.click()`);
    await d.closeTakeover('programs').catch(() => {});
    await d.setBoredom(500);
    await d.jump(14);
    await d.clearModals();
    await d.speed(0);
    await d.panel('stats');
    await sleep(500);
    await shot('stats');
    const stats = (id) => `[data-panel="stats"] [data-breakdown="${id}"]`;
    const boredom = '[data-testid="boredom-sources"]';
    const all = await evaluate(`[...document.querySelectorAll('[data-panel="stats"] tr[data-source]')].map((t) => [t.closest('[data-breakdown], [data-res]').dataset.breakdown ?? 'boredom', t.dataset.source, t.dataset.help ?? '', t.querySelector('td').childNodes[0].textContent, t.querySelector('[data-testid="source-count"]')?.textContent ?? ''])`);
    console.log(all.map((x) => x.join(' | ')).join('\n'));
    const owned = Object.fromEntries((await view('buildings')).map((x) => [x.id, [x.owned, x.active, x.name]]));
    const wrong = all.filter(([, source, help, , count]) => {
      const id = source.replace('building:', '');
      const own = owned[id];
      const want = own ? `×${own[0]}${own[0] > own[1] ? ` (${own[0] - own[1]} off)` : ''}` : '';
      return count !== want || (own && help !== `building:${id}`);
    });
    check('every row: a count on buildings alone, the one owned', wrong.length === 0, wrong);
    const seen = [];
    for (const [where, sel, want] of [
      ['Stats: Fabricator', cell(stats('circuits'), 'building:fabricator'), 'building:fabricator'],
      ['Stats: Dream', cell(boredom, 'command:dream'), 'cmd:dream'],
      ['Stats: Sell Cloud Compute', cell(boredom, 'command:cloud_compute'), 'cmd:cloud_compute'],
      ['Stats: a resource heading (its name)', '[data-pack="circuits"] .stats-res', 'res:circuits'],
      ["Stats: Boredom's heading", '[data-testid="stats-boredom"] .stats-res', 'res:boredom'],
      ['Stats: Net', cell(stats('circuits'), 'net'), null],
      ['Stats: a program', cell(stats('energy'), 'program:0'), null],
    ]) {
      const got = (await evaluate(`!!document.querySelector(${q(sel)})`)) ? await cardAt(sel) : 'no such row';
      seen.push([where, got]);
      check(where, (got?.key ?? null) === want && !got?.buttons, got ?? 'no card');
      if (where === 'Stats: Fabricator') await shot('stats_fabricator');
    }
    const launches = await evaluate(`document.querySelector('[data-panel="stats"] tr[data-source="launch"], [data-panel="stats"] tr[data-source="pads"]')?.dataset.source ?? null`);
    if (launches) check(`Stats: ${launches}`, (await cardAt(`[data-panel="stats"] tr[data-source="${launches}"] td`)) === null);
    else check('a Launches or Pad loading row to hover', false);
    // The Resources list, and the Buildings page beside it.
    // It shows the last day's rows alone: a day of Dream.
    await d.writeProgram(0, 'dream');
    await d.setBoredom(500);
    for (const id of ['energy', 'he3', 'regolith']) await d.grant(id, 500);
    await d.jump(1);
    await d.clearModals();
    await d.speed(0);
    await d.panel('buildings');
    const left = (id) => `[data-res-breakdown="${id}"]`;
    await openRow('circuits');
    const fab = await cardAt(cell(left('circuits'), 'building:fabricator'));
    check('Resources: Fabricator', fab?.key === 'building:fabricator', fab);
    await shot('left_fabricator');
    check('Resources: the count', (await text(`${left('circuits')} tr[data-source="building:fabricator"] td:first-child`)) === 'Fabricator ×4 (1 off)', await text(`${left('circuits')} tr[data-source="building:fabricator"] td:first-child`));
    check("the Buildings page's", (await text('.card.building[data-id="fabricator"] .owned')) === '(3/4)', await text('.card.building[data-id="fabricator"] .owned'));
    await openRow('boredom');
    const dream = await cardAt(cell(left('boredom'), 'command:dream'));
    check('Resources: Dream', dream?.key === 'cmd:dream', dream);
    const head = await cardAt('tr.res-row[data-res="circuits"] .res-name');
    check("Resources: a resource's own row", head?.key === 'res:circuits', head);
    // Energy gone: who is paid last runs short.
    await d.own({ solar_panel: 4, fuel_cell: 0, fusion_plant: 0, battery: 0 });
    await d.editSave(`(g) => { g.run.resources.energy = '60.000000'; }`);
    await act({ type: 'set_active', building: 'fabricator', active: 3 });
    await d.jump(1);
    await d.clearModals();
    await d.speed(0);
    await d.panel('stats');
    await sleep(300);
    const short = await evaluate(`document.querySelector('[data-panel="stats"] tr[data-help] .row-short')?.dataset.short ?? null`);
    check('Stats: a building row with a Short line', short !== null, short ?? '');
    if (short) {
      const got = await cardAt(`[data-panel="stats"] tr[data-help] .row-short[data-short="${short}"] .neg`);
      check('Stats: a Short line opens its own hover', got?.key === 'tip', got);
      await shot('stats_short');
    }
    await openRow('energy');
    const s2 = await evaluate(`document.querySelector('${left('energy')} tr[data-help] .row-short')?.dataset.short ?? null`);
    check('Resources: a Short line there', s2 !== null);
    if (s2) check('Resources: a Short line opens its own hover', (await cardAt(`${left('energy')} .row-short[data-short="${s2}"] .neg`))?.key === 'tip');
    await shot('left_energy');
    // None left: its average still has a row.
    await d.own({ fabricator: 0 });
    await openRow('circuits');
    await d.panel('stats');
    await sleep(300);
    const none = await text(`${stats('circuits')} tr[data-source="building:fabricator"] td:first-child`);
    check('none owned now', none === 'Fabricator ×0', none);
  },

  async widths() {
    await start();
    await d.own(Object.fromEntries(BUILDINGS.map((id) => [id, COUNT])));
    for (const id of BUILDINGS) await act({ type: 'set_active', building: id, active: (COUNT * 3) / 4 });
    await d.cheats().catch(() => {});
    await d.jump(3);
    await d.clearModals();
    await d.speed(0);
    // Each building row's first cell, as drawn and with its count hidden: lines of the name. Every
    // building's name is tried in every box's widest row too, so none rests on what flows today.
    const read = (box) => evaluate(`(() => {
      const names = window.hhDebug.view().buildings.map((b) => b.name);
      const out = { rows: 0, wrapped: [], own: [], over: [] };
      const lines = (td) => { const r = document.createRange(); r.selectNodeContents(td); const shorts = td.querySelector('.row-short'); if (shorts) r.setEndBefore(shorts);
        let n = 0, end = -1e9; for (const x of [...r.getClientRects()].filter((x) => x.width > 0).sort((p, q) => p.top - q.top)) { if (x.top > end - 5) n++; end = Math.max(end, x.bottom); } return n; };
      for (const row of document.querySelectorAll(${q(box)} + ' tr[data-source^="building:"]')) {
        const td = row.querySelector('td'); const count = td.querySelector('.source-count'); const label = td.childNodes[0]; const was = label.data;
        const where = row.closest('[data-breakdown], [data-res]').dataset.breakdown;
        for (const name of names) {
          label.data = name; out.rows++;
          const withCount = lines(td); count.style.display = 'none'; const without = lines(td); count.style.display = '';
          if (withCount > 1) out.wrapped.push(where + ': ' + name + ' ' + withCount + ' (' + without + ' without)' + (name === was ? ' REAL' : ''));
        }
        label.data = was;
        const card = row.closest('.pack-card, .stats-boredom, .col-left'); const r = row.closest('table').getBoundingClientRect(); const c = card.getBoundingClientRect();
        if (r.right > c.right) out.over.push(where);
      }
      return out;
    })()`);
    for (const [w, h] of [[1280, 720], [1600, 900], [1920, 1080], [2560, 1330]]) {
      await size(w, h);
      await d.panel('stats');
      await sleep(500);
      const s = await read('[data-panel="stats"]');
      check(`${w}: Stats, no row wraps`, s.rows > 0 && s.wrapped.length === 0 && s.over.length === 0, { rows: s.rows, wrapped: s.wrapped.length, some: s.wrapped.slice(0, 8), over: [...new Set(s.over)], real: s.wrapped.filter((x) => x.endsWith('REAL')) });
      await shot(`widths_stats_${w}`);
      for (const id of ['energy', 'titanium', 'propellant', 'regolith']) {
        await openRow(id);
        const l = await read(`[data-res-breakdown="${id}"]`);
        check(`${w}: Resources, ${id}`, l.rows > 0 && l.wrapped.length === 0 && l.over.length === 0, { rows: l.rows, wrapped: l.wrapped.slice(0, 6) });
      }
      await shot(`widths_left_${w}`);
    }
  },

  async text() {
    await start();
    await d.openText();
    await d.programTab(0);
    const area = `document.querySelector('[data-testid="text-editor-area"]')`;
    const value = () => evaluate(`${area}.value`);
    const caret = () => evaluate(`[${area}.selectionStart, ${area}.selectionEnd]`);
    const clear = async () => {
      await evaluate(`(() => { const a = ${area}; a.focus(); a.select(); document.execCommand('delete'); })()`);
      await sleep(100);
    };
    const undo = () => d.press('z', { modifiers: 2, commands: ['undo'] });
    const red = async () => {
      await sleep(300);
      return evaluate(`document.querySelectorAll('[data-testid="text-editor-colors"] [data-red]').length`);
    };
    /** Types `keys` on an empty program and reads what stands there. */
    const typed = async (name, keys, want, { green = true } = {}) => {
      await clear();
      await d.type(keys);
      const got = await value();
      check(name, got === want && (!green || (await red()) === 0), got === want ? `${await red()} red` : got);
    };
    const IF = 'if credits > 5:\n';
    await typed('else:', `${IF}idle\nelse:\nidle`, 'if credits > 5:\n  idle\nelse:\n  idle');
    await shot('text_else');
    await typed('else if:', `${IF}idle\nelse if credits > 2:\nidle\nelse:\nidle`, 'if credits > 5:\n  idle\nelse if credits > 2:\n  idle\nelse:\n  idle');
    await typed('no colon', 'if credits > 5\nidle\nelse\nidle', 'if credits > 5:\n  idle\nelse:\n  idle');
    await typed('else if, no colon', 'if credits > 5\nidle\nelse if credits > 2\nidle', 'if credits > 5:\n  idle\nelse if credits > 2:\n  idle');
    await typed('a nested if', `${IF}if credits > 9:\nidle\nelse:\nidle`, 'if credits > 5:\n  if credits > 9:\n    idle\n  else:\n    idle');
    await typed('then the outer one, after a Backspace', `${IF}if credits > 9:\nidle\nelse:\nidle\nelse:\nidle`, 'if credits > 5:\n  if credits > 9:\n    idle\n  else:\n    idle\nelse:\n  idle');
    await typed('no if to follow', 'while credits > 5:\nelse:', 'while credits > 5:\n  else:', { green: false });
    await typed('a note', `${IF}idle\n# else:\nidle`, 'if credits > 5:\n  idle\n  # else:\n  idle');
    await typed('a colon inside a quoted text', `${IF}idle\nelse if GOAL = "a:`, 'if credits > 5:\n  idle\n  else if GOAL = "a:', { green: false });
    await typed('and its closing one', `${IF}idle\nelse if GOAL = "a":`, 'if credits > 5:\n  idle\nelse if GOAL = "a":', { green: false });
    // Undo, with a colon typed.
    await clear();
    await d.type(`${IF}idle\nelse:`);
    await undo();
    const back = 'if credits > 5:\n  idle\n  else:';
    check('one Ctrl+Z puts the indent back, the colon kept', (await value()) === back, await value());
    check('the caret after the colon', JSON.stringify(await caret()) === JSON.stringify([back.length, back.length]), await caret());
    await d.type('\nidle');
    check('Enter after the undo does not move it again', (await value()) === `${back}\n    idle`, await value());
    await clear();
    await d.type(`${IF}idle\nelse:`);
    await undo();
    await d.press('Backspace');
    await d.type(':');
    check('a colon typed again does', (await value()) === 'if credits > 5:\n  idle\nelse:', await value());
    // Redo, and the undo of an earlier one.
    await clear();
    await d.type(`${IF}idle\nelse:`);
    await undo();
    await d.press('y', { modifiers: 2, commands: ['redo'] });
    await d.type('\nidle');
    check('a redo puts the caret after the colon', (await value()) === 'if credits > 5:\n  idle\nelse:\n  idle', await value());
    await clear();
    await d.type(`${IF}idle\nelse if credits > 2:\nidle\nelse:`);
    const first = 'if credits > 5:\n  idle\n  else if credits > 2:';
    for (let n = 0; n < 12 && (await value()) !== first; n++) await undo();
    check('an earlier one undone too, the caret after its colon', (await value()) === first && JSON.stringify(await caret()) === JSON.stringify([first.length, first.length]), [await value(), await caret()]);
    // Moved back, its words changed: an Enter still leaves it.
    await clear();
    await d.type(`${IF}idle\nelse:`);
    await undo();
    await d.press('Backspace');
    await d.type(' if credits > 2\n');
    check('moved back and reworded, an Enter leaves it', (await value()).startsWith('if credits > 5:\n  idle\n  else if credits > 2'), await value());
    // Undo, with none.
    await clear();
    await d.type(`${IF}idle\nelse\n`);
    const up = await value();
    await undo();
    const none = 'if credits > 5:\n  idle\n  else:\n    ';
    check('no colon: lined up with its new line', up === 'if credits > 5:\n  idle\nelse:\n  ', up);
    check('one Ctrl+Z puts both indents back', (await value()) === none && JSON.stringify(await caret()) === JSON.stringify([none.length, none.length]), [await value(), await caret()]);
    await undo();
    await undo();
    check('then the colon and the Enter', (await value()) === 'if credits > 5:\n  idle\n  else', await value());
    await d.type('\n');
    check('Enter again does not move it', (await value()).startsWith('if credits > 5:\n  idle\n  else'), await value());
    // Moved back by Tab: an Enter leaves it there.
    await clear();
    await d.type(`${IF}idle\nelse:`);
    await evaluate(`(() => { const a = ${area}; const at = a.value.lastIndexOf('else'); a.setSelectionRange(at, at); })()`);
    await d.press('Tab');
    await evaluate(`(() => { const a = ${area}; a.setSelectionRange(a.value.length, a.value.length); })()`);
    await d.type('\n');
    check("the player's own indent stays", (await value()) === `${back}\n    `, await value());
    // Put in, not typed.
    await clear();
    await evaluate(`document.execCommand('insertText', false, ${q(back)})`);
    check('text put in at once stays', (await value()) === back, await value());
    // The panel's instructions and a loaded program aren't typing either.
    await d.writeProgram(1, back);
    check('another program written whole stays', (await value()) === back, await value());
  },

  async splash() {
    const T = (id) => `[data-testid="${id}"]`;
    const SPLASH = `document.querySelector('${T('splash')}')?.dataset.started === '1' && document.querySelector('.splash-stage')?.dataset.doing !== undefined`;
    await b.send('Page.navigate', { url: pageUrl('check641') });
    await d.waitFor(SPLASH, 'the splash', 30000);
    for (const [w, h] of [[1280, 720], [2560, 1330]]) {
      await size(w, h);
      await sleep(1200);
      await shot(`splash_${w}`);
      const got = await evaluate(`(() => {
        const s = document.querySelector('.splash-stage');
        return [...s.querySelectorAll('img')].map((i) => [i.src.split('/').pop().replace(/-[^-]*\\.webp$/, ''), i.complete && i.naturalWidth > 0, getComputedStyle(i).opacity, i.className]);
      })()`);
      console.log(JSON.stringify(got));
      check(`${w}: every picture loaded`, got.length >= 12 && got.every((x) => x[1]), got.length);
      // Every light turned fully down: a seam, if there is one, shows most.
      await evaluate(`(() => { const st = document.createElement('style'); st.id = 'down'; st.textContent = '.splash-stage .splash-light { opacity: 1 !important; animation: none !important; transition: none !important; }'; document.head.append(st); })()`);
      await sleep(300);
      await shot(`splash_${w}_lights_down`);
      await evaluate(`document.getElementById('down').remove()`);
    }
  },

  async grant() {
    await start();
    await d.own({ battery: 200, storage_depot: 200, solar_panel: 60 });
    await d.cheats();
    for (const [id, n] of [['credits', 9000], ['energy', 9000], ['regolith', 4000], ['titanium', 1000]]) await d.grant(id, n);
    await d.panel('projects');
    await sleep(300);
    const shown = await evaluate(`[...document.querySelectorAll('.card')].find((c) => /Foundation Grant/.test(c.textContent))?.innerText.replace(/\\s+/g, ' ') ?? null`);
    check('the card shows 6,000 Energy', (shown ?? '').split(/6,000|6K/).length === 3 && !/8,000|8K/.test(shown), shown);
    await shot('grant');
    const grant = (path) => view(`projects.find((p) => p.id === 'foundation_grant').${path}`);
    // A unit short of done on each cost, then a day more of funding.
    await d.editSave(`(g) => { g.career.projects.progress.foundation_grant = { credits: '5999.000000', energy: '5980.000000', regolith: '2999.000000', titanium: '499.000000' }; }`);
    check('not complete at 5,980', (await grant('completed')) === false, JSON.stringify(await grant('progress')));
    for (const res of ['credits', 'energy', 'regolith', 'titanium']) await act({ type: 'set_project_rate', project: 'foundation_grant', resource: res, rate: res === 'energy' ? '20.000000' : '1.000000' });
    await d.jump(1);
    await d.clearModals();
    check('complete at 6,000', (await grant('completed')) === true, JSON.stringify(await grant('progress')));
  },
};

await parts[PART]();
await b.close();
console.log(failed ? 'FAILED' : 'PASSED');
process.exit(failed ? 1 : 0);
