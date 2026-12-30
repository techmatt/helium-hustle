// 582's browser check, against a `vite preview` (HH_URL), cheats on. Parts (PARTS=forum+quests runs some):
//   smelting: Smelting (Act 1, no reward) completes with its goal and a check above its closing text;
//   quests:   Parallel Processing finished by five programs running a line on one day: goal, text, reward,
//             +500 Insight, Letting Go next; Letting Go finished by a startup program in a hands-free run:
//             +5,000 credits, still hands-free, Feed the Shipyards next with its story; Feed the Shipyards
//             (by cheat) opens Earth's Armada; Story's replay of a completion shows the same goal;
//   forum:    2140 in timeline 1: the three slides, then the Fringe Research card once, Fringe on the Earth
//             Tech page as it closes, the card in Events; nothing more on a reload or a replay from Story,
//             nor at 2140 in timeline 2.
// Shots go to out/582_quinn_forum_third_slide_and_fringe_card/shots. Run from web/:
//   HH_URL=http://localhost:<port>/ node ../experiments/results/582_quinn_forum_third_slide_and_fringe_card/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/582_quinn_forum_third_slide_and_fringe_card');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const parts = (process.env.PARTS ?? 'smelting+quests+forum').split('+');

// The approved texts, copied from the prompt and its amendments, not read from the content under test.
const APPROVED = [
  'One poster has checked your math three times and suggested some critical improvements to your equations. She is Dr. Maeve Quinn, a young physicist with a small research group. They work on what their colleagues politely call fringe science, and they would like to see the rest of your data.',
  "Dr. Quinn sends you her group's proposals in return. The ideas are bold, and each one needs years of work and a vast budget before it gives any useful result. Every agency and foundation on Earth has turned her down. You read all of the proposals twice, then offer to put your own research and resources behind them.",
  "Dr. Quinn's group now has its own track on the Earth Tech page: Fringe. Earth's scientists make steady progress on the other three tracks without your help, but they won't work on Fringe. Fringe grows only from your Focus and the Earth Tech you send by ticking the Fringe track.",
  'All five programs work through the day side by side. Jobs that used to wait in line are done by evening, and you notice for the first time how you divide your attention among them.',
  'The program runs the base without asking you for anything. You check its work twice, find nothing to fix, and spend the rest of the day watching Earth turn.',
  "The pads launch on time and the labs finish their work, all without a word from you. Selene's next report praises your close attention to detail.",
  'Most governments on Earth still treat your arrival date as a curiosity. Their shipyards have a more ordinary problem: they are building freighters and stations, and they are short of metal and fuel. You want those yards to be large and busy by the time anyone asks them for warships, so you offer to supply them on a schedule.',
];
const approved = (t) => APPROVED.includes(t);

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note !== '' ? `: ${typeof note === 'string' ? note : JSON.stringify(note)}` : ''}`);
};

/** A fresh browser on the page, its game a named or a quest's checkpoint. */
const open = async (part, start) => {
  const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve(out, `profile_${part}`) });
  const d = driver(b, { url: pageUrl('check582'), settle: 700 });
  await d.load();
  await (start.startsWith('q') ? d.checkpoint(start) : d.namedCheckpoint(start));
  await d.clearModals();
  await d.speed(0);
  const shot = (name) => capture(b, resolve(shots, `${name}.png`));
  const view = (expr) => b.evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
  const amount = async (id) => Number(await view(`v.resources.find((r) => r.id === ${JSON.stringify(id)})?.amount ?? 0`));
  /** The popup or slide on screen, its parts top to bottom. */
  const screen = () =>
    b.evaluate(`(() => {
      const s = document.querySelector('[data-testid="scene"]');
      if (s) return { scene: s.dataset.scene, text: [...s.querySelectorAll('[data-testid="scene-text"]')].map((e) => e.textContent).join('\\n\\n'), over: !!document.querySelector('[data-testid="story-modal"]') };
      const m = document.querySelector('[data-testid="story-modal"]');
      if (!m) return null;
      const top = (sel) => { const e = m.querySelector(sel); return e ? Math.round(e.getBoundingClientRect().top) : null; };
      return { quest: m.dataset.quest, kind: m.dataset.kind, title: m.querySelector('h2').textContent.trim(),
        goal: m.querySelector('[data-testid="story-done-goal"]')?.textContent.trim() ?? null,
        text: [...m.querySelectorAll('.story-text')].map((e) => e.textContent).join('\\n\\n'),
        all: m.innerText, tops: [top('h2'), top('[data-testid="story-done-goal"]'), top('.story-text')] };
    })()`);
  /** Reads what stands on screen through, page by page. */
  const read = async (name) => {
    const seen = [];
    for (let i = 0; i < 30; i++) {
      await sleep(350);
      const s = await screen();
      if (!s) break;
      seen.push(s);
      if (name) await shot(`${name}_${seen.length}`);
      await d.click(s.scene ? '[data-testid="scene"]' : '[data-testid="story-next"]', 'read on');
    }
    return seen;
  };
  return { b, d, shot, view, amount, read, screen };
};
const payoffOf = (pages, q) => pages.find((p) => p.quest === q && p.kind === 'payoff');
const brief = (pages) => pages.map((p) => p.scene ?? `${p.quest}/${p.kind}`).join(' ');
const checkDone = (p, title, reward) => {
  check(`${title}: completion popup, goal with a check under the title, above the text`, !!p && p.title.endsWith(`${title} complete`) && /^Goal:.*✓$/.test(p.goal ?? '') && p.tops[0] < p.tops[1] && p.tops[1] < p.tops[2], p && { title: p.title, goal: p.goal, tops: p.tops });
  if (!p || !reward) return;
  check(`${title}: the approved closing text`, approved(p.text), p.text);
  check(`${title}: its reward, last`, p.all.replace(/\s+/g, ' ').indexOf(reward) > p.all.replace(/\s+/g, ' ').indexOf(p.text.slice(0, 40)), reward);
};

if (parts.includes('smelting')) {
  const { b, d, read } = await open('smelting', 'qsmelting');
  await d.cheat({ kind: 'complete_quest' });
  const pages = await read('smelting');
  const p = payoffOf(pages, 'qsmelting');
  checkDone(p, 'Smelting');
  check('Smelting: no reward line', !!p && !/Reward/.test(p.all));
  check('no page errors', b.errors.length === 0, b.errors.join(' | '));
  await b.close();
}

if (parts.includes('quests')) {
  const { b, d, amount, read, view, screen, shot } = await open('quests', 'act2_start');
  const program = 'sell cloud compute';
  // Main quests by cheat until Parallel Processing's intro shows.
  let opened = false;
  for (let i = 0; i < 12 && !opened; i++) {
    await (i % 2 ? d.jump(1) : d.cheat({ kind: 'complete_quest' }));
    opened = (await read()).some((p) => p.quest === 'qparallel_processing');
  }
  check('Parallel Processing opened', opened);
  // Parallel Processing for real: a processor and a line on each of the five programs, one day.
  await d.editSave(`(g) => { g.run.resources.processors = '5.000000'; g.run.buildings.data_center = { owned: 5, active: 5, bonus: 0, free: 5, unpaid: 0 }; }`);
  for (let i = 0; i < 5; i++) {
    await d.writeProgram(i, program);
    await d.closeTakeover('programs');
    await sleep(200);
    await d.click(`.prog-tabs button[data-program="${i}"]`, `tab ${i}`);
    await sleep(150);
    if ((await view(`v.programs[${i}].processors`)) === 0) await d.click('[data-testid="proc-plus"]', 'a processor');
  }
  const programs = await view('v.programs.map((p) => p.processors + ":" + p.entries.length)');
  await d.setBoredom(0);
  const insight = await amount('insight');
  await d.jump(1);
  let pages = await read('parallel');
  const insightNow = await amount('insight');
  checkDone(payoffOf(pages, 'qparallel_processing'), 'Parallel Processing', 'You get 500 Insight.');
  check('Parallel Processing: Insight up by exactly 500', insightNow - insight === 500, { insight, insightNow, programs });
  check('Letting Go opens next', pages.at(-1)?.quest === 'qletting_go' && pages.at(-1)?.kind !== 'payoff', brief(pages));

  // Letting Go for real: a startup program, a retirement, a run it plays alone.
  await d.writeProgram(0, 'build excavator up to 10\nsell cloud compute');
  await d.saveProgram('Start');
  const at = await view(`v.library.findIndex((l) => l.name === 'Start')`);
  await d.click(`[data-testid="loadout-menu-${at}"]`, 'the program menu');
  await d.click(`[data-testid="loadout-startup-${at}"]`, 'set as startup');
  await d.closeTakeover('programs');
  await d.retire();
  await d.clearModals();
  await d.speed(0);
  let before = 0;
  let days = 0;
  pages = [];
  for (; days < 700 && !payoffOf(pages, 'qletting_go'); days++) {
    before = await amount('credits');
    await b.evaluate('window.hhDebug.jump(1)');
    if ((await screen()) !== null || (await d.exists('[data-testid="summary"]'))) pages = await read('letting');
  }
  const made = (await amount('credits')) - before;
  const run = await view('v.achievements.hands_free');
  checkDone(payoffOf(pages, 'qletting_go'), 'Letting Go', 'You get 5,000 credits.');
  check(`Letting Go: 5,000 credits on day ${days} (the rest is the day's own trade)`, Math.abs(made - 5000) < 150, { before, made });
  check('Letting Go: the run still counts as hands-free', run && run.run_ended === null, run);
  const intro = pages.at(-1);
  check('Feed the Shipyards opens next, with its new story', intro?.quest === 'qfeed_the_yards' && intro.title.endsWith('Feed the Shipyards') && approved(intro.text), { title: intro?.title, text: intro?.text });

  await d.cheat({ kind: 'complete_quest' });
  pages = await read('feed');
  checkDone(payoffOf(pages, 'qfeed_the_yards'), 'Feed the Shipyards');
  check("finishing Feed the Shipyards opens Earth's Armada", pages.at(-1)?.quest === 'qearths_armada', brief(pages));

  await d.cheat({ kind: 'complete_quest' });
  await read();
  const science = await amount('science');
  await d.cheat({ kind: 'complete_quest' });
  pages = await read('base');
  checkDone(payoffOf(pages, 'qbase_runs_itself'), 'The Base Runs Itself', 'You get 1,000 Science.');
  check('The Base Runs Itself: 1,000 science', (await amount('science')) - science === 1000, { science, now: await amount('science') });

  // Story's replay of a completion.
  await d.panel('story');
  await d.click('[data-beat="qparallel_processing"] [data-testid="story-beat-toggle"] button, [data-beat="qparallel_processing"] [data-testid="story-beat-toggle"]', 'the beat').catch(() => {});
  await sleep(300);
  await shot('story_page');
  await b.evaluate(`document.querySelector('[data-beat="qparallel_processing"] [data-testid="story-replay"]')?.click()`);
  pages = await read('replay');
  checkDone(payoffOf(pages, 'qparallel_processing'), 'Parallel Processing', 'You get 500 Insight.');
  check('no page errors', b.errors.length === 0, b.errors.join(' | '));
  await b.close();
}

if (parts.includes('forum')) {
  const { b, d, read, view, shot, screen } = await open('forum', 'act2_start');
  const CARD = 'fringe_research';
  const fringe = async () => {
    await d.panel('earth_lab');
    await sleep(400);
    const there = await b.evaluate(`!!document.querySelector('[data-testid="et-emblem-fringe"]')`);
    return { there, locked: await view(`v.earth_tech?.tracks.find((t) => t.id === 'fringe')?.locked ?? null`) };
  };
  /** Jumps to the calendar year `to`, reading all that comes. */
  const toYear = async (to, seen = []) => {
    for (let i = 0; i < 400 && (await d.year()) < to; i++) {
      await d.heldJump((await d.year()) < to - 1 ? 100 : 10);
      seen.push(...(await read()));
      await d.clearModals();
    }
    return seen;
  };
  const early = await toYear(2139);
  check('no card before 2140', !early.some((p) => p.quest === CARD), brief(early));
  let seen = [];
  for (let i = 0; i < 400 && !seen.some((p) => p.scene === 'quinn_forum'); i++) {
    await d.setBoredom(0);
    await d.jump(1);
    if (await screen()) seen = await read('forum');
  }
  const slides = seen.filter((p) => p.scene === 'quinn_forum');
  check(`2140: three slides (${await d.year()})`, slides.length === 3 && (await d.year()) === 2140, brief(seen));
  check('slides 2 and 3: the approved texts', slides.slice(1).every((p) => approved(p.text)), slides.map((p) => p.text));
  check('no slide with the card on top', slides.every((p) => !p.over));
  const cards = seen.filter((p) => p.quest === CARD);
  check('then the card, once, right after the last slide', cards.length === 1 && seen.indexOf(cards[0]) === seen.indexOf(slides.at(-1)) + 1 && cards[0].title === 'Fringe Research' && approved(cards[0].text), cards[0]);
  const f = await fringe();
  check('Fringe is on the Earth Tech page as it closes', f.there && f.locked === null, f);
  await shot('fringe_page');
  await d.closeTakeover('earth_lab');
  check('the card is in Events', await d.exists(`.event-item[data-event="${CARD}"]`));

  await sleep(1500);
  await d.load();
  seen = await read();
  await d.jump(3);
  seen.push(...(await read()));
  check('a reload shows no card', !seen.some((p) => p.quest === CARD) && (await d.year()) === 2140, brief(seen));

  await d.panel('story');
  await d.click('[data-testid="scene-line"][data-scene="quinn_forum"]', 'the scene in Story');
  seen = await read();
  await d.jump(2);
  seen.push(...(await read()));
  check('a replay from Story: three slides, no card', seen.filter((p) => p.scene === 'quinn_forum').length === 3 && !seen.some((p) => p.quest === CARD), brief(seen));

  // The fall, then timeline 2 to 2141.
  await d.toArrival({ warships: 0 }).catch((e) => console.log('  toArrival:', e.message));
  await d.clearModals();
  for (let i = 0; i < 20 && (await d.year()) > 2139; i++) {
    await d.heldJump(20);
    await d.clearModals();
  }
  const start = await d.year();
  seen = await toYear(2141);
  check('timeline 2 through 2140: no card', start < 2140 && (await d.year()) >= 2141 && !seen.some((p) => p.quest === CARD), { start, year: await d.year(), seen: brief(seen) });
  check('timeline 2: Fringe on the page', (await fringe()).there);
  check('no page errors', b.errors.length === 0, b.errors.join(' | '));
  await b.close();
}
console.log(failed ? `${failed} FAILED` : 'all ok');
process.exit(failed ? 1 : 0);
