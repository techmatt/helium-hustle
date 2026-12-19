// 402's browser check, against `vite preview`:
//   HH_URL=<vite preview> node experiments/results/402_library_save_ctrl_s/browser_check.mjs
// Shots and result.json go to out/402_library_save_ctrl_s/browser_check/ (out of git).
//  save:   BasicStart loaded into Program B reads "Program B (BasicStart)", its row green; an
//          edit reads "(BasicStart*)", the row yellow; Ctrl+S saves (clean again, the
//          browser's dialog held off); another row's Save asks "Overwrite?" first, disarms
//          after ~3 s, and a second press saves (that row the source); Ctrl+S on a tab with
//          no source focuses the Save-as name.
//  groups: Blocks' Build and Research dropdowns under their panels' headings (A15372).
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/402_library_save_ctrl_s/browser_check');
mkdirSync(out, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (name, ok, detail = '') => {
  results.push({ name, ok: !!ok, detail: typeof detail === 'string' ? detail : JSON.stringify(detail) });
  say(ok ? 'PASS' : 'FAIL', name, detail);
};

const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const d = driver(b, { url: `${url}?dev`, settle: 700 });
const { evaluate, send } = b;
const shot = (name) => capture(b, resolve(out, `${name}.png`));
try {
  await d.load();
  const { click, setValue, waitFor, speed, debugMenu, exists } = d;
  const AREA = '[data-testid="text-editor-area"]';
  await debugMenu();
  await speed(0);
  await setValue('#scenario', 'everything');
  await click('#start-scenario');
  await speed(1);
  await waitFor(`window.hhDebug.logic()`, 'program logic', 8000);
  await speed(0);
  await d.clearModals();
  await click('.nav-tile[data-nav="programs"]');
  await waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 4000);
  if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]');
  await waitFor(`!!document.querySelector('[data-testid="text-editor"]')`, 'Text mode', 4000);
  const typeIn = async (text) => {
    await setValue(AREA, text);
    await sleep(700); // paused: auto-applies after ~300 ms
  };
  const saveAs = async (name) => {
    await setValue('[data-testid="loadout-name"]', name);
    await click('[data-testid="loadout-save-new"]');
    await sleep(300);
  };
  const tab = (i) => evaluate(`document.querySelector('[data-testid="text-editor-tab-${i}"]')?.textContent ?? ''`);
  const names = () => evaluate(`[...document.querySelectorAll('.library-list li .loadout-name')].map((x) => x.textContent)`);
  const rowClass = (i) => evaluate(`document.querySelector('.library-list li[data-loadout="${i}"]')?.className ?? ''`);
  const saveText = (i) => evaluate(`document.querySelector('[data-testid="loadout-overwrite-${i}"]')?.textContent ?? ''`);
  // Ctrl+S as the keyboard sends it; a window listener (after the page's) notes whether the
  // browser's own handling was held off.
  await evaluate(`window.__ctrlS = []; window.addEventListener('keydown', (e) => { if (e.key === 's') window.__ctrlS.push(e.defaultPrevented); })`);
  const ctrlS = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', { type, key: 's', code: 'KeyS', windowsVirtualKeyCode: 83, modifiers: 2 });
    }
    await sleep(400);
  };

  // A: "2x idle" saved as BasicStart, then "4x idle" as Other.
  await typeIn('2x idle');
  await saveAs('BasicStart');
  await typeIn('4x idle');
  await saveAs('Other');
  const all = await names();
  const iBasic = all.indexOf('BasicStart');
  const iOther = all.indexOf('Other');
  check('save: two programs saved', iBasic >= 0 && iOther >= 0, all);
  check('save: A reads its last save', /Program A \(Other\)$/.test(await tab(0)), await tab(0));
  // B: Load BasicStart.
  await click('[data-testid="text-editor-tab-1"]');
  await sleep(300);
  check('save: B with no source reads plain', (await tab(1)).trim() === 'Program B', await tab(1));
  await click(`[data-testid="loadout-load-${iBasic}"]`);
  await sleep(400);
  check('save: B reads "Program B (BasicStart)"', (await tab(1)).endsWith('Program B (BasicStart)'), await tab(1));
  check('save: BasicStart\'s row green', /source-clean/.test(await rowClass(iBasic)), await rowClass(iBasic));
  check('save: Other\'s row untinted (A\'s source, not the open tab\'s)', !/source-/.test(await rowClass(iOther)), await rowClass(iOther));
  await shot('loaded-clean');
  // An edit.
  await typeIn('2x idle\n1x idle');
  check('save: edited, "(BasicStart*)"', (await tab(1)).endsWith('Program B (BasicStart*)'), await tab(1));
  check('save: the row yellow', /source-unsaved/.test(await rowClass(iBasic)), await rowClass(iBasic));
  await shot('edited-unsaved');
  // Ctrl+S.
  await ctrlS();
  const prevented = await evaluate('window.__ctrlS');
  check('save: Ctrl+S held off the browser\'s dialog', prevented.length > 0 && prevented.every(Boolean), prevented);
  check('save: Ctrl+S saved, "(BasicStart)" again', (await tab(1)).endsWith('Program B (BasicStart)'), await tab(1));
  check('save: the row green again', /source-clean/.test(await rowClass(iBasic)), await rowClass(iBasic));
  const basicLines = await evaluate(`document.querySelector('.library-list li[data-loadout="${iBasic}"] .loadout-lines')?.textContent`);
  check('save: BasicStart holds the edit', /2 lines/.test(basicLines ?? ''), basicLines);
  // Ctrl+S in Text with an unapplied draft (running: it waits for Apply): applied first.
  await speed(1);
  await sleep(300);
  await setValue(AREA, '2x idle\n1x idle\n3x idle');
  await sleep(600);
  check('save: a running draft reads "*"', (await tab(1)).endsWith('(BasicStart*)'), await tab(1));
  await ctrlS();
  await speed(0);
  const basicLines3 = await evaluate(`document.querySelector('.library-list li[data-loadout="${iBasic}"] .loadout-lines')?.textContent`);
  check('save: Ctrl+S applied the draft and saved it', /3 lines/.test(basicLines3 ?? '') && (await tab(1)).endsWith('(BasicStart)'), { basicLines3, tab: await tab(1) });
  // Save on the source row: at once.
  check('save: the source row\'s button reads Save', (await saveText(iBasic)) === 'Save', await saveText(iBasic));
  // Another row's Save: "Overwrite?" first, disarms after ~3 s.
  const otherLines = await evaluate(`document.querySelector('.library-list li[data-loadout="${iOther}"] .loadout-lines')?.textContent`);
  await click(`[data-testid="loadout-overwrite-${iOther}"]`);
  await sleep(200);
  check('save: another row asks "Overwrite?"', (await saveText(iOther)) === 'Overwrite?', await saveText(iOther));
  const otherLines1 = await evaluate(`document.querySelector('.library-list li[data-loadout="${iOther}"] .loadout-lines')?.textContent`);
  check('save: nothing saved on the first press', otherLines1 === otherLines, { otherLines, otherLines1 });
  await shot('overwrite-armed');
  await sleep(3300);
  check('save: disarmed after ~3 s', (await saveText(iOther)) === 'Save', await saveText(iOther));
  // A press elsewhere disarms too.
  await click(`[data-testid="loadout-overwrite-${iOther}"]`);
  await sleep(100);
  await evaluate(`document.querySelector('[data-testid="loadout-name"]').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))`);
  await sleep(100);
  check('save: a press elsewhere disarms', (await saveText(iOther)) === 'Save', await saveText(iOther));
  // Two presses save, and Other becomes B's source.
  await click(`[data-testid="loadout-overwrite-${iOther}"]`);
  await sleep(100);
  await click(`[data-testid="loadout-overwrite-${iOther}"]`);
  await sleep(300);
  const otherLines2 = await evaluate(`document.querySelector('.library-list li[data-loadout="${iOther}"] .loadout-lines')?.textContent`);
  check('save: the second press saves', /3 lines/.test(otherLines2 ?? ''), otherLines2);
  check('save: Other is B\'s source now', (await tab(1)).endsWith('Program B (Other)') && /source-clean/.test(await rowClass(iOther)) && !/source-/.test(await rowClass(iBasic)), { tab: await tab(1), other: await rowClass(iOther) });
  check('save: A, clean, not marked "*" by B\'s save over its source (395)', /Program A \(Other\)$/.test(await tab(0)), await tab(0));
  // C, no source: Ctrl+S focuses the Save-as name.
  await click('[data-testid="text-editor-tab-2"]');
  await sleep(300);
  await evaluate(`document.querySelector(${q(AREA)})?.focus()`);
  await ctrlS();
  const focused = await evaluate(`document.activeElement?.dataset?.testid ?? document.activeElement?.tagName`);
  check('save: no source, Ctrl+S focuses the name', focused === 'loadout-name', focused);
  // A long name is cut with "…" (CSS): its box narrower than its text.
  await click('[data-testid="text-editor-tab-1"]');
  await sleep(300);
  await saveAs('A very long program name for the tab'); // the cap is 40 characters
  const cut = await evaluate(`(() => { const s = document.querySelector('[data-testid="text-editor-tab-1"] .te-tab-source'); return s ? [s.clientWidth, s.scrollWidth] : null; })()`);
  check('save: a long name is cut', cut && cut[0] < cut[1], cut);
  await shot('long-name');

  // ---- groups: Blocks' dropdowns under headings ----
  await typeIn('build solar panel\nresearch panel efficiency');
  await click('[data-testid="mode-blocks"]');
  await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'Blocks', 4000);
  await sleep(300);
  const groups = (sel) => evaluate(`[...(document.querySelector(${q(sel)})?.querySelectorAll('optgroup') ?? [])].map((g) => g.label + ':' + g.children.length)`);
  const build = await groups('select[aria-label="Building"]');
  check('groups: Build under Core, Capacity, then the rest', build.length >= 3 && build[0].startsWith('Core:') && build[1].startsWith('Capacity:'), build);
  const research = await groups('.line-logic[data-verb="research"] select[aria-label="Target"]');
  check('groups: Research under its categories', research.length >= 2, research);
  await shot('blocks-groups');
} catch (e) {
  check('no error', false, String(e?.stack ?? e));
} finally {
  b.close();
}
writeFileSync(resolve(out, 'result.json'), JSON.stringify(results, null, 2));
const failed = results.filter((r) => !r.ok);
say(`${results.length - failed.length}/${results.length} passed`);
process.exit(failed.length ? 1 : 0);
