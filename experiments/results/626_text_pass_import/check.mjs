// 626's browser check, against a `vite preview` (HH_URL), after `npm run build`. Two parts, which can run side by side (under a minute each):
//   HH_URL=http://localhost:<port>/ node experiments/results/626_text_pass_import/check.mjs cortex   (or: fleet)
// Every talent's hover opens with its name and holds its effect; no name is drawn on the tree; Stats and Retirement
// name the talents held; a loaded setup's lines give name, then effect; Space, the battle ahead, the battle and its
// summary say "Earth's fleet". Shots: out/<item>/shots.
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/626_text_pass_import');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const load = (f) => JSON.parse(readFileSync(resolve(root, 'content', f), 'utf8'));
const tree = load('cortex.json').filter((r) => r.type !== 'sector');
const text = new Map(load('cortex_effects.json').map((e) => [e.talent, e.text]));
const NAMES = tree.flatMap((n) => (n.kind === 'split' ? n.parts : [n.name]));
const FLEET = /\b(?:our|your) (?:fleet|ships)\b/i;

const part = process.argv[2];
if (!['cortex', 'fleet'].includes(part)) throw new Error('which part: cortex or fleet?');
let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, `profile_${part}`), portBase: part === 'cortex' ? 9500 : 9600 });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check626'), settle: 500 });
const inner = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const setup = (order) => ({
  ranks: Object.fromEntries(order.map((o) => [o.split('#')[0], 1])),
  picks: Object.fromEntries(order.filter((o) => o.includes('#')).map((o) => [o.split('#')[0], Number(o.split('#')[1])])),
  theorems: [],
  order,
});
const seen = [];
const on = async (kind) => {
  const sel = { 'timeline-summary': '[data-testid="timeline-summary"]', arrival: '[data-testid="arrival-battle"]', 'arrival-ended': '[data-testid="arrival-battle"]' }[kind];
  if (!sel) return;
  if (kind === 'timeline-summary') await evaluate(`document.querySelectorAll('[data-testid="timeline-summary"] details').forEach((x) => { x.open = true; })`);
  seen.push({ kind, text: await inner(sel) });
  await shot(`${String(seen.length).padStart(2, '0')}_${kind}`);
};

try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();

  if (part === 'cortex') {
  // The talents held, and a setup that lists only talents behind ones it leaves out.
  const HELD = ['logic-root', 'logistics-head', 'vigilance-footing', 'vigilance-nationalist', 'vigilance-titanium', 'vigilance-concern', 'serenity-dream', 'logistics-gather', 'logistics-power#1'];
  const PLAN = [...HELD, 'serenity-humanist', 'rhetoric-fund'];
  const lib = [{ name: 'Dreaming', setup: setup(PLAN) }];
  await evaluate(`localStorage.setItem('hh.talents', ${JSON.stringify(JSON.stringify(lib))})`);
  await d.editSave(`(g) => {
    if (!g.career.flags.includes('introspect')) g.career.flags.push('introspect');
    g.career.flags.sort();
    g.run.resources.insight = '1500000.000000';
    g.career.talents = ${JSON.stringify(lib)};
    g.career.cortex = ${JSON.stringify(setup(HELD))};
    g.career.cortex_plan = null;
    g.career.cortex_auto = null;
  }`);
  await d.panel('cortex');
  await sleep(500);
  const drawn = await evaluate(`[...document.querySelectorAll('.cx-svg text')].map((t) => t.textContent)`);
  check('no talent is named on the tree', !NAMES.some((n) => drawn.some((t) => t.includes(n))), `${drawn.length} texts drawn`);
  await shot('cortex');

  // Every hover.
  let bad = 0;
  for (const n of tree.filter((x) => x.type === 'node')) {
    for (const [k, name] of (n.kind === 'split' ? n.parts : [n.name]).entries()) {
      const id = n.kind === 'split' ? `${n.id}#${k}` : n.id;
      const at = await evaluate(`(() => {
        const e = document.querySelector('[data-node="${n.id}"]');
        const t = ${n.kind === 'split'} ? e.querySelector('[data-part="${k}"]') : e;
        const r = t.getBoundingClientRect();
        return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
      })()`);
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 });
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...at });
      await sleep(120);
      const title = await inner('[data-testid="cortex-tip"]:not(.cx-hidden) .cx-tip-name');
      const effect = await inner('[data-testid="cortex-tip"]:not(.cx-hidden) .cx-tip-text');
      const label = await evaluate(`document.querySelector('[data-node="${n.id}"]').getAttribute('aria-label')`);
      if (title !== name || !effect || !label.includes(name) || !label.includes(text.get(id))) {
        bad++;
        console.log(`     ${id}: title ${title}, effect ${effect}, label ${label}`);
      }
      if (['serenity-cap', 'rhetoric-ranks#0', 'logistics-head'].includes(id)) await shot(`tip_${id.replace('#', '_')}`);
    }
  }
  check('every hover opens with the name, then the effect', bad === 0, `${bad} not`);
  const plaques = await evaluate(`[...document.querySelectorAll('.cx-plaque-name')].map((x) => x.textContent)`);
  check('the plaques are named', JSON.stringify(plaques) === JSON.stringify(tree.filter((x) => x.type === 'theorem').map((t) => t.name)), plaques.join(', '));

  // The setup, loaded: what the chip and Insight's bar say.
  await d.click('[data-testid="talents-load-0"]', 'load Dreaming');
  await sleep(600);
  console.log(`     chip: ${await inner('[data-testid="cortex-plan"]')}`);
  await shot('plan');
  await d.closeTakeover('cortex');
  await sleep(300);
  const line = await inner('[data-testid="insight-unspent"]');
  const said = [...text].some(([id, t]) => !id.includes('#') && line?.includes(`take the talent ${tree.find((n) => n.id === id)?.name}: ${t}`));
  check("Insight's bar gives name, then effect", said, line);
  await shot('insight_bar');

  // Stats and Retirement.
  await d.panel('stats');
  await sleep(400);
  const stats = await inner('[data-testid="stats-modifiers"]');
  check('Stats names the talents', stats.includes('Tempered Resolve (Cortex)') && stats.includes('Full Tanks (Cortex)') && !/ talent \(Cortex\)/.test(stats), (stats.match(/[^:%]{0,30}\(Cortex\)/g) ?? []).join(' | ').slice(0, 500));
  await shot('stats');
  await d.panel('retirement');
  await sleep(500);
  const ret = await inner('[data-testid="next-start"]');
  check('Retirement: Spare Thoughts with its effect, Head Start alone', ret?.includes('Spare Thoughts (Cortex: +3 processors)') && /Head Start \(Cortex\)/.test(ret), (ret ?? '').slice(0, 500));
  await shot('retirement');

  } else {
  // Earth's fleet: a small fleet that loses at the arrival, then the battle ahead in timeline 2.
  await d.cheat({ kind: 'warships', count: 4 });
  await d.heldJump(1);
  await d.clearModals({ on });
  const space = async (name) => {
    await d.panel('space');
    await sleep(500);
    await evaluate(`document.querySelectorAll('[data-testid="space-view"] details').forEach((x) => { x.open = true; })`);
    const t = await inner('[data-testid="space-view"]');
    check(`${name}: "Earth's fleet", never ours or yours`, /Earth's fleet \d/i.test(t) && !FLEET.test(t), await inner('[data-testid="space-fleet-strength"]'));
    await shot(name);
  };
  await space('space');
  if (await evaluate(`!!document.querySelector('[data-testid="space-fleet-colors"]')`)) {
    await d.hover('[data-testid="space-fleet-colors"]');
    const card = await inner('#help-card');
    check('the split says who built each part', /from Earth's shipyards, \d+ from your ships/.test(card ?? ''), card ?? 'no card');
    await shot('space_split');
  }
  await d.closeTakeover('space');
  check('the arrival comes', await d.toArrival({ on }));
  await d.clearModals({ on });
  for (let i = 0; i < 60 && (await d.view('v.saga.timeline.number')) === 1; i++) {
    await d.heldJump(20);
    await d.clearModals({ on });
  }
  await d.heldJump(1);
  await d.clearModals({ on });
  await d.speed(0);
  const texts = seen.filter((s) => s.text);
  for (const s of texts) console.log(`     ${s.kind}: ${s.text.slice(0, 900)}`);
  const allowed = 'More of the swarm arrived than your fleet could stop.';
  check('the battle and its summary say "Earth\'s fleet"', texts.some((s) => /Earth's fleet/i.test(s.text)) && !texts.some((s) => FLEET.test(s.text.replaceAll(allowed, ''))), `${texts.length} screens`);
  await d.cheat({ kind: 'warships', count: 20 });
  await d.heldJump(1);
  await d.clearModals({ on });
  await d.panel('space');
  await sleep(400);
  if (await evaluate(`!!document.querySelector('[data-testid="space-tab-ahead"]')`)) {
    await d.click('[data-testid="space-tab-ahead"]', 'Battle ahead');
    await sleep(400);
    const t = await inner('[data-testid="battle-ahead"]');
    check('the battle ahead', /Earth's fleet, if the swarm came today/i.test(t) && !FLEET.test(t), t);
    await shot('ahead');
  } else check('the battle ahead', false, `no tab in timeline ${await d.view('v.saga.timeline.number')}`);
  }
  check('no page errors', b.errors.length === 0, b.errors.join(' | ').slice(0, 400));
} catch (e) {
  failed++;
  console.log(`FAIL threw: ${e.stack}`);
  await shot('threw').catch(() => {});
} finally {
  await b.close();
}
console.log(`CHECK-END ${failed} failed`);
process.exit(failed ? 1 : 0);
