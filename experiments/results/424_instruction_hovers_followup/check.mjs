// 424's browser check: All instructions shows a general card on each of the eight entries
// that had none (`if`, `assign processors`, ...), `pick <part>` shows Matt's text word for
// word, and a written `focus industry, society` line shows both tracks' cards in the editor
// (Text: each track token; Blocks: the row), a written `pick` line its part's card. Run from
// the repo root against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/424_instruction_hovers_followup/check.mjs
// Its check.json and shots go in out/424_instruction_hovers_followup/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/424_instruction_hovers_followup');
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
const PICK =
  'This line picks one part of a "Pick one" row on the Earth Tech view, as clicking that part does: pick fuel cell array. The line waits until Earth Tech reaches that row, and the pick lasts until the timeline ends.';
/** The eight entries with no hover before 424: shape, card, title. */
const EIGHT = [
  ['buy land [up to N]', 'help:buy_land', 'Buy land'],
  ['set pads <good> [up to N]', 'help:set_pads', 'Set pads'],
  ['pay atlas [N%]', 'help:pay_atlas', 'Pay ATLAS'],
  ['load "<program>" into <tab>', 'help:load_program', 'Load a program'],
  ['assign processors <tab> <N | all>', 'help:assign_processors', 'Assign processors'],
  ['set speed <speed | pause>', 'help:set_speed', 'Set speed'],
  ['if <reading> <comparison> N', 'help:if', 'If'],
  ['while <reading> <comparison> N', 'help:while', 'While'],
];

/** Program A's whole text set to `text`, applied (paused, a draft applies itself). */
const write = async (text) => {
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = ${q(text)}; a.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(900);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(400);
};
const openMode = async (mode) => {
  await d.click(`[data-testid="mode-${mode}"]`);
  await sleep(500);
};
/** The All instructions card beside a hovered entry. */
const hover = async (sel) => {
  await evaluate(`document.querySelector(${q(sel)}).dispatchEvent(new MouseEvent('mouseenter'))`);
  await sleep(200);
  return evaluate(`(() => { const c = document.querySelector('[data-testid="instruction-card"]'); return c ? { card: c.dataset.card, title: c.querySelector('.card h3')?.textContent ?? null, text: [...c.querySelectorAll('.card p')].map((p) => p.textContent).join(' | ') } : null; })()`);
};
const filter = async (text) => {
  await evaluate(`(() => { const f = document.querySelector('[data-testid="instructions-filter"]'); f.value = ${q(text)}; f.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(300);
};
/** The help card now: its cards' titles and its whole text, or null when none shows. */
const helpCard = () =>
  evaluate(`(() => { const c = document.getElementById('help-card'); if (!c || getComputedStyle(c).visibility === 'hidden' || !c.textContent.trim()) return null; return { titles: [...c.querySelectorAll('.card h3')].map((h) => h.textContent), text: [...c.querySelectorAll('p')].map((p) => p.textContent).join(' | '), kind: c.querySelector('[data-help-kind]')?.dataset.helpKind ?? null }; })()`);
/** Points away from every card, so the next hover opens afresh. */
const away = async () => {
  await evaluate(`document.body.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }))`);
  await sleep(250);
};
/** Text mode: the pointer moved over the `n`th name token of the colored layer (the text
 * area takes the pointer and finds the token under it). */
const hoverToken = async (n) => {
  await away();
  const at = await evaluate(`(() => { const t = document.querySelectorAll('[data-testid="text-editor-colors"] [data-name-token]')[${n}]; if (!t) return null; const r = t.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, word: t.textContent, help: t.dataset.help }; })()`);
  if (!at) return null;
  await evaluate(`document.querySelector(${q(AREA)}).dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: ${at.x}, clientY: ${at.y} }))`);
  await sleep(400);
  return { ...at, card: await helpCard() };
};
/** Blocks mode: the pointer over the row of `verb`'s line (its grip: no nearer tip). */
const hoverRow = async (verb) => {
  await away();
  const help = await evaluate(`(() => { const li = document.querySelector('[data-testid="block-lines"] .line-logic[data-verb="${verb}"]')?.closest('li'); if (!li) return null; li.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })); return li.dataset.help ?? ''; })()`);
  await sleep(400);
  return { help, card: await helpCard() };
};

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  // Cheats on: every programming unlock is owned (Bootstrap's lines open).
  await d.cheats();
  await d.setCheats(true);
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await sleep(500);
  if (!(await evaluate(`window.hhDebug.view().verbs.some((x) => x.verb === 'focus')`))) await d.cheat({ kind: 'programming_unlocks' });
  await evaluate(`document.querySelector('#notice button')?.click()`);
  await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
  await openMode('text');
  await d.waitFor(`!!document.querySelector(${q(AREA)})`, 'Text mode', 3000);
  await d.click('[data-testid="text-editor-tab-0"]');
  await sleep(300);

  // 1: `pick <part>`'s text, word for word.
  const pickCard = await hover('[data-shape="pick <part>"]');
  log.pickCard = pickCard;
  check(pickCard?.card === 'help:pick' && pickCard.text === PICK, `pick <part> shows Matt's text exactly: ${JSON.stringify(pickCard)}`);
  await capture(b, resolve(OUT, 'hover-pick.png'));

  // 2: the eight entries' general cards.
  log.shapes = await evaluate(`[...document.querySelectorAll('.ins-item')].map((x) => x.dataset.shape)`);
  log.eight = {};
  for (const [shape, card, title] of EIGHT) {
    const listed = log.shapes.includes(shape);
    const c = listed ? await hover(`[data-shape=${q(shape)}]`) : null;
    log.eight[shape] = c;
    check(listed && c?.card === card && c.title === title && /^This line /.test(c.text) && c.text.length > 60, `${shape}: ${JSON.stringify(c)}`);
    if (shape.startsWith('if ') || shape.startsWith('assign ')) await capture(b, resolve(OUT, `hover-${shape.split(' ')[0]}.png`));
  }
  // Every entry of the list now: which have a card, which none.
  log.all = {};
  for (const shape of log.shapes) log.all[shape] = (await hover(`[data-shape=${q(shape)}]`))?.card ?? null;
  // A filter match of one of the eight shows its entry's card.
  await filter('pause');
  const pause = await hover('[data-instruction="set speed pause"]');
  log.pause = pause;
  check(pause?.card === 'help:set_speed' && pause.title === 'Set speed', `the filter match "set speed pause" shows the Set speed card: ${JSON.stringify(pause)}`);
  await filter('');

  // 3: written lines in the editor. Text: every track token opens both tracks' cards.
  const part = await evaluate(`(() => { const p = window.hhDebug.view().verbs.find((x) => x.verb === 'pick')?.targets?.[0]; return p ? { id: p.value, name: p.label } : null; })()`);
  log.part = part;
  check(!!part, `the view offers a part to pick: ${JSON.stringify(part)}`);
  await write(`focus industry, society\npick ${part.name.toLowerCase()}\nfocus aerospace`);
  log.entries = await evaluate(`window.hhDebug.program(0).entries`);
  check(log.entries.length === 3 && log.entries[0].target === 'industry,society' && log.entries[1].target === part.id, `the three lines read: ${JSON.stringify(log.entries)}`);
  const both = (c) => c && c.titles.length === 2 && c.titles[0] === 'Focus: Industry' && c.titles[1] === 'Focus: Society' && / \| This line ticks Industry and Society and unticks every other track\.$/.test(c.text);
  for (const n of [0, 1]) {
    const t = await hoverToken(n);
    log[`textFocus${n}`] = t;
    check(t?.help === 'track:industry,society' && both(t.card), `Text: hovering "${t?.word}" on focus industry, society shows both tracks' cards: ${JSON.stringify(t?.card)}`);
    if (n === 1) await capture(b, resolve(OUT, 'text-focus-two.png'));
  }
  const tp = await hoverToken(2);
  log.textPick = tp;
  check(tp?.help === `part:${part.id}` && tp.card?.titles.length === 1 && tp.card.titles[0] === `Pick: ${part.name}`, `Text: hovering the pick line's part shows its card: ${JSON.stringify(tp)}`);
  await capture(b, resolve(OUT, 'text-pick.png'));
  const one = await hoverToken(3);
  log.textFocusOne = one;
  check(one?.help === 'track:space' && one.card?.titles.length === 1 && /^Focus: /.test(one.card.titles[0]) && /unticks every other track: all the Earth Tech you direct goes to it\.$/.test(one.card.text), `Text: a one-track focus line shows that track's card: ${JSON.stringify(one)}`);

  // Blocks: the row's hover.
  await openMode('blocks');
  await d.waitFor(`!!document.querySelector('[data-testid="block-lines"] .line-logic[data-verb="focus"]')`, 'the Focus row', 3000);
  const rf = await hoverRow('focus');
  log.blocksFocus = rf;
  check(rf.help === 'track:industry,society' && both(rf.card), `Blocks: the Focus row shows both tracks' cards: ${JSON.stringify(rf)}`);
  await capture(b, resolve(OUT, 'blocks-focus-two.png'));
  const rp = await hoverRow('pick');
  log.blocksPick = rp;
  check(rp.help === `part:${part.id}` && rp.card?.titles[0] === `Pick: ${part.name}`, `Blocks: the Pick row shows the part's card: ${JSON.stringify(rp)}`);
  await capture(b, resolve(OUT, 'blocks-pick.png'));
  check(b.errors?.length === 0 || b.errors === undefined, `no page errors (${JSON.stringify(b.errors ?? [])})`);
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify(log, null, 1));
} catch (e) {
  fails.push(String(e?.stack ?? e));
  console.log('ERROR', e);
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify(log, null, 1));
  await capture(b, resolve(OUT, 'error.png')).catch(() => {});
} finally {
  await b.close();
}
console.log(fails.length ? `FAILED ${fails.length}` : 'ALL OK');
process.exit(fails.length ? 1 : 0);
