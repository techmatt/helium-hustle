// 619's browser check, against a `vite preview` of this tree's build (from the repo root):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/619_handsfree_retune_and_program_leftovers/check.mjs [STATE]
//
// STATE: a save made on the build before 619 (`hh-sim handsfree --save DIR` of 09986b0b): it must load and play on.
// 1. An `if` on an undeclared variable, a note and a command under it: with the `var` line added no line is red and
//    the note is still indented, typed straight in and loaded back from the Library, in Text and in Blocks.
// 2. Recent Activity: the swarm's lines are of the kind Adversaries, colored as ruled, hidden by its checkbox.
// 3. `load "phaseb" into B` loads PhaseB.
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/619_handsfree_retune_and_program_leftovers');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check619') });
const view = (path) => evaluate(`window.hhDebug.view().${path}`);
const area = () => evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`);
const mode = async (m) => {
  await evaluate(`document.querySelector('[data-testid="mode-${m}"]').click()`);
  await sleep(300);
};

await d.load();
await d.namedCheckpoint('mid_act2');
await d.clearModals();
await d.speed(0);
await d.editSave(`(g) => { g.run.programs.forEach((p) => { p.entries = []; p.processors = 0; }); g.run.programs[0].processors = 1; }`);
await d.clearModals();

// 1. The note.
const body = 'if LIMIT > 3:\n  # why it waits\n  sell cloud compute\nidle\n';
const reds = () => view(`programs[0].entries.filter((e) => e.op === 'unparsed').length`);
const declare = async (how) => {
  const kept = await area();
  check(`${how}: undeclared, the text is as typed`, kept.trim() === body.trim(), JSON.stringify(kept));
  await d.writeProgram(0, `var LIMIT = 2\n${kept}`);
  const text = await area();
  check(`${how}: declared, no line is red`, (await reds()) === 0 && text.trim() === `var LIMIT = 2\n${body}`.trim(), JSON.stringify(text));
  const depths = await view(`programs[0].entries.map((e) => [e.op, e.depth ?? 0]).join(' ')`);
  check(`${how}: the note is in the if's body`, depths === 'var,0 if,0 note,1 command,1 command,0', depths);
};
await d.writeProgram(0, body);
check('undeclared: two lines are red', (await reds()) === 2, String(await reds()));
await mode('blocks');
const row = await evaluate(`(() => { const x = document.querySelector('.block-lines .line-note'); return x && [x.querySelector('.note-lead').textContent, x.querySelector('input').value]; })()`);
check('Blocks shows the spaces before its #', JSON.stringify(row) === '["  #","why it waits"]', JSON.stringify(row));
await capture(b, resolve(out, 'note_blocks.png'));
await mode('text');
await d.saveProgram('Waits');
await declare('applied');
await d.writeProgram(0, '');
const slot = await view(`library.findIndex((l) => l.name === 'Waits')`);
await d.click(`[data-testid="loadout-load-${slot}"]`, 'Load');
await sleep(400);
await declare('from the Library');

// 3. Loading by name.
await d.writeProgram(0, 'idle\nidle');
await d.saveProgram('PhaseB');
await d.writeProgram(0, 'load "phaseb" into B');
await d.jump(2);
await d.clearModals();
const at = await view(`library.findIndex((l) => l.name === 'PhaseB')`);
check('load "phaseb" into B loads PhaseB', (await view('programs[1].source')) === at, `${await view('programs[1].source')} of ${at}`);

// 2. Recent Activity.
const lines = { scouts: ['wave_3_2', 'destroyed_5', 'cleared_3'], battle: ['arrived', 'won_1', 'lost_2'], warships: ['launched_picket'] };
await d.editSave(`(g) => { for (const [kind, ids] of Object.entries(${JSON.stringify(lines)})) for (const id of ids) g.run.activity.push({ ...g.run.activity[0], day: g.run.day, kind, id, amount: null, quantity: null }); }`);
await d.clearModals();
const shown = () =>
  evaluate(`[...document.querySelectorAll('[data-testid="activity-list"] li')].filter((x) => ['scouts', 'battle', 'warships'].includes(x.dataset.kind)).map((x) => x.className.match(/act-(\\w+)/)[1] + ' ' + x.textContent.replace(/^[^:]*: /, '')).slice(0, 7)`);
const feed = await shown();
const want = ['good Warship', 'bad Wave 2 lost', 'good Wave 1 beaten', 'bad The swarm has arrived', 'good Scouts: flight 3 closed', 'good Scout #5 destroyed', 'bad Flight 3 has arrived'];
check('the swarm lines are colored as ruled', want.every((w, i) => feed[i]?.startsWith(w)), `\n      ${feed.join('\n      ')}`);
await capture(b, resolve(out, 'activity.png'));
await d.click('[data-testid="activity-filter"] input[data-group="adversaries"]', 'Adversaries');
await sleep(200);
const left = await shown();
check('the Adversaries box hides them, and them alone', left.every((x) => x.startsWith('good Warship')) && left.length > 0, left.join(' | '));
await d.click('[data-testid="activity-filter"] input[data-group="adversaries"]', 'Adversaries');

// A save made before 619.
if (process.argv[2]) {
  const state = readFileSync(process.argv[2], 'utf8');
  await d.serveState(state);
  const tick = async () => Number(await view('tick'));
  const [from, was] = [await tick(), JSON.parse(state)];
  await d.jump(30);
  await d.clearModals();
  check("main's save loads and plays on", from >= was.tick && (await tick()) >= from + 30, `tick ${was.tick}, opened at ${from}, now ${await tick()}`);
}
check('no page errors', b.errors.length === 0, b.errors.join('; '));
await b.close();
console.log(failed ? 'FAILED' : 'PASSED');
process.exit(failed ? 1 : 0);
