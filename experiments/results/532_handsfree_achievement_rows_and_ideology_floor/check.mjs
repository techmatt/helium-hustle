// 532's browser check of the Achievements page's six rows and the hands-free marker, against a
// `vite preview` (HH_URL), from the Mid-Act 2 checkpoint: the rows' order, each hands-free row's
// color, the marker before and after a project is funded by hand (and its hover), the Programs tabs
// and title line at 1280 (593 moved the marker there), and a retirement with an ideology below 0. Both themes. Shots in out/<item>/shots.
// Run from web/, after `npm run build`:
//   HH_URL=http://localhost:55375/ node ../experiments/results/532_handsfree_achievement_rows_and_ideology_floor/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/532_handsfree_achievement_rows_and_ideology_floor');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1400, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check532'), settle: 700 });
const size = (width, height) => send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
const marker = (page) =>
  evaluate(`[...document.querySelectorAll('${page} .hands-free')].map((x) => ({ text: x.textContent.trim(), tip: x.title || x.dataset.tip || '', color: getComputedStyle(x).color, ended: x.dataset.ended ?? null }))`);
const rows = () =>
  evaluate(`[...document.querySelectorAll('[data-panel="achievements"] [data-testid="achievement-row"]')].map((r) => ({
    id: r.dataset.row, name: r.querySelector('h3').childNodes[0].textContent.trim(), entries: r.querySelectorAll('[data-testid="badge"]').length,
    border: getComputedStyle(r).borderLeftColor + ' ' + getComputedStyle(r).borderLeftWidth, heading: getComputedStyle(r.querySelector('h3')).color, reward: r.querySelector('.row-reward').textContent }))`);
const theme = (t) => evaluate(`document.documentElement.dataset.theme = ${JSON.stringify(t)}`);

await d.load();
await d.namedCheckpoint('mid_act2');
await d.clearModals();
await d.speed(0);
await evaluate('window.hhDebug.jump(3)');
await sleep(500);
await d.clearModals();
await d.speed(0);

await d.panel('achievements');
for (const t of ['light', 'dark']) {
  await theme(t);
  await sleep(200);
  const r = await rows();
  if (t === 'light') console.log(r.map((x) => `  ${x.id} "${x.name}" ${x.entries} ${x.reward}`).join('\n'));
  check(`${t}: six rows in order`, r.map((x) => x.id).join() === 'hands_free_runs,row1,row2,row3,hands_free_timelines,row4' && r.every((x) => x.entries === 6));
  const [run, timeline] = [r[0], r[4]];
  const plain = r.filter((x) => x.id.startsWith('row'));
  check(`${t}: two row colors, the others neutral`, run.border !== timeline.border && run.heading !== timeline.heading && new Set(plain.map((x) => x.heading)).size <= 2 && plain.every((x) => x.heading !== run.heading && x.heading !== timeline.heading && x.border.endsWith(' 0px')), `${run.heading} / ${timeline.heading} / ${plain.map((x) => x.heading).join(' ')}`);
  console.log('  marker', JSON.stringify(await marker('[data-panel="achievements"]')));
  await shot(`achievements-${t}`);
}
await theme('light');

await d.panel('projects');
await evaluate(`[...document.querySelectorAll('[data-panel="projects"] .proj-row button')].find((x) => x.textContent.trim() === 'Max' && !x.disabled).click()`);
await sleep(300);
await d.panel('achievements');
const after = await marker('[data-panel="achievements"]');
console.log('  after funding by hand', JSON.stringify(after));
check('funding by hand ends the run and the timeline', after.length === 2 && after.every((x) => x.ended !== null), after.map((x) => x.tip).join(' | '));
await shot('achievements-ended');

await size(1280, 900);
await d.panel('programs');
for (const mode of ['text', 'blocks']) {
  await d.click(`[data-testid="mode-${mode}"]`, mode).catch(() => {});
  await sleep(300);
  const bar = await evaluate(`(() => { const bar = document.querySelector('[data-takeover="programs"] .te-bar'); const tabs = [...bar.querySelectorAll('.te-tabs button')]; const m = document.querySelector('[data-takeover="programs"] .takeover-head .hands-free-marker');
    return { tops: [...new Set(tabs.map((x) => Math.round(x.getBoundingClientRect().top)))], tabs: tabs.length, marker: m?.textContent, h: Math.round(m?.getBoundingClientRect().height ?? 0) }; })()`);
  check(`1280 ${mode}: the program tabs on one row, the marker on the title line`, bar.tops.length === 1 && !!bar.marker, JSON.stringify(bar));
  await shot(`programs-1280-${mode}`);
}
await size(1600, 1400);

await d.setIdeology({ nationalist: -500, humanist: 500, rationalist: 0 });
await d.panel('ideologies');
console.log('  Ideologies says', await evaluate(`[...document.querySelectorAll('[data-panel="ideologies"] p, [data-panel="ideologies"] li')].map((x) => x.textContent).filter((x) => /retir/i.test(x)).join(' | ')`));
await d.panel('retirement');
console.log('  Retirement says', await evaluate(`document.querySelector('[data-panel="retirement"]').innerText.split('\\n').filter((x) => /ideolog/i.test(x)).join(' | ')`));
await shot('retirement');
await d.click('[data-testid="retire"]');
await d.waitFor(`!!document.querySelector('[data-testid="retire-confirm"]')`, 'the confirmation');
await d.click('[data-testid="retire-confirm"]');
await d.waitFor(`!!document.querySelector('[data-testid="continue"]')`, 'the run summary');
const carried = await evaluate(`document.querySelector('[data-testid="continue"]').parentElement.querySelector('[data-testid="ideology-below-zero"]')?.parentElement.innerText.replace(/\\s+/g, ' ')`);
check('the run summary says a score below 0 went back to 0', /Humanist/.test(carried ?? '') && !/Nationalist/.test(carried), carried);
await shot('summary');
check('no page errors', b.errors.length === 0, b.errors.slice(0, 3).join(' | '));
await b.close();
process.exit(failed ? 1 : 0);
