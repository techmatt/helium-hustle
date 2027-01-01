// 651's browser checks, against a `vite preview` of this tree's build (from the repo root):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/651_whole_unit_loads_and_small_fixes/check.mjs <part>
//
//   pads    the day after a day with no energy, a `load pads` line names the unpaid upkeep (its light, its hover,
//           mark in Text); with every pad returning it says "no pad ready"
//   away    the Retirement page's time away against the run summary's: a manual retirement, one cut short by the
//           arrival, one on its eve (none), and the boredom cap's inside a day
//   backup  the question for a backup with an older game in it, and where the game in play went
// Screenshots go to out/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const PART = process.argv[2];
const out = resolve(root, 'out/651_whole_unit_loads_and_small_fixes/check');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${typeof note === 'string' ? note : JSON.stringify(note)}`}`);
};
const b = await launch({ width: 1440, height: 1000, emulate: true, profileRoot: resolve(out, `profile-${PART}`), portBase: { pads: 9300, away: 9800, backup: 10300 }[PART] });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check651'), readyMs: 30000 });
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.innerText.trim() ?? null`);
const tipAt = async (sel) => {
  await d.hover(sel);
  return evaluate(`(() => { const c = document.querySelector('#help-card'); return c && getComputedStyle(c).visibility !== 'hidden' ? c.innerText.trim() : null; })()`);
};

const UNPAID = "a Launch Pad's upkeep was unpaid";
const NONE = 'no pad ready';
const ROW = { [UNPAID]: 'line.pad_unpaid', [NONE]: 'line.no_pad' };

const parts = {
  async pads() {
    await d.load();
    await d.namedCheckpoint('mid_act2');
    await d.clearModals();
    const pads = (cooldown) => `(g) => {
      const b = (n) => ({ owned: n, active: n, bonus: 0, free: n, unpaid: 0 });
      g.run.buildings = { data_center: b(1), launch_pad: b(2), storage_depot: b(2) };
      g.run.resources.processors = '1.000000';
      g.run.resources.he3 = '80.500000';
      g.run.resources.energy = '${cooldown ? 50 : 0}.000000';
      g.run.pads = [0, 1].map(() => ({ good: 'he3', paused: false, cargo: '0.000000', cooldown: ${cooldown} }));
    }`;
    const line = async (tag) => {
      const says = await d.view(`v.programs[0].says[0]`);
      await d.panel('programs');
      await d.click('[data-testid="mode-blocks"]', 'Blocks mode');
      await sleep(300);
      const hover = await tipAt('.block-lines .rep-bar, .block-lines .rep-dots, .block-lines [data-line-status]');
      await shot(`pads_${tag}`);
      await d.openText();
      await sleep(300);
      const mark = await tipAt('[data-testid="text-editor"] [data-line="0"]');
      await d.closeTakeover('programs');
      await sleep(300);
      const light = await tipAt('.prog-tabs button[data-program="0"]');
      return { says: JSON.stringify(says), hover, light, mark };
    };
    for (const [tag, cooldown, want, not] of [['unpaid', 0, UNPAID, NONE], ['returning', 9, NONE, UNPAID]]) {
      await d.editSave(pads(cooldown));
      await d.writeProgram(0, 'load pads\nidle');
      await d.editSave(`(g) => { g.run.programs[0].processors = 1; }`);
      await d.jump(1); // The day with no energy: its upkeep goes unpaid.
      await d.clearModals();
      await d.editSave(`(g) => {
        const c = g.run.buildings.data_center; // Its own upkeep went unpaid too: the program runs again.
        if (c.unpaid) { c.unpaid = 0; g.run.resources.processors = '1.000000'; }
        g.run.resources.energy = '50.000000'; g.run.programs[0].entry = 0; g.run.programs[0].step = 0; }`);
      await d.jump(1);
      await d.clearModals();
      const x = await line(tag);
      check(`${tag}: the engine's row`, x.says.includes(ROW[want]) && !x.says.includes(ROW[not]), x.says);
      for (const k of ['hover', 'light', 'mark']) check(`${tag}: the line's ${k}`, !!x[k]?.includes(want) && !x[k].includes(not), x[k]?.slice(0, 400));
    }
  },

  async away() {
    for (const [name, edit, forced] of [
      ['by hand', `(g) => { g.run.day = 800; }`],
      ['cut short by the arrival', `(g) => { const t = g.saga.timeline; t.day = t.arrival - 1 - 1000; }`],
      ["on the arrival's eve", `(g) => { const t = g.saga.timeline; t.day = t.arrival - 1; }`],
      ['the boredom cap', `(g) => { g.run.day = 800; }`, true],
    ]) {
      await d.load();
      await d.namedCheckpoint('mid_act2');
      await d.clearModals();
      await d.editSave(edit);
      if (forced) await d.setBoredom((await d.view(`Number(v.boredom.cap)`)) - 0.001);
      await d.panel('retirement');
      await sleep(300);
      const page = await text('[data-testid="away"]');
      const was = await d.view(`v.saga.timeline.day`);
      if (forced) {
        await d.jump(1);
        await d.waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the forced retirement', 8000);
      } else await d.retire();
      const sum = await text('[data-testid="summary-away"] .num');
      await shot(`away_${name.replace(/\W+/g, '_')}`);
      const time = page.match(/^You are back online in (\S+), (.+) from now\.$/);
      const want = time ? `${time[2]} (back in ${time[1]})` : `0 days (back in ${await d.view(`v.saga.year`)})`;
      check(`${name}: the same time, in the same words`, sum === want, { page, sum, days: (await d.view(`v.saga.timeline.day`)) - was });
      await d.clearModals();
    }
  },

  async backup() {
    await send('Page.addScriptToEvaluateOnNewDocument', {
      source: `window.__files = []; { const make = URL.createObjectURL; URL.createObjectURL = (x) => { try { x.text().then((t) => window.__files.push(t)); } catch {} return make.call(URL, x); }; }`,
    });
    await send('Page.setInterceptFileChooserDialog', { enabled: true });
    await send('DOM.enable');
    await d.load();
    await d.namedCheckpoint('act2_start');
    await d.clearModals();
    await d.menuTab('saves');
    await d.click('[data-testid="export-everything"]', 'export everything');
    await d.waitFor(`window.__files.length > 0`, 'the file');
    const file = JSON.parse(await evaluate('window.__files.at(-1)'));
    const kept = file.games[0];
    // A second game this build can't read: the older question.
    const other = ['1', '2', '3', 1, 2, 3].find((s) => typeof s === typeof kept.slot && s !== kept.slot);
    file.games.push({ slot: other, save: { ...kept.save, state: '{"old":1}' } });
    const path = resolve(out, 'backup.json');
    writeFileSync(path, JSON.stringify(file));
    // The game in play moves on from the backup, so the two are told apart.
    await d.editSave(`(g) => { g.run.resources.credits = '4321.000000'; }`);
    await d.jump(3);
    await d.clearModals();
    const left = await d.view(`v.day`);
    await d.menuTab('saves');
    await d.click('[data-testid="import-everything"]', 'import everything');
    const { result } = await send('DOM.getDocument', {});
    const node = await send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
    await send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
    await d.waitFor(`!!document.querySelector('[data-testid="backup-confirm"]')`, 'the question');
    const asked = await text('[data-testid="backup-confirm"]');
    check('the older question says where the game in play goes', /^This version cannot read every game/.test(asked) && /the game in play is kept in that game's list, under Latest/.test(asked), asked);
    await shot('backup_question');
    await evaluate('window.__stale = true');
    await d.click('[data-testid="backup-replace"]', 'replace');
    await d.waitFor(`!window.__stale && !!document.querySelector('.nav-tile')`, 'the reload', 30000);
    await sleep(1000);
    await d.clearModals();
    check("the page is on the backup's game", (await d.view(`v.day`)) === left - 3, `${await d.view(`v.day`)}, left on ${left}`);
    await d.menuTab('saves');
    await d.waitFor(`document.querySelector('[data-testid="menu-saves"]')?.dataset.ready === '1'`, 'the saves list');
    const latest = await text('[data-testid="saves-latest"]');
    check('the game in play is there, newest, under Latest', new RegExp(`day ${left + 1}\\b`, 'i').test(latest.split('Load')[0]), { latest, left });
    await shot('backup_after');
  },
};
try {
  await parts[PART]();
} catch (e) {
  check(`${PART} ran`, false, String(e.stack ?? e));
  await shot(`error_${PART}`).catch(() => {});
}
if (b.errors?.length) check('no page error', false, b.errors);
await b.close?.();
console.log(failed ? 'FAILED' : 'DONE');
process.exit(failed ? 1 : 0);
