// 432: the done-when, in the browser, against `vite preview` (HH_URL):
//   with 0 free points, planner mode places 12 numbered talents and saves them; out of
//   planner mode the real tree is unchanged; loading that setup on a fresh respec with 8
//   points takes talents 1 to 8.
//   HH_URL=http://localhost:60357/ node experiments/results/432_talent_planner_mode/check.mjs
// HH_SHOTS=<dir> saves screenshots there. Prints PASS/FAIL lines; exits 1 on any FAIL.
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q, pageUrl } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check', 'node experiments/results/432_talent_planner_mode/check.mjs');
const shots = process.env.HH_SHOTS ? resolve(process.env.HH_SHOTS) : null;
if (shots) mkdirSync(shots, { recursive: true });
let failed = 0;
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (ok, what, evidence = '') => {
  if (!ok) failed++;
  say(ok ? 'PASS' : 'FAIL', what, evidence);
};

/** The done-when's twelve, in the order placed: Logic whole, then three of Logistics. */
const TWELVE = [
  ['logic-root'], ['logic-rational'], ['logic-research'], ['logic-introspect', 1], ['logic-science'], ['logic-contrib'],
  ['logic-memory'], ['logic-simulate'], ['logic-x'], ['logistics-head'], ['logistics-gather'], ['logistics-pads'],
];

const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve('out/432_talent_planner_mode/profile') });
const d = driver(b, { url, settle: 700 });
const ev = (expr) => b.evaluate(expr);
/** The real Cortex as the engine's view holds it: what must not change. */
const real = () =>
  ev(`(() => { const c = window.hhDebug.view().cortex; return JSON.stringify({
    free: c.free, points: c.points, spent: c.spent, pending: c.pending, draft: c.draft, auto: c.auto,
    nodes: c.nodes.filter((n) => n.rank || n.active_rank).map((n) => [n.id, n.rank, n.pick, n.active_rank, n.active_pick, n.pending]),
    theorems: c.theorems.filter((t) => t.learned || t.active).map((t) => [t.id, t.learned, t.active]) }); })()`);
/** The tree as drawn: each lit node's rank, pick and plan number. */
const drawn = () =>
  ev(`JSON.stringify([...document.querySelectorAll('[data-node]')].filter((n) => n.dataset.rank !== '0' || n.dataset.activeRank !== '0').map((n) => [n.dataset.node, n.dataset.rank, n.dataset.pick, n.dataset.state, n.dataset.pending, n.querySelector('.cx-plan-num')?.dataset.planNumber ?? '']))`);
const numbers = async () => Object.fromEntries(JSON.parse(await drawn()).map((r) => [r[0], r[5]]));
const core = () => ev(`[document.getElementById('cortex-core-tp').textContent.trim(), document.getElementById('cortex-core-sub').textContent.trim()]`);
const flash = () => ev(`document.getElementById('cortex-flash').textContent.trim()`);
const clickNode = (id, part) =>
  ev(`(() => { const n = document.querySelector('[data-node=${q(id).slice(1, -1)}]'); const t = ${part === undefined ? `n.querySelector('g')` : `n.querySelector('[data-part="${part}"]')`}; t.dispatchEvent(new MouseEvent('click', { bubbles: true })); })()`);
const rightClick = (sel) => ev(`document.querySelector(${q(sel)}).dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }))`);
const planner = async (on) => {
  if ((await ev(`document.getElementById('cortex-planner').checked`)) !== on) await d.click('#cortex-planner', 'planner mode');
  await sleep(150);
};
const shot = async (name) => shots && capture(b, resolve(shots, `${name}.png`));

try {
  await d.load();
  await d.clearModals();
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.panel('cortex');
  say('checkpoint:', await real());

  // 0 free points: spend any the checkpoint leaves, on the real tree.
  for (let i = 0; i < 40 && (await ev(`window.hhDebug.view().cortex.free`)) > 0; i++) {
    const id = await ev(`document.querySelector('[data-node][data-state="buyable"]:not(.cx-split)')?.dataset.node ?? null`);
    if (!id) break;
    await clickNode(id);
    await sleep(120);
  }
  // A day played, so nothing is an open draft when the comparison is taken.
  await d.jump(1);
  await d.clearModals();
  await d.speed(0);
  await d.panel('cortex');
  const before = await real();
  const beforeDrawn = await drawn();
  check(JSON.parse(before).free === 0, '0 free points on the real tree', before);
  await shot('1_real_before');

  // Planner mode: an empty plan, "∞" over the points it uses.
  await planner(true);
  check((await drawn()) === '[]', 'the plan starts empty', await drawn());
  check(JSON.stringify(await core()) === JSON.stringify(['∞', '0 POINTS USED']), 'the center shows ∞ and the points used', await core());
  const hint = await flash();
  check(/^Planner mode shows a scratch plan/.test(hint), 'the hint box says what planner mode does', hint);
  check(/larger than your talent points loads in its saved order/.test(hint), 'and how a too-large setup loads', '');
  // A locked talent takes no click (a prerequisite isn't planned).
  await clickNode('logic-rational');
  check((await drawn()) === '[]', 'a talent whose prerequisite is not planned is not placed', await flash());

  for (const [id, part] of TWELVE) {
    await clickNode(id, part);
    await sleep(60);
  }
  let nums = await numbers();
  check(TWELVE.every(([id], i) => nums[id] === String(i + 1)), '12 talents placed, numbered 1 to 12 in the order placed', nums);
  check(JSON.stringify(await core()) === JSON.stringify(['∞', '12 POINTS USED']), 'the center shows the 12 points the plan uses', await core());
  check((await real()) === before, 'the engine’s real Cortex is unchanged while planning', '');
  await shot('2_plan_of_12');

  // Removing renumbers; re-placing puts it last. Then back to the order placed.
  await rightClick('[data-node="logic-memory"]');
  await sleep(80);
  nums = await numbers();
  check(!nums['logic-memory'] && nums['logic-simulate'] === '7' && nums['logistics-pads'] === '11', 'removing one renumbers the rest', nums);
  await clickNode('logic-memory');
  await sleep(80);
  nums = await numbers();
  check(nums['logic-memory'] === '12', 're-placed, it takes the last number', nums);
  // A removal that would strand a talent is refused, as on the real tree.
  await rightClick('[data-node="logic-root"]');
  await sleep(80);
  check(/^Can't remove/.test(await flash()), 'a removal that would strand talents is refused', await flash());
  // A Theorem can't be planned without the plan's Axioms (one Logic Axiom only here).
  check((await ev(`document.querySelector('[data-theorem="theorem-serenity-logic"]').getAttribute('aria-disabled')`)) === 'true', 'a Theorem needs the plan’s own Axioms', '');
  // Start again for the order the done-when names: Clear plan, then the twelve.
  await d.click('#cortex-respec', 'clear plan');
  await sleep(80);
  check((await drawn()) === '[]', 'Clear plan empties the plan', await flash());
  for (const [id, part] of TWELVE) {
    await clickNode(id, part);
    await sleep(60);
  }

  // Save the plan.
  await d.setValue('[data-testid="talents-name"]', 'Plan of twelve');
  await d.click('[data-testid="talents-save-new"]', 'save plan');
  await sleep(200);
  const rows = await ev(`[...document.querySelectorAll('[data-testid="cortex-talents"] li')].map((li) => li.textContent.replace(/\\s+/g, ' ').trim())`);
  const at = rows.findIndex((r) => r.startsWith('Plan of twelve'));
  check(at >= 0 && /12 talents/.test(rows[at]), 'the plan is saved as a setup of 12 talents', rows);
  const saved = await ev(`JSON.stringify(window.hhDebug.view().talents.find((t) => t.name === 'Plan of twelve')?.setup.order ?? null)`);
  check(saved === JSON.stringify(TWELVE.map(([id, part]) => (part === undefined ? id : `${id}#${part}`))), 'saved in the order placed', saved);
  check((await real()) === before, 'saving the plan changed nothing in the real Cortex', '');

  // Out of planner mode: the real tree exactly as it was.
  await planner(false);
  check((await drawn()) === beforeDrawn, 'back out of planner mode the real tree is drawn as before', '');
  check((await real()) === before, 'and the engine’s real Cortex is unchanged', '');
  const c0 = await core();
  check(c0[0] === '0' && /FREE POINTS/.test(c0[1]), 'the center shows the real free points again', c0);
  await shot('3_real_after');
  // The plan is kept while the page is open.
  await planner(true);
  nums = await numbers();
  check(TWELVE.every(([id], i) => nums[id] === String(i + 1)), 'the plan is kept when the mode is switched off and on', '');
  // Load in planner mode pulls a setup into the plan and leaves the real talents alone.
  await d.click('#cortex-respec', 'clear plan');
  await d.click(`[data-testid="talents-load-${at}"]`, 'load into the plan');
  await sleep(150);
  nums = await numbers();
  check(TWELVE.every(([id], i) => nums[id] === String(i + 1)) && (await real()) === before, 'Load in planner mode fills the plan, not the real talents', await flash());
  await planner(false);

  // A fresh respec: Respec, then a retirement applies it.
  await d.click('#cortex-respec', 'respec');
  await d.panel('retirement');
  await d.click('[data-testid="retire"]', 'retire');
  await sleep(300);
  if (await d.exists('[data-testid="retire-confirm"]')) await d.click('[data-testid="retire-confirm"]', 'retire confirm');
  await sleep(800);
  await d.clearModals();
  await d.speed(0);
  await d.panel('cortex');
  let now = JSON.parse(await real());
  check(now.nodes.length === 0 && now.theorems.length === 0, 'after the respec’s retirement the real tree is empty', now);
  // Eight points: Insight granted up to the eighth, if the checkpoint has fewer.
  for (let i = 0; i < 20 && now.points < 8; i++) {
    const need = await ev(`Math.ceil(Number(window.hhDebug.view().cortex.to_next)) + 1`);
    await d.grant('insight', need);
    await sleep(120);
    now = JSON.parse(await real());
  }
  say('points now:', now.points, 'free:', now.free);
  const take = Math.min(now.points, 12);
  check(now.points === 8, 'the player has 8 talent points', `points ${now.points}`);
  const at2 = await ev(`[...document.querySelectorAll('[data-testid="cortex-talents"] li')].findIndex((li) => li.textContent.trim().startsWith('Plan of twelve'))`);
  await d.click(`[data-testid="talents-load-${at2}"]`, 'load for real');
  await sleep(200);
  say('flash:', await flash());
  await d.jump(1);
  await d.clearModals();
  await d.speed(0);
  await d.panel('cortex');
  const order = await ev(`JSON.stringify(window.hhDebug.view().cortex.nodes.filter((n) => n.active_rank > 0).map((n) => n.id).sort())`);
  const want = JSON.stringify(TWELVE.slice(0, take).map(([id]) => id).sort());
  check(order === want, `loading it with ${now.points} points takes talents 1 to ${take}`, order);
  const auto = await ev(`JSON.stringify(window.hhDebug.view().cortex.auto)`);
  check(JSON.parse(auto)?.waiting === 12 - take, `the other ${12 - take} wait for points`, auto);
  await shot('4_loaded_with_8');
} catch (e) {
  failed++;
  say('ERROR', String(e?.stack ?? e));
} finally {
  if (b.errors.length) {
    failed++;
    say('PAGE ERRORS', b.errors);
  }
  b.close();
}
say(failed ? `${failed} FAILED` : 'ALL PASS');
process.exit(failed ? 1 : 0);
