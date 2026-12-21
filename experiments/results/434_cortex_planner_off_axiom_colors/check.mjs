// 434: the done-when, in the browser, against `vite preview` (HH_URL):
//   1. planner mode on with a plan placed: another panel while paused keeps it on, time
//      running with the Cortex open keeps it on, another panel with time running turns it
//      off; back on the Cortex the real tree shows with the box unticked, and ticking it
//      shows the same plan;
//   2. with no Axioms every Axiom mark is in its branch's color, flat; with one free Logic
//      Axiom, Logic's marks glow on the plaques, the box, the core and its capstone;
//   3. the hint box's text.
//   HH_URL=http://localhost:57360/ node experiments/results/434_cortex_planner_off_axiom_colors/check.mjs
// HH_SHOTS=<dir> saves screenshots there. Prints PASS/FAIL lines; exits 1 on any FAIL.
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q, pageUrl } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check', 'node experiments/results/434_cortex_planner_off_axiom_colors/check.mjs');
const shots = process.env.HH_SHOTS ? resolve(process.env.HH_SHOTS) : null;
if (shots) mkdirSync(shots, { recursive: true });
let failed = 0;
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (ok, what, evidence = '') => {
  if (!ok) failed++;
  say(ok ? 'PASS' : 'FAIL', what, evidence);
};

const HINT = 'Left-click adds a point; right-click takes one back. A removed talent works until your next retirement. A saved setup loads in order as points come.';
/** Logic whole, in an order the tree takes: its capstone gives one Logic Axiom. */
const LOGIC = [['logic-root'], ['logic-rational'], ['logic-research'], ['logic-introspect', 1], ['logic-science'], ['logic-contrib'], ['logic-memory'], ['logic-simulate'], ['logic-x']];
const BRANCHES = ['serenity', 'logistics', 'logic', 'rhetoric', 'vigilance'];

const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve('out/434_cortex_planner_off_axiom_colors/profile') });
const d = driver(b, { url, settle: 700 });
const ev = (expr) => b.evaluate(expr);
const real = () =>
  ev(`(() => { const c = window.hhDebug.view().cortex; return JSON.stringify({
    free: c.free, points: c.points, axioms_free: c.axioms_free,
    nodes: c.nodes.filter((n) => n.rank || n.active_rank).map((n) => [n.id, n.rank, n.pick]),
    theorems: c.theorems.filter((t) => t.learned || t.active).map((t) => t.id) }); })()`);
const drawn = () =>
  ev(`JSON.stringify([...document.querySelectorAll('[data-node]')].filter((n) => n.dataset.rank !== '0' || n.dataset.activeRank !== '0').map((n) => [n.dataset.node, n.dataset.rank, n.dataset.pick, n.querySelector('.cx-plan-num')?.dataset.planNumber ?? '']))`);
const flash = () => ev(`document.getElementById('cortex-flash').textContent.trim()`);
const clickNode = (id, part) =>
  ev(`(() => { const n = document.querySelector('[data-node=${q(id).slice(1, -1)}]'); const t = ${part === undefined ? `n.querySelector('g')` : `n.querySelector('[data-part="${part}"]')`}; t.dispatchEvent(new MouseEvent('click', { bubbles: true })); })()`);
const ticked = () => ev(`document.getElementById('cortex-planner').checked`);
const planner = async (on) => {
  if ((await ticked()) !== on) await d.click('#cortex-planner', 'planner mode');
  await sleep(150);
};
/** The page, and the left column and the core enlarged. */
const shot = async (name) => {
  if (!shots) return;
  await capture(b, resolve(shots, `${name}.png`));
  const box = (sel) => ev(`(() => { const r = document.querySelector(${q(sel)}).getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })()`);
  await capture(b, resolve(shots, `${name}_side.png`), { clip: { ...(await box('.cx-side')), scale: 2.5 } });
  await capture(b, resolve(shots, `${name}_core.png`), { clip: { ...(await box('[data-testid="cortex-core"]')), scale: 5 } });
  await capture(b, resolve(shots, `${name}_logic_x.png`), { clip: { ...(await box('[data-node="logic-x"]')), scale: 6 } });
};
const openCortex = async () => {
  await d.panel('cortex');
  await sleep(150);
};
const leaveCortex = async () => {
  await d.click('.nav-tile[data-nav="buildings"]', 'Buildings');
  await sleep(200);
  check(!(await d.exists('[data-takeover="cortex"]')), 'the Cortex is closed on another panel', '');
};

/** Every Axiom mark drawn, by surface: its branch, whether it glows (the class and the
 * computed filter), its computed color against the branch's token, and its opacity (its
 * own and every ancestor's up to the Cortex root, multiplied). */
const marks = () =>
  ev(`(() => {
    const root = document.querySelector('[data-testid="cortex"]');
    const probe = document.createElement('span');
    root.appendChild(probe);
    const token = (br) => { probe.style.color = 'var(--cx-' + br + ')'; return getComputedStyle(probe).color; };
    const want = Object.fromEntries(${JSON.stringify(BRANCHES)}.map((br) => [br, token(br)]));
    probe.remove();
    const alpha = (el) => { let a = 1; for (let e = el; e && e !== root.parentElement; e = e.parentElement) a *= Number(getComputedStyle(e).opacity); return a; };
    const row = (surface, el, branch, colorOf, glowEl = el) => {
      const cs = getComputedStyle(el);
      const filter = getComputedStyle(glowEl).filter;
      return { surface, branch, color: colorOf(cs) === want[branch], alpha: alpha(el), glow: filter !== 'none', lit: (glowEl.dataset.lit ?? glowEl.dataset.axiomGlow) === '1', gray: /grayscale/.test(filter) };
    };
    const out = [];
    for (const el of root.querySelectorAll('.cx-stud')) out.push(row('stud:' + el.closest('[data-theorem]').dataset.theorem, el, el.dataset.axiomBranch, (cs) => cs.backgroundColor));
    for (const el of root.querySelectorAll('.cx-cost-ax')) out.push(row('cost:' + el.closest('[data-theorem]').dataset.theorem, el, el.dataset.axiomBranch, (cs) => cs.color));
    for (const el of root.querySelectorAll('.cx-ax')) out.push(row('box', el.querySelector('.cx-ax-mark'), el.dataset.axiomBranch, (cs) => cs.color));
    for (const el of root.querySelectorAll('.cx-core-ax-mark')) out.push(row('core', el, el.dataset.axiomBranch, (cs) => cs.fill));
    for (const el of root.querySelectorAll('[data-node].cx-end')) {
      const br = el.dataset.node.replace(/-x$/, '');
      const ring = el.querySelector('.cx-end-ring');
      const r = row('capstone', el.querySelector('.cx-glyph'), br, (cs) => (el.classList.contains('cx-owned') ? getComputedStyle(el).color : cs.fill));
      // The glow is the diamond's (Matt, Dec 21); the halo says owned or buyable, as on any talent.
      r.lit = el.dataset.axiomGlow === '1';
      r.alpha *= Number(getComputedStyle(ring).strokeOpacity);
      r.halo = !!el.querySelector('.cx-halo');
      r.haloWant = ['owned', 'buyable', 'partial'].includes(el.dataset.state);
      r.ringGlow = getComputedStyle(ring).filter !== 'none';
      out.push(r);
    }
    return JSON.stringify(out);
  })()`);
/** The marks' checks: all in color at full opacity, and glowing exactly where `glows(mark)`. */
const checkMarks = async (when, glows, surfaces) => {
  const all = JSON.parse(await marks());
  const bad = all.filter((m) => !m.color || m.alpha < 0.999 || m.gray);
  check(bad.length === 0, `${when}: every Axiom mark (${all.length}) is in its branch's color at full opacity`, bad.slice(0, 6));
  const wrong = all.filter((m) => m.glow !== glows(m) || m.lit !== glows(m));
  check(wrong.length === 0, `${when}: the marks that glow are exactly those the rule names`, wrong.slice(0, 6));
  const caps = all.filter((m) => m.surface === 'capstone');
  check(caps.length === 5 && caps.every((m) => m.halo === m.haloWant && !m.ringGlow), `${when}: a capstone's halo follows its state (owned or buyable), not its Axiom`, caps.map((m) => [m.branch, m.halo, m.glow]));
  const seen = [...new Set(all.map((m) => m.surface.split(':')[0]))].sort();
  check(JSON.stringify(seen) === JSON.stringify(surfaces), `${when}: the surfaces drawn`, seen);
  return all;
};

try {
  await d.load();
  await d.clearModals();
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await openCortex();
  say('checkpoint:', await real());

  // ---- 3. the hint box ----
  check((await flash()) === HINT, 'the hint box reads the new text exactly', await flash());

  // ---- 2a. a save with no Axioms: a respec, applied by a retirement ----
  await d.click('#cortex-respec', 'respec');
  await d.panel('retirement');
  await d.click('[data-testid="retire"]', 'retire');
  await sleep(300);
  if (await d.exists('[data-testid="retire-confirm"]')) await d.click('[data-testid="retire-confirm"]', 'retire confirm');
  await sleep(800);
  await d.clearModals();
  await d.speed(0);
  await openCortex();
  let now = JSON.parse(await real());
  check(now.nodes.length === 0 && now.theorems.length === 0 && now.axioms_free === 0, 'after the respec the real tree is empty: no Axioms', now);
  await checkMarks('no Axioms', () => false, ['capstone', 'core', 'cost', 'stud']);
  check(!(await d.exists('[data-testid="cortex-axioms"]')), 'no Available Axioms box with none free', '');
  await shot('1_no_axioms_light');
  await ev(`document.documentElement.dataset.theme = 'dark'`);
  await sleep(200);
  await checkMarks('no Axioms, dark theme', () => false, ['capstone', 'core', 'cost', 'stud']);
  await shot('1_no_axioms_dark');
  await ev(`document.documentElement.dataset.theme = 'light'`);
  await sleep(200);

  // ---- 2b. one free Logic Axiom, held for real ----
  for (let i = 0; i < 30 && now.points < LOGIC.length; i++) {
    const need = await ev(`Math.ceil(Number(window.hhDebug.view().cortex.to_next)) + 1`);
    await d.grant('insight', need);
    await sleep(120);
    now = JSON.parse(await real());
  }
  for (const [id, part] of LOGIC) {
    await clickNode(id, part);
    await sleep(80);
  }
  // A day played commits the paused draft.
  await d.jump(1);
  await d.clearModals();
  await d.speed(0);
  await openCortex();
  now = JSON.parse(await real());
  const sectors = JSON.parse(await ev(`JSON.stringify(window.hhDebug.view().cortex.sectors.map((s) => [s.id, s.axioms_free]))`));
  check(JSON.stringify(sectors.filter((s) => s[1] > 0)) === '[["logic",1]]', 'one free Axiom held, of Logic', sectors);
  const lit = await checkMarks('one free Logic Axiom', (m) => m.branch === 'logic', ['box', 'capstone', 'core', 'cost', 'stud']);
  const glowing = [...new Set(lit.filter((m) => m.glow).map((m) => m.surface.split(':')[0]))].sort();
  check(JSON.stringify(glowing) === JSON.stringify(['box', 'capstone', 'core', 'cost', 'stud']), 'Logic glows on the plaques (studs and cost diamonds), the box, the core and its capstone', glowing);
  // A capstone's tooltip draws its Axiom: the diamond in the branch color, glowing for Logic only.
  const tipMark = async (id) => {
    await ev(`document.querySelector('[data-node="${id}"] g').dispatchEvent(new MouseEvent('mouseenter'))`);
    await sleep(120);
    const m = await ev(`(() => { const e = document.querySelector('[data-testid="cortex-tip"] .cx-tip-axiom .cx-ax-mark'); if (!e) return null;
      const p = document.createElement('span'); p.style.color = 'var(--cx-${id.replace(/-x$/, '')})'; e.parentElement.appendChild(p); const want = getComputedStyle(p).color; p.remove();
      return { color: getComputedStyle(e).color === want, lit: e.dataset.lit, glow: getComputedStyle(e).filter !== 'none' }; })()`);
    await ev(`document.querySelector('[data-node="${id}"]').dispatchEvent(new MouseEvent('mouseleave'))`);
    return m;
  };
  const tipLogic = await tipMark('logic-x');
  const tipSerenity = await tipMark('serenity-x');
  check(tipLogic?.color && tipLogic.lit === '1' && tipLogic.glow, 'the Logic capstone’s tooltip mark is in color and glows', tipLogic);
  check(tipSerenity?.color && tipSerenity.lit === '0' && !tipSerenity.glow, 'the Serenity capstone’s tooltip mark is in color, flat', tipSerenity);
  await shot('2_logic_free_light');
  await ev(`document.documentElement.dataset.theme = 'dark'`);
  await sleep(200);
  await shot('2_logic_free_dark');
  await ev(`document.documentElement.dataset.theme = 'light'`);
  await sleep(200);

  // ---- 1. planner mode switches itself off ----
  const before = await real();
  const beforeDrawn = await drawn();
  await planner(true);
  check((await drawn()) === '[]', 'the plan starts empty', await drawn());
  // 2c. In planner mode the rule reads the plan's own Axioms: an empty plan has none.
  await checkMarks('planner mode, empty plan', () => false, ['capstone', 'core', 'cost', 'stud']);
  const PLAN = [['serenity-root'], ['logistics-head'], ['logic-root'], ['logic-rational']];
  const open = JSON.parse(await ev(`JSON.stringify([...document.querySelectorAll('[data-node][data-state="buyable"]:not(.cx-split)')].map((n) => n.dataset.node))`));
  const first = PLAN.map(([id]) => id).filter((id) => open.includes(id) || id === 'logic-rational');
  for (const id of first) {
    await clickNode(id);
    await sleep(80);
  }
  const plan = await drawn();
  check(JSON.parse(plan).length >= 2, 'a plan is placed', plan);
  await shot('3_plan');

  // Paused on another panel: the mode stays on.
  await leaveCortex();
  await sleep(500);
  await openCortex();
  check((await ticked()) === true && (await drawn()) === plan, 'paused on another panel and back: planner mode is still on, the plan as placed', '');
  // Time running with the Cortex open: the mode stays on.
  const day0 = await ev(`window.hhDebug.view().day`);
  await d.speed(1);
  for (let i = 0; i < 80 && (await ev(`window.hhDebug.view().day`)) === day0; i++) await sleep(100);
  check((await ev(`window.hhDebug.view().day`)) > day0, 'time ran with the Cortex open', '');
  check((await ticked()) === true && (await drawn()) === plan, 'time running with the Cortex open: planner mode is still on', '');
  await d.speed(0);
  // Another panel and time running: the mode turns off, the plan kept.
  await leaveCortex();
  const day1 = await ev(`window.hhDebug.view().day`);
  await d.speed(1);
  for (let i = 0; i < 80 && (await ev(`window.hhDebug.view().day`)) === day1; i++) await sleep(100);
  check((await ev(`window.hhDebug.view().day`)) > day1, 'time ran on another panel', '');
  await d.speed(0);
  await d.clearModals();
  await d.speed(0);
  await openCortex();
  check((await ticked()) === false, 'back on the Cortex the box is unticked', '');
  check((await ev(`document.querySelector('[data-testid="cortex"]').dataset.planner`)) === '0', 'and the view is out of planner mode', '');
  check((await drawn()) === beforeDrawn, 'the real tree is drawn', await drawn());
  const after = JSON.parse(await real());
  check(JSON.stringify([after.nodes, after.theorems]) === JSON.stringify([JSON.parse(before).nodes, JSON.parse(before).theorems]), 'the engine’s real talents are unchanged', '');
  check((await flash()) === HINT, 'the hint box is the real tree’s', await flash());
  await shot('4_back_real');
  await planner(true);
  check((await drawn()) === plan, 'ticking the box shows the same plan', await drawn());
  await shot('5_plan_again');
  // Off by the checkbox keeps it too; Clear plan empties it.
  await planner(false);
  await planner(true);
  check((await drawn()) === plan, 'off and on by the checkbox keeps the plan', '');
  await d.click('#cortex-respec', 'clear plan');
  await sleep(100);
  check((await drawn()) === '[]', 'Clear plan empties it', '');

  // 2d. A plan with Logic whole: the plan's own Axiom lights Logic's marks.
  for (const [id, part] of LOGIC) {
    await clickNode(id, part);
    await sleep(60);
  }
  await checkMarks('planner mode, Logic whole in the plan', (m) => m.branch === 'logic', ['box', 'capstone', 'core', 'cost', 'stud']);
  await shot('6_plan_logic');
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
