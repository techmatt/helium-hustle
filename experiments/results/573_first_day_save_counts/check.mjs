// 573's browser check: on a run's first day, what Letting Go and The Base Runs Itself say of the run,
// in the right column and on Story's card, and that the step they name makes it count. Against a
// `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ node experiments/results/573_first_day_save_counts/check.mjs
// HH_QUEST (qletting_go or qbase_runs_itself; default both, ~1 min) runs one quest's half: the two can
// run side by side. Output (shots, log) goes to out/573_first_day_save_counts/check/<quest or both>/.
// Exit 1 on a FAIL.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { start, edit } from '../../../web/scripts/engine.mjs';

const QUEST = process.env.HH_QUEST;
const here = resolve('out/573_first_day_save_counts/check', QUEST ?? 'both');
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

const MAIN = ['qpower_boot_sequence', 'qsmelting', 'qfirst_shipment', 'qfull_load', 'qtrade', 'qa_voice', 'qdeep_space_telescope', 'qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qfeed_the_yards', 'qletting_go', 'qearths_armada', 'qbase_runs_itself'];
/** Mid-Act 2's start at main quest `quest`, no side quest open, Program A empty, the Library as `library`. */
const at = (quest, library) =>
  edit(start('mid_act2'), (g) => {
    const done = new Set(g.career.completed_quests.filter((x) => !MAIN.includes(x)));
    for (const x of MAIN.slice(0, MAIN.indexOf(quest))) done.add(x);
    g.career.completed_quests = [...done].sort();
    // 595: the run counts for a quest that was open as it began.
    if (['qletting_go', 'qbase_runs_itself'].includes(quest)) g.run.quest_at_start = quest;
    for (const p of g.run.programs) {
      Object.assign(p, { entries: [], entry: 0, step: 0 });
      delete p.source;
      delete p.saved;
    }
    if (!library) g.career.library = [];
  });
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
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
/** Every place the reason shows now: [standing, text]. */
const shown = () => evaluate(`[...document.querySelectorAll('[data-testid="quest-run"]')].map((e) => [e.dataset.standing, e.innerText.replace(/\\s+/g, ' ').trim()])`);
/** The reason in the right column, then with Story open too: `standing` everywhere, `words` in each. */
const says = async (name, standing, words) => {
  await d.closeTakeover('programs').catch(() => {});
  const right = await shown();
  await d.panel('story');
  await sleep(400);
  const story = await shown();
  await shot(name.replace(/\W+/g, '-'));
  await d.closeTakeover('story').catch(() => {});
  const ok = right.length > 0 && story.length > right.length - 1 && [...right, ...story].every(([s, t]) => s === standing && t.includes(words));
  check(name, ok, [await view('[v.quest.id, v.day]'), right, story]);
};
const library = async () => {
  await d.panel('programs');
  if ((await evaluate(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await d.click('[data-testid="library-fold"]');
  await sleep(200);
};
const slot = (name) => view(`v.library.findIndex((l) => l.name === ${q(name)})`);
const mark = async (name) => {
  await library();
  const i = await slot(name);
  await d.click(`[data-testid="loadout-menu-${i}"]`);
  await d.click(`[data-testid="loadout-startup-${i}"]`);
  await sleep(300);
};
const rowDo = async (what, name) => {
  await library();
  await d.programTab(0);
  const i = await slot(name);
  const button = `[data-testid="loadout-${what === 'save' ? 'overwrite' : what}-${i}"]`;
  await d.click(button);
  await sleep(200);
  // Another row's Save asks "Overwrite?" first.
  if (what === 'save' && (await evaluate(`document.querySelector(${q(button)}).innerText.includes('?')`))) await d.click(button);
  await sleep(300);
};
const nextRun = async () => {
  await d.closeTakeover('programs').catch(() => {});
  await d.retire();
  await d.clearModals();
  await d.speed(0);
};
const type = async (text) => {
  await d.openText();
  await d.programTab(0);
  await evaluate(`(() => { const a = document.querySelector('[data-testid="text-editor-area"]'); a.focus(); a.select(); document.execCommand('insertText', false, ${q(text)}); })()`);
};
const COUNTS = 'This run counts';
const OVER = "Save Program A's edits over your startup program";

try {
  await d.load();
  await d.setCheats(true);
  for (const quest of QUEST ? [QUEST] : ['qletting_go', 'qbase_runs_itself']) {
    const w = (s) => `${quest} ${s}`;
    // Nothing saved: each reason in turn, each step done.
    await serve(at(quest, false));
    await says(w('nothing saved'), 'not_yet', 'Write a program in Program A');
    await d.writeProgram(0, '5x sell cloud compute');
    await says(w('lines, nothing saved'), 'not_yet', 'Save Program A to the Library');
    await library();
    await d.saveProgram('Mine');
    await says(w('saved, no mark'), 'not_yet', 'Mark the saved program in Program A');
    await library();
    await d.click(`[data-testid="loadout-menu-0"]`);
    await d.click(`[data-testid="loadout-delete-0"]`);
    await sleep(300);
    await says(w('its saved copy deleted'), 'not_yet', 'Save Program A to the Library');
    await library();
    await d.saveProgram('Mine');
    await d.writeProgram(0, '6x sell cloud compute');
    await says(w('edited, no mark'), 'not_yet', 'Mark a saved program as Startup');
    await mark('Mine');
    await says(w('marked, on its edits'), 'not_yet', OVER);
    await rowDo('load', 'Mine');
    await says(w('and loaded'), 'counts', COUNTS);

    // Held back by edits at a run's start, then saved over.
    await d.jump(1);
    await d.writeProgram(0, '7x sell cloud compute');
    await nextRun();
    check(w('Program A is held back'), (await view('v.programs[0].unsaved')) && (await view('v.day')) <= 1, await view('[v.day, v.programs[0].light, v.programs[0].unsaved]'));
    await says(w('held back'), 'not_yet', OVER);
    await rowDo('save', 'Mine');
    await says(w('saved over it'), 'counts', COUNTS);
    await d.jump(2);
    await says(w('two days on'), 'counts', COUNTS);

    // Held back, a day played, then saved over: too late.
    await d.writeProgram(0, '8x sell cloud compute');
    await nextRun();
    await d.jump(1);
    await rowDo('save', 'Mine');
    await says(w('saved over it on day two'), 'not_loaded', "didn't load when it began");

    // Emptied on the first day: a load is asked for, and works.
    await d.writeProgram(0, '9x sell cloud compute');
    await nextRun();
    await d.writeProgram(0, '');
    await says(w('emptied'), 'not_yet', 'Load your startup program');
    await rowDo('load', 'Mine');
    await says(w('emptied, then loaded'), 'counts', COUNTS);

    // Text typed and saved before it applies itself.
    await d.jump(1);
    await d.writeProgram(0, '2x sell cloud compute');
    await nextRun();
    await library();
    await type('3x sell cloud compute');
    await rowDo('save', 'Mine');
    await says(w('a Text draft saved over it'), 'counts', COUNTS);
    check(w('the draft was saved'), (await view(`JSON.stringify(v.library.find((l) => l.name === 'Mine'))`)).includes('3'), await view(`v.library.find((l) => l.name === 'Mine')`));
  }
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
