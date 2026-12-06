// 270's browser check, against a `vite preview` (HH_URL): Matt's Dec 5 Earth Tech systems.
// 1.6's checkpoint (or Set current quest's scout to 1.7 with a stale one), its quest completed
// and a day played; then:
//   1. Earth Tech: the track named "Aerospace"; each open track's next node named, the one
//      after it "??"; each track's passive line.
//   2. 150,000 Earth Tech granted and a day played: the "-class" ship names reached; the
//      Aerospace Axiom's card says "Vigilance Axiom".
//   3. Jumped to the first scout wave: the Space panel's Earth production breakdown has its
//      "Shipments" line.
// Shots go to out/270_earth_tech_systems/shots (the executor's own checks; CLAUDE.md,
// Screenshots). Run from web/: HH_URL=http://localhost:PORT/ node ../experiments/results/270_earth_tech_systems/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/270_earth_tech_systems');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, cheats, grant } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const clearModals = async () => {
  for (let i = 0; i < 30; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
const jump = async (days) => {
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
  await evaluate(`window.hhDebug.jump(${days})`);
  await settle();
  await clearModals();
};
const openEarthTech = async () => {
  await key('Escape');
  await settle();
  if (!(await exists('[data-takeover="earth_lab"]'))) await click('.nav-tile[data-nav="earth_lab"]');
  await waitFor(`!!document.querySelector('[data-takeover="earth_lab"] [data-view="earth-tech"]')`, 'the Earth Tech view', 3000);
  await settle();
};
// Each track: its name, its nodes in order (id, state, shown name) and its passive line.
const tracks = () =>
  evaluate(`[...document.querySelectorAll('.et-rows .et-row')].map((row) => ({
    track: row.dataset.category,
    name: row.querySelector('.et-name')?.textContent?.trim() ?? '',
    locked: row.classList.contains('locked'),
    lever: row.querySelector('.et-lever')?.textContent?.trim() ?? null,
    nodes: [...row.querySelectorAll('.et-chain > .et-n')].map((n) => ({ id: n.dataset.node, state: n.dataset.state, name: n.querySelector('.et-nname')?.textContent?.trim() ?? '' })),
  }))`);

try {
  await load();
  await settle();
  await clearModals();
  await cheats();
  const label = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === 'qdeep_space_telescope')?.textContent ?? ''`);
  console.log(`1.6 in Set current quest: ${label}`);
  if (/checkpoint/.test(label) && !/stale/.test(label)) {
    await setValue('#set-quest', 'qdeep_space_telescope');
    await sleep(4000);
    await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
    await settle();
    await clearModals();
    await evaluate(`window.hhDebug.cheat({ kind: 'complete_quest' })`);
  } else {
    await setValue('#set-quest', 'qcountdown');
    await sleep(1000);
    await waitFor(`document.getElementById('pilot-status')?.dataset.running !== '1'`, 'the scout to 1.7', 600000);
  }
  await settle();
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  await jump(1);
  await waitFor(`!!document.querySelector('[data-testid="calendar-strip"]')`, 'the calendar', 10000);
  await openEarthTech();

  // 1. Aerospace, the next node named, later ones "??", the passive lines.
  let t = await tracks();
  console.log(JSON.stringify(t.map((x) => [x.name, x.lever, x.nodes.slice(0, 3).map((n) => `${n.state}:${n.name}`)])));
  check(t.some((x) => x.track === 'space' && x.name === 'Aerospace'), 'the space track is named "Aerospace"');
  check(!t.some((x) => x.name === 'Space'), 'no track named "Space"');
  for (const x of t.filter((x) => !x.locked)) {
    const i = x.nodes.findIndex((n) => n.state !== 'reached' && n.state !== 'waiting');
    check(i >= 0 && x.nodes[i].name !== '??', `${x.name}: its next node is named (${x.nodes[i]?.name})`);
    check(x.nodes[i + 1]?.name === '??', `${x.name}: the node after it is "??" (${x.nodes[i + 1]?.name})`);
    check(!!x.lever, `${x.name}: its passive line (${x.lever})`);
  }
  await shot('earth_tech_start');

  // 2. Rows reached: the "-class" names and the Aerospace Axiom's card.
  await grant('earth_tech_points', 150000);
  await jump(1);
  await openEarthTech();
  t = await tracks();
  const names = t.flatMap((x) => x.nodes.map((n) => n.name));
  console.log(`names: ${names.join(' | ')}`);
  check(names.includes('Tender-class') && names.includes('Hornet-class'), 'the ship rows read "<Ship>-class" (Tender-class, Hornet-class)');
  check(!names.some((n) => / Yards$/.test(n)), 'no "<Ship> Yards" name left');
  const aero = t.find((x) => x.track === 'space');
  check(/×1\.\d\d/.test(aero?.lever ?? ''), `Aerospace's passive shows its factor (${aero?.lever})`);
  const c = await evaluate(`(() => { const s = document.querySelector('.et-n[data-node="space_axiom"] .et-socket');
    if (!s) return null; const r = s.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  if (c) {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
    await sleep(300);
    const card = await evaluate(`[...document.querySelectorAll('.et-card')].find((e) => getComputedStyle(e).display !== 'none')?.textContent ?? ''`);
    console.log(`card: ${card}`);
    check(/Vigilance Axiom/.test(card) && /Aerospace Axiom/.test(card), 'the Aerospace Axiom card: "Vigilance Axiom", its name');
    await shot('aerospace_axiom_card');
  } else check(false, 'the Aerospace Axiom node is drawn');
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await shot('earth_tech_rows');

  // 3. The Space panel's Earth production breakdown, from the first wave.
  await key('Escape');
  for (let i = 0; i < 12 && !(await evaluate(`!!window.hhDebug.swarm()?.concern_since`)); i++) await jump(5000);
  check(await evaluate(`!!window.hhDebug.swarm()?.concern_since`), 'the first wave came (production runs)');
  await key('Escape');
  await settle();
  if (!(await exists('[data-takeover="space"]'))) await click('.nav-tile[data-nav="space"]');
  await settle();
  const more = await evaluate(`(() => { const d = document.querySelector('[data-testid="space-more-production"]');
    if (d) d.open = true; return !!d; })()`);
  await settle();
  const prod = await evaluate(`(() => { const sw = window.hhDebug.swarm(); return sw ? sw.production_mult_parts.map((p) => p.label + ' ' + p.amount) : []; })()`);
  console.log(`production parts: ${prod.join(' | ')}`);
  check(prod.some((p) => /^Shipments: /.test(p)), 'the view carries the "Shipments" production line');
  const text = await evaluate(`document.querySelector('[data-testid="space-card-production"]')?.innerText ?? ''`);
  check(more && /Shipments: \d/.test(text), `the Space panel's Earth production dropdown shows the "Shipments" line`);
  await shot('space_production');
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
}
await b.close?.();
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
