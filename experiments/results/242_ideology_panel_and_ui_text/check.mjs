// 242's browser check against a `vite preview` build (HH_URL): the Ideologies panel shows
// Matt's intro, one card a faction with its effect line (a positive, a negative and a zero
// rank: the scores are set in the autosave, then the page reloads it), no doubled faction
// name, and the Details checkbox (off by default) reveals the effect list, each line with
// its formula on hover. Projects shows its new intro. Shots here and in the Drive folder.
//   HH_URL=http://localhost:<port>/ node experiments/results/242_ideology_panel_and_ui_text/check.mjs
import { copyFileSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const OUT = 'out/242_ideology_panel_and_ui_text';
const SHOTS = resolve(process.env.SHOTS ?? 'experiments/results/242_ideology_panel_and_ui_text');
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; shots stay in this folder (CLAUDE.md, Screenshots)
mkdirSync(SHOTS, { recursive: true });
const b = await launch({ width: 1440, height: 1000, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { waitFor, click, setValue, load, debugMenu, readStory, panel, speed } = d;
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const shot = async (name, clip) => {
  const file = resolve(SHOTS, `242_${name}.png`);
  await capture(b, file, clip ? { clip: { ...clip, scale: 1 } } : {});
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/242_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
const panelBox = async (sel) =>
  evaluate(`(() => { const r = document.querySelector('${sel}').getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: Math.min(r.height, 2000) }; })()`);

await load(url);
await readStory();
await debugMenu();
await setValue('#scenario', 'everything');
await click('#start-scenario');
await sleep(800);
await readStory();
await speed(0);
// Every research, so each tagged building and boredom tool is one the player has seen.
check(await evaluate(`window.hhDebug.cheat({ kind: 'complete_research' })`), 'all research completed (cheat)');
await sleep(1500);

// Scores in the save: Humanist rank 5 (its major effect), Nationalist rank −2, Rationalist 0.
const set = await evaluate(`(() => {
  const s = JSON.parse(localStorage.getItem('hh.save'));
  const st = JSON.parse(s.state);
  st.run.ideology = { nationalist: '-150.000000', humanist: '800.000000', rationalist: '10.000000' };
  s.state = JSON.stringify(st);
  localStorage.setItem('hh.save', JSON.stringify(s));
  // The page saves again as it unloads: block its writes until the reload (a new document).
  Storage.prototype.setItem = () => {};
  return Object.keys(st.run.ideology).length;
})()`);
check(set === 3, 'scores written into the autosave');
await load(url);
await readStory();
await speed(0);
await panel('ideologies');
await sleep(500);

const intro = await evaluate(`document.querySelector('[data-panel="ideologies"] > p.muted')?.textContent.trim()`);
check(
  intro === "Three of Earth's factions watch what you do. Funding one raises its rank, which makes its buildings cheaper and strengthens its own perks, but costs you standing with the other two.",
  `the intro: ${intro}`,
);
const cards = await evaluate(`[...document.querySelectorAll('[data-panel="ideologies"] .axis')].map((a) => ({
  axis: a.dataset.axis, text: a.innerText.replace(/\\s+/g, ' ').trim(),
  effect: a.querySelector('.axis-effect')?.textContent.trim(), rank: a.querySelector('.axis-rank-num')?.textContent.trim(),
  img: [...a.querySelectorAll('img')].map((i) => i.alt) }))`);
console.log(JSON.stringify(cards, null, 1));
check(cards.length === 3, 'one card a faction');
for (const c of cards) {
  const name = c.axis[0].toUpperCase() + c.axis.slice(1);
  const said = (c.text.match(new RegExp(name, 'gi')) ?? []).length;
  check(said === 1 && c.img.every((a) => a === ''), `${c.axis}: its name once (${said}), emblem alt empty`);
}
const card = (a) => cards.find((c) => c.axis === a);
check(/cheaper/.test(card('humanist').effect) && /Dream relief ×1\.61/.test(card('humanist').effect) && /costs only its energy/.test(card('humanist').effect), `Humanist rank 5: ${card('humanist').effect}`);
check(/more expensive/.test(card('nationalist').effect), `Nationalist negative: ${card('nationalist').effect}`);
check(card('rationalist').effect === 'No effect yet.', `Rationalist rank 0: ${card('rationalist').effect}`);
check(
  (await evaluate(`!!document.querySelector('[data-testid="ideology-details"]')`)) === false,
  'Details off by default',
);
await shot('ideologies_cards', await panelBox('[data-panel="ideologies"]'));

await click('[data-testid="ideology-details-toggle"] input');
await sleep(400);
const details = await evaluate(`[...document.querySelectorAll('[data-testid="ideology-details"] li')].map((l) => ({ kind: l.dataset.kind, text: l.textContent.trim(), title: l.title }))`);
console.log(JSON.stringify(details, null, 1));
check(details.length > 0 && details.every((x) => x.title.length > 0), `Details lists ${details.length} effects, each with a formula`);
const kinds = new Set(details.map((x) => x.kind));
check(['price', 'cap', 'relief', 'dream_energy_only', 'fade'].every((k) => kinds.has(k)), `kinds: ${[...kinds].join(', ')}`);
await shot('ideologies_details', await panelBox('[data-panel="ideologies"]'));
// Off again for the next check (kept per browser).
await click('[data-testid="ideology-details-toggle"] input');

await panel('projects');
await sleep(400);
const pIntro = await evaluate(`document.querySelector('[data-panel="projects"] > p.muted')?.textContent.trim()`);
check(pIntro === 'Some projects pay off for the rest of the run, some for the whole timeline, and some forever.', `Projects intro: ${pIntro}`);
const errs = b.errors ?? [];
check(errs.length === 0, `no page errors (${errs.length}): ${errs.slice(0, 3).join(' | ')}`);

console.log('\n' + results.join('\n'));
await b.close();
process.exit(results.some((r) => r.startsWith('FAIL')) ? 1 : 0);
