// 543's browser check against a `vite preview` (HH_URL): a program line's note stays until the
// line runs again. Every animation frame at 1x is read, in Text, Blocks and the right column:
//   A. an `until done:` block whose `build` can't be paid for several rounds: once there, its note is
//      never away for a frame, its numbers change, and it goes on the day the build succeeds;
//   B. a failing last line: its note is there past the wrap, softer, its hover "an earlier pass";
//      Restart clears it; an edit to it clears it;
//   C. row heights and widths don't change as notes come and go; 50x: it stays there too.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/543_program_failure_notes_stay/check.mjs
// Output: out/543_program_failure_notes_stay/check/. About a minute.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/543_program_failure_notes_stay/check');
mkdirSync(out, { recursive: true });
const log = [];
let failures = 0;
const say = (s) => {
  console.log(s);
  log.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9100 });
const page = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const { evaluate } = b;
const { click, setValue, speed, clearModals, waitFor } = page;
const AREA = '[data-testid="text-editor-area"]';

/** Reads line `k`'s note (Text), its row's slot in `list`, the pointer and the sizes, a frame at a time. */
const watch = (k) =>
  evaluate(`(() => {
    const seen = window.__seen = [];
    const go = () => {
      const p = window.hhDebug.program(0);
      const note = document.querySelectorAll('.te-notes .te-row')[${k}];
      const row = (l) => {
        const li = document.querySelector(l + ' li[data-line="${k}"]');
        const s = li?.querySelector('.line-status, [data-line-why]');
        const r = li?.getBoundingClientRect();
        return li ? { text: s?.textContent.trim() ?? '', old: !!s?.classList.contains('old-note'), size: Math.round(r.width) + 'x' + Math.round(r.height) } : null;
      };
      seen.push({ day: document.querySelector('#day')?.textContent, entry: p.entry, outcome: p.outcomes[${k}], note: note ? note.textContent.trim() : null, old: !!note?.classList.contains('old-note'), tip: note?.dataset.tip ?? '', side: row('.side-lines'), blocks: row('.block-lines') });
      if (window.__seen === seen) requestAnimationFrame(go);
    };
    go();
  })()`);
const stop = () => evaluate(`(() => { const s = window.__seen; window.__seen = null; return s; })()`);
const mode = async (m) => {
  if (!(await page.exists('[data-testid="text-editor"], [data-testid="block-editor"]'))) await click('.nav-tile[data-nav="programs"]');
  await sleep(300);
  await click(`[data-testid="mode-${m}"]`);
  await sleep(300);
};
const program = async (text) => {
  await mode('text');
  await setValue(AREA, text);
  await sleep(500);
  if (await evaluate(`!document.querySelector('[data-testid="text-editor-apply"]')?.disabled`)) await click('[data-testid="text-editor-apply"]');
  await sleep(300);
};
const credits = (n) => page.editSave(`(g) => { g.run.resources.credits = '${n}.000000'; }`);
const texts = (s, of) => [...new Set(s.map(of))];

try {
  await page.load();
  await page.debugMenu();
  await speed(0);
  await setValue('#scenario', 'everything');
  await click('#start-scenario');
  await sleep(800);
  await page.autoStory();
  await clearModals();
  await speed(0);
  await credits(5);
  await page.autoStory();

  // A
  await program('until done:\n  build research lab up to 6\n  sell cloud compute\n  idle\nidle');
  if (await evaluate(`window.hhDebug.program(0).processors === 0`)) await click('.prog-procs [data-testid="proc-plus"], #proc-plus');
  say(`program: ${JSON.stringify(await evaluate(`(({ entries, processors, running, locked }) => ({ ops: entries.map((e) => e.op), processors, running, locked }))(window.hhDebug.program(0))`))}`);
  await watch(1);
  await speed(1);
  await waitFor(`window.__seen.at(-1).note`, 'the first failure', 20000);
  const from = await evaluate(`window.__seen.length - 1`);
  await sleep(12000);
  await speed(0);
  await capture(b, resolve(out, 'A-older.png'));
  const a = (await stop()).slice(from);
  const fails = a.filter((x, i) => x.outcome === 'failed' && a[i - 1]?.outcome !== 'failed').length + 1;
  check(fails >= 3 && a.every((x) => x.note.startsWith('failed: needed')), `A: ${fails} rounds failed, ${a.length} frames, the note in every one: ${JSON.stringify(texts(a, (x) => x.note))}`);
  check(texts(a, (x) => x.note).length >= 3, 'A: its numbers change');
  check(a.some((x) => x.old) && a.some((x) => !x.old) && a.every((x) => x.old === (x.outcome === null || x.outcome === 'jumped')), 'A: full strength on the day it ran, softer after');
  for (const [r, n] of [['credits', 90000], ['titanium', 9000], ['circuits', 9000]]) await page.grant(r, n);
  await watch(1);
  await speed(1);
  await waitFor(`window.__seen.some((x) => x.outcome === 'ran')`, 'the build to succeed', 20000).catch((e) => say(String(e)));
  await sleep(1500);
  await speed(0);
  const w = await stop();
  const at = w.findIndex((x) => x.outcome === 'ran');
  check(at > 0 && w.slice(0, at).every((x) => x.note.startsWith('failed')) && w.slice(at).every((x) => !x.note), `A: it goes on the day the build succeeds (frame ${at} of ${w.length})`);

  // B
  await credits(5);
  await page.autoStory();
  await program('idle\nidle\nbuild research lab');
  await watch(2);
  await speed(1);
  await waitFor(`window.__seen.at(-1).outcome === null && window.__seen.at(-1).note`, 'the wrap', 30000);
  await waitFor(`window.__seen.at(-1).entry === 2`, 'the next pass', 30000);
  await speed(0);
  const wrap = await stop();
  const first = wrap.findIndex((x) => x.note);
  check(wrap.slice(first).every((x) => x.note), `B: the last line's note stays past the wrap (${wrap.length - first} frames)`);
  const tip = await evaluate(`document.querySelectorAll('.te-notes .te-row')[2].dataset.tip ?? ''`);
  check(/^Failed on an earlier pass: needed .*\.$/.test(tip), `B: Text's hover: ${tip}`);
  const rowTip = await evaluate(`document.querySelector('.side-lines li[data-line="2"]').dataset.tip ?? ''`);
  check(/Failed on an earlier pass: needed .*Have \d+\.$/.test(rowTip), `B: the row's hover: ${rowTip}`);
  await capture(b, resolve(out, 'B-text.png'));
  await mode('blocks');
  await watch(2);
  await speed(1);
  await sleep(6000);
  const bl = await stop();
  await speed(0);
  await capture(b, resolve(out, 'B-blocks.png'));
  check(bl.every((x) => /^needs/.test(x.blocks.text)), `B: Blocks' slot: ${JSON.stringify(texts(bl, (x) => x.blocks.text))}`);
  check(texts(bl, (x) => x.blocks.size).length === 1 , `C: Blocks' row keeps its size: ${texts(bl, (x) => x.blocks.size)}`);
  // The right column's list shows beside a panel, not in the Programs view.
  await click('.nav-tile[data-nav="buildings"]');
  await sleep(400);
  await watch(2);
  await speed(1);
  await sleep(6000);
  const side = await stop();
  await speed(0);
  await capture(b, resolve(out, 'B-side.png'));
  check(side.every((x) => /^needs/.test(x.side.text)) && side.some((x) => x.side.old) && side.some((x) => !x.side.old), `B: the right column's slot: ${JSON.stringify(texts(side, (x) => x.side.text))}`);
  check(texts(side, (x) => x.side.size).length === 1 && side[0].side.size !== '0x0', `C: the right column's row keeps its size: ${texts(side, (x) => x.side.size)}`);
  await mode('text');
  await watch(2);
  await speed(50);
  await sleep(1500);
  await speed(0);
  const fast = await stop();
  check(fast.every((x) => x.note?.startsWith('failed: needed')), `C: 50x: the note in all ${fast.length} frames`);
  const note = () => evaluate(`document.querySelectorAll('.te-notes .te-row')[2]?.textContent.trim()`);
  await program('idle\nidle\nbuild research lab up to 50');
  check((await note()) === '', `B: an edit to the line clears it: ${JSON.stringify(await note())}`);
  await page.jump(3);
  check((await note()).startsWith('failed'), 'B: it fails again');
  await evaluate(`[...document.querySelectorAll('button')].find((x) => x.textContent.trim() === 'Restart').click()`);
  await sleep(300);
  check((await note()) === '', `B: Restart clears it: ${JSON.stringify(await note())}`);
  await credits(30);
  await page.autoStory();
  await program('idle\nidle\n20x buy ice');
  await page.jump(23);
  check(/^partial: bought \d+ of \d+/.test(await note()), `partial, in amber: ${await note()}`);
  await capture(b, resolve(out, 'partial.png'));
} catch (e) {
  check(false, String(e.stack ?? e).slice(0, 600));
  await capture(b, resolve(out, 'error.png')).catch(() => {});
} finally {
  if (b.errors?.length) check(false, `page errors: ${JSON.stringify(b.errors).slice(0, 500)}`);
  b.close();
}
say(failures ? `${failures} failed` : 'all ok');
writeFileSync(resolve(out, 'log.txt'), `${log.join('\n')}\n`);
process.exit(failures ? 1 : 0);
