// 581's browser check against a `vite preview` (HH_URL): one reason for why a program line didn't act,
// wherever it shows. An example each of a line that is locked, short of a resource, short of its count,
// passed over by an `if`, and failed; for each, the text of the tab light's hover, the right column's row
// and its handle, Blocks' row and its handle, Text's dot and Text's note, each of which must hold the
// engine's reason word for word. A row's hover that is a card is read by hovering it. (587: the light
// never names a line an `if` passed over, so that example's reason is read off the row.)
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/581_one_reason_for_a_skipped_line/check.mjs
// Output: out/581_one_reason_for_a_skipped_line/check/. About a minute; CASES=locked+short runs those alone,
// beside another with its own PORT_BASE.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/581_one_reason_for_a_skipped_line/check');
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

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, `profile_${process.env.CASES ?? 'all'}`), portBase: Number(process.env.PORT_BASE ?? 9100) });
const page = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const { evaluate } = b;
const { click, speed, clearModals, panel } = page;

/** What hovering the element `find` (an expression) shows. */
const hover = async (find) => {
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 });
  await sleep(120);
  const at = await evaluate(`(() => { const e = ${find}; if (!e) return null; e.scrollIntoView({ block: 'nearest' }); const r = e.getBoundingClientRect(); return { x: r.x + Math.min(r.width / 2, 40), y: r.y + r.height / 2 }; })()`);
  if (!at) return null;
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
  await sleep(500);
  return evaluate(`[...document.querySelectorAll('[role="tooltip"], .tooltip, .tip')].map((e) => e.innerText).join(' ').replace(/\\s+/g, ' ').trim()`);
};

/** Every place that explains line `l` of Program A, by name. */
const places = async (l) => {
  const seen = {};
  await page.closeTakeover('programs');
  await sleep(200);
  seen.light = await hover(`document.querySelector('.prog-tabs button[data-program="0"]')`);
  seen['right row'] = await hover(`document.querySelector('.side-lines li[data-line="${l}"] .line-main')`);
  seen['right handle'] = await hover(`document.querySelector('.side-lines li[data-line="${l}"] .grip')`);
  await panel('programs');
  await click('[data-testid="mode-blocks"]', 'Blocks');
  await sleep(300);
  seen['Blocks row'] = await hover(`document.querySelector('.block-lines li[data-line="${l}"] .line-main') ?? document.querySelector('.block-lines li[data-line="${l}"]')`);
  seen['Blocks handle'] = await hover(`document.querySelector('.block-lines li[data-line="${l}"] .grip')`);
  seen['Blocks slot'] = await evaluate(`document.querySelector('.block-lines li[data-line="${l}"] [data-line-why], .block-lines li[data-line="${l}"] .short-note')?.innerText ?? ''`);
  await capture(b, resolve(out, `${name}_blocks.png`));
  await page.openText();
  await page.programTab(0);
  await sleep(300);
  seen['Text dot'] = await hover(`document.querySelector('.te-gutter [data-line="${l}"]')`);
  seen['Text note hover'] = await hover(`document.querySelectorAll('.te-notes .te-row')[${l}]`);
  seen['Text note'] = await evaluate(`document.querySelectorAll('.te-notes .te-row')[${l}]?.innerText ?? ''`);
  await capture(b, resolve(out, `${name}_text.png`));
  return seen;
};

let name = '';
/** Plays `text` a day at a time until line `l` says `why`, then reads every place. */
const example = async ({ id, scenario, text, line, why, note = true, quiet = false, before }) => {
  name = id;
  await page.startScenario(scenario);
  await page.ownKept();
  await clearModals();
  await speed(0);
  if (before) await before();
  await page.writeProgram(0, text);
  for (let d = 0; d < 6; d++) {
    await page.jump(1);
    await clearModals();
    if (await evaluate(`${why}.test(JSON.stringify(window.hhDebug.view().programs[0].status?.tip ?? null) + JSON.stringify(window.hhDebug.view().programs[0].says[${line}]))`)) break;
  }
  const seen = await places(line);
  say(`\n${id}: ${JSON.stringify(text)}, line ${line + 1}`);
  for (const [k, v] of Object.entries(seen)) say(`     ${k}: ${v}`);
  // The reason as the light words it, which every other place must hold.
  const lit = seen.light?.match(/ · [^·]*?: (.+)$/)?.[1] ?? '';
  const reason = quiet ? (seen['right row']?.match(/this pass: ([^.]+)/)?.[1] ?? '') : lit;
  if (quiet) check(lit === '' && /runs in full$/.test(seen.light ?? ''), `${id}: the light names no line: "${seen.light}"`);
  else check(reason !== '', `${id}: the light names the line and why: "${reason}"`);
  for (const [k, v] of Object.entries(seen)) {
    if (k === 'light' || k === 'Blocks slot' || (!note && k === 'Text note')) continue;
    // A locked building's card says its lock on its own line, "Locked: requires X" (Matt, 401).
    const lock = id === 'locked_card' && k.endsWith('row') ? `Locked: ${reason.slice('locked ('.length, -1)}` : reason;
    check(reason !== '' && (v ?? '').includes(lock), `${id}: ${k}`);
  }
};

const cases = process.env.CASES?.split('+');
const EXAMPLES = [
  { id: 'locked', scenario: 'golden_start', text: 'idle\ndream', line: 1, why: '/line.locked/' },
  { id: 'short', scenario: 'golden_start', text: 'build solar panel\nidle', line: 0, why: '/resources.needed|over_storage/' },
  { id: 'count', scenario: 'pad_loading', text: 'set pads titanium 9\nidle', line: 0, why: '/pads_short|pads_one/', note: false },
  { id: 'if', scenario: 'golden_start', text: 'if credits >= 900000:\n  buy ice\nidle', line: 1, why: '/jump_false/', note: false, quiet: true },
  { id: 'failed', scenario: 'pad_loading', text: 'load "gone" into B\nidle', line: 0, why: '/line.load_no_program/' },
  // Besides the five: a locked row whose hover is its building's card, and a line that doesn't read.
  { id: 'locked_card', scenario: 'golden_start', text: 'build excavator\nidle', line: 0, why: '/line.locked/' },
  { id: 'invalid', scenario: 'golden_start', text: 'idle\nfrobnicate', line: 1, why: '/said_invalid/' },
];
await page.load();
await page.autoStory();
for (const e of EXAMPLES) if (!cases || cases.includes(e.id)) await example(e);
check(b.errors.length === 0, `no page errors: ${b.errors.join(' | ')}`);
say(`${failures} failures`);
writeFileSync(resolve(out, `log_${process.env.CASES ?? 'all'}.txt`), log.join('\n') + '\n');
await b.close();
process.exit(failures ? 1 : 0);
