// 455: the done-when, in the browser, against `vite preview` (HH_URL):
//   1. planner mode: with Dream, a sleep part, Introspect and Retirement placed, "Attention
//      decreases 20% faster" is added next, as talent 5; locked, its hover names and outlines
//      all four talents that would open it;
//   2. the curved line in Vigilance is not drawn, every line is straight, and the four changed
//      talents show their new text;
//   3. a plaque has one set of diamonds, one a branch, each with its Axiom's hover card; a
//      Serenity Axiom fills Serenity's diamond on its two pairs and Epiphany and no other, in a
//      plan and on the real tree; a learned Theorem's stay filled, the others' go hollow.
//   HH_URL=http://localhost:65422/ node experiments/results/455_cortex_two_way_lines_and_talents/check.mjs
// HH_SHOTS=<dir> saves screenshots there. Prints PASS/FAIL lines; exits 1 on any FAIL.
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q, pageUrl } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check', 'node experiments/results/455_cortex_two_way_lines_and_talents/check.mjs');
const shots = process.env.HH_SHOTS ? resolve(process.env.HH_SHOTS) : null;
if (shots) mkdirSync(shots, { recursive: true });
let failed = 0;
const check = (ok, what, evidence = '') => {
  if (!ok) failed++;
  console.log(ok ? 'PASS' : 'FAIL', what, typeof evidence === 'string' ? evidence : JSON.stringify(evidence));
};

const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve('out/455_cortex_two_way_lines_and_talents/profile') });
const d = driver(b, { url, settle: 700 });
const json = async (expr) => JSON.parse(await b.evaluate(`JSON.stringify(${expr})`));
const click = async (id, part) => {
  await b.evaluate(`document.querySelector('[data-node="${id}"] ${part === undefined ? 'g' : `[data-part="${part}"]`}').dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
  await sleep(120);
};
const hover = async (id, part) => {
  await b.evaluate(`document.querySelector('[data-node="${id}"] ${part === undefined ? 'g' : `[data-part="${part}"]`}').dispatchEvent(new MouseEvent('mouseenter'))`);
  await sleep(150);
  return json(`(() => { const t = document.querySelector('[data-testid="cortex-tip"]'); return { name: t.querySelector('.cx-tip-name')?.textContent, text: t.querySelector('.cx-tip-text')?.textContent, why: t.querySelector('.cx-tip-why')?.textContent,
    outlined: [...document.querySelectorAll('.cx-prereq')].map((e) => e.closest('[data-node]').dataset.node).sort(), lines: document.querySelectorAll('.cx-need-line').length }; })()`);
};
const leave = (id) => b.evaluate(`document.querySelector('[data-node="${id}"]').dispatchEvent(new MouseEvent('mouseleave'))`);
const plaques = () => json(`[...document.querySelectorAll('[data-theorem]')].map((p) => ({ id: p.dataset.theorem, state: p.querySelector('.cx-plaque-state')?.textContent ?? '',
  marks: [...p.querySelectorAll('[data-axiom-branch]')].map((s) => { const cs = getComputedStyle(s.querySelector('path')); return { branch: s.dataset.axiomBranch, lit: s.dataset.lit === '1', filled: cs.fill === cs.color, outlined: cs.stroke === cs.color, glow: getComputedStyle(s).filter !== 'none' }; }) }))`);
const filled = (ps) => ps.flatMap((p) => p.marks.filter((m) => m.filled).map((m) => `${p.id}:${m.branch}`)).sort();
const shot = async (name) => {
  if (!shots) return;
  for (const theme of ['light', 'dark']) {
    await b.evaluate(`document.documentElement.dataset.theme = '${theme}'`);
    await sleep(250);
    await capture(b, resolve(shots, `${name}_${theme}.png`));
    const box = await json(`(() => { const r = document.querySelector('[data-testid="cortex-theorems"]').getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })()`);
    await capture(b, resolve(shots, `${name}_${theme}_case.png`), { clip: { ...box, scale: 2 } });
  }
  await b.evaluate(`document.documentElement.dataset.theme = 'light'`);
  await sleep(150);
};
const SERENITY = ['theorem-rhetoric-serenity:serenity', 'theorem-serenity-logic:serenity', 'theorem-unified:serenity'];
const same = (x, y) => JSON.stringify(x) === JSON.stringify(y);

try {
  await d.load();
  await d.clearModals();
  await d.debugMenu();
  await d.setValue('#scenario', 'cortex');
  await d.click('#start-scenario', 'the cortex scenario');
  await sleep(500);
  await d.clearModals();
  await d.speed(0);
  await d.panel('cortex');
  await sleep(300);

  // ---- 2. the lines and the texts ----
  const edges = await json(`[...document.querySelectorAll('[data-edge]')].map((e) => ({ key: e.dataset.edge, points: (e.querySelector('.cx-e-line').getAttribute('d').match(/[ML]/g) ?? []).length }))`);
  check(!edges.some((e) => e.key.includes('vigilance-profile') && e.key.includes('vigilance-fund')), 'no line from Low profile to the Fund Nationalists talent', `${edges.length} lines`);
  check(edges.every((e) => e.points === 2), 'every line is one straight segment', edges.filter((e) => e.points !== 2));
  const texts = {};
  for (const [id, part, want] of [
    ['bridge-serenity-logistics', undefined, /15% Energy upkeep/],
    ['logistics-power', 1, /Propellant.*30%/],
    ['logistics-stock', 1, /Ice Extractor.*50%/],
    ['rhetoric-ranks', 0, /0\.1.*Insight|Insight.*0\.1/],
  ]) {
    texts[id] = await hover(id, part);
    check(want.test(`${texts[id].name} ${texts[id].text}`.replace(/\s+/g, ' ')), `${id}${part ?? ''} shows its new effect`, `${texts[id].name} | ${texts[id].text}`);
    await leave(id);
  }

  // ---- 1. planner mode ----
  await d.click('#cortex-planner', 'planner mode');
  await sleep(200);
  let ps = await plaques();
  check(ps.length === 6 && ps.every((p) => p.marks.length === (p.id === 'theorem-unified' ? 5 : 2)), 'one diamond a branch on each plaque: two on a pair, five on Epiphany', ps.map((p) => p.marks.length));
  check(ps.every((p) => p.marks.every((m) => !m.filled && m.outlined && !m.glow && !m.lit)), 'an empty plan: every diamond hollow, outlined in its color, no glow');
  await shot('1_none');
  const locked = await hover('serenity-attention');
  const four = ['bridge-serenity-logistics', 'serenity-calm', 'serenity-humanist', 'serenity-retire'];
  check(same(locked.outlined, four) && locked.lines === 4, 'locked, its four openers are outlined, a line to each', locked);
  check(locked.why.startsWith('Locked: needs') && locked.why.includes('Retirement is 1 year shorter') && locked.why.includes('Calm industry') && !locked.why.includes('Pick one'), 'and named', locked.why);
  await leave('serenity-attention');
  for (const [id, part] of [['serenity-dream'], ['serenity-sleep', 1], ['serenity-introspect'], ['serenity-retire']]) await click(id, part);
  const state = (id) => b.evaluate(`document.querySelector('[data-node="${id}"]').dataset.state`);
  check((await state('serenity-attention')) === 'buyable' && (await state('serenity-humanist')) !== 'owned' && (await state('serenity-calm')) !== 'owned', 'the path placed, Attention can be added with neither lower neighbor');
  await click('serenity-attention');
  const number = await b.evaluate(`document.querySelector('[data-node="serenity-attention"] .cx-plan-num')?.dataset.planNumber`);
  check(number === '5', '"Attention decreases 20% faster" is talent 5 of the plan', number);

  // ---- 3. a Serenity Axiom, in the plan ----
  for (const id of ['serenity-exchange', 'serenity-x']) await click(id);
  ps = await plaques();
  check(same(filled(ps), SERENITY), "the plan's Serenity Axiom fills Serenity's diamond on its two pairs and Epiphany, no other", filled(ps));
  check(ps.every((p) => p.marks.every((m) => m.filled === m.glow && m.filled === m.lit && m.outlined)), 'the filled ones glow, the hollow ones do not');
  await shot('2_plan_serenity');
  const at = await json(`(() => { const r = document.querySelector('[data-theorem="theorem-unified"] [data-axiom-branch="serenity"]').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at[0], y: at[1] });
  await sleep(700);
  const card = await b.evaluate(`[...document.querySelectorAll('body *')].map((e) => e.textContent.trim()).find((x) => /^Serenity Axiom/.test(x) && x.length < 80 && /holds/.test(x)) ?? ''`);
  check(/^Serenity Axiom.*The plan holds 1 · 1 free$/.test(card), "a diamond's hover is its Axiom's card, reading the plan's own", card);
  if (shots) await capture(b, resolve(shots, '3_hover.png'));
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1100, y: 5 });
  await d.click('#cortex-planner', 'planner mode off');
  await sleep(200);

  // ---- 3. the same on the real tree, then a Theorem learned ----
  await b.evaluate(`window.hhDebug.cheat({ kind: 'grant', resource: 'insight', amount: '1000000' })`);
  await sleep(300);
  const before = filled(await plaques());
  const held = await json(`window.hhDebug.view().cortex.nodes.filter((n) => n.rank).map((n) => n.id)`);
  check(!held.includes('serenity-x') && !before.some((x) => x.endsWith(':serenity')), 'the real tree starts with no Serenity Axiom', held);
  for (const [id, part] of [['serenity-dream'], ['serenity-sleep', 0], ['serenity-introspect'], ['serenity-retire'], ['serenity-exchange'], ['serenity-x']]) if (!held.includes(id)) await click(id, part);
  check(same(filled(await plaques()), [...before, ...SERENITY].sort()), 'gaining it for real fills the same three and no other', filled(await plaques()));
  for (const [id, part] of [['logic-root'], ['logic-rational'], ['logic-introspect', 0], ['logic-simulate'], ['logic-exchange'], ['logic-x']]) if (!held.includes(id)) await click(id, part);
  await shot('4_two_free');
  await d.click('[data-theorem="theorem-serenity-logic"]', 'learn the pair');
  await sleep(200);
  ps = await plaques();
  const pair = ps.find((p) => p.id === 'theorem-serenity-logic');
  check(pair.marks.every((m) => m.filled && m.glow) && /Learned/.test(pair.state), 'the learned pair reads as learned, its two diamonds filled', pair);
  check(!ps.some((p) => p !== pair && p.marks.some((m) => ['serenity', 'logic'].includes(m.branch) && m.filled)), "its Axioms spent, the others' are hollow again", filled(ps));
  await shot('5_learned');
  check(b.errors.length === 0, 'no page errors', b.errors.slice(0, 3));
} catch (e) {
  check(false, 'the check ran through', String(e?.stack ?? e));
} finally {
  await b.close();
}
process.exit(failed ? 1 : 0);
