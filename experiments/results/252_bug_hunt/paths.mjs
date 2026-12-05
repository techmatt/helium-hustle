// 252's round on paths not yet driven in 248-250, against a `vite preview` (HH_URL), at
// HH_WIDTH (default 1280) in HH_THEME (default light). Cheats on, from 2.1's saved checkpoint
// (2120), the calendar jumped past First Contact (2160), then Earth Tech maxed: 400,000
// Earth Tech granted (the run's stock, split over the open tracks at the day's end), so every
// track runs to its capstone; each waiting "Pick one" picked with the keyboard (Tab to a part,
// Enter), and each capstone's hover card read. Then every screen the capstones touch, each
// audited (scripts/audit.mjs) and shot: Earth Tech, Projects (AEGIS, the Swarm Jammer, the
// Fringe Institute), Ideologies (Unity), Space (ship tech's rows), Launch Pads, the Timeline
// view; then the calendar to the arrival's last year (the Timeline view's Now beside the
// arrival). Shots in out/252_bug_hunt/paths-<width>-<theme>/. Run from web/:
//   HH_URL=http://localhost:52898/ node ../experiments/results/252_bug_hunt/paths.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('paths');
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const out = resolve(here, `../../../out/252_bug_hunt/paths-${WIDTH}-${THEME}`);
mkdirSync(out, { recursive: true });
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9700 });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, cheats, panel } = driver(b, { url, settle: 700, readyMs: 30000 });
const findings = [];
const note = (what) => {
  findings.push(what);
  console.log(`FINDING ${what}`);
};
let n = 0;
const shot = async (name) => {
  await capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
  for (const f of await evaluate(AUDIT)) note(`${name}: ${f.kind}: ${f.what}`);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
const screen = () =>
  evaluate(`(() => {
    const has = (s) => !!document.querySelector(s);
    if (has('[data-testid="arrival-battle"]')) return 'arrival';
    if (has('[data-testid="timeline-summary"]')) return 'timeline-summary';
    if (has('[data-testid="scene"]')) return 'scene';
    if (has('[data-testid="story-modal"]')) return 'story';
    if (has('[data-testid="summary"]')) return 'run-summary';
    return 'game';
  })()`);
const key = async (k, code, vk) => {
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: vk });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk });
  await sleep(150);
};
const esc = () => key('Escape', 'Escape', 27);
const hover = async (sel) => {
  const p = await evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null; e.scrollIntoView({ block: 'nearest' }); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
  if (!p) return false;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p.x, y: p.y });
  await sleep(350);
  return true;
};
const clear = async () => {
  for (let i = 0; i < 60; i++) {
    const s = await screen();
    if (s === 'scene') await click('[data-testid="scene"]');
    else if (s === 'story') await click('[data-testid="story-next"]');
    else if (s === 'run-summary') await click('[data-testid="continue"]');
    else return s;
    await sleep(250);
  }
  return screen();
};
const jump = async (days) => {
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
  await evaluate(`window.hhDebug.jump(${days})`);
  await sleep(300);
  await clear();
};
const takeover = async (id) => {
  await clear();
  await click(`.nav-tile[data-nav="${id}"]`);
  await sleep(500);
};

try {
  await load();
  await clear();
  if (THEME !== 'light') {
    await panel('options');
    await click(`#theme [data-theme-pick="${THEME}"]`);
  }
  await cheats();
  await setValue('#set-quest', 'qcountdown');
  await sleep(3000);
  await waitFor(READY, 'the checkpoint', 30000);
  await clear();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  // Past Fringe's opening (2140) and First Contact (2160: the Space tile); a jump stops at a beat.
  for (let i = 0; i < 80 && (await year()) < 2161; i++) await jump((await year()) < 2158 ? 365 : 30);
  console.log(`year ${await year()}`);
  // Earth Tech maxed: the run's stock, split over the open tracks at the day's end.
  const granted = await evaluate(`window.hhDebug.cheat({ kind: 'grant', resource: 'earth_tech_points', amount: '400000' })`);
  if (!granted) note('the Earth Tech grant was refused');
  await jump(1);
  await takeover('earth_lab');
  await shot('earth-tech-maxed');
  // Each waiting pick by the keyboard: focus its first part, Enter.
  for (let i = 0; i < 8; i++) {
    const id = await evaluate(`(() => { const p = document.querySelector('.et-part[role="button"]'); if (!p) return null; p.focus(); return p.dataset.part; })()`);
    if (!id) break;
    await key('Enter', 'Enter', 13);
    await sleep(400);
    const left = await evaluate(`document.querySelector('.et-part[data-part="${id}"]')?.getAttribute('role')`);
    if (left === 'button') note(`Enter on part ${id} didn't pick it`);
    console.log(`picked ${id}`);
  }
  await shot('earth-tech-picked');
  const caps = await evaluate(`[...document.querySelectorAll('.et-n.et-capstone')].map((n) => n.dataset.node + ':' + n.dataset.state)`);
  console.log(`capstones: ${caps.join(', ')}`);
  for (const c of caps.map((x) => x.split(':')[0])) {
    if (await hover(`.et-n[data-node="${c}"] .et-socket`)) {
      const card = await text(`.et-n[data-node="${c}"] .et-card`);
      console.log(`card ${c}: ${(card ?? '').slice(0, 200)}`);
      await shot(`card-${c}`);
    }
  }
  await evaluate(`document.querySelector('[data-takeover="earth_lab"] details')?.setAttribute('open', '')`);
  await sleep(300);
  await shot('earth-tech-breakdown');
  await esc();
  // Let a few days play, so the capstones' effects show.
  await jump(3);
  for (const id of ['projects', 'ideologies', 'launch_pads', 'research']) {
    await panel(id);
    await sleep(300);
    await shot(id);
  }
  console.log(`projects: ${(await text('[data-panel="projects"]'))?.replace(/\s+/g, ' ').slice(0, 600)}`);
  await panel('ideologies');
  console.log(`ideologies: ${(await text('[data-panel="ideologies"]'))?.replace(/\s+/g, ' ').slice(0, 400)}`);
  await takeover('space');
  await evaluate(`document.querySelectorAll('.space-card-more').forEach((d) => { d.open = true; })`);
  await sleep(300);
  await shot('space-open');
  console.log(`matchup: ${(await text('[data-testid="space-card-matchup"]'))?.replace(/\s+/g, ' ').slice(0, 400)}`);
  await esc();
  await takeover('timeline');
  await shot('timeline');
  await esc();
  // The arrival's last years: the Timeline view's Now beside the arrival.
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  await sleep(300);
  await clear();
  await takeover('timeline');
  await shot('timeline-eve');
  await esc();
} catch (e) {
  note(`stopped: ${String(e?.stack ?? e).slice(0, 300)}`);
  await capture(b, resolve(out, 'failure.png')).catch(() => {});
} finally {
  for (const e of b.errors) note(`console: ${e}`);
  console.log(`${findings.length} findings`);
  b.close();
}
