// 587's browser check against a `vite preview` (HH_URL): the Meditation Gardens' effectiveness on the
// Garden's card and in Dream's relief hover (G), and Compact's picture at the right panel's foot (P).
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/587_garden_effectiveness/check.mjs
// Shots and the log: out/587_garden_effectiveness/check/. About a minute; ONLY=G or P runs one.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/587_garden_effectiveness/check');
mkdirSync(out, { recursive: true });
const ONLY = process.env.ONLY ?? 'GP';
const log = [];
let failures = 0;
const say = (s) => { console.log(s); log.push(s); };
const check = (what, ok, note) => { say(`${ok ? 'ok  ' : 'FAIL'} ${what}${note === undefined ? '' : `: ${typeof note === 'string' ? note : JSON.stringify(note)}`}`); if (!ok) failures++; };

const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: Number(process.env.PORT_BASE ?? 9500) });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check587'), settle: 500, readyMs: 30000 });
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const size = async (width, height) => {
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await sleep(400);
};
await d.load();
await d.namedCheckpoint('act2_start');
await d.clearModals();
await d.speed(0);

const GARDEN = '.card.building[data-id="meditation_garden"]';
/** A base with `n` Gardens, energy to spare and Dream open. */
const gardens = (n) => d.editSave(`(g) => {
  const own = (n) => ({ owned: n, active: n, bonus: 0, free: n, unpaid: 0 });
  g.saga.timeline.earth_tech.reached.meditation_garden_tech = 0;
  g.saga.timeline.earth_tech.reached.meditation_garden_build = 0;
  g.career.flags = [...new Set([...g.career.flags, 'meditation_garden'])].sort();
  g.run.research = [...new Set([...g.run.research, 'dream_protocols'])].sort();
  Object.assign(g.run.buildings, { meditation_garden: own(${n}), solar_panel: own(60), battery: own(10), storage_depot: own(8), data_center: own(4) });
  delete g.run.garden_lost;
  Object.assign(g.run.resources, { boredom: '400.000000', energy: '300.000000', he3: '40.000000', land: '200.000000', credits: '4000.000000', regolith: '200.000000' });
  for (const p of g.run.programs) Object.assign(p, { entries: [], entry: 0, step: 0, processors: 0 });
}`);
/** What the page shows: the card's note, its per-Garden line, Dream's relief hover, and the day's energy paid. */
const seen = async () => {
  await d.panel('buildings');
  const card = await evaluate(`(() => { const c = document.querySelector('${GARDEN}'); c.scrollIntoView({ block: 'center' }); return { note: c.querySelector('[data-testid="effectiveness"]')?.innerText ?? null, text: c.innerText.replace(/\\s+/g, ' ') }; })()`);
  await d.panel('commands');
  const at = await evaluate(`(() => { const e = document.querySelector('.card.command[data-id="dream"] [data-testid="command-boredom"]'); e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.x + 30, y: r.y + r.height / 2 }; })()`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 });
  await sleep(120);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...at });
  await sleep(500);
  const hover = await evaluate(`[...document.querySelectorAll('[role="tooltip"], .tooltip, .tip')].map((e) => e.innerText).join(' ').replace(/\\s+/g, ' ').trim()`);
  const v = await evaluate(`(() => { const v = window.hhDebug.view(); const c = v.buildings.find((x) => x.id === 'meditation_garden'); return { e: Number(c.effectiveness), active: c.active, dream: Number(v.commands.find((x) => x.id === 'dream').boredom), paid: v.breakdown.find((x) => x.resource === 'energy')?.rows.find((r) => r.source === 'building:meditation_garden')?.consumed ?? '0' }; })()`);
  return { ...card, hover, ...v };
};
const run = async (n) => {
  await evaluate(`window.hhDebug.act?.({ type: 'set_active', building: 'meditation_garden', active: ${n} })`);
  await sleep(100);
  const now = () => evaluate(`window.hhDebug.view().buildings.find((x) => x.id === 'meditation_garden').active`);
  // No debug hook for an action: the card's own − and + buttons.
  await d.panel('buildings');
  for (let i = 0; i < 12 && (await now()) !== n; i++) {
    const more = (await now()) < n;
    await evaluate(`document.querySelectorAll('${GARDEN} .card-head button')[${more ? 1 : 0}].click()`);
    await sleep(120);
  }
  if ((await now()) !== n) throw new Error(`the Gardens did not switch to ${n}`);
};
const tell = (what, s) => say(`     ${what}: ${Math.round(s.e * 1000) / 10}%, ${s.active} on, Dream ${s.dream}, energy paid ${s.paid}\n       card: ${s.note}\n       hover: ${s.hover}`);

if (ONLY.includes('G')) {
  await gardens(4);
  const full = await seen();
  await d.jump(6);
  await d.clearModals();
  let s = await seen();
  tell('powered, 6 days on', s);
  check('powered: relief as before, nothing said', s.e === 1 && s.note === null && !/%/.test(s.hover) && s.dream === full.dream && Number(s.paid) > 0);
  // Two, so a third's regolith fits its storage.
  await gardens(2);
  const two = await seen();
  await d.panel('buildings');
  await d.click(`${GARDEN} h3`, 'build a Garden');
  s = await seen();
  tell('one more built', s);
  check('right after building another: more relief, nothing said', /3 Meditation Gardens/.test(s.hover) && s.e === 1 && s.note === null && !/%/.test(s.hover) && s.dream < two.dream);
  await d.jump(1);
  s = await seen();
  check('and a day later', s.e === 1 && s.note === null);

  await gardens(4);
  await d.writeProgram(0, 'run meditation garden all');
  await d.writeProgram(1, 'dream');
  await d.writeProgram(2, 'run meditation garden 0');
  await d.closeTakeover('programs');
  await evaluate(`(() => { for (const i of [0, 1, 2]) window.hhDebug.act?.({ type: 'set_processors', program: i, processors: 1 }); })()`);
  for (const i of [0, 1, 2]) {
    if ((await evaluate(`window.hhDebug.view().programs[${i}].processors`)) > 0) continue;
    await d.click(`.prog-tabs button[data-program="${i}"]`);
    await evaluate(`[...document.querySelectorAll('.prog-procs button')].find((x) => x.textContent.trim() === '+').click()`);
    await sleep(150);
  }
  check('three programs with a processor each', await evaluate(`window.hhDebug.view().programs.slice(0, 3).every((p) => p.processors === 1)`));
  await run(0);
  let was = 1;
  const steps = [];
  for (let i = 0; i < 10; i++) {
    await d.jump(1);
    const v = await evaluate(`Number(window.hhDebug.view().buildings.find((x) => x.id === 'meditation_garden').effectiveness)`);
    steps.push(v);
    if (Math.abs(v - was * 0.9) > 1e-4) check(`day ${i + 1} loses a tenth`, false, [was, v]);
    was = v;
  }
  check('on, Dream, off: loses 10% of the effect a day', Math.abs(steps[9] - 0.9 ** 10) < 1e-4, steps.map((x) => x.toFixed(3)).join(' '));
  s = await seen();
  tell('the three programs, day 10', s);
  check('it says so, and pays nothing', /^Gardens at 35%, falling to 0%/.test(s.note ?? '') && /at 35%, falling to 0%/.test(s.hover) && Number(s.paid) === 0);
  await d.jump(60);
  s = await seen();
  check('toward none', s.e < 0.001, s.e);

  await gardens(4);
  const swing = [];
  for (let i = 0; i < 60; i++) {
    if (i % 2 === 0 || i < 4) await run(i % 2 === 0 ? 4 : 0);
    else await run(0);
    await d.jump(1);
    if (i >= 56) swing.push(await evaluate(`Number(window.hhDebug.view().buildings.find((x) => x.id === 'meditation_garden').effectiveness)`));
  }
  check('on every other day: around half', swing.every((x) => x > 0.45 && x < 0.55), swing.map((x) => x.toFixed(3)).join(' '));

  await gardens(4);
  await run(0);
  s = await seen();
  check('switched off today: nothing said yet', s.note === null);
  await d.jump(7);
  s = await seen();
  tell('a week off', s);
  check('a week off reads 48%', s.note === 'Gardens at 48%, falling to 0% while any are off or short of energy' && s.hover.includes('4 Meditation Gardens at 48%, falling to 0%') && /0\.24/.test(s.text), s.text);
  await d.panel('buildings');
  await evaluate(`document.querySelector('${GARDEN}').scrollIntoView({ block: 'center' })`);
  await shot('week-off');
  await run(4);
  s = await seen();
  tell('switched on', s);
  check('switched on: rising', s.note === 'Gardens at 48%, rising to 100% while powered');
  const back = [];
  for (let i = 0; i < 45 && back.at(-1) !== 1; i++) {
    await d.jump(1);
    back.push(await evaluate(`Number(window.hhDebug.view().buildings.find((x) => x.id === 'meditation_garden').effectiveness)`));
  }
  s = await seen();
  check('climbs back to 100% and says nothing again', back.at(-1) === 1 && back.every((x, i) => i === 0 || x > back[i - 1]) && s.note === null, `${back.length} days, the last before full ${back.at(-2)}`);
}

if (ONLY.includes('P')) {
  // A few days in, three side quests are open.
  await d.jump(3);
  await d.clearModals();
  await d.speed(0);
  await d.editSave(`(g) => { for (const p of g.run.programs) Object.assign(p, { entries: [], entry: 0, step: 0 }); }`);
  await d.writeProgram(0, Array.from({ length: 40 }, (_, i) => `${i + 2}x sell cloud compute`).join('\n'));
  await d.closeTakeover('programs');
  await d.click('.prog-tabs button[data-program="0"]');
  const read = () => evaluate(`(() => {
    const col = document.querySelector('.col-right'), pic = col.querySelector('.horizon'), img = pic.querySelector('img'), list = col.querySelector('.activity');
    const r = (e) => { const x = e.getBoundingClientRect(); return { w: Math.round(x.width), h: Math.round(x.height), bottom: Math.round(x.bottom) }; };
    const line = parseFloat(getComputedStyle(list).lineHeight) || 18;
    return { sides: document.querySelectorAll('[data-side-quest]').length, compact: !!col.querySelector('.prog-window.is-compact'), box: r(pic), img: r(img), natural: img.naturalWidth / img.naturalHeight, list: r(list).h, lines: Math.round(list.clientHeight / line * 10) / 10, over: col.scrollHeight - col.clientHeight, bottom: Math.round(col.getBoundingClientRect().bottom), hidden: getComputedStyle(img).display === 'none' };
  })()`);
  for (const [w, h] of [[1600, 900], [1920, 1080], [1280, 800], [1280, 600]]) {
    await size(w, h);
    const full = await read();
    await shot(`full-${w}x${h}`);
    await d.click('[data-testid="prog-compact"]');
    await sleep(300);
    const on = await read();
    await shot(`compact-${w}x${h}`);
    say(`     ${w}x${h} full: ${JSON.stringify(full)}\n     ${w}x${h} compact: ${JSON.stringify(on)}`);
    const whole = (on.hidden && on.box.h < 64) || (Math.abs(on.img.w / on.img.h - on.natural) < 0.05 && on.img.h <= on.box.h + 1 && on.img.h >= 56);
    check(`${w}x${h}: three side quests, the picture whole and smaller${on.hidden ? ' (hidden)' : ''}`, on.sides === 3 && whole && on.box.h < full.box.h);
    if (h >= 900) check(`${w}x${h}: Recent Activity well past two lines, nothing off the window`, on.lines >= 4 && on.over <= 0 && on.box.bottom <= on.bottom, { lines: on.lines, over: on.over });
    await d.click('[data-testid="prog-compact"]');
    await sleep(200);
  }
}
check('no page errors', b.errors.length === 0, b.errors.join(' | '));
say(`${failures} failures`);
writeFileSync(resolve(out, `log_${ONLY}.txt`), log.join('\n') + '\n');
await b.close();
process.exit(failures ? 1 : 0);
