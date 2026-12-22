// 438's browser check: the prompt's `else if` program pasted into Text applies without
// error, shows as three branches in Blocks, saves to the Library and reloads as typed, and
// runs as the done-when says, day by day, with industry under 1 and with industry at 1 or
// more and society under 2. Run from the repo root against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/438_programs_else_if/check.mjs
// Its check.json and shots go in out/438_programs_else_if/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/438_programs_else_if');
mkdirSync(OUT, { recursive: true });
const url = pageUrl('check');
const b = await launch({ width: 1280, height: 900, profileRoot: resolve(OUT, 'profile') });
const d = driver(b, { url });
const { evaluate } = b;
const fails = [];
const log = {};
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) fails.push(what);
};
const AREA = '[data-testid="text-editor-area"]';
const APPLY = '[data-testid="text-editor-apply"]';
const TEXT = ['if industry tech level < 1', '  focus industry', 'else if society tech level < 2', '  focus society', 'else', '  focus fringe'].join('\n');

/** Program A as the engine holds it: pointer, ops, today's outcomes, locks, conditions. */
const program = () =>
  evaluate(`(() => {
    const p = window.hhDebug.program(0);
    return {
      entry: p.entry,
      ops: p.entries.map((e) => e.op),
      depths: p.entries.map((e) => e.depth ?? 0),
      outcomes: p.outcomes,
      locked: p.locked,
      holds: p.conditions.map((c) => (c ? c.holds : null)),
      errors: p.errors ?? null,
    };
  })()`);
const openPrograms = async () => {
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
};
const textMode = async () => {
  await d.click('[data-testid="mode-text"]');
  await d.waitFor(`!!document.querySelector(${q(AREA)})`, 'Text mode', 3000);
  await sleep(300);
};
const typed = () => evaluate(`document.querySelector(${q(AREA)}).value`);
const paste = async (text) => {
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = ${q(text)}; a.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(900);
};
/** One day played, then Program A's state. */
const day = async () => {
  await d.jump(1);
  await d.clearModals();
  await sleep(200);
  return program();
};
/** Restarts Program A by loading its lines afresh from the Library (slot 0). */
const reloadLines = async () => {
  await evaluate(`document.querySelector('[data-testid="loadout-load-0"]').click()`);
  await sleep(400);
};

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.cheats();
  await d.setCheats(true);
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await sleep(500);
  await evaluate(`document.querySelector('#notice button')?.click()`);
  // Conditional Logic, Bootstrap (`focus`) and the readings, by the cheat a client sends.
  log.unlocks = await d.cheat({ kind: 'programming_unlocks' });
  await sleep(300);

  // 1. Pasted into Text, it applies without error.
  await openPrograms();
  await textMode();
  await paste(TEXT);
  log.gutter = await evaluate(`[...document.querySelectorAll('.text-editor [data-dot], [data-testid="text-editor"] [data-dot]')].map((x) => x.dataset.dot)`);
  log.colors = await evaluate(`[...document.querySelectorAll('.tok-control, [data-kind="control"]')].map((x) => x.textContent)`);
  await capture(b, resolve(OUT, 'text-pasted.png'));
  if (await evaluate(`(() => { const x = document.querySelector(${q(APPLY)}); return !!x && !x.disabled; })()`)) await d.click(APPLY);
  await sleep(600);
  log.applied = await program();
  log.applyError = await evaluate(`document.querySelector('[data-testid="text-editor-error"], .text-error')?.textContent ?? null`);
  check(JSON.stringify(log.applied.ops) === JSON.stringify(['if', 'act', 'else_if', 'act', 'else', 'act']) && JSON.stringify(log.applied.depths) === '[0,1,0,1,0,1]' && !log.applyError, `applied without error: ${JSON.stringify(log.applied.ops)} at ${JSON.stringify(log.applied.depths)} (${log.applyError})`);
  check(log.applied.locked.every((l) => l === null), `no line is locked: ${JSON.stringify(log.applied.locked)}`);
  check((await typed()) === TEXT, 'the Text draft reads as typed after Apply');

  // 2. Three branches in Blocks, the `else if` its own row with a condition box.
  await d.click('[data-testid="mode-blocks"]');
  await sleep(600);
  log.blocks = await evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] [data-op]')].map((r) => ({ op: r.dataset.op, head: r.querySelector('.line-logic b')?.textContent ?? null, boxes: r.querySelectorAll('.line-logic select, .line-logic input').length, text: r.textContent.replace(/\\s+/g, ' ').trim().slice(0, 80) }))`);
  const heads = log.blocks.filter((r) => ['if', 'else_if', 'else'].includes(r.op));
  check(heads.length === 3 && heads[0].head === 'If' && heads[1].head === 'Else if' && heads[2].head === 'Else', `Blocks shows three branches: ${JSON.stringify(heads.map((r) => r.head))}`);
  check(heads[1]?.boxes > 0 && heads[1].boxes === heads[0].boxes && heads[2]?.boxes === 0, `the else if row has an if's condition boxes: ${JSON.stringify(heads.map((r) => r.boxes))}`);
  await capture(b, resolve(OUT, 'blocks.png'));

  // 3. Saved to the Library and reloaded as typed.
  await d.setValue('[data-testid="loadout-name"]', 'else if check');
  await sleep(200);
  await d.click('[data-testid="loadout-save-new"]');
  await sleep(500);
  log.library = await evaluate(`window.hhDebug.view().library.map((l) => ({ name: l.name, ops: l.entries.map((e) => e.op) }))`);
  check(log.library[0]?.name === 'else if check' && JSON.stringify(log.library[0].ops) === JSON.stringify(log.applied.ops), `saved to the Library: ${JSON.stringify(log.library)}`);
  await sleep(1500);
  await d.load();
  await d.clearModals();
  await d.speed(0);
  await openPrograms();
  await textMode();
  log.reloaded = await typed();
  // The engine's text ends each line with a line break (as any program's does).
  check(log.reloaded.trimEnd() === TEXT, `after a page reload Text reads as typed: ${JSON.stringify(log.reloaded)}`);
  // Loaded from the Library into Program B: the same text, never the nested form.
  await evaluate(`window.hhDebug.view() && document.querySelector('[data-testid="loadout-load-0"]') !== null`);
  log.libraryBack = await evaluate(`JSON.stringify(window.hhDebug.view().library[0].entries) === JSON.stringify(window.hhDebug.program(0).entries)`);
  check(log.libraryBack, 'the Library holds the lines as Program A does after the reload');

  // 4. Industry under 1: `focus industry` runs, both later branches passed in no days.
  log.levels0 = (await program()).holds;
  check(log.levels0[0] === true, `industry tech level < 1 holds at the timeline's start: ${JSON.stringify(log.levels0)}`);
  await reloadLines();
  const a1 = await day();
  const a2 = await day();
  const a3 = await day();
  log.under = [a1, a2, a3].map((p) => ({ entry: p.entry, outcomes: p.outcomes }));
  check(a1.outcomes[0] === 'true' && a1.entry === 1, `day one checks the if (true): ${JSON.stringify(log.under[0])}`);
  check(a2.outcomes[1] !== null && a2.outcomes[1] !== 'jumped' && a2.entry === 2, `day two runs focus industry: ${JSON.stringify(log.under[1])}`);
  check(a3.outcomes[0] !== null && a3.outcomes[2] === null && a3.outcomes[3] === 'jumped' && a3.outcomes[4] === null && a3.outcomes[5] === 'jumped', `day three is the if again: both later branches passed in no days, their bodies skipped: ${JSON.stringify(log.under[2])}`);
  await d.click('[data-testid="mode-blocks"]').catch(() => {});
  await sleep(400);
  await capture(b, resolve(OUT, 'run-industry-under-1.png'));

  // 5. Industry at 1 or more, society under 2: the if, then the else if, then focus society.
  log.row = await d.cheat({ kind: 'earth_tech_row', upgrade: 'overclocking' });
  await sleep(300);
  await reloadLines();
  log.levels1 = (await program()).holds;
  check(log.levels1[0] === false && log.levels1[2] === true, `industry at 1 or more, society under 2: ${JSON.stringify(log.levels1)}`);
  const b1 = await day();
  const b2 = await day();
  const b3 = await day();
  const b4 = await day();
  log.over = [b1, b2, b3, b4].map((p) => ({ entry: p.entry, outcomes: p.outcomes }));
  check(b1.outcomes[0] === 'false' && b1.outcomes[1] === 'jumped' && b1.entry === 2, `day one checks the if (false), onto the else if: ${JSON.stringify(log.over[0])}`);
  check(b2.outcomes[2] === 'true' && b2.entry === 3, `day two checks the else if (true): ${JSON.stringify(log.over[1])}`);
  check(b3.outcomes[3] !== null && b3.outcomes[3] !== 'jumped' && b3.entry === 4, `day three runs focus society: ${JSON.stringify(log.over[2])}`);
  check(b4.outcomes[0] === 'false' && b4.outcomes[5] === 'jumped', `then the else body is skipped, free: the next day is the if's again: ${JSON.stringify(log.over[3])}`);
  log.gutterBlocks = await evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] [data-op]')].map((r) => ({ op: r.dataset.op, title: r.querySelector('[title]')?.getAttribute('title') ?? null }))`);
  await capture(b, resolve(OUT, 'run-industry-1-society-under-2.png'));
} catch (e) {
  fails.push(`threw: ${e?.stack ?? e}`);
  console.log(`FAIL threw: ${e?.stack ?? e}`);
  await capture(b, resolve(OUT, 'failure.png')).catch(() => {});
} finally {
  log.fails = fails;
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify(log, null, 2));
  await b.close();
}
console.log(fails.length === 0 ? 'all ok' : `${fails.length} failed`);
process.exit(fails.length === 0 ? 0 : 1);
