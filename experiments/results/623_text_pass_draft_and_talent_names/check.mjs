// 623's browser check, against a `vite preview` of a static build: an arrival won shows "Silence the
// Resonator" complete, then the ending scene, closing on "To be continued". Run from web/:
//
//   HH_URL=http://localhost:<port>/ node ../experiments/results/623_text_pass_draft_and_talent_names/check.mjs
//
// Shots go to out/<item>/shots. (609's check.mjs, part `won`, covers what follows the summary.)
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const TEXT = "A crack opens along the Resonator's hull. The admirals order every ship to fire into it, and you watch from the Moon as it spreads to the far side.";
const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/623_text_pass_draft_and_talent_names');
mkdirSync(resolve(out, 'shots'), { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9500 });
const d = driver(b, { url: pageUrl('check623'), settle: 500, readyMs: 60000 });
await d.load();
await d.cheats();
await d.namedCheckpoint('mid_act2');
await d.clearModals();
await d.editSave(`(g) => { g.career.completed_quests = [...new Set([...g.career.completed_quests, 'qfirst_encounter'])].sort(); }`);
console.log(`     quest before: ${await d.view('v.quest?.id')}`);
for (let i = 0; i < 6; i++) await d.cheat({ kind: 'warships', count: 100 });

const seen = [];
const on = async (kind, x) => {
  const row = { kind, quest: x.quest ?? '', text: (x.text ?? '').trim() };
  if (kind === 'story') Object.assign(row, await b.evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); return { page: m.dataset.kind, text: m.innerText }; })()`));
  if (JSON.stringify(seen.at(-1)) === JSON.stringify(row)) return;
  seen.push(row);
  await capture(b, resolve(out, 'shots', `${String(seen.length).padStart(2, '0')}-${kind}.png`));
};
if (!(await d.toArrival({ on }))) throw new Error('no arrival');
for (let i = 0; i < 120 && !seen.some((r) => r.kind === 'timeline-summary'); i++) {
  await d.clearModals({ on });
  await d.heldJump(30);
  await sleep(300);
}
await d.clearModals({ on });
for (const r of seen) console.log(`     ${r.kind} ${r.quest} ${r.page ?? ''}: ${JSON.stringify(r.text.slice(0, 260))}`);

const popup = seen.findIndex((r) => r.quest === 'qsilenced' && r.page === 'payoff');
const card = seen.findIndex((r) => r.kind === 'scene' && /To be continued/i.test(r.text));
const scene = seen.findIndex((r) => r.kind === 'scene' && /The Resonator breaks apart/.test(r.text));
const p = seen[popup]?.text ?? '';
check('the popup, complete, with its goal and the text', /Silence the Resonator\s*complete/i.test(p) && p.includes(TEXT) && /Destroy the Resonator/.test(p));
check('then the scene, then "To be continued"', popup >= 0 && popup < scene && scene < card, `${popup} < ${scene} < ${card}`);
check('no story page after the card', !seen.slice(card + 1).some((r) => r.kind === 'story' || r.kind === 'scene'));
check('no page errors', !b.errors?.length, JSON.stringify(b.errors ?? []));
await b.close();
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
