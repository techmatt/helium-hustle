// 609's browser checks, against a `vite preview` of a static build. Run from web/:
//
//   HH_URL=http://localhost:57927/ node ../experiments/results/609_remove_acts_3_to_5_placeholders/check.mjs [gap|fall|encounter|won|atlas]
//
// 1. Timeline 1 with The Base Runs Itself done: the quest box and Story count down to the swarm.
// 2. That timeline falls: the scene, the timeline summary, then Busy Skies over timeline 2.
// 3. A fall that opens First Encounter: its story also waits for the summary.
// 4. A won battle: the ending slides, the closing card, the summary, and a new timeline that plays on
//    with the closing line; a reload keeps it.
// 5. ATLAS's card: Happening now.
// Shots go to out/<item>/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/609_remove_acts_3_to_5_placeholders');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

const PARTS = ['gap', 'fall', 'encounter', 'won', 'atlas'];
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, `profile-${process.argv[2] ?? 'all'}`), portBase: 9300 + 40 * PARTS.indexOf(process.argv[2] ?? 'gap') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check609'), settle: 500, readyMs: 60000 });
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const line = () => d.text('[data-testid="no-quest"]');
const boxed = () => evaluate(`document.querySelector('[data-testid="no-quest"]')?.innerText ?? null`);

const CHAIN = ['qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qletting_go', 'qfeed_the_yards', 'qbase_runs_itself'];
/** The save's career with `quests` done (sorted, as the engine keeps them) and `drop` not. */
const done = (quests, drop = []) =>
  d.editSave(`(g) => {
    const all = new Set([...g.career.completed_quests, ...${JSON.stringify(quests)}]);
    for (const q of ${JSON.stringify(drop)}) all.delete(q);
    g.career.completed_quests = [...all].sort();
  }`);

/** Plays from here through whatever stands over the game, one row for each thing shown (its text once). */
const through = async (label, { days = 12, step = 1, until }) => {
  const seen = [];
  const add = async (kind, note) => {
    const complete = kind === 'story' && (await evaluate(`/complete$/.test(document.querySelector('[data-testid="story-modal"] h2, [data-testid="story-modal"] .modal-title')?.innerText.trim() ?? '')`));
    const row = { kind, note, complete, timeline: await view('v.saga.timeline?.number ?? v.saga.number ?? null') };
    const last = seen.at(-1);
    if (last && last.kind === kind && last.note === note && last.complete === complete) return;
    seen.push(row);
    await shot(`${label}-${String(seen.length).padStart(2, '0')}-${kind}`);
  };
  const on = async (kind, x) => add(kind, (x.quest ?? x.text ?? '').trim());
  await d.clearModals({ on });
  if (!(await d.toArrival({ on }))) throw new Error('no arrival');
  for (let i = 0; i < days; i++) {
    await d.clearModals({ on });
    if (until && (await until())) break;
    await d.heldJump(step);
    await sleep(300);
  }
  for (const r of seen) console.log(`     ${r.kind}${r.complete ? ' complete' : ''} (timeline ${r.timeline}): ${r.note.slice(0, 110)}`);
  return seen;
};

const only = process.argv[2];
const part = async (name, f) => {
  if (only && only !== name) return;
  console.log(`-- ${name}`);
  try {
    await f();
  } catch (e) {
    failed = true;
    console.log(`FAIL ${name}: ${e.stack}`);
    await shot(`error-${name}`).catch(() => {});
  }
};

await d.load();
await d.cheats();

await part('gap', async () => {
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await done(CHAIN);
  await d.jump(1);
  await d.clearModals();
  // The calendar set to each day left in turn: whole years down, then days, to the arrival's eve.
  for (const to of [29000, 1459, 1095, 1094, 730, 365, 364, 2, 1]) {
    await d.editSave(`(g) => { g.saga.timeline.day = g.saga.timeline.arrival - ${to}; }`);
    const left = await view('v.saga.days_left ?? v.saga.timeline?.days_left ?? null');
    console.log(`     year ${await d.year()}, days left ${left}: ${await line()}`);
    const want = left >= 365 ? [Math.floor(left / 365), 'year'] : [left, 'day'];
    check(`${left} days left`, (await line()) === `The swarm reaches Earth in ${want[0]} ${want[1]}${want[0] === 1 ? '' : 's'}. Every launch and every Earth Tech upgrade helps the shipyards get ready.`);
  }
  check('the gap line shows', /^The swarm reaches Earth in \d+ (years?|days?)\. Every launch and every Earth Tech upgrade helps the shipyards get ready\.$/.test(((await boxed()) ?? '').split('\n').at(-1)), await boxed());
  await shot('gap');
  await d.click('.nav-tile[data-nav="story"]');
  await sleep(400);
  check('Story shows it too', /The swarm reaches Earth in/.test((await d.text('[data-testid="story-no-quest"]')) ?? ''), await d.text('[data-testid="story-no-quest"]'));
  await shot('gap-story');
});

await part('fall', async () => {
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await done(CHAIN);
  const seen = await through('fall', { until: async () => (await view('v.quest?.id')) === 'qearths_armada' && !(await d.exists('[data-testid="story-modal"]')) });
  const order = seen.map((r) => (r.kind === 'story' ? r.note : r.kind));
  const at = (k) => order.lastIndexOf(k);
  check('the scene, the summary, then Busy Skies', at('scene') >= 0 && at('scene') < at('timeline-summary') && at('timeline-summary') < order.indexOf('qearths_armada'), order.join(' > '));
  check('Busy Skies opens over timeline 2', seen.find((r) => r.note === 'qearths_armada')?.timeline === 2);
  check('the quest box holds Busy Skies', (await view('v.quest?.id')) === 'qearths_armada');
});

await part('encounter', async () => {
  // Timeline 4 with Busy Skies done by the same fall that ends it.
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await done([], ['qfirst_encounter', 'qearths_armada']);
  console.log(`     quest before: ${await view('v.quest?.id')}`);
  await d.cheat({ kind: 'complete_quest' });
  const seen = await through('encounter', { days: 6 });
  const i = seen.findIndex((r) => r.kind === 'timeline-summary');
  // A completion popup (its title marked complete) may come before the summary; a Begin never.
  const stories = seen.map((r, k) => [k, r]).filter(([, r]) => r.kind === 'story' && !r.complete && /^q(?!uinn)/.test(r.note));
  check('a story told near the end never sits between the fall and its summary', stories.every(([k]) => k > i || k < seen.findIndex((r) => r.kind === 'arrival' || r.kind === 'arrival-ended')), seen.map((r) => r.note.slice(0, 20) || r.kind).join(' > '));
});

await part('won', async () => {
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await done(['qfirst_encounter']);
  console.log(`     quest before: ${await view('v.quest?.id')}, timeline ${await view('v.saga.number ?? v.saga.timeline?.number')}`);
  // A fleet no wave stands against (the client's own cheat).
  for (let i = 0; i < 6; i++) await d.cheat({ kind: 'warships', count: 100 });
  let dayOne = null;
  const seen = await through('won', { days: 120, step: 30, until: async () => {
    if ((await line()) === null) return false;
    dayOne = await view('({ day: v.day, quest: v.quest?.id, no_quest: v.no_quest })');
    return true;
  } });
  const text = await boxed();
  check('the ending plays, closing on its card', seen.some((r) => r.kind === 'scene' && /To be continued/i.test(r.note)), '');
  const card = seen.findIndex((r) => r.kind === 'scene' && /To be continued/i.test(r.note));
  check('the summary comes after the card', seen.findIndex((r, k) => k > card && r.kind === 'timeline-summary') > card);
  check('no popup after the summary', seen.at(-1).kind === 'timeline-summary', seen.at(-1).note);
  check('nothing says Act 3', !seen.some((r) => /Act 3/.test(r.note)));
  check('the new timeline opens on it, before a day is played', dayOne?.no_quest === 'story_over' && dayOne.day === 0, JSON.stringify(dayOne));
  check('the closing line', /The Resonator is gone, and three more are on their way\. To be continued\.$/.test(text ?? ''), text);
  const t0 = await view('v.tick');
  await d.jump(30);
  await d.clearModals();
  check('the new timeline plays on', (await view('v.tick')) > t0, `${t0} to ${await view('v.tick')}, year ${await d.year()}`);
  await shot('won-after');
  await d.click('.nav-tile[data-nav="story"]');
  await sleep(400);
  check('Story shows the line and Acts 1 and 2 only', /To be continued/.test((await d.text('[data-testid="story-no-quest"]')) ?? '') && !(await evaluate(`/Act [345]/.test(document.querySelector('[data-panel="story"]')?.innerText ?? '')`)));
  await shot('won-story');
  await sleep(1500);
  await d.load();
  await d.clearModals();
  check('a reload keeps it', /To be continued\.$/.test((await boxed()) ?? ''));
});

await part('atlas', async () => {
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  // Land enough for him to act, and Threat Forecasting's scan not bought.
  await d.grant('land', 400);
  for (let i = 0; i < 7; i++) { await d.heldJump(60); await d.clearModals(); }
  await d.panel('adversaries');
  await sleep(300);
  const now = await evaluate(`document.querySelector('[data-testid="atlas-now"]')?.innerText ?? null`);
  check('Happening now', now !== null && /^Happening now/i.test(now), JSON.stringify(now));
  console.log(`     effects: ${await view('JSON.stringify(v.atlas?.effects ?? null)')}`);
  await shot('atlas');
});

check('no page errors', !(b.errors?.length), JSON.stringify(b.errors ?? []));
await b.close();
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
