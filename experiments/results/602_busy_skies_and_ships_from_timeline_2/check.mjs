// 602's browser check, against a `vite preview` (HH_URL), after `npm run build` (~1 min; HH_PART=a or b for one career):
//   HH_URL=http://localhost:<port>/ node experiments/results/602_busy_skies_and_ships_from_timeline_2/check.mjs
// Two careers from the Act 2 start, timeline 1. (a) has The Base Runs Itself done, (b) is still at it. Each: the first
// scouts, wave 1 "???" and no word of a ship of the player's; the retirement page with credits left; the arrival, wave 1's
// number; the fall; timeline 2's first day: the Ships group, its card once, A Ship of Your Own, and Busy Skies, at once in
// (a), as The Base Runs Itself completes in (b). Shots: out/<item>/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/602_busy_skies_and_ships_from_timeline_2');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const CHAIN = ['qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qletting_go', 'qfeed_the_yards'];
const CLASSES = /ship_tender|ship_hornet|ship_cutter|ship_dreadnought|ship_ranger|ship_carrier|"aegis"/;

const career = async (part) => {
  const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, `profile_${part}`), portBase: part === 'a' ? 9300 : 9340 });
  const { evaluate } = b;
  const d = driver(b, { url: pageUrl('check602'), settle: 500 });
  const say = (name, ok, note) => check(`${part}: ${name}`, ok, note);
  const inner = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
  const has = (sel) => evaluate(`!!document.querySelector(${JSON.stringify(sel)})`);
  const view = (js) => evaluate(`((v) => (${js}))(window.hhDebug.view())`);
  const shot = (name) => capture(b, resolve(shots, `${part}_${name}.png`));
  const seen = [];
  const on = async (kind, detail) => {
    const text = kind === 'story' ? await inner('[data-testid="story-modal"]') : '';
    seen.push({ kind, quest: detail.quest ?? null, text });
    if (kind === 'story' && /The Ships Group/i.test(text)) await shot('card');
  };
  const matchup = async () => {
    await d.panel('space');
    await sleep(400);
    await evaluate(`document.querySelector('[data-testid="space-more-matchup"]')?.setAttribute('open', '')`);
    await sleep(150);
    return { wave: await inner('[data-testid="space-next-wave-strength"]'), card: await inner('[data-testid="space-card-matchup"]') };
  };
  try {
    await d.load();
    await d.cheats();
    await d.namedCheckpoint('act2_start');
    await d.clearModals();
    await d.heldJump(1);
    await d.clearModals();
    await d.editSave(`(g) => {
      const done = new Set([...g.career.completed_quests, ...${JSON.stringify(part === 'a' ? [...CHAIN, 'qbase_runs_itself'] : CHAIN)}]);
      g.career.completed_quests = [...done].sort();
      g.career.flags = [...new Set([...g.career.flags, 'yards_fed'])].sort();
      const t = g.saga.timeline;
      t.day = t.arrival - Math.round((t.arrival - t.day) / 2);
    }`);
    for (let i = 0; i < 4; i++) {
      await d.heldJump(300);
      await d.clearModals();
    }
    await d.speed(0);
    say('timeline 1', (await view('v.saga.timeline.number')) === 1);
    const quest1 = await view('v.quest?.id ?? null');
    say('the open main quest', quest1 === (part === 'a' ? null : 'qbase_runs_itself'), String(quest1));
    const space = await matchup();
    say('wave 1 is ??? before the arrival', space.wave === 'Wave 1: ???', space.wave);
    say('the card gives no number of the wave', !/Wave 1 ≈|≈ \d+ \(/.test(space.card), space.card);
    say('the intel rank and its multiplier stay', /rank/i.test(space.card) && /×\d/.test(space.card));
    say('no Watch and Battle ahead buttons', !(await has('[data-testid="space-tab-ahead"]')));
    await shot('t1_space');
    await d.closeTakeover('space');
    await d.panel('projects');
    await sleep(300);
    say('no Ships group', !(await has('[data-testid="projects-group-ships"]')));
    await shot('t1_projects');
    await d.panel('adversaries');
    await sleep(200);
    const adv = await inner('[data-testid="adversary-swarm"]');
    say('the scouts card asks for no ships', adv?.includes('Earth\'s warships hunt the scouts on their own') && !/Build warships/.test(adv));
    await d.panel('earth_lab');
    await sleep(300);
    say('no A Ship of Your Own', (await view(`v.side_quests.map((q) => q.id).join()`)).indexOf('qship_of_your_own') < 0);
    const named = await view(`Object.entries(v).filter(([k, x]) => ${CLASSES}.test(JSON.stringify(x))).map(([k]) => k)`);
    say('where the view still names a class (locked or for the programs)', true, JSON.stringify(named));
    const locked = await view(`v.projects.filter((p) => p.group === 'ships').map((p) => p.id + ':' + p.unlocked)`);
    say('the view opens no ship', locked.every((x) => x.endsWith('false')), locked.join(' '));
    const heads = await evaluate(`[...document.querySelectorAll('.app, body')].map((x) => x.innerText).join(' ').match(/[^.\\n]*(Ships group|warships? of your own|build (a )?(war)?ships?)[^.\\n]*/gi) ?? []`);
    say('no line on the page of building ships', heads.length === 0, JSON.stringify(heads));
    await d.closeTakeover('earth_lab');
    // The retirement page and the run summary, credits left.
    await d.grant('credits', 50000);
    await d.panel('retirement');
    await sleep(300);
    const retire = await inner('[data-panel="retirement"]');
    say('the Retirement page promises nothing for the credits', !/shipyard|last credits|ship points/i.test(retire), retire.slice(0, 200));
    await shot('t1_retirement');
    await d.retire();
    const sum = await inner('[data-testid="summary"]');
    say('nor does the run summary', !/shipyard|last credits|ship points/i.test(sum), sum.slice(0, 220));
    await d.clearModals();
    // The arrival.
    const battle = await d.toArrival({ warships: 12 });
    say('the wave arrives', battle);
    await d.speed(0);
    const met = await view('v.swarm.battle.makeup.find((w) => w.wave === v.swarm.next_wave)?.strength ?? null');
    say('from the arrival on its strength shows', met !== null, String(met));
    await shot('t1_battle');
    seen.length = 0;
    await d.clearModals({ on });
    await d.heldJump(1);
    await d.clearModals({ on });
    await d.heldJump(1);
    await d.clearModals({ on });
    await d.speed(0);
    // Timeline 2.
    const cards = seen.filter((s) => /The Ships Group/i.test(s.text));
    say('the card, once, after the summary and the scene', cards.length === 1 && seen.findIndex((s) => /The Ships Group/i.test(s.text)) > seen.map((s) => s.kind).lastIndexOf('timeline-summary'),
      seen.map((s) => `${s.kind}${s.quest ? `(${s.quest})` : ''}`).join(', '));
    console.log(`     card: ${cards[0]?.text}`);
    const at = (what) => seen.findIndex((s) => s.quest === what);
    if (part === 'a') say('Busy Skies is told after the fall', at('qearths_armada') > seen.map((s) => s.kind).lastIndexOf('scene'));
    await d.panel('projects');
    await sleep(300);
    say('the Ships group is open', await has('[data-testid="projects-group-ships"]'), (await inner('[data-testid="projects-group-ships"]'))?.slice(0, 260));
    await shot('t2_projects');
    say('A Ship of Your Own with it', (await view(`v.side_quests.map((q) => q.id).join()`)).includes('qship_of_your_own'));
    if (part === 'b') {
      say('The Base Runs Itself is still the quest', (await view('v.quest?.id')) === 'qbase_runs_itself');
      await d.cheat({ kind: 'complete_quest' });
      await sleep(400);
      await d.clearModals({ on });
    }
    say('Busy Skies', (await view('v.quest?.id')) === 'qearths_armada', await view('v.quest?.title'));
    say('with its bar', await view('!!v.quest?.progress'), JSON.stringify(await view('v.quest?.progress')));
    await shot('t2_quest');
    // The Space page opens with the career's first scouts: jump there.
    const again = await matchup();
    say("wave 1's strength in timeline 2", /^Wave 1 ≈ \d+/.test(again.wave ?? ''), again.wave);
    await shot('t2_space');
    await d.closeTakeover('space');
    say('no page errors', (b.errors ?? []).length === 0, JSON.stringify(b.errors ?? []));
  } catch (e) {
    failed++;
    console.log(`FAIL ${part}: ${e.stack}`);
    await capture(b, resolve(shots, `${part}_error.png`)).catch(() => {});
  } finally {
    await b.close?.();
  }
};

const only = process.env.HH_PART;
await Promise.all(['a', 'b'].filter((p) => !only || p === only).map(career));
console.log(failed ? `${failed} FAILED` : 'all ok');
process.exit(failed ? 1 : 0);
