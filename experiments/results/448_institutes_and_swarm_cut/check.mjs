// 448's page check, against a `vite preview` of a static build, from the repo root:
//   HH_URL=http://localhost:<port>/ node experiments/results/448_institutes_and_swarm_cut/check.mjs
// Act 2 Timeline 4's checkpoint, cheats on:
//  1  two Science Institute Grants funded by a program's `fund` line: Earth's own research +4 a
//     day, Focus +2 points, the third at ×1.25² the first, all of it after a retirement
//  2  Vigilance's capstone bought in the Cortex: its own bonus, and 3 a day more
//  3  a Rationalist rank (set in the save): the multiplier shown beside Focus, and a ticked
//     track's day grows by it
// Output (shots, result.json) in out/448_institutes_and_swarm_cut/check/. Exit 1 on a FAIL.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const OUT = resolve('out/448_institutes_and_swarm_cut/check');
mkdirSync(OUT, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const b = await launch({ width: 1280, height: 900, emulate: true, profileRoot: resolve(OUT, 'profile'), log: true });
const { evaluate } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 40000 });
const log = [];
const check = (name, ok, detail = '') => {
  log.push({ name, ok: !!ok, detail });
  console.log(ok ? 'PASS' : 'FAIL', name, JSON.stringify(detail));
};
const near = (a, x, tol = 1e-3) => Math.abs(a - x) <= tol;
const shot = (n) => capture(b, resolve(OUT, `${n}.png`));
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const audit = async (where) => {
  const found = (await evaluate(AUDIT)) ?? [];
  check(`audit ${where}`, found.length === 0, found.slice(0, 6));
};
const GRANT = 'science_institute_grant';
const grantRow = () => view(`(() => { const p = v.projects.find((x) => x.id === '${GRANT}'); return { done: p.completions, credits: Number(p.costs.credits), science: Number(p.costs.science), unlocked: p.unlocked }; })()`);
/** Earth's own research a day, before any multiplier. */
const own = () => view('Number(v.earth_tech.passive)');
const share = () => view('Number(v.earth_tech.focus_share)');
const patch = async (js) => {
  await sleep(1500);
  await evaluate(`(() => {
    const save = JSON.parse(localStorage.getItem('hh.save'));
    const st = JSON.parse(save.state);
    ${js}
    save.state = JSON.stringify(st);
    localStorage.setItem('hh.save', JSON.stringify(save));
    window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }));
  })()`);
  await d.load();
  await d.clearModals();
  await d.speed(0);
};
const day = async (n = 1) => {
  await d.jump(n);
  await d.clearModals();
  await d.speed(0);
};
const card = `.card.project[data-id="${GRANT}"]`;

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await day(2);
  console.log('view keys', JSON.stringify(await view(`Object.fromEntries(Object.entries(v.earth_tech).filter(([k]) => k !== 'tracks'))`)));

  // 1. Two grants.
  const first = await grantRow();
  check('open at the timeline start, 25,000 credits and 1,000 science', first.unlocked && first.credits === 25000 && first.science === 1000, first);
  await d.panel('projects');
  await sleep(300);
  console.log('card before:', await text(card));
  await shot('1-card-before');
  const own0 = await own();
  const share0 = await share();
  await d.panel('programs');
  await d.click('[data-testid="mode-text"]');
  await sleep(400);
  const AREA = '[data-testid="text-editor-area"]';
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = 'fund science institute grant'; a.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); })()`);
  await sleep(700);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(300);
  check('the fund line parses', await view('v.programs[0].entries.length === 1'), await view('v.programs[0].entries.map((e) => [e.op, e.verb, e.target, e.project])'));
  await d.click('.nav-tile[data-nav="programs"]');
  // (30 credits a day at most: about 1,900 days for the two; boredom held at 0.)
  for (let i = 0; i < 40 && (await grantRow()).done < 2; i++) {
    await d.grant('credits', 100000);
    await d.grant('science', 5000);
    await d.setBoredom(0);
    await day(75);
  }
  const two = await grantRow();
  check('two funded by the line', two.done === 2, two);
  check("Earth's own research +4 a day", near((await own()) - own0, 4), [own0, await own()]);
  check('Focus +2 points', near((await share()) - share0, 0.02, 2e-3), [share0, await share()]);
  check('the third costs ×1.25² the first', near(two.credits, 25000 * 1.5625, 1) && near(two.science, 1562.5, 1), two);
  await d.panel('projects');
  await sleep(300);
  console.log('card after:', await text(card));
  await shot('1-card-after');
  await audit('Projects');
  await d.panel('earth_lab');
  await sleep(500);
  console.log('own:', await text('[data-testid="et-own-sources"]'));
  console.log('focus:', await text('[data-testid="et-focus-sources"]'));
  check('both lists name the institutes', /Science Institute Grant/.test((await text('[data-testid="et-own-sources"]')) ?? '') && /Science Institute Grant: \+2/.test((await text('[data-testid="et-focus-sources"]')) ?? ''));
  await shot('1-earth-tech');
  await audit('Earth Tech');
  await d.click('.nav-tile[data-nav="earth_lab"]');

  // A retirement by hand.
  const run = await view('v.run_number ?? v.career?.run_number');
  await d.panel('retirement');
  console.log('gap line:', await text('[data-testid="gap-research"]'));
  await d.click('[data-testid="retire"]');
  await sleep(300);
  await d.click('[data-testid="retire-confirm"]');
  await sleep(500);
  await d.clearModals();
  await day(2);
  const after = await grantRow();
  check('after a retirement: still two, the third at the same price', after.done === 2 && near(after.credits, 39062.5, 1), [run, await view('v.run_number ?? v.career?.run_number'), after]);
  check('after a retirement: own research +4, Focus +2 points still in it', near((await own()) - own0, 4) && (await view(`v.earth_tech.focus_projects.map((x) => Number(x.share))`))[0] === 0.02, [await own(), await share(), await view('v.earth_tech.focus_projects')]);

  // 2. Vigilance's capstone.
  await d.cheat({ kind: 'grant', resource: 'insight', amount: '500000' });
  await day(1);
  const own1 = await own();
  const mult1 = await view(`v.earth_tech.tracks.map((t) => [t.id, t.gain_mult ?? t.gain ?? t.mult ?? null])`);
  await d.panel('cortex');
  await sleep(600);
  for (const id of ['vigilance-nationalist', 'vigilance-attention', 'vigilance-profile', 'vigilance-intel', 'vigilance-x']) {
    for (let k = 0; k < 6; k++) {
      const s = await evaluate(`(() => { const n = document.querySelector('[data-node="${id}"]'); return { rank: Number(n.dataset.rank), pips: n.querySelectorAll('.cx-pip').length || 1, state: n.dataset.state }; })()`);
      if (s.rank >= s.pips) break;
      await evaluate(`document.querySelector('[data-node="${id}"] g').dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
      await sleep(200);
    }
  }
  await evaluate(`(() => { const g = document.querySelector('[data-node="vigilance-x"] g'); g.dispatchEvent(new MouseEvent('mouseenter')); g.dispatchEvent(new MouseEvent('mousemove', { bubbles: true })); })()`);
  await sleep(400);
  const tip = await text('[data-testid="cortex-tip"]');
  console.log('capstone card:', tip);
  check('the capstone reads both', /10%/.test(tip ?? '') && /3 more Earth Tech a day/.test(tip ?? ''), tip);
  await shot('2-capstone');
  await d.click('.nav-tile[data-nav="cortex"]');
  await day(3);
  const sources = await view('v.earth_tech.own_sources');
  check('own research +3 a day from the capstone', near((await own()) - own1, 3), sources);
  const mult2 = await view(`v.earth_tech.tracks.map((t) => [t.id, t.gain_mult ?? t.gain ?? t.mult ?? null])`);
  console.log('track gains', JSON.stringify(mult1), '->', JSON.stringify(mult2));

  // 3. Rationalist's multiplier on Focus. A track alone ticked, the funnel shut, one day's points.
  const tickedDay = async () => {
    const p0 = await view(`v.earth_tech.tracks.map((t) => [t.id, Number(t.points)])`);
    await d.jump(1);
    const p1 = await view(`v.earth_tech.tracks.map((t) => [t.id, Number(t.points)])`);
    return { checked: await view('v.earth_tech.checked'), gain: p1.map(([id, x], i) => [id, x - p0[i][1]]), focus: await view('Number(v.earth_tech.focus)'), mult: await view('Number(v.earth_tech.active_mult)'), share: await share(), own: await own() };
  };
  if (!(await view('v.earth_tech.checked.length'))) {
    await d.panel('earth_lab');
    await sleep(400);
    await evaluate(`document.querySelector('[data-takeover="earth_lab"] [role="checkbox"]').click()`);
    await sleep(300);
    await d.click('.nav-tile[data-nav="earth_lab"]');
  }
  await patch(`st.run.ideology = { ...st.run.ideology, nationalist: '0', humanist: '0', rationalist: '0' };`);
  const zero = await tickedDay();
  await patch(`st.run.ideology = { ...st.run.ideology, rationalist: '3000' };`);
  const some = await tickedDay();
  console.log('rank 0:', JSON.stringify(zero), '\nranked:', JSON.stringify(some));
  check('a positive Rationalist rank multiplies', some.mult > 1 && zero.mult === 1, [zero.mult, some.mult]);
  // The track's own gain multiplier (a capstone's or a row's), from the day at rank 0.
  const gain = zero.focus / (zero.own * zero.share);
  check('the Focus figure is own × share × multiplier', near(some.focus, some.own * some.share * some.mult * gain, 0.02), { focus: some.focus, own: some.own, share: some.share, mult: some.mult, gain });
  const t = some.checked[0];
  const [g0, g1] = [zero, some].map((x) => x.gain.find(([id]) => id === t)?.[1]);
  const grew = [zero, some].map((x) => x.focus / x.checked.length);
  check('the ticked track grows by it', g1 > g0, { track: t, day: [g0, g1], focusEach: grew });
  await d.panel('earth_lab');
  await sleep(500);
  const chip = await text('[data-testid="et-focus-mult"]');
  check('the chip beside Focus', /Rationalist ×1\.\d+/.test(chip ?? ''), chip);
  await shot('3-focus-mult');
  await audit('Earth Tech, ranked');
} catch (e) {
  check('ran through', false, String(e?.stack ?? e));
  await shot('error').catch(() => {});
} finally {
  writeFileSync(resolve(OUT, 'result.json'), JSON.stringify(log, null, 1));
  await b.close?.();
}
const bad = log.filter((x) => !x.ok);
console.log(`${log.length - bad.length} of ${log.length} pass`);
process.exit(bad.length ? 1 : 0);
