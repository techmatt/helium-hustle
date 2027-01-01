// 625's browser check, against a `vite preview` (HH_URL), after `npm run build` (~1 min):
//   HH_URL=http://localhost:<port>/ node experiments/results/625_own_ships_by_earth_tech_and_winnable_wave_one/check.mjs
// (~2 min; HH_PART=ship stops, as a throw, once the ship is in the fleet: ~40 s.)
// One career from the Act 2 start, The Base Runs Itself done. Timeline 1: no Ships group until Tender-class opens, then the
// Tender alone, funded and finished; a fleet by cheats beats wave 1 (130 at intel rank 0), the popups, wave 2 a year on
// and the fall; timeline 2: no group on the first day, back with Hornet-class. Shots: out/<item>/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/625_own_ships_by_earth_tech_and_winnable_wave_one');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const DONE = ['qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qletting_go', 'qfeed_the_yards', 'qbase_runs_itself'];
const FLEET = 800;
const GROUP = '[data-testid="projects-group-ships"]';

const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check625'), settle: 500 });
const inner = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const has = (sel) => evaluate(`!!document.querySelector(${JSON.stringify(sel)})`);
const view = (js) => evaluate(`((v) => (${js}))(window.hhDebug.view())`);
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const seen = [];
const on = async (kind, detail) => {
  const sel = { story: '[data-testid="story-modal"]', 'timeline-summary': '[data-testid="timeline-summary"]', scene: '[data-testid="scene"]', 'arrival-ended': '[data-testid="arrival-battle"]' }[kind];
  const text = sel ? await inner(sel) : '';
  seen.push({ kind, quest: detail.quest ?? null, text });
  if (kind !== 'scene') await shot(`${String(seen.length).padStart(2, '0')}_${kind}`);
};
const told = (from) => seen.slice(from).map((s) => `${s.kind}${s.quest ? `(${s.quest})` : ''}`).join(', ');
const group = async () => {
  await d.panel('projects');
  await sleep(300);
  return (await has(GROUP)) ? evaluate(`[...document.querySelectorAll('${GROUP} .card.project h3')].map((x) => x.innerText)`) : null;
};
const sides = () => view('v.side_quests.map((q) => q.id)');
const tenders = () => view('v.swarm.fleet.tender ?? 0');
const ships = `(document.querySelector('${GROUP} .card.project'))`;

try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.heldJump(1);
  await d.clearModals();
  await d.editSave(`(g) => {
    g.career.completed_quests = [...new Set([...g.career.completed_quests, ...${JSON.stringify(DONE)}])].sort();
    g.career.flags = [...new Set([...g.career.flags, 'yards_fed'])].sort();
    const t = g.saga.timeline;
    t.day = t.arrival - Math.round((t.arrival - t.day) / 2);
  }`);
  // Stores for the ship's titanium: with none built the cap is 20.
  await d.own({ storage_depot: 100 });
  // The scouts' years, so Space and its fleet show.
  for (let i = 0; i < 4; i++) {
    await d.heldJump(300);
    await d.clearModals();
  }
  await d.heldJump(1);
  await d.clearModals();
  await d.speed(0);
  check('timeline 1, no main quest open', (await view('v.saga.timeline.number')) === 1 && (await view('v.quest?.id ?? null')) === null);
  check('no Ships group before a class opens', (await group()) === null);
  check('nor A Ship of Your Own', !(await sides()).includes('qship_of_your_own'));
  await shot('t1_projects_before');

  // Tender-class opens.
  let from = seen.length;
  check('Tender-class opens (cheat)', await d.cheat({ kind: 'earth_tech_row', upgrade: 'tender_yards' }));
  await d.heldJump(1);
  await d.clearModals({ on });
  await d.heldJump(1);
  await d.clearModals({ on });
  const cards = await group();
  check('the Tender alone is offered', JSON.stringify(cards) === '["Tender"]', JSON.stringify(cards));
  check('the card came, once', seen.slice(from).filter((s) => /Your Own Warships/i.test(s.text)).length === 1, told(from));
  console.log(`     card: ${seen.slice(from).find((s) => /Your Own Warships/i.test(s.text))?.text}`);
  check('A Ship of Your Own is open', (await sides()).includes('qship_of_your_own'));
  await shot('t1_projects_open');
  const rate = (id) => evaluate(`window.hhDebug.act({ type: 'set_project_rate', project: '${id}', resource: 'credits', rate: '1' })`);
  check('the Hornet cannot be funded', !(await rate('ship_hornet')), await inner('#notice'));
  let before = 0;
  for (const r of await view(`Object.keys(v.projects.find((p) => p.id === 'ship_tender').rates)`)) await d.grant(r, 100000);
  const maxes = await evaluate(`(() => { const m = [...${ships}.querySelectorAll('button')].filter((x) => x.innerText.trim() === 'Max'); m.forEach((x) => x.click()); return m.length; })()`);
  check('its funding buttons are there', maxes > 0, String(maxes));
  let built = 0;
  for (let i = 0; i < 60 && !built; i++) {
    for (const r of await view(`Object.keys(v.projects.find((p) => p.id === 'ship_tender').rates)`)) await d.grant(r, 100000);
    before = await tenders();
    // A ship takes at least 740 days' funding (`fund_days`): most of it at a stride, the end day by day.
    await d.heldJump(i < 24 ? 30 : 1);
    await d.clearModals({ on });
    built = await view(`v.projects.find((p) => p.id === 'ship_tender').completions`);
  }
  check('a Tender is finished', built > 0, built ? String(built) : await view(`JSON.stringify(v.projects.find((p) => p.id === 'ship_tender'))`));
  await d.panel('projects');
  await shot('t1_tender_built');
  await d.panel('space');
  await sleep(400);
  const now = await tenders();
  check('and joins the fleet', now > before, `Tenders ${before} to ${now}; ${(await inner('[data-testid="space-card-matchup"]'))?.slice(0, 260)}`);
  await shot('t1_space');
  await d.closeTakeover('space');
  check('A Ship of Your Own is done', await evaluate(`/Quest complete: 2\\.d/.test(document.body.innerText)`));
  if (process.env.HH_PART === 'ship') throw new Error('stopped after the ship (HH_PART)');

  // Wave 1, at intel rank 0.
  await d.editSave(`(g) => { g.saga.timeline.swarm.intel = '0.000000'; }`);
  from = seen.length;
  check('wave 1 arrives', await d.toArrival({ warships: FLEET, on }));
  await d.speed(0);
  const reads = await inner('[data-testid="battle-swarm-strength"]');
  check('wave 1 reads 130 once met, at intel rank 0', reads === '130' && (await view('v.swarm.rank')) === 0, reads);
  await d.clearModals({ on });
  await d.heldJump(1);
  await d.clearModals({ on });
  await d.heldJump(1);
  await d.clearModals({ on });
  check('still timeline 1, wave 1 beaten', (await view('v.saga.timeline.number')) === 1 && (await view('v.swarm.next_wave')) === 2, told(from));
  for (const s of seen.slice(from)) console.log(`     ${s.kind} ${s.quest ?? ''}: ${s.text.slice(0, 700)}`);
  check('Silence the Resonator is the main quest', (await view('v.quest?.id')) === 'qsilenced', await view('v.quest?.id ?? null'));

  // Wave 2, a year on.
  from = seen.length;
  const met = await d.year();
  let days = 0;
  while (!(await d.atArrival()) && days < 800) {
    await d.clearModals({ on, until: d.atArrival });
    if (await d.atArrival()) break;
    const step = days < 340 ? 20 : 1;
    await d.heldJump(step);
    days += step;
  }
  check('wave 2 arrives about a year on', days > 300 && days < 400, `${days} days, ${met} to ${await d.year()}`);
  await d.clearModals({ on });
  await d.heldJump(1);
  await d.clearModals({ on });
  for (const s of seen.slice(from)) console.log(`     ${s.kind} ${s.quest ?? ''}: ${s.text.slice(0, 1500)}`);
  check('Earth falls to wave 2', (await view('v.saga.timeline.number')) === 2, told(from));
  const last = await view('JSON.stringify(v.saga.last_end.end.battles.map((x) => x.outcome))');
  check('one wave won', last === '["won","lost"]', last);

  // Timeline 2.
  await d.heldJump(1);
  await d.clearModals({ on });
  await d.speed(0);
  check('no Ships group on timeline 2\'s first day', (await group()) === null);
  await shot('t2_projects_before');
  check('Silence the Resonator stays the main quest', (await view('v.quest?.id')) === 'qsilenced', await view('v.quest?.id ?? null'));
  from = seen.length;
  await d.cheat({ kind: 'earth_tech_row', upgrade: 'hornet_yards' });
  await d.heldJump(1);
  await d.clearModals({ on });
  await d.heldJump(1);
  await d.clearModals({ on });
  const back = await group();
  check('the group is back with the Hornet alone', JSON.stringify(back) === '["Hornet"]', JSON.stringify(back));
  check('no second card', !seen.slice(from).some((s) => /Your Own Warships/i.test(s.text)), told(from));
  await shot('t2_projects_back');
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
