// 471's checks in the page, against a `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=RPC node experiments/results/471_cleanup/check.mjs
// HH_WIDTH (default 1280). Shots go to out/471_cleanup/check/<steps>-<width>/. Exit 1 on a FAIL. Steps:
//  R  every project open on the Timeline 4 start, completed: its popup's reward text is its card's
//  P  the Text editor's auto-apply holds and the right column's status slots, through
//     cdp.mjs's program helpers
//  C  the Cortex after its split: hovers, a talent taken, a Theorem's sectors lit, planner mode
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const ONLY = process.env.HH_ONLY ?? 'RPC';
const here = resolve(`out/471_cleanup/check/${ONLY}-${WIDTH}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const b = await launch({ width: WIDTH, height: 800, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate } = b;
const d = driver(b, { url: `${url}?dev`, settle: 500, readyMs: 60000 });

let failed = 0;
const is = (step, name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want);
  if (!ok) failed++;
  console.log(ok ? 'PASS' : 'FAIL', `${step}:`, name, JSON.stringify(ok ? got : { got, want }).slice(0, 500));
};
const shot = (name) => capture(b, resolve(here, `${name}.png`));
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const lines = (sel) => evaluate(`[...document.querySelectorAll(${q(`${sel} .effect-group`)})].map((x) => x.textContent.trim())`);

const timeline4 = async () => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.cheat({ kind: 'programming_unlocks' });
};

const steps = {};

steps.R = async () => {
  await timeline4();
  const open = await view('v.projects.filter((p) => p.unlocked).map((p) => ({ id: p.id, name: p.name, ship: p.group === "ships", costs: Object.keys(p.costs) }))');
  let read = 0;
  for (const p of open) {
    await d.panel('projects');
    const card = `.card.project[data-id="${p.id}"]`;
    if (!(await d.exists(card))) continue;
    const onCard = p.ship ? null : await lines(card);
    const desc = await d.text(`${card} .desc`);
    await d.cheat({ kind: 'project_costs', project: p.id, costs: Object.fromEntries(p.costs.map((c) => [c, '1'])) });
    for (const c of p.costs) await d.grant(c, 50);
    await evaluate(`[...document.querySelectorAll(${q(`${card} button`)})].filter((x) => x.textContent === 'Max').forEach((x) => x.click())`);
    let popup = null;
    for (let i = 0; i < 6 && !popup; i++) {
      await d.jump(1);
      for (let k = 0; k < 12 && (await d.exists('[data-testid="story-modal"]')); k++) {
        if (await d.exists('[data-testid="project-done"]') && (await d.text('[data-testid="story-modal"]')).includes(p.name)) {
          popup = { lines: await lines('[data-testid="project-done"]'), desc: await d.text('[data-testid="project-done-body"]') };
          await shot(`R-${p.id}`);
        }
        await d.click('[data-testid="story-next"]');
        await sleep(80);
      }
    }
    read++;
    // A Ships card shows its description and no effect lines.
    if (p.ship) is('R', `${p.id}: the card's description`, popup?.desc, desc);
    else is('R', p.id, popup?.lines, onCard);
  }
  is('R', 'projects read (at least 3)', read >= 3, true);
  console.log('read', read, 'of', open.length);
};

steps.P = async () => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  await d.startScenario('rich');
  await d.clearModals();
  await d.speed(0);
  await d.cheat({ kind: 'programming_unlocks' });
  await d.writeProgram(0, 'build solar panel up to 4\nif credits < 1\n  idle\nuntil done:\n  buy land\nidle');
  const ops = () => view('v.programs[0].entries.map((e) => e.op)');
  is('P', 'written and applied', await ops(), ['build', 'if', 'command', 'until_done', 'buy_land', 'command']);
  await d.saveProgram('checked');
  is('P', 'saved', await view('v.library.some((l) => l.name === "checked")'), true);
  const apply = () => evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return [x.textContent.trim(), x.disabled]; })()`);
  const upTo = () => view('v.programs[0].entries[0].up_to');
  const caretTo = (at) => evaluate(`(() => { const a = document.querySelector('[data-testid="text-editor-area"]'); a.focus(); a.setSelectionRange(${at}, ${at}); })()`);
  // A number half typed holds the timer until the caret leaves it.
  await caretTo('build solar panel up to 4'.length);
  await d.type('2');
  await sleep(900);
  is('P', 'a number being typed is held, Apply offered', [await apply(), JSON.stringify(await upTo()).includes('42')], [['Apply', false], false]);
  await caretTo(0);
  await d.press('ArrowLeft', { commands: ['moveLeft'] });
  await sleep(900);
  is('P', 'applied once the caret leaves it', [await apply(), JSON.stringify(await upTo()).includes('42')], [['Applied', true], true]);
  // A header no line names yet waits.
  await d.writeProgram(0, 'idle');
  await caretTo(0);
  await d.type('RESERVE = 300\n');
  await sleep(900);
  is('P', 'a header no line names is held', [await apply(), await view('v.variables.some((x) => x.name === "RESERVE")')], [['Apply', false], false]);
  // A block line half typed over waits.
  await d.writeProgram(0, 'if credits < 1\n  idle\nidle');
  await caretTo('if credits < 1'.length);
  for (let i = 0; i < 4; i++) await d.press('Backspace', { commands: ['deleteBackward'] });
  await sleep(900);
  is('P', 'a block line half typed over is held', [await apply(), await ops()], [['Apply', false], ['if', 'command', 'command']]);
  await d.press('z', { modifiers: 2, commands: ['undo'] });
  await sleep(900);
  // The right column's slots: 3.5em on a row that can fail, none on one that can't.
  await d.writeProgram(0, 'build solar panel up to 4\nif credits < 1\n  idle\nuntil done:\n  buy land\nidle');
  await d.closeTakeover('programs');
  const slots = await evaluate(`[...document.querySelectorAll('.side-lines .line.logic')].map((l) => { const s = l.querySelector('.line-main > .line-status'); return [l.dataset.op, s ? parseFloat(getComputedStyle(s).minWidth) > 0 : null]; })`);
  is('P', 'status slots', slots, [['build', true], ['if', false], ['until_done', true], ['buy_land', true]]);
  await shot('P-right');
};

steps.C = async () => {
  await timeline4();
  await d.panel('cortex');
  await sleep(300);
  const cx = await view('({ nodes: v.cortex.nodes.map((n) => [n.id, n.state]), theorems: v.cortex.theorems.map((t) => [t.id, t.name]) })');
  is('C', 'nodes and plaques drawn', await evaluate(`[document.querySelectorAll('.cx-node').length, document.querySelectorAll('.cx-plaque').length]`), [cx.nodes.length, cx.theorems.length]);
  is('C', 'node states', await evaluate(`[...document.querySelectorAll('.cx-node')].every((n) => (${JSON.stringify(Object.fromEntries(cx.nodes))})[n.dataset.node] === n.dataset.state)`), true);
  is('C', 'every glyph drawn', await evaluate(`[...document.querySelectorAll('.cx-node .cx-glyph')].every((g) => g.children.length > 0)`), true);
  const focus = (id) => evaluate(`document.querySelector('[data-node="${id}"]').focus()`);
  // The mouse over the middle of `sel` (a headless page fires no focus events).
  const hover = async (sel) => {
    const [x, y] = await evaluate(`(() => { const e = document.querySelector(${q(sel)}); e.scrollIntoView({ block: 'nearest' }); const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
  };
  for (const st of ['owned', 'locked', 'buyable', 'open']) {
    const n = cx.nodes.find(([, s]) => s === st);
    if (!n) continue;
    await hover(`[data-node="${n[0]}"] .cx-disc, [data-node="${n[0]}"] .cx-slice`);
    await sleep(150);
    const tip = await evaluate(`[document.querySelector('.cx-tip-name')?.textContent, document.querySelector('[data-testid="cortex-tip-why"]')?.textContent]`);
    is('C', `hover on ${st}: ${tip.join(' | ')}`, tip.every((x) => !!x), true);
    if (st === 'locked') {
      is('C', 'its ways in outlined', await evaluate(`document.querySelectorAll('.cx-prereq').length > 0 && document.querySelectorAll('.cx-need-line').length > 0`), true);
      await shot('C-locked');
    }
  }
  const light = () => evaluate(`document.querySelectorAll('.cx-sector[data-lit="1"]').length`);
  await hover('.cx-plaque');
  await sleep(100);
  is('C', "a Theorem lights its branches", (await light()) >= 2, true);
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await sleep(100);
  is('C', 'and lets go', await light(), 0);
  await d.click('#cortex-planner');
  await sleep(200);
  const first = await evaluate(`document.querySelector('.cx-node[data-state="buyable"]:not(.cx-split)').dataset.node`);
  await focus(first);
  await d.press('Enter');
  await sleep(200);
  is('C', 'planner: numbered', await evaluate(`document.querySelector('[data-node="${first}"] [data-plan-number]')?.dataset.planNumber`), '1');
  is('C', 'planner: the flash', (await d.text('#cortex-flash')).startsWith('Planned '), true);
  await shot('C-plan');
  await d.press('Delete');
  await sleep(200);
  is('C', 'planner: taken out', await evaluate(`document.querySelectorAll('[data-plan-number]').length - document.querySelectorAll('.cx-plaque[data-plan-number]').length`), 0);
};

for (const s of ONLY) {
  try {
    await steps[s]();
  } catch (e) {
    failed++;
    console.log('FAIL', `${s}:`, String(e).slice(0, 600));
    await shot(`${s}-error`).catch(() => {});
  }
}
is('page', 'no page errors', b.errors, []);
b.close();
process.exit(failed ? 1 : 0);
