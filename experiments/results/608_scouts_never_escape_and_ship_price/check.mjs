// 608's browser check, against a `vite preview` (HH_URL), after `npm run build` (~4 min; HH_PART=quest skips to timeline 2, ~20 s, its ship count unread: no scout seen yet):
//   HH_URL=http://localhost:<port>/ node experiments/results/608_scouts_never_escape_and_ship_price/check.mjs
// One career from the Act 2 start. Timeline 1: a retirement across 2160 opens on First Contact, its scout at full hull,
// with The First Kill still to come; then to the arrival, Earth's ships gone for a while and every scout's hull kept up
// (the save is edited), so the 4 the game allows are reached: never a fifth, and no text on Space, Adversaries or
// the activity feed says a scout can leave. Timeline 2: A Ship of Your Own pays 2,000 Science and adds no second ship.
// Shots: out/<item>/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/608_scouts_never_escape_and_ship_price');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const LEAVES = /[^.\n]*(escap|teleport|scouts? (can |will |may )?(leaves?|left|depart|go home)|slip(s|ped)? away)[^.\n]*/gi;

const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile'), portBase: 9360 });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check608'), settle: 500 });
const view = (js) => evaluate(`((v) => (${js}))(window.hhDebug.view())`);
const inner = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const leaving = new Set();
/** Every word on the page and in its hovers. */
const read = async () => {
  const text = await evaluate(`document.body.innerText + '\\n' + [...document.querySelectorAll('[data-tip], [title]')].map((x) => (x.dataset.tip ?? '') + ' ' + (x.title ?? '')).join('\\n')`);
  for (const m of text.match(LEAVES) ?? []) leaving.add(m.trim());
  return text.length;
};
const scouts = () => view('(v.swarm?.scouts ?? []).map((s) => ({ n: s.number, wave: s.wave, hull: Number(s.hull), max: Number(s.max_hull) }))');
try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.heldJump(1);
  await d.clearModals();
  // To within a year of the first flight, then a retirement across it. The checkpoint's calendar is timeline 1's.
  const seen = [];
  const on = async (kind) => {
    const id = await evaluate(`document.querySelector('[data-testid="scene"]')?.dataset.scene ?? document.querySelector('[data-testid="story-modal"]')?.dataset.quest ?? null`);
    if (seen.at(-1)?.id !== id || seen.at(-1)?.kind !== kind) seen.push({ kind, id, scouts: await scouts() });
    if (id === 'scouts_first') await shot('first_contact');
    await read();
  };
  while ((await d.year()) < 2159) {
    await d.heldJump((await d.year()) < 2157 ? 200 : 60);
    await d.clearModals();
  }
  if (process.env.HH_PART !== 'quest') {
  const none = await scouts();
  check('no scout before the retirement', none.length === 0, `in ${await d.year()}`);
  await d.retire();
  await d.clearModals({ on });
  const after = await scouts();
  check('the retirement crosses 2160', (await d.year()) >= 2160, String(await d.year()));
  check('the new run opens on First Contact', seen.some((s) => s.id === 'scouts_first'), seen.map((s) => `${s.kind}:${s.id}`).join(', '));
  check('no First Kill with it', !seen.some((s) => /kill/i.test(s.id ?? '')));
  check('its scout at full hull', after.length >= 1 && after[0].wave === 1 && after[0].hull === after[0].max, JSON.stringify(after));
  await d.panel('space');
  await sleep(400);
  await read();
  await shot('space_first');
  await d.closeTakeover('space');
  // To The First Kill, played on.
  let killed = null;
  for (let i = 0; i < 40 && !killed; i++) {
    await d.heldJump(60);
    await d.clearModals({ on });
    if (seen.some((s) => /kill/i.test(s.id ?? ''))) killed = await d.year();
  }
  check('The First Kill comes later, in the run', killed !== null, String(killed));
  // The most: no ships, and hulls kept up, so every flight piles on the last.
  let most = 0;
  let tries = 0;
  let years = [];
  // No boredom from here: a forced retirement's gap would skip years of it.
  await d.cheat({ kind: 'boost', production: '1', research: '1', boredom: '0' });
  for (; tries < 60 && !(await d.atArrival()); tries++) {
    if ((await d.year()) >= 2198) break;
    await d.editSave(`(g) => { const w = g.saga.timeline.swarm; w.ships = []; w.building = []; }`);
    await d.heldJump(200);
    await d.clearModals({ on });
    const now = await scouts();
    if (now.length > most) years.push(`${now.length} in ${await d.year()} (${now.map((s) => `flight ${s.wave}`).join(', ')})`);
    most = Math.max(most, now.length);
    if (tries % 6 === 0) {
      await d.panel('space');
      await sleep(200);
      await evaluate(`document.querySelectorAll('details').forEach((x) => x.setAttribute('open', ''))`);
      await read();
      if (now.length === 4) await shot('space_four');
      const rows = await evaluate(`document.querySelectorAll('[data-testid="space-scouts"] .space-scout').length`);
      check(`Space shows ${now.length} scout rows`, rows === now.length, String(await d.year()));
      await d.closeTakeover('space');
      await d.panel('adversaries');
      await sleep(200);
      await read();
      await shot('adversaries');
      await d.closeTakeover('adversaries');
    }
  }
  check('4 at once at the most, and reached', most === 4, years.join('; '));
  await d.panel('adversaries');
  await sleep(200);
  const adv = await inner('[data-testid="adversary-swarm"]');
  check('the Adversaries card says the most there can be', /At most 4/.test(adv ?? ''), adv?.slice(0, 900));
  await d.closeTakeover('adversaries');
  }
  // Timeline 2: A Ship of Your Own.
  await d.toArrival({ warships: 0 });
  await d.clearModals({ on });
  await d.heldJump(1);
  await d.clearModals({ on });
  await d.speed(0);
  check('timeline 2', (await view('v.saga.timeline.number')) === 2);
  await d.panel('projects');
  await sleep(300);
  const quest = await view(`v.side_quests.find((q) => q.id === 'qship_of_your_own') ?? null`);
  check('A Ship of Your Own says its science', /2,000 Science/.test(JSON.stringify(quest)), JSON.stringify(quest).slice(0, 400));
  const goods = await view(`Object.keys(v.projects.find((p) => p.id === 'ship_cutter').costs)`);
  for (const good of goods) await d.grant(good, 5000);
  await sleep(200);
  const own = () => view(`({ science: Number(v.resources.find((r) => r.id === 'science')?.amount ?? 0), ships: v.swarm?.ships.length ?? -1 })`);
  const before = await own();
  // A day or two of real funding, then its price cut to what is paid: the ship is done the next day.
  await evaluate(`[...document.querySelectorAll('.card.project[data-id="ship_cutter"] button')].filter((x) => x.textContent.trim() === 'Max').forEach((x) => x.click())`);
  await shot('ship_cutter');
  await d.heldJump(2);
  await d.cheat({ kind: 'project_costs', project: 'ship_cutter', costs: Object.fromEntries(goods.map((x) => [x, '1'])) });
  const texts = [];
  for (let i = 0; i < 4 && !texts.some((x) => /Your first warship/.test(x ?? '')); i++) {
    await d.heldJump(1);
    await d.clearModals({ on: async (kind) => { if (kind === 'story') texts.push(await inner('[data-testid="story-modal"]')); } });
  }
  const then = await own();
  check('it completes, with its payoff', texts.some((t) => /Your first warship lifts off/.test(t ?? '')), texts.join(' | ').slice(0, 500));
  check('2,000 Science', then.science - before.science >= 2000 && then.science - before.science < 2100, `${before.science} to ${then.science}`);
  check('one ship, its own', before.ships >= 0 && then.ships - before.ships === 1, `${before.ships} to ${then.ships}`);
  check('no text says a scout can leave', leaving.size === 0, [...leaving].join(' | '));
  check('no page errors', (b.errors ?? []).length === 0, JSON.stringify(b.errors ?? []));
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failed ? `${failed} FAILED` : 'ALL OK');
process.exit(failed ? 1 : 0);
