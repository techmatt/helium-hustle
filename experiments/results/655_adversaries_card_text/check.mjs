// 655's browser check, against a `vite preview` of this tree's build (from the repo root, under a minute):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/655_adversaries_card_text/check.mjs
//
// The Adversaries cards' sentences in each state, at 1280 and 2560 wide, each state the mid-Act 2 checkpoint edited:
// ATLAS not met, met but not noticed this timeline, noticed with no price, with a price, paid off; scouts here, none,
// and after the swarm's arrival; speculators here and away, with and without Threat Forecasting.
// Shots: out/655_adversaries_card_text/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/655_adversaries_card_text');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${ok ? '' : `: ${JSON.stringify(note)}`}`);
};
const b = await launch({ width: 1280, height: 1100, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check655') });

/** Each card's text by part: the `dt` labels' `dd`s, and the lines above them. */
const READ = `(() => {
  const flat = (e) => e ? e.innerText.replace(/\\s+/g, ' ').trim() : null;
  const at = (s) => flat(document.querySelector(s));
  const card = (s) => {
    const c = document.querySelector(s);
    if (!c) return null;
    const facts = {};
    for (const dt of c.querySelectorAll('dt')) facts[flat(dt)] = flat(dt.nextElementSibling);
    return { ...facts, status: flat(c.querySelector('.adv-status')), wide: c.scrollWidth > c.clientWidth };
  };
  const spec = document.querySelector('[data-testid="speculators-countdown"]')?.closest('.adv-card');
  if (spec) spec.id = 'spec-card';
  return {
    atlas: card('[data-testid="adversary-atlas"]'), notice: at('[data-testid="atlas-notice"]'), price: at('[data-testid="atlas-price"]'), paid: at('[data-testid="atlas-paid"]'),
    swarm: card('[data-testid="adversary-swarm"]'), intel: at('[data-testid="adversary-swarm-intel"]'),
    spec: card('#spec-card'), sideways: document.querySelector('[data-panel="adversaries"]').scrollWidth > document.querySelector('[data-panel="adversaries"]').clientWidth,
  };
})()`;

const NEXT = (price, paid) => `{ action: 'land_tax', until: 100, price: '${price}.000000', paid: '${paid}.000000', peak: '${price ? 0.4 : 0}', days: ${price ? 200 : 0} }`;
const ATLAS = (price, paid) => `g.career.atlas = { noticed: 7200, next: ${NEXT(price, paid)}, last_share: '0.000000', landed: 0, asked_total: '0.000000', paid_total: '0.000000' };`;
const MET = `if (!g.career.seen_events.includes('speculators_arrive')) { g.career.seen_events.push('speculators_arrive'); g.career.seen_events.sort(); }`;
const HERE = `g.run.waves.landed = 1; g.run.markets.he3.speculators = '45.000000';`;
const FORECAST = `g.run.research.push('threat_forecasting'); g.run.research.sort(); g.run.waves.credits = ['60000.000000'];`;

const OLD_DRAWN = 'Land you own past 90, once he has noticed you. Land past 300 makes him no stronger.';
const NEW_DRAWN = 'Each land you own from 90 to 300.';
const MORE = 'The more credits you earn, the bigger the next wave.';
const COMES = 'New flights come from 2160 until the swarm arrives.';
const DO = "Each scout raises the swarm's intel every day until it is destroyed. At most 4 can be here at once.";
const WAVE = 'A wave comes every 45 days. It spreads over every market, but most of it goes where your launches paid best since the last wave. The more speculators are on a market, the less its good pays.';
/** What every state's swarm and speculators cards say. */
const same = (r, at) => {
  check(`${at}: Comes`, r.swarm?.Comes === COMES, r.swarm);
  check(`${at}: What they do (scouts)`, r.swarm?.['What they do'] === DO, r.swarm);
  check(`${at}: Counters stay`, r.swarm?.Counters === "Build warships earlier in the timeline. Earth's warships hunt the scouts on their own (see Space).", r.swarm);
  check(`${at}: What they do (speculators)`, r.spec?.['What they do'] === WAVE, r.spec);
};

const STATES = [
  { name: 'atlas-not-met', edit: `g.career.flags = g.career.flags.filter((f) => f !== 'atlas_met');`, read: (r, at) => check(`${at}: no ATLAS card`, r.atlas === null, r.atlas) },
  {
    name: 'not-noticed, no scouts, speculators away', edit: '',
    read: (r, at) => {
      check(`${at}: notice`, r.notice === 'He notices you once you own more than 120 land in a timeline (now 30).', r.notice);
      check(`${at}: price`, r.price === 'ATLAS asks nothing for now.', r.price);
      check(`${at}: Drawn by, the old line`, r.atlas['Drawn by'] === OLD_DRAWN, r.atlas);
      check(`${at}: intel`, r.intel === "Intel rank 0: the swarm's ships will arrive ×1.00 as strong", r.intel);
      check(`${at}: speculators away`, r.spec.status === 'Away' && r.spec['Drawn by'] === MORE, r.spec);
      check(`${at}: no scouts`, r.swarm.status === 'Away', r.swarm);
    },
  },
  {
    name: 'no-price, scouts here, speculators here', edit: `${ATLAS(0, 0)} ${HERE} g.saga.timeline.day = 21899; g.saga.timeline.swarm.intel = '2100.000000';`, jump: 1,
    read: (r, at) => {
      check(`${at}: notice`, r.notice === 'You own 30 land.', r.notice);
      check(`${at}: price`, r.price === 'His next action will do nothing: you had too little land when he chose it.', r.price);
      check(`${at}: Drawn by`, r.atlas['Drawn by'] === NEW_DRAWN, r.atlas);
      check(`${at}: intel`, r.intel === "Intel rank 1: the swarm's ships will arrive ×1.05 as strong", r.intel);
      check(`${at}: scouts here`, r.swarm.status === 'Active', r.swarm);
      check(`${at}: speculators here`, r.spec.status === 'Active' && r.spec['Drawn by'] === MORE, r.spec);
    },
  },
  {
    name: 'price, Threat Forecasting, speculators here', edit: `${ATLAS(1290, 640)} ${HERE} ${FORECAST}`,
    read: (r, at) => {
      check(`${at}: price`, r.price === 'ATLAS wants 1,290 fresh Insight before his next action. Paid in full, that action is 90% less effective.', r.price);
      check(`${at}: notice`, r.notice === 'You own 30 land.', r.notice);
      check(`${at}: paid so far`, /^Paid so far: 640 of 1,290 /.test(r.paid), r.paid);
      check(`${at}: Drawn by`, r.atlas['Drawn by'] === NEW_DRAWN, r.atlas);
      check(`${at}: speculators, Drawn by`, new RegExp(`^${MORE.replace('.', '\\.')} One speculator comes for every 600 of them(, before your talents make the wave smaller)?\\.$`).test(r.spec['Drawn by']), r.spec);
    },
  },
  {
    name: 'paid-off, Threat Forecasting, speculators away', edit: `${ATLAS(1290, 1290)} ${FORECAST}`,
    read: (r, at) => {
      check(`${at}: price`, r.price === 'ATLAS is paid off: he has all 1,290 Insight he wanted, and his next action is 90% less effective. All new Insight is yours until he names his next price.', r.price);
      check(`${at}: Drawn by`, r.atlas['Drawn by'] === NEW_DRAWN, r.atlas);
      check(`${at}: notice`, r.notice === 'You own 30 land.', r.notice);
      check(`${at}: speculators away`, r.spec.status === 'Away', r.spec);
    },
  },
  {
    name: 'arrived', edit: `g.saga.timeline.day = g.saga.timeline.arrival; g.saga.timeline.battle.begun = true; g.saga.timeline.battle.next = g.saga.timeline.day + 300; g.saga.timeline.swarm.intel = '2100.000000';`,
    read: (r, at) => check(`${at}: intel, the old line`, r.intel === "Intel rank 1: the arrival's ships are ×1.05 as strong against human ships", r.intel),
  },
];

try {
  await d.load();
  await d.cheats();
  for (const [i, s] of STATES.entries()) {
    await d.namedCheckpoint('mid_act2');
    await d.clearModals();
    await d.editSave(`(g) => { ${MET} ${s.edit} }`);
    if (s.jump) await d.jump(s.jump);
    await d.clearModals();
    await d.panel('adversaries');
    for (const width of [1280, 2560]) {
      const size = { width, deviceScaleFactor: 1, mobile: false };
      await send('Emulation.setDeviceMetricsOverride', { ...size, height: 1700 });
      await sleep(250);
      const at = `${s.name}, ${width}`;
      const r = await evaluate(READ);
      s.read(r, at);
      same(r, at);
      check(`${at}: nothing wider than its card`, !r.sideways && !r.atlas?.wide && !r.swarm?.wide && !r.spec?.wide, r);
      await capture(b, resolve(shots, `${i}-${width}.png`));
    }
  }
  check('no page errors', b.errors.length === 0, b.errors);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await capture(b, resolve(shots, 'failed.png'));
}
await b.close();
console.log(failed ? `FAILED ${failed}` : 'PASSED');
process.exit(failed ? 1 : 0);
