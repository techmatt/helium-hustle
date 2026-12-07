// 283's browser check of the Ideologies milestones and the Microwave Receiver's gate, against a
// `vite preview` (HH_URL). From 2.1's saved checkpoint the save is patched (on a same-origin
// static file, so the game's own pagehide save can't overwrite it, as 282's check.mjs) to give
// Nationalist a career-wide record of rank 10 at a current score of 0. Then: each card lists
// milestones 5 / 10 / 15 / 20; Nationalist's 5 and 10 say what they give, its 15 and 20 and
// every other axis's read "??"; the Buildings panel has no Microwave Receiver until the save
// also counts Earth Grid Expansion completed. Shots go to out/283_ideology_rank_milestones/shots.
// Run from web/:
//   HH_URL=http://localhost:50961/ node ../experiments/results/283_ideology_rank_milestones/check.mjs
import { mkdirSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check283');
const out = resolve(here, '../../../out/283_ideology_rank_milestones');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url, settle: 700 });
const { load, toAct2, panel, waitFor } = d;
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));

/** Patches the saved state with `fn` (a function body over `st`) from a static page. */
const patch = async (body) => {
  await evaluate(`window.dispatchEvent(new Event('pagehide'))`);
  await sleep(500);
  const still = readdirSync(resolve(here, '../../../web/dist/assets')).find((f) => /\.webp$/.test(f));
  await b.send('Page.navigate', { url: new URL(`assets/${still}`, url).href });
  await sleep(1500);
  const r = await evaluate(`(() => {
    const save = JSON.parse(localStorage.getItem('hh.save'));
    const st = JSON.parse(save.state);
    ${body}
    save.state = JSON.stringify(st);
    localStorage.setItem('hh.save', JSON.stringify(save));
    return 'ok';
  })()`);
  await load();
  return r;
};

await load();
await toAct2();
const p1 = await patch(`
  st.saga.ideology_record = { nationalist: 10 };
  st.run.ideology = { humanist: '0.000000', nationalist: '0.000000', rationalist: '0.000000' };
  if (!st.run.enabled_panels.includes('ideologies')) st.run.enabled_panels.push('ideologies');
  st.run.enabled_panels.sort();
`);
check('save patched', p1 === 'ok', p1);
await panel('ideologies');
await waitFor(`!!document.querySelector('[data-testid="axis-milestones-nationalist"]')`, 'the milestones');
const m = await evaluate(`(() => {
  const o = {};
  for (const ax of ['nationalist', 'humanist', 'rationalist']) {
    o[ax] = [...document.querySelectorAll('[data-testid="axis-milestones-' + ax + '"] li')].map((li) => li.textContent.trim());
  }
  return o;
})()`);
console.log(JSON.stringify(m));
check('each axis lists 5 / 10 / 15 / 20', ['nationalist', 'humanist', 'rationalist'].every((a) => m[a].map((t) => t.split(' ')[0]).join(',') === '5,10,15,20'));
check('reached milestones say what they give', /Lunar Power Exchange/.test(m.nationalist[0]) && /Shipyard output/.test(m.nationalist[1]), `${m.nationalist[0]} | ${m.nationalist[1]}`);
check('unreached read "??"', m.nationalist.slice(2).every((t) => /\?\?$/.test(t)) && [...m.humanist, ...m.rationalist].every((t) => /\?\?$/.test(t)));
await shot('ideologies');
await panel('buildings');
await sleep(500);
const before = await evaluate(`document.body.innerText.includes('Microwave Receiver')`);
check('no Microwave Receiver before Earth Grid Expansion', !before);
const p2 = await patch(`st.career.projects.completions.earth_grid_expansion = 1;`);
check('save patched (Earth Grid Expansion)', p2 === 'ok', p2);
await panel('buildings');
await sleep(800);
const after = await evaluate(`document.body.innerText.includes('Microwave Receiver')`);
check('the Microwave Receiver once Earth Grid Expansion is completed', after);
await shot('buildings_receiver');
const bad = results.filter((r) => !r.ok).length;
console.log(`${results.length - bad}/${results.length} ok; page errors: ${b.errors.length}`);
for (const e of b.errors) console.log('  ' + e);
await b.close();
process.exit(bad || b.errors.length ? 1 : 0);
