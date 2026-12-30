// 594's browser check against a `vite preview` (HH_URL): ATLAS's Land tax, his share and the new systems' cards.
//   tax     300 land, an unpaid Land tax landing: a launch and the Proving Grounds' credits pay 60% less
//           than in the same game without it, a quest's credits in full, the breakdown names it; half
//           its duration on, 30%
//   share   a career that has just met ATLAS: 0%, his price unpaid until the slider is raised
//   cards   from a career before each moment: Earth Tech, ATLAS, The Cortex, The Space Page once each,
//           right after its scene or popup, Space still opening; none on a replay
//   past    a career past all four: no popup, all four in Events
//   act1    Speculators and Political Currents show their new paragraph
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/594_atlas_land_tax_and_system_cards/check.mjs [part...]
// Output: out/594_atlas_land_tax_and_system_cards/check/. About 2 minutes.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/594_atlas_land_tax_and_system_cards/check');
mkdirSync(out, { recursive: true });
const only = process.argv.slice(2);
let failures = 0;
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};
const near = (a, b, by = 0.005) => Math.abs(a - b) <= by * Math.max(1, Math.abs(b));

const CARDS = ['earth_tech_card', 'cortex_card', 'space_card', 'atlas_card'];

async function part(name, portBase, run) {
  if (only.length && !only.includes(name)) return;
  const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, name), portBase });
  const d = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
  // Every scene and popup in the order read, a run of the same one once.
  const seen = [];
  const texts = {};
  const on = async (kind) => {
    const id = await b.evaluate(`(() => { const s = document.querySelector('[data-testid="scene"]') ?? document.querySelector('[data-testid="story-modal"]'); return s?.dataset.scene ?? s?.dataset.quest ?? null; })()`);
    if (!id) return;
    if (kind === 'story') texts[id] = `${texts[id] ?? ''}${await d.text('[data-testid="story-modal"]')}`;
    if (seen.at(-1) !== id) seen.push(id);
    if (CARDS.includes(id)) await capture(b, resolve(out, `${id}.png`));
  };
  const view = (expr) => b.evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
  const listed = () => b.evaluate(`[...document.querySelectorAll('[data-event]')].map((e) => e.dataset.event)`);
  const clear = () => d.clearModals({ on });
  try {
    await d.load();
    await clear();
    await run({ b, d, seen, texts, on, view, listed, clear });
  } catch (e) {
    check(false, `${name}: ${e.stack}`);
  }
  check(b.errors.length === 0, `${name}: no page errors ${b.errors.join(' | ')}`);
  b.close();
}

const credits = `Number(v.resources.find((x) => x.id === 'credits').amount)`;

await part('tax', 9100, async ({ b, d, view, clear }) => {
  await d.namedCheckpoint('mid_act2');
  await clear();
  // 300 land in all, one pad full of Helium-3 and fueled, one Proving Grounds, no program running.
  await d.editSave(`(g) => {
    const own = (n) => ({ owned: n, active: n, bonus: 0, free: n, unpaid: 0 });
    g.run.programs.forEach((p) => { p.processors = 0; });
    g.run.buildings = { battery: own(40), solar_panel: own(10), proving_grounds: own(1) };
    g.run.resources.land = '300.000000';
  }`);
  await d.setBoredom(0);
  await d.jump(1);
  await clear();
  const a = await view('v.atlas');
  check(Number(a.land_owned) === 300, `land owned ${a.land_owned}`);
  check(a.share === 0, `his share is ${a.share}%`);
  await d.heldJump(a.countdown);
  await clear();
  const on = await view('v.atlas');
  const tax = on.effects.find((x) => x.action === 'land_tax');
  check(tax && Number(tax.size) === 0.6 && Number(on.next_action?.paid ?? 0) === 0, `the day it lands: ${JSON.stringify(tax)}`);
  // The landing day itself: the Proving Grounds' credits and what the tax took of them.
  const rows = await view(`v.breakdown.find((x) => x.resource === 'credits').rows.map((x) => ({ label: x.label, produced: Number(x.produced), consumed: Number(x.consumed) }))`);
  const took = rows.find((x) => x.label === 'ATLAS: Land tax');
  const made = rows.reduce((n, x) => n + x.produced, 0);
  check(took && near(took.consumed, made * 0.6), `the breakdown: ${JSON.stringify(rows)}`);
  await b.evaluate(`document.querySelector('[data-res="credits"]')?.click()`);
  await sleep(300);
  await capture(b, resolve(out, 'breakdown.png'));
  const snap = async (edit) => {
    await d.editSave(`(g) => {
      g.run.resources.he3 = '0.000000'; g.run.resources.propellant = '100.000000'; g.run.resources.energy = '500.000000';
      (${edit})(g);
      const own = (n) => ({ owned: n, active: n, bonus: 0, free: n, unpaid: 0 });
      g.run.buildings.launch_pad = own(1);
      g.run.pads = [{ good: 'he3', paused: false, cargo: '100.000000', cooldown: 0 }];
      const chain = ${JSON.stringify(['qpower_boot_sequence', 'qsmelting', 'qfirst_shipment', 'qfull_load', 'qtrade', 'qa_voice', 'qdeep_space_telescope', 'qexperiments_service', 'qartificial_cognition', 'qparallel_processing'])};
      g.career.completed_quests = chain.sort();
    }`);
    await d.panel('launch_pads');
    const shown = Number(await view('v.pads[0].pays'));
    const hover = await b.evaluate(`document.querySelector('[data-testid="pays-0"]').dataset.tip ?? ''`);
    const c0 = await view(credits);
    await b.evaluate(`document.querySelector('[data-testid="launch-0"]').click()`);
    await sleep(500);
    await clear();
    const c1 = await view(credits);
    await d.cheat({ kind: 'complete_quest' });
    await sleep(500);
    await clear();
    const c2 = await view(credits);
    await d.setBoredom(0);
    await d.jump(1);
    await clear();
    const day = await view(`v.breakdown.find((x) => x.resource === 'credits').rows.map((x) => [x.label, Number(x.produced), Number(x.consumed)])`);
    return { shown, hover, launch: c1 - c0, reward: c2 - c1, day };
  };
  // Without the tax first: the same game, his effects gone; then with the tax, back at its landing day's size.
  const state = await b.evaluate(`JSON.parse(localStorage.getItem('hh.save')).state`);
  const back = (kill) => `(g) => { const s = JSON.parse(${JSON.stringify(state)}); for (const k of Object.keys(g)) delete g[k]; Object.assign(g, s); if (${kill}) g.career.atlas.effects = {}; }`;
  const taxed = await snap(back(false));
  const free = await snap(back(true));
  check(free.launch > 0 && near(taxed.launch, free.launch * 0.4) && near(taxed.shown, taxed.launch), `a launch: ${taxed.launch} (shown ${taxed.shown}) against ${free.launch}`);
  check(/0\.4 \(ATLAS: Land tax\)/.test(taxed.hover) && !/Land tax/.test(free.hover), `the pad's pay names it: ${JSON.stringify(taxed.hover)}`);
  check(taxed.reward === 5000 && free.reward === 5000, `a one-time reward: ${taxed.reward} and ${free.reward}`);
  console.log('     the day after:', JSON.stringify(taxed.day), JSON.stringify(free.day));
  await d.editSave(back(false));
  await d.heldJump(137);
  await clear();
  const half = (await view('v.atlas')).effects.find((x) => x.action === 'land_tax');
  check(Number(half.size) === 0.3, `half its duration later: ${JSON.stringify(half)}`);
  await d.panel('adversaries');
  await capture(b, resolve(out, 'atlas_tax.png'));
  console.log('     his card:', (await d.text('[data-testid="atlas-effects"]')) ?? '');
});

const ACT2 = ['qpower_boot_sequence', 'qsmelting', 'qfirst_shipment', 'qfull_load', 'qtrade', 'qa_voice', 'qdeep_space_telescope'];

await part('cards', 9700, async ({ b, d, seen, texts, on, view, listed, clear }) => {
  const count = (id) => seen.filter((x) => x === id).length;
  const after = (id, what) => seen[seen.indexOf(id) - 1] === what;
  // Earth Tech: from Act 1's last quest.
  // Played there, as a player does: the Telescope's project paid up ends the run.
  await d.checkpoint('qdeep_space_telescope');
  await clear();
  const dst = await view(`v.projects.find((p) => p.id === 'deep_space_telescope').costs`);
  await d.editSave(`(g) => {
    const p = {};
    g.run.project_rates.deep_space_telescope = {};
    for (const [k, c] of Object.entries(${JSON.stringify(dst)})) {
      p[k] = (Number(c) - 0.5).toFixed(6);
      g.run.resources[k] = k === 'credits' ? '20000.000000' : '10.000000';
      g.run.project_rates.deep_space_telescope[k] = '1.000000';
    }
    g.career.projects.progress.deep_space_telescope = p;
  }`);
  seen.length = 0;
  await d.jump(1);
  await clear();
  console.log('     Act 2:', seen.join(', '));
  const i = seen.indexOf('earth_tech_card');
  check(count('earth_tech_card') === 1 && i > seen.indexOf('act2') && seen.indexOf('act2') >= 0, "Earth Tech's card follows Act 2's scene and its objective, once");
  check(/You can speed them up by building Proving Grounds/.test(texts.earth_tech_card ?? ''), 'its text');
  check((await listed()).includes('earth_tech_card'), 'it is in Events');
  // The Cortex: the project one step short.
  seen.length = 0;
  const q = [...ACT2, 'qexperiments_service'].sort();
  await d.editSave(`(g) => {
    g.career.completed_quests = ${JSON.stringify(q)};
    g.saga.timeline.earth_tech.reached.artificial_cognition_tech = g.saga.timeline.day;
    const p = { credits: '25000', titanium: '1000', circuits: '1000', science: '2000' };
    g.career.projects.progress.artificial_cognition = Object.fromEntries(Object.entries(p).map(([k, x]) => [k, (Number(x) * 0.5).toFixed(6)]));
    g.run.resources.credits = '90000.000000';
  }`);
  await d.setBoredom(0);
  const cost = await view(`v.projects.find((p) => p.id === 'artificial_cognition')`);
  console.log('     the project:', JSON.stringify(cost).slice(0, 300));
  await d.editSave(`(g) => {
    for (const [k, c] of Object.entries(${JSON.stringify(cost.costs)})) {
      g.career.projects.progress.artificial_cognition[k] = (Number(c) - 0.5).toFixed(6);
      g.run.resources[k] = k === 'credits' ? '20000.000000' : '10.000000';
      (g.run.project_rates.artificial_cognition ??= {})[k] = '1.000000';
    }
  }`);
  seen.length = 0;
  for (let n = 0; n < 5 && !seen.includes('cortex_card'); n++) {
    await d.jump(1);
    await clear();
  }
  console.log('     Artificial Cognition:', seen.join(', '));
  check(count('cortex_card') === 1 && after('cortex_card', 'qartificial_cognition'), "The Cortex's card follows the quest's completion popup, once");
  check((await listed()).includes('cortex_card'), 'it is in Events');
  // ATLAS: 200 land.
  seen.length = 0;
  await d.editSave(`(g) => { g.run.resources.land = '200.000000'; }`);
  await d.jump(1);
  await clear();
  console.log('     ATLAS:', seen.join(', '));
  check(count('atlas_card') === 1 && after('atlas_card', 'atlas_first'), "ATLAS's card follows his scene, once");
  const a0 = await view('v.atlas');
  check(a0.share === 0 && Number(a0.price) > 0 && a0.share_blocked == null, `just met: share ${a0.share}%, price ${a0.price}`);
  await d.panel('adversaries');
  check(/0%/.test((await d.text('.atlas-share')) ?? ''), `his card: ${await d.text('.atlas-share')}`);
  await capture(b, resolve(out, 'atlas_share.png'));
  // Insight made goes to the player until the share is raised.
  await d.grant('energy', 1000);
  await d.grant('science', 1000);
  const insight = `Number(v.resources.find((x) => x.id === 'insight').amount)`;
  await d.runOnly('introspect', ['whatever runs now']);
  await d.setBoredom(0);
  const had = await view(insight);
  await d.jump(5);
  await clear();
  const a1 = await view('v.atlas');
  const got = (await view(insight)) - had;
  check(got > 0 && Number(a1.paid) === 0, `Insight made ${got}, paid ${a1.paid}`);
  await d.panel('adversaries');
  await b.evaluate(`(() => { const e = document.querySelector('.atlas-share input'); const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; set.call(e, '100'); e.dispatchEvent(new Event('input', { bubbles: true })); e.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(300);
  await d.grant('energy', 1000);
  await d.jump(5);
  await clear();
  const a2 = await view('v.atlas');
  check(a2.share === 100 && Number(a2.paid) > 0, `raised to ${a2.share}%, paid ${a2.paid}`);
  // First Contact, then the Space screen.
  seen.length = 0;
  await d.editSave(`(g) => { g.run.resources.land = '20.000000'; g.run.programs.forEach((p) => { p.processors = 0; }); }`);
  const met = await d.toFirstContact({ on });
  check(met && !seen.includes('space_card'), 'First Contact on screen, its card not before it');
  seen.length = 0;
  await clear();
  console.log('     First Contact:', seen.join(', '));
  check(seen.join() === 'scouts_first,space_card', "The Space Page's card follows the scene, once");
  check(await d.exists('[data-takeover="space"]'), 'the Space screen opens after it');
  check((await listed()).includes('space_card'), 'it is in Events');
  // Replays.
  seen.length = 0;
  await d.closeTakeover('space');
  await d.panel('story');
  for (const scene of ['act2', 'scouts_first', 'atlas_first']) {
    const there = await b.evaluate(`(() => { const e = [...document.querySelectorAll('[data-scene="${scene}"]')].find((x) => x.matches('button, [role="button"]')) ?? document.querySelector('[data-scene="${scene}"] button') ?? document.querySelector('[data-scene="${scene}"]'); if (!e) return false; e.click(); return true; })()`);
    await sleep(400);
    await clear();
    if (await d.exists('[data-takeover="space"]')) await d.closeTakeover('space');
    if (!(await d.exists('[data-panel="story"]'))) await d.panel('story');
    check(there && seen.includes(scene), `${scene} replayed`);
  }
  console.log('     replays:', seen.join(', '));
  check(!seen.some((x) => CARDS.includes(x)), 'no card with a replay');
});

await part('past', 10300, async ({ d, seen, listed, clear }) => {
  await d.namedCheckpoint('mid_act2');
  await clear();
  await d.editSave(`(g) => { const mine = ${JSON.stringify(CARDS)}; g.career.seen_events = g.career.seen_events.filter((x) => !mine.includes(x)); for (const x of mine) delete g.run.events[x]; }`);
  seen.length = 0;
  await d.jump(2);
  await clear();
  const l = await listed();
  check(!seen.some((x) => CARDS.includes(x)), `no popup (${seen.join(', ') || 'none at all'})`);
  check(CARDS.every((x) => l.includes(x)), `Events lists ${l.join(', ')}`);
});

await part('act1', 10900, async ({ d, seen, texts, clear }) => {
  await d.checkpoint('qa_voice');
  await clear();
  await d.completeResearch();
  await d.jump(1);
  await clear();
  check(/Funding a faction raises your rank with it and lowers your rank with the other two\./.test(texts.ideology_unlock ?? ''), `Political Currents: ${texts.ideology_unlock}`);
  // Speculators: the same game with their first wave landed and the card not seen yet.
  await d.editSave(`(g) => {
    g.career.seen_events = g.career.seen_events.filter((x) => x !== 'speculators_arrive');
    delete g.run.events.speculators_arrive;
    g.run.waves.landed = Math.max(1, g.run.waves.landed);
    g.run.markets.he3.speculators = '40.000000';
  }`);
  await d.jump(1);
  await clear();
  check(/They come in waves, and the more you have earned lately, the bigger the wave\./.test(texts.speculators_arrive ?? ''), `Speculators: ${texts.speculators_arrive}`);
});

console.log(failures ? `${failures} FAILED` : 'all ok');
process.exit(failures ? 1 : 0);
