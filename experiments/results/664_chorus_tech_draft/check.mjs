// 664's browser check against a `vite preview` (HH_URL), from "Act 3 start":
//   A. the card, the tile and its dot, the page: cores, sources, picks;
//   B. Leap Ahead asks for a track and takes Fringe: its first rows open on the Earth Tech page;
//   C. Core Reconstruction funded gives a second core; Both Ways taken lights both halves of a "Pick one" row;
//   D. a `pick both ways` line's hover, the instructions panel's entries, the reading and a waiting line;
//   E. the same line in a startup program takes it on the next timeline's first day;
//   F. from "Mid-Act 2", a won arrival: nothing before it, the card's popup and the tile after;
//   G. Resonance Theory gives the second core for Silence ATLAS: his card, and nothing of his carried over.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/664_chorus_tech_draft/check.mjs
// Output: out/664_chorus_tech_draft/check/. About four minutes (ONLY=A: A to E, ONLY=F: F and G, side by side about three).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/664_chorus_tech_draft/check');
mkdirSync(out, { recursive: true });
const log = [];
let failures = 0;
const say = (s) => {
  console.log(s);
  log.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

const ONLY = process.env.ONLY ?? '';
const width = Number(process.env.WIDTH ?? 1600);
const b = await launch({ width, height: 950, emulate: true, profileRoot: resolve(out, `profile${ONLY}`), portBase: ONLY === 'F' ? 9340 : 9300 });
const page = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const { evaluate } = b;
const { click, clearModals, speed, panel, exists, view, text, jump } = page;
const shot = (name) => capture(b, resolve(out, `${name}-${width}.png`));
const act = (a) => evaluate(`window.hhDebug.act(${JSON.stringify(a)})`);
const cores = () => view('[v.chorus.free, v.chorus.spent]');
const pick = (id) => `[data-pick="${id}"]`;
const words = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText ?? ''`);

try {
  await page.load();
  await page.namedCheckpoint('act3_start');
  await sleep(500);
  if (ONLY !== 'F') {
  // A
  await clearModals();
  // A load pops nothing up that came before it: the card is on Events here, and F sees it pop up.
  check(await view(`v.event_texts.some((e) => e.id === 'chorus_card')`), 'the card is on Events');
  check(await exists('.nav-tile[data-nav="chorus"]'), 'the tile');
  check(await exists('[data-testid="chorus-core-dot"]'), 'its dot');
  await panel('chorus');
  await sleep(300);
  check(JSON.stringify(await cores()) === '[1,0]', `one core free: ${await cores()}`);
  say(await words('[data-view="chorus"]'));
  await shot('panel');
  // B
  await click(`${pick('leap_ahead')} [data-testid="chorus-take"]`);
  await sleep(200);
  say(await words(pick('leap_ahead')));
  check(await evaluate(`document.querySelector('[data-testid="chorus-take-confirm"]').disabled`), 'no track chosen: not to be confirmed');
  await shot('ask');
  await click(`${pick('leap_ahead')} label[data-track="fringe"] input`);
  await sleep(100);
  await click('[data-testid="chorus-take-confirm"]');
  await sleep(400);
  check(JSON.stringify(await cores()) === '[0,1]', `taken: ${await cores()}`);
  check((await words(`${pick('leap_ahead')} [data-testid="chorus-taken"]`)) === 'Taken on Fringe', 'its card says so');
  await shot('taken');
  await panel('earth_lab');
  await sleep(400);
  const rows = await view(`v.earth_tech.tracks.find((t) => t.id === 'fringe').upgrades.filter((u) => u.reached).map((u) => u.row)`);
  check(JSON.stringify(rows) === '[1,2,4]', `Fringe's rows reached: ${rows}`);
  await shot('fringe');
  // C
  await act({ type: 'cheat', cheat: { kind: 'grant', resource: 'credits', amount: '200000' } });
  await act({ type: 'cheat', cheat: { kind: 'grant', resource: 'science', amount: '20000' } });
  await panel('projects');
  await sleep(300);
  await shot('projects');
  for (const [res, n] of [['credits', '100000'], ['science', '3000']]) {
    const max = await view(`v.projects.find((p) => p.id === 'core_reconstruction').max_rates.${res}`);
    const done = await act({ type: 'set_project_rate', project: 'core_reconstruction', resource: res, rate: Number(max) < Number(n) ? max : `${n}.000000` });
    say(`rate ${res}: max ${max}, set ${done}`);
  }
  // At most 40 credits a day, as any project without a `fund_days`: 2,500 days.
  for (let i = 0; i < 40 && (await view('v.chorus.free')) < 1; i++) {
    await act({ type: 'cheat', cheat: { kind: 'grant', resource: 'credits', amount: '20000' } });
    await page.heldJump(100);
    await clearModals();
  }
  await speed(0);
  say(JSON.stringify(await view(`(({ progress, rates, actual_rates, costs, completions }) => ({ progress, rates, actual_rates, costs, completions, day: v.saga.timeline.day }))(v.projects.find((p) => p.id === 'core_reconstruction'))`)));
  check((await view('v.chorus.free')) === 1, `a second core: ${await cores()}`);
  await panel('chorus');
  await sleep(200);
  say(await words('[data-testid="chorus-sources"]'));
  await click(`${pick('both_ways')} [data-testid="chorus-take"]`);
  await sleep(100);
  await click('[data-testid="chorus-take-confirm"]');
  await sleep(300);
  await panel('earth_lab');
  await sleep(300);
  const both = await evaluate(`[...document.querySelectorAll('.et-n[data-state="reached"].et-branch')].map((e) => e.innerText + ' | ' + e.dataset.pick)`);
  say(JSON.stringify(both));
  check(both.length > 0 && both.every((x) => x.split(' | ')[1].includes(' ')), 'both halves held');
  await evaluate(`document.querySelector('.et-n[data-state="reached"].et-branch').scrollIntoView()`);
  await page.hover('.et-n[data-state="reached"].et-branch .et-nname');
  await shot('both');
  // D
  await page.writeProgram(0, 'pick both ways\npick silence atlas\npick leap ahead fringe\nif cores > 1:\n  idle\nidle');
  await sleep(300);
  say(JSON.stringify(await evaluate(`[...document.querySelectorAll('.te-note, [class*="note"]')].map((e) => e.innerText).filter(Boolean).slice(0, 12)`)));
  await shot('text');
  await click('[data-testid="mode-blocks"]', 'Blocks').catch(() => {});
  await sleep(300);
  await shot('blocks');
  await act({ type: 'cheat', cheat: { kind: 'grant', resource: 'energy', amount: '100' } });
  await panel('adversaries');
  await sleep(300);
  await panel('retirement');
  await sleep(300);
  check((await words('[data-testid="carries-over"]')).includes('Your cores and Chorus Tech picks'), 'What carries over names them');
  // E
  await page.writeProgram(0, 'pick both ways\nidle');
  await page.saveProgram('Start664');
  const slot = await view(`v.library.findIndex((l) => l.name === 'Start664')`);
  await click(`[data-testid="loadout-menu-${slot}"]`);
  await click(`[data-testid="loadout-startup-${slot}"]`);
  await sleep(200);
  const n0 = await view('v.saga.timeline.number');
  await page.toArrival({ warships: 0 });
  await clearModals({ max: 200 });
  for (let i = 0; i < 20 && (await view('v.saga.timeline.number')) === n0; i++) {
    await jump(1);
    await clearModals({ max: 200 });
  }
  await speed(0);
  check((await view('v.saga.timeline.number')) === n0 + 1, 'the next timeline');
  if ((await view('v.chorus.spent')) === 0) await jump(1);
  const day = await view(`[v.chorus.picks.find((p) => p.id === 'both_ways').taken_day, v.saga.act2_year, v.saga.start_year, v.saga.days_per_year]`);
  check(day[0] === (day[1] - day[2]) * day[3], `the startup program took it on the first day: ${day}`);
  check(JSON.stringify(await cores()) === '[0,1]', `of the one core: ${await cores()}`);
  await panel('chorus');
  await sleep(300);
  await shot('next');
  }
  if (ONLY !== 'A') {
  // F
  await page.namedCheckpoint('mid_act2');
  await sleep(500);
  await clearModals();
  check(!(await exists('.nav-tile[data-nav="chorus"]')) && !(await view('v.chorus')), 'no tile before the first win');
  const n1 = await view('v.saga.timeline.number');
  await page.toArrival({ warships: 20000 });
  let card = false;
  const on = async (kind) => {
    if (kind !== 'story' || card) return;
    if (!((await text('[data-testid="story-modal"]')) ?? '').includes('found its name: the Chorus')) return;
    card = true;
    say(await words('[data-testid="story-modal"]'));
    await shot('card');
  };
  await clearModals({ max: 200, on });
  // Three waves, 2,920 days between each.
  for (let i = 0; i < 80 && !card && (await view('v.saga.timeline.number')) === n1; i++) {
    await page.heldJump(100);
    await clearModals({ max: 200, on });
  }
  await speed(0);
  if (!card) await jump(1);
  await clearModals({ max: 200, on });
  say(JSON.stringify(await view('v.saga.timeline.number')) + ' ' + JSON.stringify(await view('v.saga.arrival ?? null')).slice(0, 300));
  check((await view('v.saga.timeline.number')) === n1 + 1 && card, `the card pops up after the first win: day ${await view('v.day')}`);
  check(await exists('.nav-tile[data-nav="chorus"]'), 'with its tile');
  // G
  await act({ type: 'cheat', cheat: { kind: 'grant', resource: 'science', amount: '20000' } });
  await panel('research');
  await sleep(300);
  await shot('research');
  check(await act({ type: 'research', research: 'resonance_theory' }), 'Resonance Theory bought');
  check((await cores())[0] === 2, `two cores: ${await cores()}`);
  await panel('chorus');
  await click(`${pick('silence_atlas')} [data-testid="chorus-take"]`);
  await sleep(150);
  await shot('silence');
  await click('[data-testid="chorus-take-confirm"]');
  await sleep(300);
  const a = await view('[v.atlas?.silenced, v.atlas?.countdown, v.atlas?.effects.filter((e) => e.days > 0).length]');
  check(a[0] === 'Silence ATLAS' && a[1] === null && !a[2], `ATLAS silenced: ${JSON.stringify(a)}`);
  await panel('adversaries');
  await sleep(300);
  await shot('atlas');
  await panel('retirement');
  await sleep(300);
  check(!(await words('[data-testid="carries-over"]')).includes('ATLAS, with'), 'nothing of his carries over');
  }
} catch (e) {
  check(false, String(e?.stack ?? e));
  await shot('failed').catch(() => {});
}
check(b.errors.length === 0, `no page errors: ${JSON.stringify(b.errors).slice(0, 600)}`);
writeFileSync(resolve(out, `log-${width}.txt`), log.join('\n') + '\n');
await b.close();
process.exit(failures ? 1 : 0);
