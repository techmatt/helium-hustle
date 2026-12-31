// 612's browser checks, against a `vite preview` of this tree's build (from the repo root):
//
//   HH_URL=http://localhost:53035/ node experiments/results/612_reinforcements_grow_no_time_limit/check.mjs [t1|won]
//
// t1: a timeline 1 fall whose wave comes again at least twice: the Strength card rises with each group,
//     the summary's Reinforcements row is their sum, Pause holds the countdown, Skip and Continue work paused.
// won: a later timeline's wave 1 beaten, met at 10x: the bar has Pause, 1x and 3x at 1x, Pause holds the picture
//     still, the keys do the same, 3x takes a third of the time to the same result, and Continue gives 10x back.
// Each state is served in place of its checkpoint in web/dist, put back after. Run t1 and won one at a
// time per `web/dist` file: they use different checkpoints, so both may run side by side.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const which = process.argv[2] ?? 't1';
const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/612_reinforcements_grow_no_time_limit');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const pkg = resolve(root, 'web/src/wasm');
const m = await import(pathToFileURL(resolve(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(resolve(pkg, 'hh_wasm_bg.wasm')) });
const config = readFileSync(resolve(root, 'configs/baseline.json'), 'utf8');
const battle = JSON.parse(readFileSync(resolve(root, 'configs/battle.json'), 'utf8'));
const full = Object.fromEntries(battle.ships.map((x) => [x.id, Number(battle.classes[x.class].hull) * Number(battle.warships.combat_strength)]));
const from = which === 't1' ? 'act2_start' : 'mid_act2';
const file = resolve(root, `web/public/checkpoints/${from}.json`);
const served = resolve(root, `web/dist/checkpoints/${from}.json`);
const saved = JSON.parse(readFileSync(file, 'utf8'));
const cheat = (s, c) => m.apply(s, JSON.stringify({ type: 'cheat', cheat: c }));

/** The eve of the arrival with `n` light ships in even colors. */
const eve = (n) => {
  const g = JSON.parse(cheat(cheat(m.rebase_config(saved.state, config), { kind: 'warships', count: n }), { kind: 'to_arrival' }));
  const sw = g.saga.timeline.swarm;
  sw.ships = sw.ships.slice(0, n);
  sw.ships.forEach((w, i) => {
    w.kind = ['tender', 'hornet', 'cutter'][i % 3];
    w.hull = full[w.kind].toFixed(6);
  });
  sw.intel = '1.000000';
  return JSON.stringify(g);
};
const state = eve(which === 't1' ? 24 : 30);
const after = JSON.parse(m.view(m.advance(state, 1)));
const want = which === 't1' ? after.saga.last_end.battle_summaries.at(-1) : after.swarm.battle.summaries.at(-1);
const fight = which === 't1' ? after.saga.last_end.end.battles.at(-1) : after.swarm.battle.fights.at(-1);
console.log(`-- ${which}: ${fight.outcome}, ${fight.ticks} ticks, groups ${JSON.stringify(want.swarm.groups)}`);

let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
// The canvas is drawn off the GPU, whose edges come out a shade different each time (~400 faint pixels a frame).
const b = await launch({ width: 1600, height: 1000, args: ['--disable-accelerated-2d-canvas'], profileRoot: resolve(out, `profile-${which}`), portBase: which === 't1' ? 9400 : 9500 });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check612'), settle: 700 });
const T = (id) => `document.querySelector('[data-testid="${id}"]')`;
const has = (id) => evaluate(`!!${T(id)}`);
const text = (id) => evaluate(`${T(id)}?.textContent.trim() ?? null`);
const bar = () => evaluate(`({ for: ${T('speed-bar')}.dataset.for, label: ${T('speed-bar')}.querySelector('.label').textContent, all: [...document.querySelectorAll('#speeds button')].map((x) => x.dataset.speed).join(), on: document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null })`);
const pick = (s) => d.click(`#speeds button[data-speed="${s}"]`);
/** Keeps the battle's picture in the page; then how many pixels differ from it, and by how much at most (of 255). */
const PIXELS = `(() => { const c = ${T('battle-canvas')}; return c.getContext('2d').getImageData(0, 0, c.width, c.height).data; })()`;
const keep = () => evaluate(`(window.__kept = ${PIXELS}, true)`);
const moved = () => evaluate(`(() => { const a = window.__kept, b = ${PIXELS}; if (a.length !== b.length) return { n: -1, most: 255 }; let n = 0, most = 0; for (let i = 0; i < a.length; i += 4) { const d = Math.max(Math.abs(a[i] - b[i]), Math.abs(a[i + 1] - b[i + 1]), Math.abs(a[i + 2] - b[i + 2])); if (d) n++; if (d > most) most = d; } return { n, most }; })()`);
const tick = () => evaluate('window.hhDebug.flock()?.t ?? 0');
const day = () => evaluate('window.hhDebug.view().saga.timeline.day');
const cards = () => evaluate(`({ ours: ${T('battle-ours')}?.innerText, theirs: ${T('battle-theirs')}?.innerText, strength: ${T('battle-swarm-strength')}?.textContent })`);

/** Loads the eve and lets the calendar bring the wave, at game speed `speed`. */
const meet = async (speed) => {
  await d.namedCheckpoint(from);
  await d.clearModals();
  await pick(speed);
  for (let i = 0; i < 100 && !(await has('arrival-battle')); i++) await sleep(100);
  // A beaten wave waits under its day's story pages; a fall's battle goes before them.
  if (which === 'won') await d.clearModals({ until: async () => (await evaluate('window.hhDebug.screens().pages')) === 0 });
  await d.waitFor(`!!${T('battle-canvas')}`, 'the battle', 15000);
};
/** Holds the paused picture `ms`: whether nothing moved. */
const still = async (name, ms) => {
  // The browser moves a canvas read back a few times off the GPU, which redraws a few pixels a shade off.
  for (let i = 0; i < 5; i++) {
    await keep();
    await sleep(100);
  }
  await keep();
  const [t0, c0, e0] = [await tick(), JSON.stringify(await cards()), await evaluate('window.hhDebug.earth()')];
  const over = [];
  for (const end = Date.now() + ms; Date.now() < end; await sleep(ms / 6)) over.push(await moved());
  const [t1, c1, e1] = [await tick(), JSON.stringify(await cards()), await evaluate('window.hhDebug.earth()')];
  const still = t0 === t1 && c0 === c1 && e0 === e1 && over.every((x) => x.n === 0);
  check(`${name}: no movement over ${ms / 1000} s`, still, `battle time ${t0} and ${t1}, Earth's turn ${e0} and ${e1}, pixels changed ${JSON.stringify(over)}, cards ${c0 === c1 ? 'the same' : `${c0} then ${c1}`}`);
  return t1;
};
const ended = () => d.waitFor(`!!${T('battle-ending')}`, 'the end', 120000);

try {
  writeFileSync(served, JSON.stringify({ ...saved, state, actions: [] }));
  await d.load();
  await d.cheats();
  if (which === 't1') {
    await meet(10);
    const first = await bar();
    check('the bar is the battle\'s, at 1x', first.for === 'battle' && first.all === '0,1,3' && first.on === '1', JSON.stringify(first));
    await pick(3);
    // Every 100 ms: the card's strength and which group is on; paused once in a countdown.
    const seen = [];
    let paused = false;
    for (const end = Date.now() + 120000; !(await has('battle-ending')) && Date.now() < end; await sleep(100)) {
      const s = { strength: await text('battle-swarm-strength'), under: (await text('battle-stronger')) ?? (await text('from-intel')), regroup: await text('battle-regroup') };
      if (s.strength && s.strength !== seen.at(-1)?.strength) {
        seen.push(s);
        await capture(b, resolve(shots, `t1-group-${seen.length}.png`));
      }
      if (s.regroup && !paused) {
        paused = true;
        await pick(0);
        await still(`paused in the countdown (${s.regroup})`, 3000);
        await pick(3);
      }
    }
    const shown = seen.map((x) => Number(x.strength.replace(/,/g, '')));
    const groups = want.swarm.groups.map((x) => x.points);
    check('the wave came again at least twice', groups.length >= 3, `${groups.length - 1} times`);
    check('the card showed each group\'s strength, rising', JSON.stringify(shown) === JSON.stringify(groups), JSON.stringify(seen));
    check('paused once in a countdown', paused);
    await ended();
    const row = await evaluate(`(() => { const r = document.querySelector('.bsum-swarm [data-row="reinforcements"]'); return { text: r.innerText, val: Number(r.querySelector('.bsum-val').textContent.replace(/,/g, '')) }; })()`);
    const sum = shown.slice(1).reduce((a, x) => a + x, 0);
    check('the Reinforcements row is the groups after the first', row.val === sum, `${row.val} for ${shown.slice(1).join(' + ')}`);
    await capture(b, resolve(shots, 't1-summary.png'));
    const hover = await evaluate(`(() => { const r = document.querySelector('.bsum-swarm [data-row="reinforcements"]'); const el = [r, ...r.querySelectorAll('*')].find((x) => x.title || x.dataset.tip || x.dataset.help); return el ? (el.title || el.dataset.tip || el.dataset.help) : r.outerHTML; })()`);
    console.log(`     hover: ${hover}`);
    // Again, paused at once: Skip, then Continue, both paused.
    await meet(1);
    await pick(0);
    await still('paused at the start', 2000);
    await d.click('[data-testid="battle-skip"]');
    await d.waitFor(`!!${T('battle-summary')}`, 'the summary after a paused Skip', 5000);
    check('Skip works paused', true);
    await d.click('[data-testid="battle-ending"] [data-testid="arrival-continue"]');
    await d.waitFor(`!${T('arrival-battle')}`, 'the battle left', 5000);
    check('Continue works paused', (await bar()).for === 'game', JSON.stringify(await bar()));
  } else {
    const runs = {};
    for (const s of [1, 3]) {
      await meet(10);
      const first = await bar();
      check(`met at 10x, the battle starts at 1x`, first.for === 'battle' && first.all === '0,1,3' && first.on === '1', JSON.stringify(first));
      if (s === 3) await d.press('2');
      check(`the bar shows ${s}x`, (await bar()).on === String(s));
      const [t0, w0] = [await tick(), Date.now()];
      if (s === 1) {
        // Mid-fight, shots in the air.
        await sleep(6000);
        const [d0, held0] = [await day(), Date.now()];
        await d.press(' ');
        check('Space pauses the battle', (await bar()).on === '0');
        const at = await still('paused mid-fight', 5000);
        const d1 = await day();
        check('the calendar stands still too', d1 - d0 <= 1, `day ${d0} then ${d1}`);
        await capture(b, resolve(shots, 'won-paused.png'));
        await d.press(' ');
        runs.held = Date.now() - held0;
        const back = await tick();
        check('it goes on from where it stopped, at 1x', back - at < 0.5 && (await bar()).on === '1', `${at} then ${back}`);
        await keep();
        await sleep(1000);
        const [n, on] = [await moved(), await tick()];
        check('and moves again', on - back > 0.5 && on - back < 2.5 && n.n > 5000, `battle time ${on}, pixels changed in a second ${JSON.stringify(n)}`);
      }
      await ended();
      runs[s] = { wall: Date.now() - w0 - (s === 1 ? runs.held : 0), battle: (await tick()) - t0, code: await text('battle-fingerprint'), head: await evaluate(`document.querySelector('.space-result-head').textContent`), sum: await text('battle-summary') };
      const d0 = await day();
      await d.click('[data-testid="battle-ending"] [data-testid="arrival-continue"]');
      await d.waitFor(`!${T('arrival-battle')}`, 'the battle left', 5000);
      const left = await bar();
      check('after Continue the bar has the game\'s speeds, 10x on', left.for === 'game' && left.all.startsWith('0,1,3,10') && left.on === '10', JSON.stringify(left));
      const [d1, w1] = [await day(), Date.now()];
      await sleep(2000);
      const rate = ((await day()) - d1) / ((Date.now() - w1) / 1000);
      check('and the days go by at 10x', rate > 8 && rate < 12, `${rate.toFixed(1)} days a second; day ${d0} at Continue`);
    }
    const [one, three] = [runs[1], runs[3]];
    check('3x takes about a third of the time', three.wall / one.wall > 0.28 && three.wall / one.wall < 0.4, `${one.wall} ms and ${three.wall} ms, battle time ${one.battle.toFixed(1)} and ${three.battle.toFixed(1)} s`);
    check('and ends the same way', one.code === three.code && one.head === three.head && one.sum === three.sum && one.code.includes(fight.fingerprint), `${one.head}; ${one.code}; ${three.code}; the engine's ${fight.fingerprint}`);
  }
  check('no page errors', !b.errors?.length, JSON.stringify(b.errors ?? []));
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.stack}`);
  await capture(b, resolve(shots, `error-${which}.png`)).catch(() => {});
} finally {
  await b.close();
  writeFileSync(served, readFileSync(file));
}
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
