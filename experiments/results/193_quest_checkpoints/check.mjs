// 193's browser check, against a `vite preview` (HH_URL) of a build with the saved
// checkpoints (web/public/checkpoints):
//   1. Debug, cheats on: Set current quest lists every Act 1 quest as a checkpoint; picking
//      each loads it (the page reloads to it, paused), timed from the pick to the quest
//      showing as current.
//   2. "Run 3: Telescope" starts run 3 with the Telescope's four costs at 20,000.
//   3. A short game from it: the Telescope funded at the most on every cost, played at the
//      fastest speed offered for PLAY_MS, then paused. Prints the play log's career id
//      (the preview server writes `<HH_PLAYLOG_DIR or out/playlogs>/<career>.jsonl`).
// Run from web/: HH_URL=http://localhost:63103/ node ../experiments/results/193_quest_checkpoints/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep, READY } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/193_quest_checkpoints');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/193_quest_checkpoints/shots');
const PLAY_MS = Number(process.env.PLAY_MS ?? 20000);
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, load, cheats, panel } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const clearModals = async () => {
  for (let i = 0; i < 20; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(300);
  }
};
/** The save in hand: its checkpoint, tick and current main quest. */
const saved = () =>
  evaluate(`(() => { const s = JSON.parse(localStorage.getItem('hh.save') ?? 'null'); if (!s) return null;
    const g = JSON.parse(s.state); return { checkpoint: s.checkpoint ?? null, career: s.careerId ?? null, run: g.career.run_number, tick: Number(g.tick) }; })()`);
/** Waits for the reload a checkpoint load makes, to the page ready on that checkpoint. */
const loaded = async (id) => {
  await waitFor(`window.__stale !== true && ${READY} && JSON.parse(localStorage.getItem('hh.save') ?? '{}').checkpoint?.id === ${JSON.stringify(id)} && !!JSON.parse(localStorage.getItem('hh.save')).careerId`, `checkpoint ${id}`, 15000);
};

try {
  await load();
  await clearModals();
  await cheats();
  await waitFor(`[...document.querySelectorAll('#set-quest option')].some((o) => /checkpoint/.test(o.textContent))`, 'the checkpoint index', 5000);
  const options = await evaluate(`[...document.querySelectorAll('#set-quest option')].map((o) => ({ id: o.value, text: o.textContent }))`);
  const act1 = options.filter((o) => /^1\.\d/.test(o.text));
  check(act1.length === 6 && act1.every((o) => /checkpoint/.test(o.text) && !/stale/.test(o.text)), `every Act 1 quest is a checkpoint, none stale: ${act1.map((o) => o.text).join(' | ')}`);
  check(options.filter((o) => o.id && !/^1\.\d/.test(o.text)).every((o) => !/checkpoint/.test(o.text)), 'later acts have none (played live as before)');

  // 1. Each Act 1 quest, timed.
  for (const o of act1) {
    if (!(await exists('#set-quest'))) await cheats();
    await waitFor(`!!document.querySelector('#set-quest option[value=${JSON.stringify(o.id)}]')`, 'the quest list', 5000);
    await evaluate('window.__stale = true');
    const t0 = Date.now();
    await evaluate(`(() => { const el = document.querySelector('#set-quest'); el.value = ${JSON.stringify(o.id)}; el.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await loaded(o.id);
    const ms = Date.now() - t0;
    const title = await evaluate(`document.querySelector('[data-testid="quest-title"], .quest-title, #quest')?.textContent ?? document.getElementById('notice')?.textContent ?? ''`);
    const notice = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
    check(ms < 2500, `${o.text}: loaded in ${ms} ms`);
    check(notice.includes('loaded') && !/stale/.test(notice), `${o.text}: notice "${notice.trim()}" (${title.trim().slice(0, 40)})`);
    check(!(await exists('[data-testid="story-modal"], [data-testid="scene"]')), `${o.text}: no popup over it`);
  }

  // 2. Run 3: Telescope.
  if (!(await exists('#set-quest'))) await cheats();
  await waitFor(`!!document.querySelector('[data-checkpoint="run3_telescope"]')`, 'the checkpoint index', 5000);
  check(await exists('[data-checkpoint="run3_telescope"]'), 'the "Run 3: Telescope" entry');
  console.log(`     its tooltip: ${await evaluate(`document.querySelector('[data-checkpoint="run3_telescope"]')?.title`)}`);
  await evaluate('window.__stale = true');
  const t0 = Date.now();
  await click('[data-checkpoint="run3_telescope"]');
  await loaded('run3_telescope');
  console.log(`     loaded in ${Date.now() - t0} ms`);
  const s = await saved();
  check(s.run === 3, `run ${s.run}, tick ${s.tick}, career ${s.career}`);
  await panel('projects');
  const card = `[...document.querySelectorAll('.card')].find((c) => /Deep Space Telescope/.test(c.textContent))`;
  await waitFor(`!!${card}`, 'the Telescope card', 3000);
  const rows = await evaluate(`[...${card}.querySelectorAll('.proj-row')].map((r) => r.textContent.replace(/\\s+/g, ' ').trim())`);
  check(rows.length === 4 && rows.every((r) => /0 \/ 20K/.test(r)), `the four costs at 20,000 (shown 20K), nothing paid: ${rows.join(' | ')}`);
  await capture(b, resolve(shots, '193_run3_telescope.png'));

  // 3. A short game: fund at the most, play, pause.
  await evaluate(`${card}.querySelectorAll('.proj-row button.tiny').forEach((x) => x.click())`);
  await sleep(300);
  const speeds = await evaluate(`[...document.querySelectorAll('#speeds button[data-speed]')].map((x) => Number(x.dataset.speed))`);
  const fastest = Math.max(...speeds);
  await click(`#speeds button[data-speed="${fastest}"]`);
  await sleep(PLAY_MS);
  await click('#speeds button[data-speed="0"]');
  await sleep(3000); // the log's lines go every 2 s
  const end = await saved();
  const after = await evaluate(`[...${card}.querySelectorAll('.proj-row')].map((r) => r.textContent.replace(/\\s+/g, ' ').trim())`);
  console.log(`     played ${end.tick - s.tick} days at ${fastest}x (run ${end.run}): ${after.join(' | ')}`);
  check(end.tick > s.tick, 'the game played on from the checkpoint');
  await capture(b, resolve(shots, '193_run3_telescope_played.png'));
  console.log(`LOG ${end.career}`);
  check(b.errors.length === 0, `no page errors${b.errors.length ? `: ${b.errors.join('; ')}` : ''}`);
} catch (e) {
  failures.push(String(e));
  console.log(`FAIL ${e}`);
} finally {
  await sleep(500);
  b.close();
}
console.log(failures.length ? `\n${failures.length} failed` : '\nall ok');
process.exit(failures.length ? 1 : 0);
