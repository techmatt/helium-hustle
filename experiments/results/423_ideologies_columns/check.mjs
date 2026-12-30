// 423's browser check: in a run where Humanists were funded, the Ideologies panel's columns
// show each other faction's per-fund loss with its record factor (the Nationalist/Rationalist
// difference), the fade line reads in years, and a rank-5 milestone's hover is the project's
// card. Run from the repo root against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/423_ideologies_columns/check.mjs
// Its check.json and shots go in out/423_ideologies_columns/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/423_ideologies_columns');
mkdirSync(OUT, { recursive: true });
const url = pageUrl('check');
const b = await launch({ width: 1280, height: 900, profileRoot: resolve(OUT, 'profile') });
const d = driver(b, { url });
const { evaluate } = b;
const fails = [];
const log = {};
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) fails.push(what);
};
const AREA = '[data-testid="text-editor-area"]';
const FUNDS = 20;

/** A column's rows as the page shows them. */
const column = (axis) =>
  evaluate(`(() => {
    const c = document.querySelector('[data-testid="ideology-col-${axis}"]');
    if (!c) return null;
    const row = (li) => ({ text: li.textContent.replace(/\\s+/g, ' ').trim(), moved: li.dataset.moved ?? null, perFund: li.dataset.perFund ?? null });
    return {
      rank: c.querySelector('[data-testid="ideology-col-score-${axis}"]').textContent.trim(),
      change: c.querySelector('[data-testid="ideology-change-${axis}"]').textContent.trim(),
      rows: [...c.querySelectorAll('.ideo-moves li')].map(row),
      effects: [...c.querySelectorAll('[data-testid="axis-effect-${axis}"] li')].map((li) => li.textContent.trim()),
      text: c.textContent.replace(/\\s+/g, ' ').trim(),
    };
  })()`);
/** Points the help layer at `sel` as a mouse would and returns its card. */
const hover = async (sel) => {
  await evaluate(`document.querySelector(${q(sel)}).dispatchEvent(new MouseEvent('mouseover', { bubbles: true }))`);
  await sleep(500);
  return evaluate(`(() => {
    const c = document.querySelector('[data-testid="help-card"]');
    if (!c) return null;
    const p = c.querySelector('.card.project');
    return {
      project: p?.dataset.id ?? null,
      name: p?.querySelector('h3')?.textContent ?? null,
      note: c.querySelector('.hc-note')?.textContent ?? null,
      cost: c.querySelector('[data-testid="project-cost"]')?.textContent.replace(/\\s+/g, ' ').trim() ?? null,
      effects: [...(p?.querySelectorAll('.card-text li, .card-text .effect-line') ?? [])].map((x) => x.textContent.trim()),
      desc: p?.querySelector('.project-desc')?.textContent ?? null,
      text: c.textContent.replace(/\\s+/g, ' ').trim(),
    };
  })()`);
};

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.cheats();
  await d.setCheats(true);
  // Timeline 4: Nationalist holds an investment record, Humanist and Rationalist none.
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await sleep(500);
  await d.completeResearch();
  await d.grant('credits', 100000);
  await d.grant('energy', 1000);
  await evaluate(`document.querySelector('#notice button')?.click()`);
  log.records = await evaluate(`window.hhDebug.view().saga.records.axes.map((a) => ({ axis: a.axis, rank: a.rank, cross_factor: a.cross_factor }))`);
  const rec = Object.fromEntries(log.records.map((a) => [a.axis, Number(a.cross_factor)]));
  check(rec.nationalist < 1 && rec.rationalist === 1, `the records differ: ${JSON.stringify(log.records)}`);

  // Fund Humanists, one a day.
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
  await d.click('[data-testid="mode-text"]');
  await d.waitFor(`!!document.querySelector(${q(AREA)})`, 'Text mode', 3000);
  await d.click('[data-testid="text-editor-tab-0"]');
  await sleep(300);
  if ((await evaluate(`window.hhDebug.program(0).processors`)) === 0) await d.click('[data-testid="programs-proc-plus"]');
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = 'fund humanists'; a.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(900);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(400);
  const procs = await evaluate(`window.hhDebug.program(0).processors`);
  await d.jump(Math.ceil(FUNDS / procs));
  await sleep(600);
  await d.clearModals();
  log.scores = await evaluate(`window.hhDebug.view().ideology.map((a) => ({ axis: a.axis, score: a.score, rank: a.rank }))`);
  log.funding = await evaluate(`window.hhDebug.view().ideology_funding`);

  await d.click('.nav-tile[data-nav="ideologies"]');
  await d.waitFor(`!!document.querySelector('[data-testid="ideology-columns"]')`, 'the Ideologies columns', 3000);
  await sleep(300);
  const [nat, hum, rat] = [await column('nationalist'), await column('humanist'), await column('rationalist')];
  log.columns = { nationalist: nat, humanist: hum, rationalist: rat };
  const lossRow = (c) => c.rows.find((r) => /from funding Humanists/.test(r.text));
  const [nl, rl] = [lossRow(nat), lossRow(rat)];
  check(Number(hum.rows[0].moved) > 0 && /^\+[\d.]+ from funding Humanists\s*\+[\d.]+ per Humanist fund/.test(hum.rows[0].text), `Humanist shows its own funding: ${hum.rows[0].text}`);
  check(!!nl && /per Humanist fund \(record ×0\.\d\d\)/.test(nl.text), `Nationalist's loss names its record factor: ${nl?.text}`);
  check(!!rl && /per Humanist fund$/.test(rl.text) && !/record/.test(rl.text), `Rationalist's loss has no record factor: ${rl?.text}`);
  check(Number(nl.perFund) < Number(rl.perFund) && Number(nl.moved) > Number(rl.moved) && Number(rl.moved) < 0, `Nationalist lost less per fund (${nl.perFund} against ${rl.perFund}) and in all (${nl.moved} against ${rl.moved})`);
  const score = (axis) => Number(log.scores.find((a) => a.axis === axis).score);
  check(score('nationalist') > score('rationalist'), `so its score is higher: ${score('nationalist')} against ${score('rationalist')}`);
  check(Math.abs(Number(nl.perFund) - 0.5 * rec.nationalist) < 1e-5, `the per-fund loss is 0.5 × the record factor ${rec.nationalist}: ${nl.perFund}`);
  check(/^Rank .+ · ×[\d.]+ · score /.test(nat.rank), `a column leads with rank, ×m and score: ${nat.rank}`);
  await capture(b, resolve(OUT, 'columns.png'));

  // The shared lines: the fade in years.
  log.shared = await evaluate(`[...document.querySelectorAll('[data-testid="ideology-shared"] li')].map((li) => li.textContent.trim())`);
  const dpy = await evaluate(`window.hhDebug.view().days_per_year`);
  const fade = await evaluate(`window.hhDebug.view().ideology_effects.find((e) => e.kind === 'fade')`);
  const years = (Number(fade.value) / dpy).toFixed(1);
  log.fade = { days: fade.value, dpy, years };
  check(log.shared.includes(`While you are retired, every faction's score fades, halving every ${years} years.`), `the fade reads in years (${fade.value} days ÷ ${dpy} = ${years}): ${JSON.stringify(log.shared)}`);

  // Show every effect adds the formulas inline.
  await d.click('[data-testid="ideology-details-toggle"] input');
  await sleep(300);
  log.formulas = await evaluate(`[...document.querySelectorAll('[data-panel="ideologies"] .ideo-formula')].map((x) => x.textContent.trim())`);
  check(log.formulas.some((t) => /\(record\) = /.test(t)) && log.formulas.some((t) => /^Half-life/.test(t)), `Show every effect adds the formulas: ${JSON.stringify(log.formulas.slice(0, 4))}`);
  await capture(b, resolve(OUT, 'columns-formulas.png'));
  await d.click('[data-testid="ideology-details-toggle"] input');
  await sleep(200);

  // A rank-5 milestone's hover is the project's card; rank 10 keeps its text.
  const five = '[data-testid="axis-milestones-nationalist"] .axis-milestone[data-rank="5"]';
  await evaluate(`document.querySelector(${q(five)}).scrollIntoView({ block: 'center' })`);
  await sleep(300);
  const card = await hover(five);
  log.milestoneCard = card;
  check(card?.project === 'power_exchange' && /When completed:/.test(card.text) && !!card.cost && !!card.desc, `rank 5's hover is the project card with cost and description: ${JSON.stringify(card)}`);
  check(/^Rank 5: Opens the Lunar Power Exchange project/.test(card?.note ?? ''), `its note is the slot's text: ${card?.note}`);
  await capture(b, resolve(OUT, 'milestone-hover.png'));
  const ten = await hover('[data-testid="axis-milestones-nationalist"] .axis-milestone[data-rank="10"]');
  log.rankTen = ten;
  check(ten?.project === null && /^Rank 10: /.test(ten.text), `rank 10 keeps its short text: ${ten?.text}`);
  const act3 = await hover('[data-testid="axis-milestones-nationalist"] .axis-milestone[data-rank="15"]');
  check(act3?.project === null && /Requires Act 3/.test(act3.text), `rank 15 keeps "Requires Act 3": ${act3?.text}`);
  // The cards under the columns keep their emblem, rank numeral, bar and track.
  log.cards = await evaluate(`[...document.querySelectorAll('.axis')].map((c) => ({ axis: c.dataset.axis, emblem: !!c.querySelector('.axis-emblem'), rank: c.querySelector('.axis-rank-num')?.textContent, bar: !!c.querySelector('.bar'), track: !!c.querySelector('.axis-track'), effect: !!c.querySelector('.axis-effect') }))`);
  check(log.cards.length === 3 && log.cards.every((c) => c.emblem && c.bar && c.track && !c.effect), `the three cards stay, without the effect line: ${JSON.stringify(log.cards)}`);
} catch (e) {
  fails.push(`threw: ${e?.stack ?? e}`);
  console.log(`FAIL threw: ${e?.stack ?? e}`);
  await capture(b, resolve(OUT, 'failure.png')).catch(() => {});
} finally {
  log.fails = fails;
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify(log, null, 2));
  await b.close();
}
console.log(fails.length === 0 ? 'all ok' : `${fails.length} failed`);
process.exit(fails.length === 0 ? 0 : 1);
