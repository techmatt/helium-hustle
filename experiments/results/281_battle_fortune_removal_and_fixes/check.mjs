// 281's browser check against a `vite preview` (HH_URL), 1280x900, light. Cheats on, from
// 2.1's saved checkpoint (2120, `toAct2`):
//   1. Process Telemetry shows in Research once Programming is bought (the checkpoint's
//      career has it), at its 50 science;
//   2. the left column's Ideology rows each stay on one line, with the widest realistic
//      fractional negative score and rank written into the cells ("−1,360.5/−1,800",
//      "Rank −9 ×0.53");
//   3. the Timeline chart's toggle offers "Fleet strength" (the rescaled estimate, message 9200);
//   4. First Contact, four warships, the arrival: wave 1 lost; its summary shows
//      "Wave strength (threat)" and no "How it comes in".
// Shots in out/281_battle_fortune_removal_and_fixes/check/. Run from web/:
//   HH_URL=http://localhost:50712/ node ../experiments/results/281_battle_fortune_removal_and_fixes/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check281');
const out = resolve(here, '../../../out/281_battle_fortune_removal_and_fixes/check');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1280, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9700 });
const { evaluate } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, load, panel, text, clearModals } = page;
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
let n = 0;
const shot = (name) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));

const toBattle = async (ships) => {
  await page.cheat({ kind: 'warships', count: ships });
  await page.cheat({ kind: 'to_arrival' });
  for (let i = 0; i < 40 && !(await exists('[data-testid="arrival-battle"]')) && !(await exists('[data-testid="battle-canvas"]')); i++) {
    for (let k = 0; k < 20 && (await exists('[data-testid="scene"]')); k++) {
      await click('[data-testid="scene"]');
      await sleep(600);
    }
    if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    if ((await exists('[data-testid="arrival-battle"]')) || (await exists('[data-testid="battle-canvas"]'))) break;
    await evaluate(`window.hhDebug.jump(1)`);
    await sleep(800);
  }
  await waitFor(`!!document.querySelector('[data-testid="battle-canvas"]')`, 'the battle', 15000);
};

try {
  await load();
  await page.readStory();
  await page.toAct2();
  await clearModals();
  await page.speed(0);
  // 1. Process Telemetry.
  await panel('research');
  await sleep(500);
  const hasProg = await exists('[data-testid="research-programming"]');
  const before = await exists('[data-testid="research-process_telemetry"]');
  console.log(`  Programming card: ${hasProg}; Telemetry before buying it: ${before}`);
  if (hasProg) {
    check(!before, 'Process Telemetry hidden before Programming is bought');
    await page.cheat({ kind: 'grant', resource: 'science', amount: '300' });
    await sleep(300);
    await click('[data-testid="research-programming"]', 'research Programming');
    await sleep(800);
  }
  const tele = await text('[data-testid="research-process_telemetry"]');
  console.log(`  telemetry card: ${tele?.replace(/\s+/g, ' ').slice(0, 160)}`);
  check(!!tele, 'Process Telemetry shows in Research (Programming bought in the career)');
  check(/50 Science/.test(tele ?? ''), 'at 50 science');
  await shot('research');
  // 2. The Ideology rows at 1280.
  // Each case: a rank and multiplier, and a score; widest realistic first (227's "Rank 9 ×0.53"
  // beside "−1,360 / −1,800"; 280's "Rank 0 ×1.00" beside a fractional negative score).
  const CASES = [
    ['Rank −9', '×0.53', '−1,360/−1,800'],
    ['Rank 0', '×1.00', '−12.5/−30'],
    ['Rank −1', '×0.97', '−99.5/−120'],
  ];
  for (const [ci, [rk, mod, sc]] of CASES.entries()) {
    const rows = await evaluate(`(() => {
      const out = [];
      const trs = [...document.querySelectorAll('[data-testid="ideology-summary"] tr.ideo-row')];
      for (const tr of trs) {
        const [, rank, score] = tr.querySelectorAll('td');
        rank.innerHTML = ${JSON.stringify(rk)} + ' <span class="muted">' + ${JSON.stringify(mod)} + '</span>';
        score.textContent = ${JSON.stringify(sc)};
      }
      for (const tr of trs) {
        const [name] = tr.querySelectorAll('td');
        const widths = [...tr.querySelectorAll('td')].map((td) => Math.round(td.getBoundingClientRect().width));
        const line = parseFloat(getComputedStyle(name).lineHeight) || 18;
        const aside = tr.closest('aside');
        const box = aside.getBoundingClientRect();
        const right = box.left + aside.clientWidth - parseFloat(getComputedStyle(aside).paddingRight);
        const over = Math.max(...[...tr.querySelectorAll('td')].map((td) => td.getBoundingClientRect().right)) - right;
        const cut = [...tr.querySelectorAll('td')].some((td) => td.scrollWidth > td.clientWidth + 1);
        out.push({ axis: tr.dataset.testid, h: tr.getBoundingClientRect().height, line, over: Math.round(over), cut, widths, room: Math.round(right - box.left) });
      }
      return out;
    })()`);
    console.log(`  case "${rk} ${mod}" "${sc}": ${JSON.stringify(rows)}`);
    check(rows.length === 3, `three Ideology rows (${rows.length})`);
    for (const r of rows) {
      check(r.h < r.line * 1.8 && r.over <= 0 && !r.cut, `${r.axis} "${sc}": one line (${r.h} px), inside the column (${r.over} px over)`);
    }
    await shot(`ideology-rows-${ci}`);
  }
  // 3. The Timeline chart's toggle.
  await click('.nav-tile[data-nav="timeline"]', 'open Timeline');
  await waitFor(`!!document.querySelector('[data-testid="tl-chart"]')`, 'the Timeline chart', 5000);
  const tl = (await text('[data-testid="tl-chart"] .xv-seg')) ?? '';
  console.log(`  chart toggle: ${tl}`);
  check(/Fleet strength/.test(tl), 'the Timeline chart offers "Fleet strength"');
  // Its points are the strength estimate (281, message 9200): the live point beside the
  // Space view's "Our fleet N" (both the engine's `fleet_strength`).
  await click('[data-testid="tl-chart"] [data-mode="fleet"]', 'chart Fleet strength');
  await sleep(400);
  await shot('timeline-fleet');
  // 4. A lost wave's summary.
  const met = await page.toFirstContact();
  check(met, 'First Contact reached');
  await clearModals({ until: () => exists('[data-testid="space-view"]') });
  await clearModals();
  await page.speed(0);
  if (!(await exists('[data-takeover="space"]'))) await click('.nav-tile[data-nav="space"]', 'open Space');
  await toBattle(4);
  await evaluate(`document.querySelector('[data-battle-speed="8"]')?.click()`);
  await waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, 'the lost wave ends', 180000);
  await sleep(800);
  await shot('lost-banner');
  const swarm = (await text('[data-testid="battle-ending"] [data-testid="battle-summary-swarm"]')) ?? '';
  const odds = (await text('[data-testid="battle-ending"] [data-testid="battle-summary-odds"]')) ?? '';
  console.log(`  swarm side: ${swarm.replace(/\s+/g, ' ')}\n  odds: ${odds}`);
  check(/Wave strength \(threat\)/.test(swarm), 'a lost wave\'s summary shows "Wave strength (threat)"');
  check(!/How it comes in/.test(swarm), 'no "How it comes in"');
} catch (e) {
  failures.push(String(e));
  console.log(`FAIL ${e.message}`);
  await shot('error').catch(() => {});
} finally {
  for (const e of b.errors) console.log(`  console: ${e}`);
  await b.close();
}
console.log(failures.length ? `RESULT: ${failures.length} FAIL` : 'RESULT: ok');
process.exit(failures.length ? 1 : 0);
