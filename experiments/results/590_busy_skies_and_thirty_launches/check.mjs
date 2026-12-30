// 590: Feed the Shipyards at 30 full pads, and Busy Skies (`qearths_armada`), in the page.
// Act 2's start, main quests by cheat up to Feed the Shipyards, then full pads launched by hand: 12 leave it
// open, 29 and a half too, 30 finish it; Busy Skies opens with Matt's text and the Ships group; its completion
// shows the payoff. Then every view is read for the old name.
// Run from web/ against a `vite preview`: HH_URL=http://localhost:<port>/ node ../experiments/results/590_busy_skies_and_thirty_launches/check.mjs
// Shots go to out/590_busy_skies_and_thirty_launches/check/. About a minute.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/590_busy_skies_and_thirty_launches/check');
mkdirSync(out, { recursive: true });

// Copied from the prompt, not read from the content under test.
const STORY = [
  'With the yards supplied, governments bring out plans they had put off for years: larger stations, regular flights to the Moon, and ships to travel farther out. Each plan needs patrol ships to go with it, and every admiral asks for a few more than the last one did.',
  'You encourage all of them. Your launches and the technology you send to Earth keep the yards busy, and you could also build ships of your own on the Moon.',
];
const PAYOFF = 'The patrol ships take up their routes between Earth, the stations and the Moon. You can see several of them from the base.';
const OLD = /Armada/; // The quest's id, lowercase, stays.

let failures = 0;
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, 'profile') });
const page = driver(b, { url: pageUrl('check590'), settle: 700, readyMs: 30000 });
const { evaluate } = b;
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const quest = () => view(`v.quest && { id: v.quest.id, now: Number(v.quest.progress?.now ?? -1), target: Number(v.quest.progress?.target ?? -1) }`);
const ships = () => view(`v.projects.filter((p) => ['ship_tender', 'ship_hornet', 'ship_cutter'].includes(p.id) && p.unlocked).length`);
/** Reads the popups on screen through. */
const read = async (name) => {
  const seen = [];
  for (let i = 0; i < 30; i++) {
    await sleep(350);
    if (await page.exists('[data-testid="scene"]')) {
      await page.click('[data-testid="scene"]', 'a slide');
      continue;
    }
    if (!(await page.exists('[data-testid="story-modal"]'))) break;
    seen.push(
      await evaluate(`(() => {
        const m = document.querySelector('[data-testid="story-modal"]');
        return { quest: m.dataset.quest, kind: m.dataset.kind, title: m.querySelector('h2').textContent.trim(),
          text: [...m.querySelectorAll('.story-text')].map((e) => e.innerText).join('\\n\\n'), all: m.innerText.replace(/\\s+/g, ' ') };
      })()`),
    );
    if (name) await capture(b, resolve(out, `${name}_${seen.length}.png`));
    await page.click('[data-testid="story-next"]', 'read on');
  }
  return seen;
};
const PADS = 10;
/** Launches `cargoes`, a pad each, by hand on one day, then plays the day out. */
const fly = async (cargoes, name) => {
  await page.editSave(`(g) => {
    g.run.pads = Array.from({ length: ${PADS} }, (_, i) => ({ good: 'titanium', paused: false, cargo: ${JSON.stringify(cargoes)}[i] ?? '0.000000', cooldown: 0 }));
    g.run.buildings.launch_pad = { owned: ${PADS}, active: ${PADS}, bonus: 0, free: 0, unpaid: 0 };
    g.run.buildings.battery = { owned: 40, active: 40, bonus: 0, free: 40, unpaid: 0 };
    g.run.buildings.solar_panel = { owned: 100, active: 100, bonus: 0, free: 100, unpaid: 0 };
    g.run.resources.propellant = '500.000000';
    g.run.resources.energy = '2000.000000';
    g.run.programs.forEach((p) => { p.entries = []; p.entry = 0; p.step = 0; });
  }`);
  await page.panel('launch_pads');
  for (let i = 0; i < cargoes.length; i++) {
    await page.click(`[data-testid="launch-${i}"]`, `launch ${i}`);
    await sleep(120);
  }
  await evaluate('window.hhDebug.jump(1)');
  return read(name);
};

try {
  await page.load();
  await page.namedCheckpoint('act2_start');
  await page.clearModals();
  await page.speed(0);

  let intro;
  for (let i = 0; i < 16 && !intro; i++) {
    await (i % 2 ? page.jump(1) : page.cheat({ kind: 'complete_quest' }));
    intro = (await read()).find((p) => p.quest === 'qfeed_the_yards' && p.kind !== 'payoff');
  }
  check(intro?.all.includes('Launch 30 full pads while this quest is open'), `Feed the Shipyards' intro: ${intro?.title}: ${intro?.all.match(/Goal:.*/)?.[0]}`);
  check((await ships()) === 0, 'the Ships group is closed');
  const full = '100.000000'; // A pad's cargo; the counts below would be off were it not full.
  await fly(Array(10).fill(full));
  let seen = await fly(Array(2).fill(full));
  let q = await quest();
  check(q.id === 'qfeed_the_yards' && q.now === 12 && q.target === 30 && !seen.length, `after 12 full launches it is still open: ${JSON.stringify(q)}`);
  const box = await evaluate(`document.querySelector('[data-testid="quest"]').innerText.replace(/\\s+/g, ' ')`);
  check(box.includes('Launch 30 full pads'), `the quest box: ${box}`);
  await capture(b, resolve(out, 'twelve.png'));
  await fly(Array(10).fill(full));
  seen = await fly([...Array(7).fill(full), '50.000000']);
  q = await quest();
  check(q.id === 'qfeed_the_yards' && q.now === 29, `after 29 full and a half (shown whole): ${JSON.stringify(q)}`);
  seen = await fly(['50.000000'], 'opens');
  const done = seen.find((p) => p.quest === 'qfeed_the_yards');
  const next = seen.find((p) => p.quest === 'qearths_armada');
  check(!!done && done.title.includes('Feed the Shipyards'), `30 finish it: ${done?.title}`);
  check(next?.title === '2.6 — Busy Skies', `it opens "${next?.title}"`);
  check(next?.text === STORY.join('\n\n'), `with Matt's story: ${JSON.stringify(next?.text)}`);
  check(next?.all.includes("Grow Earth's fleet to the strength of the arrival's first wave."), 'its goal stands');
  await page.panel('projects');
  await sleep(300);
  const projects = await evaluate('document.body.innerText');
  check((await ships()) === 3 && /Tender/.test(projects) && /Hornet/.test(projects) && /Cutter/.test(projects), 'the Ships group is on the Projects screen');
  await capture(b, resolve(out, 'ships.png'));

  // The old name, in everything the engine shows and in each view on screen.
  const old = [];
  if (OLD.test(await view(`JSON.stringify(v)`))) old.push('the view');
  const panels = await evaluate(`[...document.querySelectorAll('.nav-tile')].map((e) => e.dataset.panel ?? e.dataset.nav ?? e.id)`);
  for (const p of panels.filter(Boolean)) {
    await page.panel(p);
    await sleep(350);
    if (OLD.test(await evaluate('document.body.innerText'))) old.push(p);
    await page.closeTakeover(p).catch(() => {});
  }
  check(panels.filter(Boolean).length > 5 && !old.length, `no "Armada" in ${panels.join(', ')}${old.length ? `; found in ${old.join(', ')}` : ''}`);

  await page.cheat({ kind: 'complete_quest' });
  const end = (await read('payoff')).find((p) => p.quest === 'qearths_armada' && p.kind === 'payoff');
  check(end?.text === PAYOFF && end.title.includes('Busy Skies'), `the payoff: ${end?.title}: ${JSON.stringify(end?.text)}`);
  check(b.errors.length === 0, `page errors: ${JSON.stringify(b.errors)}`);
} catch (e) {
  await capture(b, resolve(out, 'failed.png'));
  throw e;
} finally {
  await b.close();
}
console.log(failures ? `${failures} FAILED` : 'all ok');
process.exit(failures ? 1 : 0);
