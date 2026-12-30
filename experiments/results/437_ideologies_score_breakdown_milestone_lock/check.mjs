// 437's browser check: Ideologies' Show score breakdown box (off: header, one This run line
// and the effects; on: the rows by source, per-fund rates and formulas), and a faction
// project opened this timeline whose run's rank is under the funding rank (Matt's picture:
// Humanist best rank 5, rank 0 now): the lock on its circle, the hover's ranks, the Projects
// card and a program's fund row. Run from the repo root against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/437_ideologies_score_breakdown_milestone_lock/check.mjs
// Its check.json and shots go in out/437_ideologies_score_breakdown_milestone_lock/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/437_ideologies_score_breakdown_milestone_lock');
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
const FIVE = '[data-testid="axis-milestones-humanist"] .axis-milestone[data-rank="5"]';

/** Sets the Humanist score in the save and reloads (no cheat sets a rank: web/TESTING.md). */
const setScore = async (score) => {
  await sleep(1500);
  await evaluate(`(() => {
    const save = JSON.parse(localStorage.getItem('hh.save'));
    const st = JSON.parse(save.state);
    st.run.ideology = { ...st.run.ideology, humanist: ${q(String(score))} };
    save.state = JSON.stringify(st);
    localStorage.setItem('hh.save', JSON.stringify(save));
    window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }));
  })()`);
  await d.load();
  await d.clearModals();
  await d.speed(0);
};
const humanist = () => evaluate(`(() => { const v = window.hhDebug.view(); const a = v.ideology.find((x) => x.axis === 'humanist'); return { rank: a.rank, best: v.career.max_ideology_ranks.humanist ?? 0, slot: a.milestones[0] }; })()`);
const openIdeologies = async () => {
  await d.click('.nav-tile[data-nav="ideologies"]');
  await d.waitFor(`!!document.querySelector('[data-testid="ideology-columns"]')`, 'the Ideologies columns', 3000);
  await sleep(300);
};
/** The rank-5 circle as drawn, and its hover card. */
const circle = async () => {
  await evaluate(`document.querySelector(${q(FIVE)}).scrollIntoView({ block: 'center' })`);
  await sleep(300);
  const dot = await evaluate(`(() => { const m = document.querySelector(${q(FIVE)}); return { lit: m.dataset.lit, locked: m.dataset.locked, mark: !!m.querySelector('.axis-milestone-lock svg'), on: m.classList.contains('axis-milestone-on') }; })()`);
  await evaluate(`document.querySelector(${q(FIVE)}).dispatchEvent(new MouseEvent('mouseover', { bubbles: true }))`);
  await sleep(500);
  const card = await evaluate(`(() => {
    const c = document.querySelector('[data-testid="help-card"]');
    if (!c) return null;
    return { project: c.querySelector('.card.project')?.dataset.id ?? null, note: c.querySelector('.hc-note')?.textContent ?? null, ranks: c.querySelector('[data-testid="project-fund-rank"]')?.textContent ?? null, text: c.textContent.replace(/\\s+/g, ' ').trim() };
  })()`);
  return { ...dot, card };
};
const column = (axis) =>
  evaluate(`(() => {
    const c = document.querySelector('[data-testid="ideology-col-${axis}"]');
    return {
      heads: [...c.querySelectorAll('.ideo-col-score, .ideo-col-head')].map((x) => x.textContent.replace(/\\s+/g, ' ').trim()),
      rows: [...c.querySelectorAll('.ideo-moves li')].map((x) => x.textContent.replace(/\\s+/g, ' ').trim()),
      rates: c.querySelectorAll('.ideo-rate').length,
      formulas: c.querySelectorAll('.ideo-formula').length,
      effects: c.querySelector('[data-testid="axis-effect-${axis}"]').textContent.replace(/\\s+/g, ' ').trim(),
      text: c.textContent.replace(/\\s+/g, ' ').trim(),
    };
  })()`);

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

  // Before rank 5 this timeline: unfilled, no lock, "Opens … Funding it then needs …".
  await openIdeologies();
  log.before = { state: await humanist(), circle: await circle() };
  check(log.before.circle.lit === '0' && !log.before.circle.mark, `not yet opened: unfilled, no lock (${JSON.stringify(log.before.state.slot)})`);
  check(/^Rank 5: Opens the AI Consciousness Act project\. Funding it then needs Humanist rank 2\.$/.test(log.before.circle.card?.note ?? '') || log.before.state.slot.text === null, `not yet opened, the hover adds the funding rank: ${log.before.circle.card?.note ?? log.before.circle.card?.text}`);

  // Rank 5 for a day (the best is recorded at the day's end), then the score of the picture.
  await setScore(600);
  await d.jump(1);
  await d.clearModals();
  log.opened = await humanist();
  check(log.opened.rank >= 5 && log.opened.best >= 5 && log.opened.slot.opened && !log.opened.slot.locked, `rank 5 opens it: ${JSON.stringify(log.opened)}`);
  await openIdeologies();
  log.openedCircle = await circle();
  check(log.openedCircle.lit === '1' && !log.openedCircle.mark && log.openedCircle.card?.note === 'Opened at rank 5 this timeline. Funding it needs Humanist rank 2.', `opened and fundable: filled, no lock, no "yours" clause: ${log.openedCircle.card?.note}`);

  await setScore('15.9');
  log.under = await humanist();
  check(log.under.rank === 0 && log.under.best >= 5, `the picture's save: best ${log.under.best}, rank ${log.under.rank}`);
  await openIdeologies();

  // 1. The checkbox: off by default.
  const box = '[data-testid="ideology-details-toggle"]';
  log.box = await evaluate(`(() => { const l = document.querySelector(${q(box)}); return { text: l.textContent.trim(), checked: l.querySelector('input').checked }; })()`);
  check(log.box.text === 'Show score breakdown' && !log.box.checked, `the box reads "Show score breakdown", off by default: ${JSON.stringify(log.box)}`);
  check(!(await evaluate(`document.body.textContent.includes('Show every effect')`)), 'no "Show every effect" on the page');
  const shared = () => evaluate(`({ lines: [...document.querySelectorAll('[data-testid="ideology-shared"] li')].map((li) => li.firstChild.textContent.trim()), formulas: [...document.querySelectorAll('[data-testid="ideology-shared"] .ideo-formula')].map((x) => x.textContent.trim()) })`);
  log.off = { columns: {}, shared: await shared() };
  for (const axis of ['nationalist', 'humanist', 'rationalist']) {
    const c = (log.off.columns[axis] = await column(axis));
    check(c.heads.length === 3 && /^×[\d.]+ · score /.test(c.heads[0]) && /^This run: /.test(c.heads[1]) && c.heads[2] === 'Effects now' && c.rows.length === 0 && c.rates === 0 && c.formulas === 0 && !/per \w+ fund/.test(c.text), `unticked, ${axis} is its header, one This run line and its effects: ${c.text}`);
  }
  check(log.off.shared.lines.some((t) => /halving every [\d.]+ years\.$/.test(t)) && log.off.shared.formulas.length === 0, `unticked, the fade sentence shows without its formula: ${JSON.stringify(log.off.shared)}`);
  await capture(b, resolve(OUT, 'unticked.png'));
  await d.click(`${box} input`);
  await sleep(300);
  log.on = { columns: {}, shared: await shared() };
  for (const axis of ['nationalist', 'humanist', 'rationalist']) {
    const c = (log.on.columns[axis] = await column(axis));
    check(c.rows.length >= 3 && c.rates >= 3 && c.rows.filter((r) => !/didn't record/.test(r)).every((r) => /from funding \w+s.*per \w+ fund/.test(r)), `ticked, ${axis} shows its rows and per-fund rates: ${JSON.stringify(c.rows)}`);
  }
  const anyFormula = Object.values(log.on.columns).some((c) => c.formulas > 0);
  log.on.factors = await evaluate(`window.hhDebug.view().ideology_funding.map((f) => ({ axis: f.axis, gain: f.gain_factors.length, loss: f.loss_factors.length }))`);
  check(anyFormula === log.on.factors.some((f) => f.gain + f.loss > 0), `ticked, a per-fund formula shows wherever a factor is on it: ${JSON.stringify(log.on.factors)}`);
  check(log.on.shared.formulas.some((t) => /^Half-life/.test(t)), `ticked, the half-life formula is under the fade sentence: ${JSON.stringify(log.on.shared.formulas)}`);
  await capture(b, resolve(OUT, 'ticked.png'));
  await d.click(`${box} input`);
  await sleep(200);

  // 2. The lock.
  log.underCircle = await circle();
  check(log.underCircle.lit === '1' && log.underCircle.on && log.underCircle.mark, `rank 0 after rank 5: the circle is filled and carries the lock: ${JSON.stringify(log.underCircle)}`);
  check(log.underCircle.card?.note === 'Opened at rank 5 this timeline. Funding it needs Humanist rank 2; yours is 0.' && log.underCircle.card?.project === 'ai_consciousness' && log.underCircle.card?.ranks === null, `its hover's top line says both ranks and yours, once: ${log.underCircle.card?.text}`);
  await capture(b, resolve(OUT, 'locked-hover.png'));

  // The Projects panel's card.
  await d.click('.nav-tile[data-nav="projects"]');
  await sleep(500);
  log.projectCard = await evaluate(`(() => { const c = document.querySelector('[data-panel="projects"] .card.project[data-id="ai_consciousness"]'); return c ? { locked: c.classList.contains('locked'), ranks: c.querySelector('[data-testid="project-fund-rank"]')?.textContent ?? null, bars: c.querySelectorAll('.proj-row .bar').length, buttons: [...c.querySelectorAll('button')].filter((x) => !x.disabled && !x.classList.contains('proj-gap')).length, text: c.textContent.replace(/\\s+/g, ' ').trim() } : null; })()`);
  check(log.projectCard?.locked && log.projectCard.ranks === 'Opened at rank 5 this timeline. Funding it needs Humanist rank 2; yours is 0.' && log.projectCard.bars === 3 && log.projectCard.buttons === 0, `the Projects card is locked, reads the same, shows its progress and has no rate buttons (#16384): ${JSON.stringify(log.projectCard)}`);
  log.otherLocked = await evaluate(`[...document.querySelectorAll('[data-panel="projects"] .card.project.locked')].map((c) => c.dataset.id)`);
  check(log.otherLocked.length === 1, `no other locked card on Projects: ${JSON.stringify(log.otherLocked)}`);
  await capture(b, resolve(OUT, 'project-card.png'));

  // A program's fund row.
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
  await d.click('[data-testid="mode-text"]');
  await d.waitFor(`!!document.querySelector(${q(AREA)})`, 'Text mode', 3000);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = 'fund ai consciousness act'; a.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(900);
  log.fundRow = await evaluate(`(() => { const t = document.querySelector('[data-name-token]'); return t ? { locked: t.dataset.helpLocked ?? null, help: t.dataset.help } : { none: document.querySelector('.text-editor, [data-testid="text-editor"]')?.textContent.slice(0, 300) ?? null }; })()`);
  check(log.fundRow.locked === 'requires Humanist rank 2; yours is 0 (opened at rank 5 this timeline)', `the fund row's hover in Text: Locked: ${log.fundRow.locked} (${JSON.stringify(log.fundRow)})`);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(400);
  await d.click('[data-testid="mode-blocks"]');
  await sleep(600);
  log.fundBlock = await evaluate(`(() => { const t = document.querySelector('[data-testid="block-lines"] [data-help="project:ai_consciousness"]'); return t ? { locked: t.dataset.helpLocked ?? null, note: t.dataset.helpNote ?? null } : null; })()`);
  check(log.fundBlock?.locked === 'requires Humanist rank 2; yours is 0 (opened at rank 5 this timeline)', `the fund row's hover in Blocks: ${JSON.stringify(log.fundBlock)}`);
  if (log.fundBlock) {
    await evaluate(`document.querySelector('[data-testid="block-lines"] [data-help="project:ai_consciousness"]').dispatchEvent(new MouseEvent('mouseover', { bubbles: true }))`);
    await sleep(500);
    log.fundCard = await evaluate(`document.querySelector('[data-testid="help-card"]')?.textContent.replace(/\\s+/g, ' ').trim() ?? null`);
    check(/Locked: requires Humanist rank 2; yours is 0 \(opened at rank 5 this timeline\)$/.test(log.fundCard ?? ''), `its card ends with the Locked line: ${log.fundCard}`);
    await capture(b, resolve(OUT, 'fund-row.png'));
  }

  // Rank 2: the mark goes.
  await setScore(100);
  log.two = await humanist();
  await openIdeologies();
  log.twoCircle = await circle();
  check(log.two.rank === 2 && log.twoCircle.lit === '1' && !log.twoCircle.mark && log.twoCircle.card?.note === 'Opened at rank 5 this timeline. Funding it needs Humanist rank 2.', `rank 2: filled, no lock: ${JSON.stringify(log.twoCircle)}`);
  await capture(b, resolve(OUT, 'rank2.png'));
  await d.click('.nav-tile[data-nav="projects"]');
  await sleep(500);
  log.projectCardOpen = await evaluate(`(() => { const c = document.querySelector('[data-panel="projects"] .card.project[data-id="ai_consciousness"]'); return c ? { locked: c.classList.contains('locked'), ranks: c.querySelector('[data-testid="project-fund-rank"]')?.textContent ?? null } : null; })()`);
  check(log.projectCardOpen?.locked === false && log.projectCardOpen.ranks === 'Opened at rank 5 this timeline. Funding it needs Humanist rank 2.', `at rank 2 the Projects card is there and says both ranks: ${JSON.stringify(log.projectCardOpen)}`);
  await capture(b, resolve(OUT, 'project-card-open.png'));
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
