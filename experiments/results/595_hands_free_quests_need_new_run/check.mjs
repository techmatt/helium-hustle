// 595's browser check: a hands-free run already past a quest's goals as it opens leaves Letting Go and
// The Base Runs Itself open and says why; the next run, played by the startup program alone, finishes
// each. Against a `vite preview` (HH_URL), from the repo root (~1 min; HH_QUEST runs one quest's half):
//   HH_URL=http://localhost:<port>/ node experiments/results/595_hands_free_quests_need_new_run/check.mjs
// Output (shots, log) goes to out/595_hands_free_quests_need_new_run/check/<quest or both>/. Exit 1 on a FAIL.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { act, edit, program } from '../../../web/scripts/engine.mjs';
import { LETTING, BASE, at } from './states.mjs';

const QUEST = process.env.HH_QUEST;
const here = resolve('out/595_hands_free_quests_need_new_run/check', QUEST ?? 'both');
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const b = await launch({ width: 1280, height: 800, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 60000 });
const out = [];
let failed = 0;
const say = (...x) => {
  const line = x.map((y) => (typeof y === 'string' ? y : JSON.stringify(y) ?? '')).join(' ');
  out.push(line);
  console.log(line);
};
const check = (name, ok, detail = '') => {
  if (!ok) failed++;
  say(ok ? 'PASS' : 'FAIL', name, detail);
};
let n = 0;
const shot = (name) => capture(b, resolve(here, `${String(++n).padStart(2, '0')}-${name}.png`));

let served = null;
const serve = async (state) => {
  if (served) await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: served });
  const source = `{ const real = window.__realFetch ??= window.fetch; window.fetch = async (u, o) => {
    const r = await real(u, o);
    if (!String(u).endsWith('mid_act2.json')) return r;
    const c = await r.json(); c.state = ${q(state)}; c.actions = [];
    return new Response(JSON.stringify(c), { headers: { 'Content-Type': 'application/json' } }); }; }`;
  served = (await send('Page.addScriptToEvaluateOnNewDocument', { source })).result?.identifier;
  await evaluate(source);
  await evaluate(`Object.keys(localStorage).filter((k) => k.startsWith('hh.library')).forEach((k) => localStorage.removeItem(k))`);
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
};
/** The run, its day, the main quest, whether the run counts, and each goal's count and target. */
const now = () =>
  evaluate(`(() => { const v = window.hhDebug.view(); return { run: v.run, day: v.day, quest: v.quest?.id ?? null, standing: v.quest?.run?.standing ?? null,
    parts: (v.quest?.sub_objectives ?? []).map((x) => [x.done, Number(x.progress.now), Number(x.progress.target)]) }; })()`);
/** Plays on `days` days; a popup on the way (an achievement, ATLAS) refuses a jump until it is read. */
const play = async (days) => {
  const { day } = await now();
  for (let i = 0; i < 10; i++) {
    const at = (await now()).day;
    if (at >= day + days) break;
    await evaluate(`window.hhDebug.jump(${day + days} - ${at})`);
    await sleep(20);
    if ((await now()).day < day + days) {
      await d.clearModals();
      await d.speed(0);
    }
  }
};
const shown = () => evaluate(`[...document.querySelectorAll('[data-testid="quest-run"]')].map((e) => [e.dataset.standing, e.innerText.replace(/\\s+/g, ' ').trim()])`);
/** The quest's status in the right column, then with Story open too: `words`, whole, in each. */
const says = async (name, standing, words) => {
  const right = await shown();
  await shot(`${name.replace(/\W+/g, '-')}-column`);
  await d.panel('story');
  await sleep(400);
  const story = await shown();
  await shot(`${name.replace(/\W+/g, '-')}-story`);
  await d.closeTakeover('story').catch(() => {});
  const all = [...right, ...story];
  check(name, right.length > 0 && story.length >= right.length && all.every(([s, t]) => s === standing && t === words), { right, story });
};
const BEFORE = '✗ This run started before the quest opened.';
const COUNTS = '✓ This run counts: it began with your startup program, and it is still hands-free.';

/** The run ends by hand, and the next plays itself until the quest completes: never before its goals are met. */
const finish = async (quest, next, goals) => {
  await d.clearModals();
  await d.retire();
  await d.clearModals();
  await d.speed(0);
  let was = await now();
  await says(`${quest} the next run counts`, 'counts', COUNTS);
  const run = was.run;
  let v = was;
  for (let i = 0; i < 90 && v.quest === quest && v.run === run; i++) {
    was = v;
    await play(20);
    v = await now();
  }
  const short = was.parts.some(([, x, target]) => x < target);
  check(`${quest} finishes in that run, hands off`, v.quest !== quest && v.run === run && short, { twenty_days_before: was, then: v });
  const g = await evaluate(`(() => { const g = window.hhDebug.view(); return { story: g.story.filter((s) => s.id === ${q(quest)}).length }; })()`);
  check(`${quest} is told as completed`, g.story === 1 && (next === null || v.quest === next), v.quest);
  say(`${quest}: goals ${goals}`);
  await shot(`${quest}-done`);
  await d.clearModals();
};

const halves = {
  async qletting_go() {
    // A run on the startup program, B to D running too; from day 500 B gives E a processor, the fifth
    // program, so Parallel Processing completes by play then, with nothing done by hand.
    let s = at('qparallel_processing', LETTING);
    s = program(s, 1, 'if run day >= 500\n  assign processors E 1');
    for (const p of [2, 3, 4]) s = program(s, p, 'idle');
    s = act(s, { type: 'retire' });
    s = edit(s, (g) => {
      g.run.buildings.data_center.owned = 8;
      g.run.buildings.data_center.active = 8;
      g.run.buildings.solar_panel.owned = 40;
      g.run.buildings.solar_panel.active = 40;
      g.run.programs.forEach((p, i) => (p.processors = i < 4 ? 1 : 0));
      g.run.resources.processors = '8.000000';
    });
    await serve(s);
    await play(490);
    const v = await now();
    check('Parallel Processing is open', v.quest === 'qparallel_processing', v);
    await play(15);
    await d.clearModals();
    await d.speed(0);
    const open = await now();
    check('finishing it opens Letting Go and leaves it open', open.quest === 'qletting_go' && open.run === v.run && open.standing === 'before_quest' && open.parts.every(([done, x, target]) => !done && x >= target), open);
    await play(20);
    check('and it stays open', (await now()).quest === 'qletting_go', await now());
    await says('qletting_go in the run it opened in', 'before_quest', BEFORE);
    await finish('qletting_go', 'qfeed_the_yards', '1,000 credits, 10 buildings');
  },
  async qbase_runs_itself() {
    let s = act(at('qearths_armada', BASE), { type: 'retire' });
    s = edit(s, (g) => {
      g.run.stats.full_pads = { he3: 12 };
      g.run.stats.research_completed = 6;
      g.run.buildings.solar_panel.owned = 30;
      g.run.buildings.solar_panel.active = 30;
    });
    await serve(s);
    await play(5);
    check('Busy Skies is open', (await now()).quest === 'qearths_armada', await now());
    await d.cheat({ kind: 'warships', count: 60 });
    await play(1);
    await d.clearModals();
    await d.speed(0);
    await play(20);
    const open = await now();
    check('finishing it opens The Base Runs Itself and leaves it open', open.quest === 'qbase_runs_itself' && open.standing === 'before_quest' && open.parts.every(([done, x, target]) => !done && x >= target), open);
    await says('qbase_runs_itself in the run it opened in', 'before_quest', BEFORE);
    await finish('qbase_runs_itself', null, '10 full pads, 25 buildings, 5 research items');
  },
};

try {
  await d.load();
  await d.setCheats(true);
  for (const [quest, half] of Object.entries(halves)) if (!QUEST || QUEST === quest) await half();
  check('no page errors', b.errors.length === 0, b.errors.slice(0, 5));
} catch (e) {
  failed++;
  say('FAIL threw', String(e.stack ?? e));
  await shot('error').catch(() => {});
} finally {
  writeFileSync(resolve(here, 'log.txt'), out.join('\n') + '\n');
  await b.close();
}
console.log(failed ? `${failed} FAILED` : 'all ok');
process.exit(failed ? 1 : 0);
