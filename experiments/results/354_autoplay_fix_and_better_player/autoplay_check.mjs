// From a new game, Autoplay On (Click through on), at a speed, for N seconds: what the save shows.
// usage: HH_URL=http://localhost:65269/ node autoplay_check.mjs [seconds] [speed] [player]
// (Run from the repo root; RESPEED=1 sets the speed again after Act 1's end, which plays on at 1x.)
import { launch, driver, sleep } from '../../../web/scripts/cdp.mjs';

const secs = Number(process.argv[2] ?? 60);
const spd = process.argv[3] ?? '200';
const player = process.argv[4] ?? '';
const url = process.env.HH_URL;
const b = await launch({ width: 1400, height: 900, profileRoot: 'out/354_autoplay_fix_and_better_player/profiles' });
const d = driver(b, { url });
await d.load();
const read = () =>
  b.evaluate(`(() => {
    const s = JSON.parse(localStorage.getItem('hh.save') ?? 'null');
    const st = s ? (typeof s.state === 'string' ? JSON.parse(s.state) : s.state) : null;
    if (!st) return { none: Object.keys(s ?? {}) };
    const owned = st.run?.buildings ?? {};
    const own = {};
    for (const [k, v] of Object.entries(owned)) { const n = typeof v === 'object' ? (v.owned ?? v.count ?? JSON.stringify(v)) : v; if (n) own[k] = n; }
    return { tick: st.tick, run: st.career?.run_number, day: st.run?.day, quests: st.career?.completed_quests,
      researched: (st.career?.researched ?? []).length, built: (st.career?.lifetime?.buildings_built ?? 0) + (st.run?.stats?.buildings_built ?? 0),
      credits: st.run?.resources?.credits, own,
      screens: window.hhDebug?.screens?.(), autoplay: document.getElementById('autoplay')?.dataset.on,
      spec: (document.getElementById('autoplay')?.getAttribute('data-tip') ?? '').split('Playing: ')[1] ?? null,
      notice: document.querySelector('.notice, #notice, [data-testid="notice"]')?.textContent ?? null };
  })()`);
console.log('start', JSON.stringify(await read()));
await d.autoStory();
if (player) {
  await d.panel('options');
  await b.evaluate(`(() => { const el = document.getElementById('autoplay-player'); el.value = ${JSON.stringify(player)}; el.dispatchEvent(new Event('change', { bubbles: true })); })()`);
}
// Click through on, Autoplay On.
await b.evaluate(`(() => { const c = document.getElementById('autoplay-click-through'); if (!c.checked) c.click(); })()`);
await d.click('#autoplay-toggle', 'autoplay');
await d.speed(spd);
for (let t = 0; t < secs; t += 10) {
  await sleep(10000);
  const r = await read();
  console.log(`${t + 10}s`, JSON.stringify(r));
  if (process.env.RESPEED && r.screens && String(r.screens.speed) !== spd) await d.speed(spd);
}
const log = await b.evaluate(`(() => { const keys = Object.keys(localStorage); return keys.map(k => k + ':' + (localStorage.getItem(k) ?? '').length).join(' '); })()`);
console.log('storage', log);
await b.close?.();
process.exit(0);
