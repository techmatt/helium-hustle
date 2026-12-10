// 311's browser check against a `vite preview` (HH_URL): a `while` program runs in the game.
// Act 2 by cheat (every programming unlock owned with Cheats on); tab A gets a `while` with
// an `if`/`else` nested in it, typed in Text mode. It reads with no red line, shows nested in
// Blocks mode (rows two deep), loops while credits are short (the tab's light shows ↻ and the
// hover names the loop), and once credits pass the mark (a grant) leaves the body for the
// line after it: no ↻ that day.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/311_while_loops/check.mjs
// Output: out/311_while_loops/check/ (screenshots, log.txt).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/311_while_loops/check');
mkdirSync(out, { recursive: true });
const failures = [];
const log = [];
const say = (s) => {
  console.log(s);
  log.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};

const PROGRAM = [
  'while credits < 1000000',
  '  if energy < 1%',
  '    sell cloud compute',
  '  else',
  '    sell cloud compute',
  'build solar panel',
  '',
].join('\n');

/** The Programs view in `mode` (text or blocks), tab A. */
async function programs(page, mode) {
  const { exists, click, clearModals } = page;
  await clearModals();
  if (!(await exists('[data-testid="text-editor"], [data-testid="block-editor"]'))) {
    await click('.nav-tile[data-nav="programs"]', 'Programs');
    await sleep(400);
  }
  const want = mode === 'text' ? 'text-editor' : 'block-editor';
  if (!(await exists(`[data-testid="${want}"]`))) await click(`[data-testid="mode-${mode}"]`, mode);
  await sleep(300);
}

/** Closes the Programs view (back to the main screen, where the right column's tabs are). */
async function close(page) {
  if (await page.exists('.takeover-close')) await page.click('.takeover-close', 'close the view');
  await sleep(300);
}

/** Tab A's light in the right column: its looping mark and hover. */
const light = (b) =>
  b.evaluate(`(() => {
    const t = document.querySelector('.prog-tabs [data-program="0"], [role="tab"][data-program="0"]');
    if (!t) return null;
    const m = t.querySelector('.prog-looping');
    return { looping: m ? m.dataset.looping : null, tip: t.getAttribute('title') ?? t.dataset.tip ?? t.getAttribute('aria-description') ?? '' };
  })()`);

const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9200 });
const page = driver(b, { url, settle: 700, readyMs: 30000 });
let n = 0;
const shot = async (what) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${what}.png`));
try {
  await page.load();
  await page.toAct2();
  say(`at ${await page.text('#day')}`);
  await programs(page, 'text');
  await page.setValue('[data-testid="text-editor-area"]', PROGRAM);
  await sleep(500);
  const marks = await b.evaluate(
    `[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status]')].map((e) => [Number(e.dataset.line), e.dataset.lineStatus, e.getAttribute('title') ?? ''])`
  );
  check(marks.every(([, st]) => st !== 'red' && st !== 'amber'), `the program reads, no red or amber line (${JSON.stringify(marks)})`);
  await shot('text');
  await page.click('[data-testid="text-editor-apply"]', 'apply');
  await sleep(400);
  await programs(page, 'blocks');
  const rows = await b.evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] > li')].map((l) => [l.dataset.op ?? 'command', Number(l.dataset.depth ?? 0)])`);
  say(`blocks rows: ${JSON.stringify(rows)}`);
  check(
    JSON.stringify(rows) === JSON.stringify([['while', 0], ['if', 1], ['command', 2], ['else', 1], ['command', 2], ['build', 0]]),
    'Blocks mode shows the while with the if/else nested in it, two deep'
  );
  await shot('blocks');
  await close(page);
  // Credits short: the body goes round, day after day.
  await page.jump(3);
  await page.clearModals();
  await sleep(500);
  const l1 = await light(b);
  say(`light while short: ${JSON.stringify(l1)}`);
  check(l1?.looping === '0', 'the tab light shows the loop (↻ on line 1)');
  check(/looping: while credits < 1,?000,?000 \(line 1\)/.test(l1?.tip ?? ''), `the hover names it (${l1?.tip})`);
  await shot('looping');
  // Past the mark: out of the body, on to the line after it; no loop that day.
  await page.grant('credits', 2000000);
  await page.jump(1);
  await page.clearModals();
  await sleep(500);
  const l2 = await light(b);
  say(`light past the mark: ${JSON.stringify(l2)}`);
  check(l2 !== null && l2.looping === null, 'no ↻ once the condition is false');
  // One processor, one step a day: that day's step left the body; the next runs the line
  // after it, the one after reads the while false and jumps its body.
  const gutter = async () => {
    await page.clearModals();
    await programs(page, 'text');
    return b.evaluate(
      `[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status]')].map((e) => [Number(e.dataset.line), e.dataset.lineStatus])`
    );
  };
  await close(page);
  await page.jump(1);
  const g1 = await gutter();
  say(`gutter the day after: ${JSON.stringify(g1)}`);
  // Ran: green, or red when the buy is refused (it still takes its step).
  check(['green', 'failed'].includes(g1.find(([x]) => x === 5)?.[1]), 'the line after the loop ran');
  await close(page);
  await page.jump(1);
  const g2 = await gutter();
  say(`gutter a day later: ${JSON.stringify(g2)}`);
  check(g2.find(([x]) => x === 0)?.[1] === 'gray', 'the while line read false (gray)');
  check([1, 2, 4].every((l) => g2.find(([x]) => x === l)?.[1] === 'gray'), 'its body jumped, the nested if and else with it');
  await shot('past');
} catch (e) {
  check(false, String(e.stack ?? e).slice(0, 500));
  await shot('error').catch(() => {});
} finally {
  const errs = b.errors ?? [];
  if (errs.length) say(`page errors: ${JSON.stringify(errs).slice(0, 600)}`);
  b.close();
}
say(failures.length ? `${failures.length} FAILED` : 'all ok');
writeFileSync(resolve(out, 'log.txt'), log.join('\n') + '\n');
process.exit(failures.length ? 1 : 0);
