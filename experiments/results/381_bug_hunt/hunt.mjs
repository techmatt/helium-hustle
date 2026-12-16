// 381's bug hunt driver: what 342-378 added, against a `vite preview` (HH_URL), cheats on.
// Steps (HH_ONLY, default ABCD):
//   A: the Cortex draft (376): ranks taken while paused (the draft chip, its count, the
//      marked nodes), one taken back, the takeover closed and reopened, a reload, Resume (the
//      draft committed), a second draft and a retirement while paused, a third and a jump.
//   B: the career-wide pickers (376): Act 2's run 2 lists Act 1's buildings, commands and
//      readings greyed in Blocks, Text and the Build card; a program naming a greyed one runs.
//   C: Restart (377): a program with repeats and `until done` run some days, Restart in
//      Blocks and in Text (dirty and clean), paused and at speed, mashed; the frame and light.
//   D: the recent views (342-377): Adversaries, Earth Tech, Space, Ideologies, Options,
//      Stats, Library and Variables in the right column, shot and audited.
//   E: the Space overlay at the width (the clock and the alert bar apart).
//   F: the page without `?dev`, Start from Act 2, Autoplay Off, Restart under a story page,
//      Space mid-Cortex edit (a draft).
//   G: Text Apply against the Variables panel (312): a header, a panel change under a clean
//      and an edited text, Apply then showing the panel's value, Restart after Apply.
// HH_WIDTH (1280), HH_THEME (light). Shots and `log.txt` to out/381_bug_hunt/hunt-<w>-<theme>.
// Run from web/:  HH_URL=http://localhost:61329/ node ../experiments/results/381_bug_hunt/hunt.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('hunt');
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCD';
const out = resolve(here, `../../../out/381_bug_hunt/hunt-${WIDTH}-${THEME}`);
mkdirSync(out, { recursive: true });
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9780 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, load, panel, text, setValue, clearModals, toAct2 } = page;
const failures = [];
const lines = [];
const say = (s) => {
  console.log(s);
  lines.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const note = (what) => say(`note ${what}`);
const flat = (s, n = 600) => (s ?? '').replace(/\s+/g, ' ').trim().slice(0, n);
let n = 0;
const seenAudit = new Set();
let errorsSeen = 0;
const errors = () => {
  const e = b.errors ?? [];
  for (const x of e.slice(errorsSeen)) {
    say(`  page error: ${String(x).slice(0, 300)}`);
    failures.push('page error');
  }
  errorsSeen = e.length;
};
const shot = async (name, audit = true) => {
  await capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
  if (audit)
    for (const f of await evaluate(AUDIT)) {
      const k = `${f.kind}: ${f.what}`;
      if (seenAudit.has(k)) continue;
      seenAudit.add(k);
      say(`  audit ${name}: ${k}`);
      failures.push(`audit ${name}: ${f.kind}`);
    }
  errors();
};
const cheat = (c) => evaluate(`window.hhDebug.cheat(${JSON.stringify(c)})`);
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const settle = () => sleep(600);
const speedTo = (sp) => evaluate(`document.querySelector('#speeds button[data-speed="${sp}"]')?.click()`);
const speedNow = () => evaluate(`window.hhDebug.screens().speed`);
const navs = () => evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);
const closeTakeover = async () => {
  for (let i = 0; i < 3 && (await exists('.takeover')); i++) {
    await evaluate(`document.querySelector('[data-testid="takeover-close"], .takeover-close')?.click()`);
    await sleep(300);
  }
};
const openTile = async (id) => {
  await closeTakeover();
  await click(`.nav-tile[data-nav="${id}"]`, id);
  await settle();
};
const hover = async (sel) => {
  const c = await evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null;
    const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  if (!c) return false;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  await sleep(350);
  return c;
};
const press = async (sel, button = 'left') => {
  const c = await hover(sel);
  if (!c) throw new Error(`nothing at ${sel}`);
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: c.x, y: c.y, button, clickCount: 1 });
  await sleep(400);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
};
const heap = async () => {
  const h = await send('Runtime.getHeapUsage').catch(() => null);
  return h?.result?.usedSize ?? h?.usedSize ?? 0;
};
const step = async (name, f) => {
  if (!ONLY.includes(name[0])) return;
  say(`== ${name}`);
  const h0 = await heap();
  const t0 = Date.now();
  try {
    await f();
  } catch (e) {
    check(false, `${name} ran: ${String(e.stack ?? e).slice(0, 400)}`);
    await capture(b, resolve(out, `error-${name[0]}.png`)).catch(() => {});
  }
  note(`${name}: ${Math.round((Date.now() - t0) / 1000)} s, heap ${(h0 / 1e6).toFixed(1)} -> ${((await heap()) / 1e6).toFixed(1)} MB`);
  errors();
};
const fresh = async () => {
  await load();
  await settle();
  await evaluate(`localStorage.setItem('hh.theme', ${JSON.stringify(THEME)})`).catch(() => {});
  await toAct2();
  await clearModals();
  await speedTo(0);
};
const readAway = async () => {
  for (let i = 0; i < 40; i++) {
    if (await exists('[data-testid="scene"]')) await click('[data-testid="scene"]');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(700);
  }
};
const reload = async () => {
  await evaluate('location.reload()');
  await sleep(1500);
  await waitFor(`!!document.querySelector('.nav-tile')`, 'after a reload', 30000);
  await sleep(800);
  await clearModals();
};

// ---- A: the Cortex draft -------------------------------------------------------------------
const cx = () => view(`v.cortex ? { draft: v.cortex.draft, changes: v.cortex.draft_changes, free: v.cortex.free, freeNow: v.cortex.free_now, spent: v.cortex.spent, activeSpent: v.cortex.active_spent, points: v.cortex.points, pending: v.cortex.pending,
  ranks: Object.fromEntries(v.cortex.nodes.filter((n) => n.rank > 0).map((n) => [n.id, n.rank])),
  drafted: v.cortex.nodes.filter((n) => n.draft).map((n) => n.id) } : null`);
const chip = async () => flat(await text('[data-testid="cortex-draft"]'), 200);
const buyable = () => evaluate(`[...document.querySelectorAll('[data-node][data-state="buyable"]:not([data-pick])')].concat([...document.querySelectorAll('[data-node][data-state="buyable"][data-pick=""]')]).map((e) => e.dataset.node)`);
const states = () => evaluate(`(() => { const m = {}; for (const e of document.querySelectorAll('[data-node]')) m[e.dataset.state] = (m[e.dataset.state] ?? 0) + 1; return m; })()`);
const toCortex = async () => {
  for (let i = 0; i < 8 && !(await navs()).includes('cortex'); i++) {
    await cheat({ kind: 'complete_quest' });
    await settle();
    await clearModals();
    await readAway();
  }
  check((await navs()).includes('cortex'), 'A: the Cortex tile');
  await cheat({ kind: 'grant', resource: 'insight', amount: '20000' });
  await speedTo(0);
  await settle();
};
/** Take up to `k` buyable nodes while paused; returns the ids taken. */
const takeSome = async (k, skip = new Set()) => {
  const taken = [];
  for (let i = 0; i < 12 && taken.length < k; i++) {
    const next = (await buyable()).find((x) => !skip.has(x) && !taken.includes(x));
    if (!next) {
      note(`A takeSome: nothing buyable left (states ${JSON.stringify(await states())}, cortex open ${await exists('[data-testid="cortex"]')})`);
      break;
    }
    skip.add(next);
    const had = (await cx()).ranks[next] ?? 0;
    await press(`[data-node="${next}"]`);
    if (((await cx()).ranks[next] ?? 0) > had) taken.push(next);
    if (!(await exists('[data-testid="cortex"]'))) await openTile('cortex');
  }
  return taken;
};

await step('A cortex draft', async () => {
  await fresh();
  await toCortex();
  await openTile('cortex');
  check((await speedNow()) === 0, `A: paused at the Cortex (speed ${await speedNow()})`);
  const c0 = await cx();
  note(`A before: ${JSON.stringify(c0)}`);
  check(c0 && !c0.draft, 'A: no draft before an edit');
  await shot('A-cortex-before');
  const skip = new Set();
  const taken = await takeSome(3, skip);
  note(`A taken: ${taken.join(', ')}`);
  check(taken.length >= 2, `A: ranks taken while paused (${taken.length})`);
  let c = await cx();
  note(`A drafting: ${JSON.stringify(c)} chip "${await chip()}"`);
  check(c.draft && c.changes === taken.length, `A: the draft counts ${taken.length} changes (${c.changes})`);
  check(taken.every((t) => c.drafted.includes(t)), 'A: each taken node marked draft');
  check(new RegExp(`Draft · ${taken.length}`).test(await chip()), `A: the chip says ${taken.length}`);
  await shot('A-draft');
  // One taken back: its point freed at once, the count down one.
  const free1 = c.free;
  await press(`[data-node="${taken.at(-1)}"]`, 'right');
  c = await cx();
  note(`A after taking back ${taken.at(-1)}: ${JSON.stringify(c)} flash "${flat(await text('#cortex-flash'), 160)}"`);
  check((c.ranks[taken.at(-1)] ?? 0) === 0 || c.ranks[taken.at(-1)] < 2, 'A: the taken-back rank gone');
  check(c.free === free1 + 1, `A: its point free again (${free1} -> ${c.free})`);
  check(c.changes === taken.length - 1, `A: the count down one (${c.changes})`);
  await shot('A-took-back');
  // Closed and reopened: the draft stays.
  await closeTakeover();
  await openTile('cortex');
  check((await cx()).draft, 'A: the draft stays through closing the Cortex');
  // A reload: the draft is game state (Career.cortex_draft).
  const pre = await cx();
  await reload();
  await speedTo(0);
  await openTile('cortex');
  const post = await cx();
  note(`A after reload: ${JSON.stringify(post)} speed ${await speedNow()} chip "${await chip()}"`);
  check(JSON.stringify(pre.ranks) === JSON.stringify(post.ranks), 'A: a reload keeps the drafted ranks');
  check(post.draft === pre.draft && post.changes === pre.changes, `A: a reload keeps the draft open (${post.draft}, ${post.changes})`);
  await shot('A-after-reload');
  // Resume: committed.
  await closeTakeover();
  await speedTo(1);
  await sleep(2500);
  await speedTo(0);
  await openTile('cortex');
  c = await cx();
  note(`A after resume: ${JSON.stringify(c)} chip "${await chip()}"`);
  check(!c.draft && c.drafted.length === 0, 'A: Resume commits the draft (no draft, no marks)');
  check(!(await exists('[data-testid="cortex-draft"]')), 'A: the chip goes');
  check(JSON.stringify(c.ranks) === JSON.stringify(post.ranks), 'A: the committed ranks are the draft\'s');
  check(!(await exists('.cx-draft')), 'A: no node drawn as draft');
  await shot('A-committed');
  // Pause mashed while drafting: a draft opened on a pause, closed on a resume.
  const more = await takeSome(1, skip);
  for (let i = 0; i < 6; i++) await speedTo(i % 2 ? 0 : 1);
  await speedTo(0);
  await sleep(500);
  note(`A after mashing: ${JSON.stringify(await cx())}`);
  // The draft commits on the next day played (cortex.md), not on the press: a resume shorter
  // than a day leaves it open, as the rules say.
  note(`A: after mashing the draft is ${(await cx()).draft ? 'open (no day played)' : 'committed'}`);
  // A draft then a retirement while paused: the build carries the draft in it.
  const later = await takeSome(1, skip);
  const beforeRetire = await cx();
  note(`A before retiring: ${JSON.stringify(beforeRetire)} (took ${more}, ${later})`);
  await closeTakeover();
  await panel('retirement');
  await settle();
  if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
    await click('[data-testid="retire"]', 'retire');
    await sleep(300);
    await click('[data-testid="retire-confirm"]', 'confirm');
    await sleep(800);
    await shot('A-retire-summary');
    await clearModals();
    await readAway();
    await speedTo(0);
    const after = await cx();
    note(`A after retiring: ${JSON.stringify(after)}`);
    check(!after.draft, 'A: no draft open after a retirement');
    for (const t of later) check((after.ranks[t] ?? 0) >= (beforeRetire.ranks[t] ?? 0), `A: ${t} drafted before the retirement is in the new run's build`);
  } else note('A: Retire disabled here');
  // A draft then a jump ahead (the cheat's days run through Rules::advance).
  await openTile('cortex');
  const j = await takeSome(1, skip);
  note(`A before jump: ${JSON.stringify(await cx())} (took ${j})`);
  await closeTakeover();
  await evaluate('window.hhDebug.jump(3)');
  await sleep(1500);
  await clearModals();
  await speedTo(0);
  const aj = await cx();
  note(`A after jump: ${JSON.stringify(aj)}`);
  check(!aj.draft, 'A: a jump commits the draft');
  await openTile('cortex');
  await shot('A-after-jump');
  // The tip of a drafted node.
  const j2 = await takeSome(1, skip);
  if (j2[0]) {
    await hover(`[data-node="${j2[0]}"]`);
    note(`A drafted node tip: ${flat(await text('[data-testid="cortex-tip"]'), 300)}`);
    await shot('A-draft-tip');
  }
  await closeTakeover();
});

// ---- B: career-wide pickers --------------------------------------------------------------
await step('B pickers', async () => {
  await fresh();
  const greyB = await view(`v.buildings.filter((b) => b.known && !b.unlocked).map((b) => b.id)`);
  const greyC = await view(`v.commands.filter((c) => c.known && !c.unlocked).map((c) => c.id)`);
  const notKnownButUnlocked = await view(`[...v.buildings.filter((b) => b.unlocked && !b.known).map((b) => b.id), ...v.commands.filter((c) => c.unlocked && !c.known).map((c) => c.id)]`);
  note(`B known, locked now: buildings ${greyB.join(' ')} | commands ${greyC.join(' ')}`);
  check(notKnownButUnlocked.length === 0, `B: everything unlocked now is known (${notKnownButUnlocked.join(' ')})`);
  await cheat({ kind: 'programming_unlocks' });
  await settle();
  await closeTakeover();
  await panel('commands');
  await settle();
  await shot('B-commands');
  // The Commands panel's Build card's options.
  const buildOpts = await evaluate(`[...document.querySelectorAll('[data-testid="target-build"] option')].map((o) => o.textContent + (o.classList.contains('unavailable') ? ' (grey)' : ''))`);
  note(`B Build card: ${buildOpts.join(', ')}`);
  check(buildOpts.length > 0, 'B: the Build card lists buildings');
  check(greyB.length === 0 || buildOpts.some((o) => /grey/.test(o)), 'B: a building known but locked shows greyed');
  await openTile('programs');
  await shot('B-programs');
  // Text: a program naming a greyed building and a greyed command.
  if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text');
  const bname = greyB[0] ? await view(`v.buildings.find((b) => b.id === ${JSON.stringify(greyB[0])}).name`) : null;
  const prog = [bname ? `build ${bname.toLowerCase()}` : 'build solar panel', 'build solar panel', 'sell cloud compute'];
  await setValue('[data-testid="text-editor-area"]', prog.join('\n') + '\n');
  await sleep(600);
  await shot('B-text-greyed');
  note(`B text gutter: ${flat(await evaluate(`[...document.querySelectorAll('.te-gutter *, .te-line-status, [data-testid^="text-line"]')].map((e) => e.className + ':' + e.textContent).join(' | ')`), 500)}`);
  await click('[data-testid="text-editor-apply"]', 'apply');
  await sleep(500);
  await click('[data-testid="mode-blocks"]', 'blocks');
  await sleep(500);
  await shot('B-blocks-greyed');
  const rows = await evaluate(`[...document.querySelectorAll('.block-lines li[data-line]')].map((li) => li.className + ' | ' + (li.querySelector('.line-status')?.textContent ?? '').trim() + ' | ' + [...li.querySelectorAll('select')].map((s) => s.selectedOptions[0]?.textContent + (s.selectedOptions[0]?.classList.contains('unavailable') ? '(grey)' : '')).join(','))`);
  note(`B rows: ${JSON.stringify(rows)}`);
  await speedTo(1);
  await sleep(3000);
  await speedTo(0);
  await shot('B-blocks-ran');
  const rows2 = await evaluate(`[...document.querySelectorAll('.block-lines li[data-line]')].map((li) => (li.querySelector('.line-status')?.textContent ?? '').trim() + ' / ' + (li.getAttribute('title') ?? li.dataset.tip ?? ''))`);
  note(`B rows after days: ${JSON.stringify(rows2)}`);
  // Each picker select, every option greyed or not: its classes and titles.
  const pickers = await evaluate(`[...document.querySelectorAll('.block-lines select, [data-testid="target-build"]')].map((s) => s.getAttribute('aria-label') + ': ' + s.options.length + ' options, ' + [...s.options].filter((o) => o.classList.contains('unavailable')).length + ' grey')`);
  note(`B pickers: ${pickers.join(' | ')}`);
  // The instruction list's cards: greyed entries.
  note(`B instruction list greyed: ${flat(await evaluate(`[...document.querySelectorAll('.unavailable')].map((e) => e.tagName + ':' + e.textContent.slice(0, 40)).join(' | ')`), 600)}`);
  await closeTakeover();
  await shot('B-right-column');
  await reload();
  await openTile('programs');
  await shot('B-after-reload');
  await closeTakeover();
});

// ---- C: Restart --------------------------------------------------------------------------
await step('C restart', async () => {
  await fresh();
  await cheat({ kind: 'programming_unlocks' });
  await cheat({ kind: 'grant', resource: 'credits', amount: '100000' });
  await settle();
  await openTile('programs');
  if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text');
  const prog = ['build solar panel', 'sell cloud compute x3', 'buy power until done', 'build solar panel'];
  await setValue('[data-testid="text-editor-area"]', prog.join('\n') + '\n');
  await sleep(500);
  await click('[data-testid="text-editor-apply"]', 'apply');
  await sleep(400);
  const ptr = () => view(`(() => { const p = v.programs[0]; return { entry: p.entry, step: p.step, repeats: p.repeats, status: p.status, running: p.running, outcomes: p.outcomes }; })()`);
  note(`C program view keys: ${JSON.stringify(await ptr())}`);
  await shot('C-text');
  await speedTo(1);
  await sleep(3000);
  await speedTo(0);
  const before = await ptr();
  await shot('C-ran');
  await click('[data-testid="text-editor-tab-restart"]', 'restart (text, clean)');
  await sleep(500);
  const after = await ptr();
  note(`C restart paused: ${JSON.stringify(before)} -> ${JSON.stringify(after)}`);
  check(after.entry === 0 || after.entry === null, `C: Restart puts the program back at line 1 (entry ${after.entry})`);
  await shot('C-restarted-paused');
  // Dirty buffer: an unapplied edit, then Restart.
  await setValue('[data-testid="text-editor-area"]', prog.slice(0, 2).join('\n') + '\n');
  await sleep(300);
  await click('[data-testid="text-editor-tab-restart"]', 'restart (text, dirty)');
  await sleep(500);
  note(`C after a dirty restart: buffer "${flat(await evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`), 200)}" program ${JSON.stringify(await view(`v.programs[0].entries.length`))} lines`);
  await shot('C-dirty-restart');
  await click('[data-testid="mode-blocks"]', 'blocks');
  await sleep(500);
  await shot('C-blocks');
  // At speed, mashed.
  await speedTo(3);
  for (let i = 0; i < 8; i++) {
    await click('[data-testid="blocks-tab-restart"]', 'restart (blocks, mashed)');
    await sleep(120);
  }
  await sleep(1500);
  await speedTo(0);
  await shot('C-mashed');
  const framed = await evaluate(`document.querySelectorAll('.block-lines li.current, .block-lines li[aria-current], .block-lines li.at').length`);
  note(`C framed rows after mashing: ${framed}`);
  // An empty program's Restart: disabled.
  await click('[data-testid="blocks-tab-1"]', 'program B');
  await sleep(300);
  check(await evaluate(`document.querySelector('[data-testid="blocks-tab-restart"]').disabled`), 'C: an empty program\'s Restart is disabled');
  await hover('[data-testid="blocks-tab-restart"]');
  await shot('C-empty-restart-hover');
  await closeTakeover();
  await shot('C-right-column');
});

// ---- G: Text Apply against the Variables panel (312's neighbors) --------------------------
await step('G text and variables', async () => {
  await fresh();
  await cheat({ kind: 'programming_unlocks' });
  await settle();
  await openTile('programs');
  if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text');
  const area = () => evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`);
  const typed = 'RESERVE = 3000\n\nif credits > RESERVE\n  build solar panel\nELSE\n  idle';
  await setValue('[data-testid="text-editor-area"]', typed);
  await sleep(500);
  await click('[data-testid="text-editor-apply"]', 'apply');
  await sleep(400);
  // A new header moves the table, which resyncs the text to the engine's (`ELSE` as `else`).
  note(`G: Apply with a new header: ${JSON.stringify(flat(await area(), 200))}`);
  check(JSON.stringify(await view(`v.variables.map((x) => [x.name, x.initial])`)).includes('"RESERVE","3000'), `G: the header set RESERVE: ${JSON.stringify(await view(`v.variables`))}`);
  await shot('G-applied');
  // The panel changes RESERVE while the untouched text is open: the text follows.
  const input = '[data-variable="RESERVE"] input';
  if (await exists(input)) {
    await evaluate(`(() => { const i = document.querySelector('${input}'); i.value = '4500'; i.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await sleep(400);
    check(/RESERVE = 4500/.test(await area()), `G: a panel change shows in the untouched text: ${JSON.stringify(flat(await area(), 120))}`);
    // An edited text keeps its edit across another panel change; Apply then writes it.
    await setValue('[data-testid="text-editor-area"]', (await area()).replace('build solar panel', 'build storage depot'));
    await sleep(400);
    await evaluate(`(() => { const i = document.querySelector('${input}'); i.value = '5000'; i.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await sleep(400);
    check(/storage depot/.test(await area()), `G: an edited text survives a panel change: ${JSON.stringify(flat(await area(), 160))}`);
    await click('[data-testid="text-editor-apply"]', 'apply 2');
    await sleep(400);
    // 328: the header left as it was doesn't overwrite the panel's 5000; the text must say so.
    check(/RESERVE = 5000/.test(await area()), `G: after Apply the header shows the panel's value: ${JSON.stringify(flat(await area(), 160))}; RESERVE ${JSON.stringify(await view(`v.variables.find((x) => x.name === 'RESERVE')?.initial`))}`);
    await shot('G-applied-2');
  } else note('G: no RESERVE row in the panel');
  // Restart right after an Apply, then reopen: the engine's text.
  await click('[data-testid="text-editor-tab-restart"]', 'restart');
  await sleep(300);
  check(!(await exists('[data-testid="text-editor-apply"]:not([disabled])')), 'G: Restart after Apply leaves nothing to apply');
  await closeTakeover();
  await openTile('programs');
  await sleep(300);
  note(`G reopened: ${JSON.stringify(flat(await area(), 200))}`);
  await shot('G-reopened');
  await closeTakeover();
});

// ---- D: recent views ---------------------------------------------------------------------
await step('D views', async () => {
  await fresh();
  for (let i = 0; i < 4; i++) {
    await cheat({ kind: 'complete_quest' });
    await clearModals();
    await readAway();
  }
  await cheat({ kind: 'grant', resource: 'credits', amount: '5000000' });
  await cheat({ kind: 'grant', resource: 'science', amount: '500000' });
  await speedTo(0);
  await settle();
  const tiles = await navs();
  note(`D tiles: ${tiles.join(' ')}`);
  for (const t of tiles) {
    if (t === 'retirement') continue;
    await openTile(t).catch(() => {});
    await shot(`D-${t}`);
    await closeTakeover();
  }
  // Options with and without ?dev is the checker's own; Talents library from the Cortex.
  if (tiles.includes('cortex')) {
    await openTile('cortex');
    if (await exists('[data-testid="talents-library"], #cortex-library')) {
      await click('[data-testid="talents-library"], #cortex-library', 'talents library');
      await settle();
      await shot('D-talents-library');
    }
    await closeTakeover();
  }
});

// ---- E: Space's overlay (355) at this width: the countdown, the alert bar, each panel ------
await step('E space overlay', async () => {
  await fresh();
  check(await cheat({ kind: 'warships', count: 3 }), 'E: warships');
  await evaluate('window.hhDebug.jump(400)');
  await sleep(1500);
  await clearModals();
  await readAway();
  await speedTo(0);
  await openTile('space');
  await shot('E-space');
  const box = (sel) => evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)})?.getBoundingClientRect(); return r ? [r.left, r.top, r.right, r.bottom].map(Math.round) : null; })()`);
  const clock = await box('[data-testid="space-arrival-clock"]');
  const alert = await box('.space-ov-alert');
  note(`E clock ${clock} alert ${alert}`);
  check(!clock || !alert || clock[2] <= alert[0] || clock[3] <= alert[1], 'E: the alert bar clear of the countdown');
  for (const sel of ['[data-testid="space-arrival-clock"]', '.space-ov-alert']) {
    if (!(await exists(sel))) continue;
    await click(sel, sel);
    await sleep(400);
    await shot(`E-open-${sel.includes('clock') ? 'countdown' : 'alert'}`);
    await click(sel, sel);
    await sleep(300);
  }
  await closeTakeover();
});

// ---- F: the page as a player opens it (no ?dev, 372), odd input on 376-377 ----------------
await step('F player page', async () => {
  const plain = new URL(url);
  plain.searchParams.delete('dev');
  await load(plain.href);
  await settle();
  await clearModals();
  await readAway();
  await panel('options');
  await shot('F-options-plain');
  check(!(await exists('[data-testid="debug"]')), 'F: no Developer section without ?dev');
  note(`F options: ${flat(await text('#panel, main, .panel'), 500)}`);
  // Start from Act 2 (Matt's row) as a player with cheats would.
  const starts = await evaluate(`[...document.querySelectorAll('button')].filter((x) => /Act 2 start/.test(x.textContent)).length`);
  note(`F "Act 2 start" buttons: ${starts}`);
  if (starts) {
    await evaluate(`window.confirm = () => true; [...document.querySelectorAll('button')].find((x) => /Act 2 start/.test(x.textContent)).click()`);
    await sleep(2500);
    await waitFor(`!!document.querySelector('.nav-tile')`, 'F: after Start from', 30000);
    await clearModals();
    await readAway();
    await shot('F-act2-start');
    note(`F after Start from: ${await text('#day')} speed ${await speedNow()}`);
  }
  // Autoplay On then Off without ?dev: no checkpoint kept (372).
  if (await exists('#autoplay-toggle')) {
    await evaluate(`document.querySelector('#autoplay-toggle').click()`);
    await speedTo(10);
    await sleep(3000);
    await evaluate(`document.querySelector('#autoplay-toggle').click()`);
    await speedTo(0);
    await sleep(500);
    await clearModals();
    await shot('F-autoplay-off');
    note(`F notice after Off: "${flat(await text('#notice'), 200)}"`);
  }
  // Restart under a story page (the clock held): the press does nothing, silently (377)?
  await cheat({ kind: 'programming_unlocks' });
  await cheat({ kind: 'complete_quest' });
  await sleep(500);
  if (await exists('[data-testid="story-modal"]')) {
    const before = await view('v.programs[0].entry');
    await evaluate(`document.querySelector('[data-testid="blocks-tab-restart"], [data-testid="text-editor-tab-restart"]')?.click()`);
    note(`F Restart under a story page: reachable ${await exists('[data-testid="blocks-tab-restart"]')} entry ${before} -> ${await view('v.programs[0].entry')}`);
    await shot('F-story-over');
  }
  await clearModals();
  await readAway();
  // The Cortex opened while the game runs: an edit at speed is no draft; Space pauses, then
  // an edit is (376).
  await toCortex();
  if ((await navs()).includes('cortex')) {
    await cheat({ kind: 'grant', resource: 'insight', amount: '20000' });
    await speedTo(1);
    await openTile('cortex');
    const t1 = await takeSome(1);
    note(`F at speed took ${t1}: ${JSON.stringify(await cx())}`);
    check(!(await cx()).draft, 'F: an edit at speed opens no draft');
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
    await sleep(400);
    note(`F after Space: speed ${await speedNow()}`);
    const t2 = await takeSome(1);
    note(`F paused took ${t2}: ${JSON.stringify(await cx())}`);
    check((await speedNow()) !== 0 || (await cx()).draft || t2.length === 0, 'F: an edit after Space pauses is a draft');
    await shot('F-cortex-space');
    await closeTakeover();
  }
});

writeFileSync(resolve(out, 'log.txt'), lines.join('\n') + '\n');
await b.close();
say(failures.length ? `RESULT: ${failures.length} finding(s): ${[...new Set(failures)].join('; ')}` : 'RESULT: ok');
writeFileSync(resolve(out, 'log.txt'), lines.join('\n') + '\n');
process.exit(failures.length ? 1 : 0);
