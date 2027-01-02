// Story, scenes, big beats and popups (story.ts), and that Act 1's quests carry pictures. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import {
  anyScenePages,
  beatPages,
  calendarYear,
  clearTold,
  completionPages,
  endsScene,
  eventPages,
  newTold,
  paragraphsOf,
  projectPages,
  replayPages,
  scenePages,
  sideQuestPages,
  summaryUp,
  tellPages,
} from '../../src/story.ts';
import { act1Quests, content } from '../content.mjs';
import { tally } from './setup.mjs';

// That every quest picture and every building, project, research, nav and resource row has
// its file under src/assets/ is hh-core's fast-lane test (crates/hh-core/src/tests/art.rs, 362).
// Every Act 1 quest (the chain before Act 2's opener, numbered by the engine, with Smelting
// since 288; no side quest since 513: 1.c, Blueprints for Everyone, went in 129, and 288
// moved 1.b and 1.d to Act 2 as 2.a and 2.b) carries one.
const act1 = act1Quests();
assert.equal(act1.length, 8, 'Act 1 has 8 quests');
assert.ok(!content('events.json').some((e) => /^1\./.test(e.beat ?? '')), 'and no side quest');
for (const e of act1) assert.ok(e.picture, `${e.beat ?? e.title} ${e.id} carries a picture`);
tally.n += act1.length;

// Act scenes (story.ts `scenePages`, docs/rulings/story-ui.md *Act scenes*): a new game opens
// on Act 1's, replacing its first quest's intro; an act boundary plays the next act's after
// the finished quest's completion, alone and last; each once a career, never under the
// autopilot or at a load.
{
  const slide = (id, o = {}) => ({ id, card: false, image: id, title: '', text: `${id} text`, view: null, pan: null, ...o });
  const sc = (id, act, quest) => ({ id, act, name: id, quest, title: quest, summary: ['Where.', 'Now.'], goal: 'Go.', picture: null, slides: [slide(`${id}_card`, { card: true, title: `Act ${act}`, text: '' }), slide(`${id}_1`)] });
  const scenes = [sc('act1', 1, 'q1'), sc('act2', 2, 'q2')];
  const opts = { pilot: false, hideSeen: true, scenes };
  const q1 = { id: 'q1', title: 'Q1', goal: 'Do it.', story: ['Begin.'], picture: null, act: 1 };
  const fresh = { run: 1, day: 0, story: [], event_texts: [], project_done: [], quest: q1, completed_quests: [], saga: { ended: 0 } };
  const t = newTold();
  const opening = tellPages(fresh, 'intro', t, opts);
  assert.deepEqual(opening.map((p) => [p.quest, p.kind, p.task]), [['act1', 'slide', undefined], ['act1', 'slide', undefined], ['q1', 'story', 'Go.']], 'a new game: the card, the slides, the objective modal (no intro)');
  assert.equal(opening[2].text, 'Where.\n\nNow.');
  assert.deepEqual([...t.scenes], ['act1']);
  const q2 = { ...q1, id: 'q2', act: 2 };
  const done1 = { id: 'q1', title: 'Q1', summary: '', goal: 'Do it.', reward: '', effect: '', body: '', chain: true, story: ['Begin.'], payoff: ['Paid.'], picture: null };
  const boundary = { ...fresh, day: 9, quest: q2, story: [done1], event_texts: [{ id: 'e', title: 'E', summary: 'e line', goal: '', reward: '', effect: '', body: '' }], completed_quests: ['q1'] };
  const shift = tellPages(boundary, 'play', t, opts);
  assert.deepEqual(shift.map((p) => [p.quest, p.kind]), [['e', 'story'], ['q1', 'payoff'], ['act2', 'slide'], ['act2', 'slide'], ['q2', 'story']], 'a boundary: the trigger popups, the completion, then the scene alone');
  assert.equal(shift[1].close, 'Continue');
  const again = newTold();
  again.scenes.add('act1');
  assert.deepEqual(tellPages(fresh, 'intro', again, opts).map((p) => p.kind), ['story'], 'a scene already played: the intro as before');
  const pilot = newTold();
  pilot.lastQuest = 'q1';
  pilot.lastAct = 1;
  tellPages(boundary, 'play', pilot, { ...opts, pilot: true });
  assert.deepEqual([...pilot.scenes], [], 'the autopilot plays no scene');
  // ...nor does one play later mid-act, there or after a load (a save from before scenes).
  const q3 = { ...q1, id: 'q3', act: 2 };
  const done2 = { ...done1, id: 'q2', payoff: [] };
  const inAct = { ...boundary, quest: q3, story: [done2], event_texts: [], completed_quests: ['q1', 'q2'] };
  assert.deepEqual(tellPages(inAct, 'play', pilot, opts).map((p) => p.quest), ['q2', 'q3'], 'after the autopilot: no scene mid-act');
  const loaded = newTold();
  tellPages({ ...boundary, story: [], event_texts: [] }, 'load', loaded, opts);
  assert.deepEqual(tellPages(inAct, 'play', loaded, opts).map((p) => p.kind), ['payoff', 'story'], 'after a load: no scene mid-act');
  // One tell finishing the act's last quest and its first: the scene stands in for the
  // first's intro, before its completion.
  const jump = newTold();
  jump.lastQuest = 'q1';
  jump.lastAct = 1;
  const both = tellPages({ ...inAct, story: [done1, done2] }, 'play', jump, opts);
  assert.deepEqual(both.map((p) => [p.quest, p.kind]), [['q1', 'payoff'], ['act2', 'slide'], ['act2', 'slide'], ['q2', 'story'], ['q2', 'payoff'], ['q3', 'story']], 'a jump across: completion, scene, then the rest');
  assert.deepEqual(scenePages(scenes[0]).at(-1).picture, null);
  // 261: an objective's own painting (a scene panel) replaces its quest's picture.
  const painted = scenePages({ ...scenes[1], picture: 'quest_pic', panel: 'countdown' }).at(-1);
  assert.deepEqual([painted.picture, painted.panel], [null, 'countdown'], "an objective's panel replaces its quest's picture");
  assert.deepEqual(scenePages({ ...scenes[1], picture: 'quest_pic', panel: null }).at(-1).picture, 'quest_pic');
  tally.n += 1;
}

// 638: a new system's card pops up once, also where the run ended the day after it (the engine fires it
// again in the new run, for Events) with "Hide popups for events you've already seen" off.
{
  const e = (id, shows) => ({ id, title: id, summary: '', goal: '', reward: '', effect: '', body: 'B.', day: 3, shows });
  const v = (run) => ({ run, day: 5, story: [], event_texts: [e('card', { panel: 'projects' }), e('burnout', null)], project_done: [], quest: null, completed_quests: [], saga: { ended: 0 } });
  const opts = { pilot: false, hideSeen: false, scenes: [] };
  const t = newTold();
  assert.deepEqual([1, 2].map((run) => tellPages(v(run), 'play', t, opts).map((p) => p.quest)), [['card', 'burnout'], ['burnout']]);
  tally.n += 1;
}

// Ahead of Schedule (564): the main quests a win skipped are told by one popup, after the win's
// own popup and scene, and by none of their own; nothing at a load or under the autopilot.
{
  const q = (id, o = {}) => ({ id, title: id.toUpperCase(), summary: '', goal: 'Do.', reward: '', effect: '', body: '', chain: true, skipped: true, story: ['Begin.'], payoff: ['Paid.'], picture: null, ...o });
  const story = [q('letting_go'), q('yards', { reward: 'More output.' }), q('base_runs'), q('encounter', { skipped: false })];
  const next = { id: 'next_act', act: 3, name: 'next_act', quest: 'next', title: 'next', summary: ['Now.'], goal: 'Go.', picture: null, slides: [{ id: 'next_1', card: false, image: 'next_1', title: '', text: 'x', view: null, pan: null }] };
  const v = { run: 9, day: 5, story, event_texts: [], project_done: [], quest: { id: 'next', title: 'Next', goal: 'Go.', story: ['On.'], picture: null, act: 3 }, completed_quests: story.map((s) => s.id), saga: { ended: 1 } };
  const opts = { pilot: false, hideSeen: true, scenes: [next] };
  const told = () => Object.assign(newTold(), { lastQuest: 'letting_go', lastAct: 2 });
  const t = told();
  const pages = tellPages(v, 'play', t, opts);
  assert.deepEqual(pages.map((p) => p.quest), ['encounter', 'encounter', 'next_act', 'next', 'ahead_of_schedule'], "the win's popups and scene, then one page");
  const last = pages.at(-1);
  assert.deepEqual([last.title, last.close], ['Ahead of Schedule', 'OK']);
  assert.deepEqual(last.ahead.map((a) => [a.title, a.reward]), [['LETTING_GO', ''], ['YARDS', 'More output.'], ['BASE_RUNS', '']]);
  assert.deepEqual(tellPages(v, 'play', t, opts), [], 'once');
  assert.deepEqual(tellPages(v, 'load', told(), opts), [], 'a load: nothing');
  assert.deepEqual(tellPages(v, 'play', told(), { ...opts, pilot: true }), [], 'the autopilot: nothing');
  tally.n += 6;
}

// Big beats (story.ts `beatsDue`, 215): a fall beat at each fall in its span, a modal beat one
// normal modal with its painting, a year beat once a timeline when the calendar hook gives a
// year (`calendarYear`: the engine's `saga.year`, 216; null in Act 1), nothing at a load or
// under the autopilot; a played beat's id is what Story's Scenes lists.
{
  const slide = (id) => ({ id, card: false, image: id, title: '', text: `${id} text`, view: null, pan: null });
  const beat = (id, trigger, slides, modal = false) => ({ id, act: null, trigger, modal, name: id, quest: '', title: '', summary: [], goal: '', picture: null, slides: slides.map(slide) });
  const scenes = [
    beat('forum', { on: 'year', year: 2140, timelines: { from: 1, to: 1 } }, ['f1', 'f2']),
    beat('first_fall', { on: 'fall', falls: { from: 1, to: 1 } }, ['a', 'b']),
    beat('fall_again', { on: 'fall', falls: { from: 2 } }, ['m'], true),
    beat('forum_short', { on: 'year', year: 2140, timelines: { from: 3 } }, ['s']),
  ];
  const fell = (n) => Array.from({ length: n }, () => ({ outcome: 'fell' }));
  const view = (falls, timeline = 1, extra = []) => ({ run: 3, day: 5, story: [], event_texts: [], project_done: [], quest: null, completed_quests: ['q0'], saga: { ended: falls, history: [...fell(falls), ...extra], timeline: { number: timeline } } });
  const opts = (o = {}) => ({ pilot: false, hideSeen: true, scenes, ...o });
  const t = newTold();
  assert.deepEqual(tellPages(view(0), 'load', t, opts()), [], 'a load: nothing');
  assert.equal(calendarYear(view(0)), null, 'Act 1: no calendar year');
  assert.equal(calendarYear({ saga: { year: 2140 } }), 2140, "Act 2: the engine's year");
  assert.deepEqual(tellPages(view(0), 'play', t, opts()), [], 'no year: the forum waits');
  // The real hook: the forum comes at 2140 in timeline 1 on its own (216).
  const real = newTold();
  const at = (year) => ({ ...view(0), saga: { ...view(0).saga, year } });
  tellPages(at(2139), 'load', real, opts({ calendar: calendarYear }));
  assert.deepEqual(tellPages(at(2139), 'play', real, opts({ calendar: calendarYear })), [], '2139: not yet');
  assert.deepEqual(tellPages(at(2140), 'play', real, opts({ calendar: calendarYear })).map((p) => p.quest), ['forum', 'forum'], '2140: the forum, on its own');
  // Fringe's card (582), due with the scene: after its last slide, and before nothing else due.
  const text = (id, after_scene) => ({ id, title: id, summary: '', goal: '', reward: '', effect: '', body: 'B.', day: 3, after_scene });
  const met = newTold();
  tellPages(at(2139), 'load', met, opts({ calendar: calendarYear }));
  const both = { ...at(2140), event_texts: [text('fringe_research', 'forum'), text('burnout', null)] };
  const order = tellPages(both, 'play', met, opts({ calendar: calendarYear })).map((p) => p.quest);
  assert.deepEqual(order, ['burnout', 'forum', 'forum', 'fringe_research'], 'the scene, then its card');
  assert.deepEqual(tellPages(both, 'play', met, opts({ calendar: calendarYear })), [], 'once');
  assert.deepEqual(tellPages(both, 'load', newTold(), opts({ calendar: calendarYear })), [], 'not at a load');
  assert.equal(tellPages(both, 'play', (() => { const n = newTold(); tellPages(at(2139), 'load', n, opts({ calendar: calendarYear })); return n; })(), opts({ calendar: calendarYear })).at(-1).follows, 'forum', "the chain's end leads where the scene's does");
  // Its scene not due (a career already past it): no popup, now or later (594).
  const late = { ...at(2140), event_texts: [text('fringe_research', 'elsewhere')] };
  const past = newTold();
  tellPages(at(2139), 'load', past, opts({ calendar: calendarYear }));
  assert.deepEqual(tellPages(late, 'play', past, opts({ calendar: calendarYear })).map((p) => p.quest), ['forum', 'forum'], 'a late card is only listed');
  assert.deepEqual(tellPages(late, 'play', past, opts({ calendar: calendarYear })), [], '...for good');
  // After a quest's completion popup, before the next quest's intro, and only then (594: The Cortex's).
  const ac = { ...text('cortex_card', null), after_quest: 'qac' };
  const qac = { ...text('qac', null), chain: true, story: ['S.'], payoff: ['P.'], goal: 'G.' };
  const done = { id: 'ac', name: 'AC', day: 3, completion: 1, costs: {} };
  const other = { id: 'b', name: 'B', day: 3, completion: 1, costs: {} };
  const withProject = { ...at(2130), story: [qac], event_texts: [ac], project_done: [done, other] };
  const fresh = () => { const n = newTold(); tellPages(at(2130), 'load', n, opts()); return n; };
  const names = (x) => tellPages(x, 'play', fresh(), opts()).map((p) => p.quest).filter((q, i, all) => q !== all[i - 1]);
  assert.deepEqual(names(withProject), ['ac', 'b', 'qac', 'cortex_card'], "the project's, the quest's, its card");
  assert.deepEqual(names({ ...withProject, quest: { ...qac, id: 'qnext', act: null } }), ['ac', 'b', 'qac', 'cortex_card', 'qnext'], "before the next quest's intro");
  assert.deepEqual(names({ ...withProject, story: [], project_done: [] }), [], 'no quest due: only listed');
  // The quest skipped by a win: after Ahead of Schedule, still once.
  const skipped = names({ ...at(2130), story: [{ ...qac, skipped: true }], event_texts: [ac] });
  assert.equal(skipped.length, 2);
  assert.equal(skipped[1], 'cortex_card', 'after Ahead of Schedule');
  // After an act scene's objective modal (594: Earth Tech's).
  const act = { id: 'act2', act: 2, trigger: null, modal: false, name: 'A', quest: 'q2', title: 'The Countdown', summary: ['S.'], goal: 'G.', picture: null, slides: [slide('x')] };
  const inAct = (n, extra = {}) => ({ ...view(0), quest: { id: `q${n}`, act: n, title: 'Q', goal: 'G.', story: ['T.'] }, ...extra });
  const crossing = newTold();
  tellPages(inAct(1), 'load', crossing, opts({ scenes: [act] }));
  assert.deepEqual(tellPages(inAct(2, { event_texts: [text('earth_tech_card', 'act2')] }), 'play', crossing, opts({ scenes: [act] })).map((p) => p.quest), ['act2', 'q2', 'earth_tech_card'], "the act's scene, its objective, the card");
  tally.n += 4;
  const first = tellPages(view(1, 2), 'play', t, opts());
  assert.deepEqual(first.map((p) => [p.quest, p.kind]), [['first_fall', 'slide'], ['first_fall', 'slide']], 'the first fall: its scene, no objective');
  assert.deepEqual(tellPages(view(1, 2), 'play', t, opts()), [], 'once');
  // 609: the quest a fall opens is told after the timeline summary: its pages wait for it.
  const opened = newTold();
  tellPages(view(0), 'load', opened, opts());
  const skies = { ...view(1, 2), quest: { id: 'skies', act: 2, title: 'Q', goal: 'G.', story: ['T.'] } };
  const told = tellPages(skies, 'play', opened, opts({ ending: true }));
  assert.deepEqual(told.map((p) => [p.quest, !!p.afterSummary]), [['first_fall', false], ['first_fall', false], ['skies', true]], 'the fall, then its quest');
  const up = (phase, storyPages) => summaryUp({ fall: phase && { phase }, storyPages });
  assert.deepEqual([up('story', told), up('summary', told), up('summary', told.slice(2)), up('summary', []), up(null, [])], [false, false, true, true, false], "the summary shows once the fall's own pages are read");
  // 609: the first arrival won plays the act's end once a career; a load past it plays nothing.
  const end = [beat('act2_end', { on: 'won' }, ['a2_end1', 'a2_close'])];
  const w = newTold();
  tellPages(view(1, 2), 'load', w, opts({ scenes: end }));
  const won = (n) => view(1, 2 + n, Array.from({ length: n }, () => ({ outcome: 'won' })));
  assert.deepEqual(tellPages(won(1), 'play', w, opts({ scenes: end })).map((p) => p.quest), ['act2_end', 'act2_end'], 'the first win: its slides');
  assert.deepEqual(tellPages(won(2), 'play', w, opts({ scenes: end })), [], 'once a career');
  assert.deepEqual(tellPages(won(1), 'load', newTold(), opts({ scenes: end })), [], 'a load past it: nothing');
  // 623: the quest that win finishes shows its completion before the ending, so the scene has the last word.
  const last = { ...text('qlast', null), chain: true, story: ['S.'], goal: 'G.', payoff: ['P.'], reward: '' };
  const over = newTold();
  tellPages(view(1, 2), 'load', over, opts({ scenes: end }));
  over.lastQuest = 'qlast';
  const ending = tellPages({ ...won(1), story: [last], quest: null, no_quest: 'story_over' }, 'play', over, opts({ scenes: end, ending: true }));
  assert.deepEqual(ending.map((p) => [p.quest, p.kind]), [['qlast', 'payoff'], ['act2_end', 'slide'], ['act2_end', 'slide']], 'its completion, then the ending');
  assert.deepEqual([ending[0].text, ending[0].doneGoal, ending[0].close], ['P.', 'G.', 'Continue'], 'its closing text, its goal, and a scene to follow');
  tally.n += 7;
  const second = tellPages(view(2, 3), 'play', t, opts());
  assert.deepEqual(second.map((p) => [p.quest, p.kind, p.panel, p.close, p.title]), [['fall_again', 'story', 'm', 'OK', 'fall_again']], 'a later fall: one modal, its painting');
  assert.equal(tellPages(view(3, 4), 'play', t, opts()).length, 1, 'every later fall');
  assert.deepEqual(tellPages(view(3, 4, [{ outcome: 'won' }]), 'play', t, opts()), [], 'a timeline won is no fall');
  assert.ok(t.scenes.has('first_fall') && t.scenes.has('fall_again') && !t.scenes.has('forum'), 'played beats count as played');
  // The calendar hook given a year: the forum in timeline 1 once, the short form each timeline from 3.
  const cal = (y) => opts({ calendar: () => y });
  const y = newTold();
  tellPages(view(0), 'load', y, cal(2139));
  assert.deepEqual(tellPages(view(0), 'play', y, cal(2139)), [], 'before the year');
  assert.deepEqual(tellPages(view(0), 'play', y, cal(2140)).map((p) => p.quest), ['forum', 'forum'], 'the year comes: the forum');
  assert.deepEqual(tellPages(view(0), 'play', y, cal(2141)), [], 'once a timeline');
  assert.deepEqual(tellPages(view(2, 2), 'play', y, cal(2140)).map((p) => p.quest), ['first_fall', 'first_fall', 'fall_again'], 'two falls in one tell: each its beat; timeline 2: not the forum (nor the short form)');
  assert.deepEqual(tellPages(view(2, 3), 'play', y, cal(2140)).map((p) => p.quest), ['forum_short'], 'timeline 3: the short form');
  assert.deepEqual(tellPages(view(3, 4), 'play', y, cal(2140)).map((p) => p.quest), ['fall_again', 'forum_short'], 'and again in timeline 4');
  // Under the autopilot the occasion passes unplayed; a load marks what has come.
  const p = newTold();
  tellPages(view(0), 'load', p, opts());
  assert.deepEqual(tellPages(view(1, 2), 'play', p, opts({ pilot: true })), []);
  assert.ok(!p.scenes.has('first_fall'), 'the autopilot: not played');
  assert.deepEqual(tellPages(view(1, 2), 'play', p, opts()), [], '...nor later');
  const l = newTold();
  assert.deepEqual(tellPages(view(1, 2), 'load', l, cal(2150)), [], 'a load past the year and a fall: nothing');
  assert.deepEqual(tellPages(view(1, 2), 'play', l, cal(2150)), []);
  assert.deepEqual(beatPages(scenes[1]).map((p) => p.slide.id), ['a', 'b']);
  // 478: Pause stands on a big beat's last slide, never on an act scene's (its modal has it).
  const two = beatPages(scenes[1]);
  assert.deepEqual([endsScene(two, scenes), endsScene(two.slice(1), scenes)], [false, true]);
  assert.equal(endsScene([two[1], { quest: 'q', kind: 'story' }], scenes), true, 'another page due after it');
  assert.equal(endsScene([{ quest: 'act9', kind: 'slide' }, { quest: 'q', kind: 'story' }], [{ id: 'act9', trigger: null }]), false);
  assert.deepEqual(anyScenePages(scenes[2]).map((p) => p.kind), ['story']);
  // A kill beat (261, Matt): the first scout destroyed in any timeline, once a career; a
  // timeline whose kill passed unplayed (the autopilot) leaves it to the next.
  const fk = [beat('first_kill', { on: 'scout_kills', kills: { from: 1, to: 1 }, timelines: { from: 1 } }, ['k1', 'k2'])];
  const kv = (timeline, destroyed) => ({ ...view(timeline - 1, timeline), swarm: { waves: 1, destroyed } });
  const k = newTold();
  tellPages(kv(1, 0), 'load', k, opts({ scenes: fk }));
  assert.deepEqual(tellPages(kv(1, 1), 'play', k, opts({ scenes: fk, pilot: true })), [], 'timeline 1: the autopilot kill');
  assert.deepEqual(tellPages(kv(2, 0), 'play', k, opts({ scenes: fk })), []);
  assert.deepEqual(tellPages(kv(2, 1), 'play', k, opts({ scenes: fk })).map((p) => p.quest), ['first_kill', 'first_kill'], "timeline 2's first kill: the beat");
  assert.deepEqual(tellPages(kv(3, 0), 'play', k, opts({ scenes: fk })), []);
  assert.deepEqual(tellPages(kv(3, 1), 'play', k, opts({ scenes: fk })), [], 'once a career');
  // Cheats' Play scene (the id alone) doesn't use it up.
  const c = newTold();
  tellPages(kv(1, 0), 'load', c, opts({ scenes: fk }));
  c.scenes.add('first_kill');
  assert.deepEqual(tellPages(kv(1, 1), 'play', c, opts({ scenes: fk })).map((p) => p.quest), ['first_kill', 'first_kill'], 'after a cheat preview: the real kill still plays it');
  // ATLAS met (306): the beat once a career, when the view first has him; a load with him
  // already met plays nothing.
  const am = [beat('atlas_first', { on: 'atlas_met' }, ['atlas_1', 'atlas_2'])];
  const av = (timeline, met) => ({ ...view(timeline - 1, timeline), atlas: met ? { countdown: 30 } : null });
  const a = newTold();
  tellPages(av(1, false), 'load', a, opts({ scenes: am }));
  assert.deepEqual(tellPages(av(1, false), 'play', a, opts({ scenes: am })), [], 'not met: nothing');
  assert.deepEqual(tellPages(av(1, true), 'play', a, opts({ scenes: am })).map((p) => p.quest), ['atlas_first', 'atlas_first'], 'met: his two slides');
  assert.deepEqual(tellPages(av(2, true), 'play', a, opts({ scenes: am })), [], 'once a career');
  const al = newTold();
  assert.deepEqual(tellPages(av(2, true), 'load', al, opts({ scenes: am })), [], 'a load past it: nothing');
  assert.deepEqual(tellPages(av(2, true), 'play', al, opts({ scenes: am })), []);
  tally.n += 1;
}

// The story modal's popups (story.ts `tellPages`): each told once per run, a seen event hidden
// with "Hide popups" on, nothing marked seen under the autopilot or at a load.
{
  const ev = (id) => ({ id, title: id, summary: `${id} line`, goal: '', reward: '', effect: 'It grows.', body: '' });
  const view = (run, events, quest = null, done = [], ended = 0) => ({ run, day: 5, story: [], event_texts: events, project_done: done, quest, completed_quests: ['q0'], saga: { ended } });
  const opts = (o = {}) => ({ pilot: false, hideSeen: true, ...o });
  const t = newTold();
  const first = tellPages(view(1, [ev('burnout')]), 'play', t, opts());
  assert.equal(first.length, 1);
  assert.equal(first[0].text, 'burnout line');
  assert.equal(first[0].effect, 'It grows.');
  assert.equal(tellPages(view(1, [ev('burnout')]), 'play', t, opts()).length, 0, 'told once a run');
  assert.equal(tellPages(view(2, [ev('burnout')]), 'play', t, opts()).length, 0, 'seen: hidden with Hide popups on');
  assert.equal(tellPages(view(3, [ev('burnout')]), 'play', t, opts({ hideSeen: false })).length, 1, 'seen: shown with it off');
  const quiet = newTold();
  assert.equal(tellPages(view(1, [ev('a')]), 'play', quiet, opts({ pilot: true })).length, 0);
  assert.equal(tellPages(view(1, [ev('b')]), 'load', quiet, opts()).length, 0);
  assert.deepEqual([...quiet.seenPopups], [], 'the autopilot and a load mark nothing seen');
  assert.equal(tellPages(view(1, [{ ...ev('c'), quiet: true }]), 'play', quiet, opts({ hideSeen: false })).length, 0, 'a quiet one is only listed (635)');
  assert.deepEqual([...quiet.seenPopups], [], 'nor marked seen');
  const q = { id: 'q1', title: 'Q1', summary: '', goal: 'Do it.', reward: '', effect: '', body: '', story: ['Begin.'], picture: null };
  const opened = tellPages(view(1, [], q), 'play', newTold(), opts());
  assert.deepEqual(opened.map((p) => [p.text, p.task]), [['Begin.', 'Do it.']], 'a new quest opens with its task last');
  assert.equal(opened.at(-1).close, undefined, 'a quest intro ends on Begin');
  // A quest boundary is two modals (139): the finished quest's completion (its payoff if
  // any, then its own reward, if any) and the next quest's intro (its story, its goal
  // last, never a reward).
  const done0 = (payoff, reward = '20 propellant.') => ({ id: 'q0', title: 'Q0', summary: '', goal: 'Did.', reward, effect: '', body: '', chain: true, story: ['Was.'], payoff, picture: null });
  const q2 = { ...q, reward: 'Its own.', story: ['One.', 'Two.\n\nTwo, second paragraph.'] };
  const shift = (payoff, reward) => {
    const tt = newTold();
    tt.lastQuest = 'q0';
    return tellPages({ ...view(1, [], q2), story: [done0(payoff, reward)] }, 'play', tt, opts());
  };
  const rows = (ps) => ps.map((p) => [p.quest, p.kind, p.text, p.task, p.reward]);
  const intro = [
    ['q1', 'story', 'One.', undefined, undefined],
    ['q1', 'story', 'Two.\n\nTwo, second paragraph.', 'Do it.', undefined],
  ];
  const bare = shift([]);
  assert.deepEqual(rows(bare), [['q0', 'payoff', '', undefined, '20 propellant.'], ...intro], 'no payoff: a completion of its title and reward, then the intro');
  assert.deepEqual(paragraphsOf(bare[2].text), ['Two.', 'Two, second paragraph.'], 'a panel keeps its paragraphs');
  assert.deepEqual(rows(shift(['Paid.'])), [['q0', 'payoff', 'Paid.', undefined, '20 propellant.'], ...intro], 'a payoff carries its own reward');
  assert.deepEqual(rows(shift(['Paid.'], '')), [['q0', 'payoff', 'Paid.', undefined, undefined], ...intro], 'no reward: no Reward line');
  assert.equal(shift([])[0].close, 'Continue', 'a completion ends on its own button');
  const alone = newTold();
  alone.lastQuest = 'q0';
  assert.equal(tellPages({ ...view(1, []), story: [done0([])] }, 'play', alone, opts()).at(-1).close, 'OK', 'a completion nothing follows closes on OK');
  // One finished though its turn never came (629: the engine gives no story): its completion alone, then the
  // next quest's intro; its replay is the completion too.
  const unopened = { ...done0(['Paid.']), story: [] };
  const only = tellPages({ ...view(1, [], q2), story: [unopened] }, 'play', newTold(), opts());
  assert.deepEqual(rows(only), [['q0', 'payoff', 'Paid.', undefined, '20 propellant.'], ...intro], 'never opened: no opening page');
  assert.equal(only[0].doneGoal, 'Did.', 'its goal met');
  assert.deepEqual(rows(replayPages(unopened)), [['q0', 'payoff', 'Paid.', undefined, '20 propellant.']], 'nor in its replay');
  // A chain quest that opened and finished between two redraws, or in one day's check (633), gets its intro, then its completion.
  const skipped = tellPages({ ...view(1, [], q2), story: [done0(['Paid.'])] }, 'play', newTold(), opts());
  assert.deepEqual(skipped.map((p) => [p.quest, p.kind, p.task, p.reward]).slice(0, 2), [['q0', 'story', 'Did.', undefined], ['q0', 'payoff', undefined, '20 propellant.']], 'skipped: its intro, then its completion');
  // Replay (Story): the intro, then the completion; a side quest's popup: its goal only.
  assert.deepEqual(rows(replayPages(done0([]))), [['q0', 'story', 'Was.', 'Did.', undefined], ['q0', 'payoff', '', undefined, '20 propellant.']], 'replay: intro, then completion');
  assert.deepEqual(rows(sideQuestPages({ ...q2, story: [] })), [['q1', 'story', '', 'Do it.', undefined]], 'a side quest popup: its goal, no reward');
  const pd0 = { id: 'p0', name: 'P0', day: 4, completion: 1, costs: { credits: '100' } };
  const side = tellPages({ ...view(1, []), story: [{ ...done0([]), id: 's1', chain: false }] }, 'play', newTold(), opts());
  assert.deepEqual(rows(side), [['s1', 'payoff', '', undefined, '20 propellant.']], 'a side completion: no story stand-in');
  // Due together (140): the trigger-based popups first (a side quest, an event, a project),
  // then the boundary last and unbroken: the completion, then the next quest's intro.
  {
    const tt = newTold();
    tt.lastQuest = 'q0';
    const all = tellPages({ ...view(1, [ev('beat')], q2, [pd0]), story: [done0([]), { ...done0([]), id: 's1', chain: false }] }, 'play', tt, opts());
    assert.deepEqual(
      all.map((p) => [p.quest ?? p.title, p.kind]),
      [['s1', 'payoff'], ['beat', 'story'], ['p0', 'payoff'], ['q0', 'payoff'], ['q1', 'story'], ['q1', 'story']],
      'triggers first, then the completion and the intro together',
    );
  }
  // A project completion: its own popup each completion, never at a load or under the pilot.
  const pd = (completion) => ({ id: 'p1', name: 'P1', day: 4, completion, costs: { credits: '100' } });
  const pt = newTold();
  assert.equal(tellPages(view(1, [], null, [pd(1)]), 'load', pt, opts()).length, 0, 'a load tells no project');
  const done2 = tellPages(view(1, [], null, [pd(1), pd(2)]), 'play', pt, opts());
  assert.deepEqual(done2.map((p) => [p.title, p.project?.id]), [['P1', 'p1']], 'the second completion pops up alone');
  assert.equal(tellPages(view(1, [], null, [pd(1), pd(2)]), 'play', pt, opts()).length, 0, 'told once');
  assert.equal(tellPages(view(2, [], null, [pd(1)]), 'play', pt, opts({ pilot: true })).length, 0, 'nothing under the pilot');
  assert.equal(tellPages(view(3, [], null, [pd(1)]), 'play', pt, opts()).length, 1, 'a run project again next run');
  // 667: a ship's popup is its class's first in a timeline; a later one tells nothing, then or after.
  const ship = (completion) => ({ ...pd(completion), id: 'ship_hornet', name: 'Hornet', ship: { id: 'hornet', flagship: false, story: 'S.', ships: completion, before: '0', after: '5' } });
  const firstShip = tellPages(view(4, [], null, [ship(1)]), 'play', pt, opts());
  assert.deepEqual(firstShip.map((p) => [p.title, p.project.completion, p.project.ship.id]), [['Hornet', 1, 'hornet']]);
  assert.equal(tellPages(view(4, [], null, [ship(1), ship(2)]), 'play', pt, opts()).length, 0, 'the second Hornet opens nothing');
  assert.equal(tellPages(view(5, [], null, [ship(3)]), 'play', pt, opts()).length, 0, 'nor a later run of the timeline');
  assert.equal(tellPages(view(1, [], null, [ship(1)], 2), 'play', pt, opts()).length, 1, "the next timeline's first");
  assert.equal(projectPages(ship(2))[0].project.completion, 2, 'its Events line opens it');
  // A new timeline starts again at run 1: its completions and events are new (134).
  assert.equal(tellPages(view(1, [], null, [pd(1)], 1), 'play', pt, opts()).length, 1, 'run 1 of the next timeline');
  assert.equal(tellPages(view(1, [ev('late')], null, [], 1), 'play', pt, opts()).length, 1, 'an event in the next timeline');
  assert.equal(tellPages(view(1, [ev('late')], null, [], 1), 'play', pt, opts()).length, 0, 'told once there too');
  clearTold(t);
  assert.equal(t.seenPopups.size + t.stories.size, 0);
  tally.n += 29;
}

// One text per purpose (Matt, 141): Burnout's popup is both its story panels, the effect on the
// last; a side quest's payoff (2.h, amendment #4248) heads its completion, its Reward under it.
{
  const burnout = { id: 'boredom_bites', title: 'Burnout', summary: 's', goal: '', reward: '', effect: 'It grows.', body: '', story: ['One.', 'Two.'] };
  const pages = eventPages(burnout);
  assert.deepEqual(pages.map((p) => p.text), ['One.', 'Two.']);
  assert.ok(!pages[0].effect && pages[1].effect === 'It grows.');
  // A system card's picture is on its first page, when it fires and opened again alike (603).
  const shows = { panel: 'cortex', adversary: null, tracks: [] };
  assert.deepEqual(eventPages({ ...burnout, shows }).map((p) => p.shows), [shows, undefined]);
  const side = { id: 'qbig_launch', title: '2.h', summary: '', goal: 'Do.', reward: 'More pay.', effect: '', body: '', chain: false, story: ['Begin.'], payoff: ['Paid.'], picture: null };
  const done = completionPages(side, 'OK');
  assert.equal(done.length, 1);
  assert.deepEqual([done[0].kind, done[0].text, done[0].reward], ['payoff', 'Paid.', 'More pay.']);
  // The goal, met, heads every page of a completion: a side quest's (357) and a main quest's (582).
  const main = completionPages({ ...side, chain: true, reward: '', payoff: ['One.', 'Two.'] }, 'Continue');
  assert.deepEqual([done[0].doneGoal, ...main.map((p) => p.doneGoal)], ['Do.', 'Do.', 'Do.']);
  assert.equal(completionPages({ ...side, chain: true, payoff: [] }, 'OK')[0].doneGoal, 'Do.', 'no closing text: the goal still');
  assert.equal(replayPages({ ...side, chain: true }).at(-1).doneGoal, 'Do.', "Story's replay too");
  // Live: a side quest completed this tick pops its completion through tellPages.
  const live = tellPages({ run: 1, day: 5, story: [side], event_texts: [], project_done: [], quest: null, completed_quests: ['qbig_launch'], saga: { ended: 0 } }, 'play', newTold(), { pilot: false, hideSeen: true });
  assert.deepEqual(live.map((p) => [p.quest, p.kind, p.text, p.reward]), [['qbig_launch', 'payoff', 'Paid.', 'More pay.']]);
  tally.n += 9;
}
