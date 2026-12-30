// 592's browser check of the `until done:` goals (research cheapest, a skipped `set pads`, a skipped
// `pick`), against a `vite preview` (HH_URL). HH_SIDE=main reads the build before the rule: the same
// steps, the old outcomes. From the repo root:
//   HH_URL=http://localhost:<port>/ HH_SIDE=new node experiments/results/592_research_cheapest_goal/check.mjs
// Shots go to out/592_research_cheapest_goal/shots.
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const side = process.env.HH_SIDE ?? 'new';
const now = side !== 'main';
const out = resolve('out/592_research_cheapest_goal');
mkdirSync(resolve(out, 'shots'), { recursive: true });
const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve(out, `profile-${side}`) });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check592'), settle: 500 });
let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const owned = async () => {
  await sleep(1300); // The save is written at most once a second.
  return evaluate(`JSON.parse(JSON.parse(localStorage.getItem('hh.save')).state).run.research`);
};
/** A day played, any popup or scene it opened read away (one holds the next day). */
const playDay = async () => {
  await d.jump(1);
  await sleep(150);
  await d.clearModals();
};
const tab = () => evaluate(`(() => { const p = window.hhDebug.program(0); return { entry: p.entry, outcomes: p.outcomes, met: p.targets_met, light: JSON.stringify(p.status ?? null) }; })()`);
const write = async (text) => {
  // Emptied first: an edit keeps the pointer on a line the new program has too.
  await d.writeProgram(0, '');
  await d.writeProgram(0, text);
  const red = await evaluate(`window.hhDebug.program(0).entries.filter((e) => e.op === 'unparsed').length`);
  if (red) throw new Error(`red lines in ${text}`);
  const locked = await evaluate(`window.hhDebug.program(0).locked`);
  if (locked.some(Boolean)) console.log('LOCKED', JSON.stringify(locked), 'in', JSON.stringify(text));
};

const UNDER = ['basic_blueprints', 'advanced_blueprints', 'proving_grounds_charter', 'geopolitical_intelligence'];
const ABOVE = 'momentum_tether';
await d.load();
await d.setCheats(true);
await d.namedCheckpoint('act2_start');
await d.clearModals();
await d.speed(0);
await d.ownKept();
await d.writeProgram(0, '');
const all = await evaluate(`window.hhDebug.view().research.map((x) => x.id)`);
await d.editSave(`(g) => {
  g.run.research = ${q(all)}.filter((id) => !${q([...UNDER, ABOVE])}.includes(id)).sort();
  g.run.resources.science = '100000.000000';
  if (!g.run.enabled_panels.includes('research')) g.run.enabled_panels = [...g.run.enabled_panels, 'research'].sort();
  g.run.programs.forEach((p, i) => { p.processors = i ? 0 : 1; p.entries = []; p.entry = 0; p.step = 0; });
}`);
const cards = await evaluate(`window.hhDebug.view().research.filter((x) => ${q([...UNDER, ABOVE])}.includes(x.id)).map((x) => [x.id, x.price ?? x.cost])`);
console.log('on sale:', JSON.stringify(cards));

// Matt's program, a line after it that tells it went on.
await write('until done:\n  research cheapest below 1000\n9x idle');
const steps = [];
let left = 0;
for (let day = 1; day <= 12 && !left; day++) {
  await playDay();
  await sleep(200);
  const has = await owned();
  steps.push(`${day}: ${UNDER.filter((x) => has.includes(x)).length}`);
  if (process.env.HH_DEBUG) console.log(day, JSON.stringify(await tab()), await evaluate(`JSON.stringify(window.hhDebug.program(0).results)`));
  if ((await tab()).entry === 2) left = day;
  if (day === 2) await capture(b, resolve(out, `shots/${side}-mid.png`));
}
const has = await owned();
const got = UNDER.filter((x) => has.includes(x));
console.log('days, bought under 1000:', steps.join(', '), '; left the block on day', left);
check(now ? 'every item under 1000 bought, then on to the next line' : 'main leaves after one purchase', left > 0 && got.length === (now ? UNDER.length : 1), got.join(', '));
check('the dearer one is left', !has.includes(ABOVE));
const met = (await tab()).met[1];
check('its target', met === (now ? true : null), String(met));
await d.click('[data-testid="mode-blocks"]', 'Blocks');
await sleep(400);
const tint = await evaluate(`document.querySelector('[data-takeover="programs"] .lines > li[data-line="1"]').hasAttribute('data-target-met')`);
check('its Blocks tint', tint === now, String(tint));
await capture(b, resolve(out, `shots/${side}-blocks.png`));

// Under a false `if`: a pad to switch never holds the block; a row to pick does until it is picked.
const ends = async (line, days = 10) => {
  await write(`until done:\n  if credits < 1\n    ${line}\n30x idle`);
  if ((await tab()).entry === 3) throw new Error('the pointer starts past the block');
  for (let i = 0; i < days; i++) {
    await playDay();
    await sleep(120);
    if ((await tab()).entry === 3) return true;
  }
  return false;
};
await d.editSave(`(g) => {
  g.run.buildings.launch_pad = { owned: 2, active: 2, bonus: 0, free: 0, unpaid: 0 };
  g.run.pads = [0, 1].map(() => ({ good: null, paused: false, cargo: '0.000000', cooldown: 0 }));
  g.run.resources.credits = '100000.000000';
}`);
check('a skipped set pads', (await ends('set pads propellant 2')) === now);
check('a skipped pick, its row not picked', (await ends('pick fringe dividends')) === !now);
// The row reached and picked by a line of its own.
if (!(await d.cheat({ kind: 'earth_tech_row', upgrade: 'fringe_first' }))) throw new Error('the earth_tech_row cheat was refused');
await write('pick fringe dividends\n9x idle');
await playDay();
check('its row picked by a pick line', (await tab()).outcomes[0] === 'ran', JSON.stringify((await tab()).outcomes));
check('a skipped pick, its row picked', await ends('pick fringe dividends'));
console.log(failed ? `${failed} FAILED` : 'all ok');
await b.close();
process.exit(failed ? 1 : 0);
