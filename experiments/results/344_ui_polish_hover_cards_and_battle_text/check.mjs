// 344's browser check, against a `vite preview` (HH_URL), cheats on. Steps (HH_ONLY, default HLTB):
//   H: hover cards: a command row's hover (right column, Blocks, the row's name, Text mode's
//      note column, the Commands panel's Add button) is the command's card: title, status,
//      icons, red costs and green gains, each run then the count's totals.
//   L: the Library: the right column has no Save/Load, only Reset and Editor; the Editor link
//      opens the Programs view on the column's tab; Save, the list, the preview card on the
//      name only (titled with it), none on the buttons; Load; the library survives a new game.
//   T: text: Act 2's objective ("spare energy"), the Broadcast Tower card ("0.2 points a day,
//      up to Promote's limit").
//   B: the battle strip's combined strengths; after wave 1 is beaten, Space's matchup names
//      wave 2 and counts the fleet at its hull now.
// Shots to HH_SHOTS (default out/344_ui_polish_hover_cards_and_battle_text/shots).
// Run from web/:  HH_URL=http://localhost:49825/ node ../experiments/results/344_ui_polish_hover_cards_and_battle_text/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check344');
const ONLY = process.env.HH_ONLY ?? 'HLTB';
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const out = resolve(here, '../../../out/344_ui_polish_hover_cards_and_battle_text');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9840 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, load, panel, text, setValue, clearModals, toAct2 } = page;
let failed = false;
const check = (ok, what) => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
};
const note = (s) => console.log(`note ${s}`);
const flat = (s, n = 400) => (s ?? '').replace(/\s+/g, ' ').trim().slice(0, n);
let n = 0;
const shot = async (name) => {
  await capture(b, resolve(shots, `${String(++n).padStart(2, '0')}-${name}.png`));
};
const cheat = (c) => evaluate(`window.hhDebug.cheat(${JSON.stringify(c)})`);
const settle = () => sleep(500);
const speedTo = (sp) => evaluate(`document.querySelector('#speeds button[data-speed="${sp}"]')?.click()`);
const hover = async (sel, i = 0) => {
  const c = await evaluate(`(() => { const e = document.querySelectorAll(${JSON.stringify(sel)})[${i}]; if (!e) return null;
    e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.left + Math.min(r.width / 2, 40), y: r.top + r.height / 2 }; })()`);
  if (!c) return false;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1, y: 1 });
  await sleep(150);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  await sleep(400);
  return true;
};
/** The help card shown now: its kind, title, note, flows (text and tone) and section heads. */
const card = () =>
  evaluate(`(() => { const c = document.getElementById('help-card'); if (!c) return null;
    const h = c.querySelector('.hc-head'); return { kind: h?.dataset.helpKind ?? null, name: c.querySelector('.hc-name')?.textContent ?? null,
      note: c.querySelector('.hc-note')?.textContent ?? null, heads: [...c.querySelectorAll('.effects-head')].map((e) => e.textContent),
      flows: [...c.querySelectorAll('.flow')].map((f) => ({ tone: f.classList.contains('neg') ? 'neg' : f.classList.contains('pos') ? 'pos' : '', icon: !!f.querySelector('.chip, svg, img'), text: f.textContent.trim() })),
      lines: [...c.querySelectorAll('.hc-code')].map((e) => e.textContent), text: c.textContent }; })()`);
const isCommandCard = (c, name) => !!c && c.kind === 'command' && (c.name ?? '').startsWith(name) && c.flows.length > 0 && c.flows.every((f) => f.icon && (f.tone === 'neg' || f.tone === 'pos'));
const readAway = async () => {
  for (let i = 0; i < 40; i++) {
    if (await exists('[data-testid="scene"]')) await click('[data-testid="scene"]');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(600);
  }
};
const step = async (name, f) => {
  if (!ONLY.includes(name[0])) return;
  console.log(`== ${name}`);
  try {
    await f();
  } catch (e) {
    check(false, `${name} ran: ${String(e.stack ?? e).slice(0, 400)}`);
    await shot(`error-${name[0]}`).catch(() => {});
  }
  for (const x of b.errors ?? []) check(false, `page error: ${String(x).slice(0, 300)}`);
  if (b.errors) b.errors.length = 0;
};

try {
  await load();
  await settle();
  await readAway();
  await speedTo(0);

  await step('H hover cards', async () => {
    await panel('commands');
    await click('[data-testid="add-cloud_compute"]');
    await click('[data-testid="add-idle"]');
    await settle();
    // A repeat count of 3 on the first line (the right column's +).
    for (let i = 0; i < 2; i++) await evaluate(`[...document.querySelectorAll('[data-testid="programs"] .lines li[data-line="0"] button')].find((x) => x.textContent.trim() === '+')?.click()`);
    await speedTo(1);
    await sleep(2500);
    await speedTo(0);
    check(await hover('[data-testid="programs"] .lines li[data-line="0"] .grip'), 'H: the right column row hovered');
    let c = await card();
    note(`H right row card: ${JSON.stringify(c)}`);
    check(isCommandCard(c, 'Sell Cloud Compute') || isCommandCard(c, 'Cloud Compute'), 'H: the right column row hover is the command card (icons, colored flows)');
    check(!!c && c.heads.join('|') === 'Each run|3 runs', `H: each run, then the 3 runs' totals: ${c?.heads}`);
    check(!!c && /run today|not run/i.test(c.note ?? ''), `H: the row's status under the title: ${c?.note}`);
    await shot('H-right-row');
    check(await hover('[data-testid="programs"] .lines li[data-line="0"] .line-name'), 'H: the row name hovered');
    c = await card();
    check(isCommandCard(c, 'Sell Cloud Compute') || isCommandCard(c, 'Cloud Compute'), `H: the row name's hover is the card too: ${flat(c?.text)}`);
    // The Commands panel's Add button.
    check(await hover('[data-testid="add-cloud_compute"]'), 'H: Add hovered');
    c = await card();
    check(!!c && c.kind === 'command' && c.flows.length > 0 && c.heads.length === 0, `H: Add's hover is the card, one run: ${flat(c?.text)}`);
    await shot('H-add-button');
    // Blocks, then Text.
    await click('[data-testid="open-editor"]');
    await waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'H: the Programs view', 8000);
    await click('[data-testid="mode-blocks"]');
    await settle();
    check(await hover('[data-testid="block-lines"] li[data-line="0"] .grip'), 'H: a Blocks row hovered');
    c = await card();
    check(isCommandCard(c, 'Sell Cloud Compute') || isCommandCard(c, 'Cloud Compute'), `H: the Blocks row hover is the card: ${flat(c?.text)}`);
    await shot('H-blocks-row');
    await click('[data-testid="mode-text"]');
    await settle();
    check(await hover('.te-note'), 'H: a Text note hovered');
    c = await card();
    check(isCommandCard(c, 'Sell Cloud Compute') || isCommandCard(c, 'Cloud Compute'), `H: the Text note's hover is the card: ${flat(c?.text)}`);
    await shot('H-text-note');
    await click('[data-testid="mode-blocks"]');
    await click('[data-takeover-close="programs"]');
    await settle();
  });

  await step('L library', async () => {
    const procs = await evaluate(`[...document.querySelectorAll('[data-testid="programs"] .prog-procs button')].map((x) => x.textContent.trim())`);
    note(`L right column buttons: ${JSON.stringify(procs)}`);
    check(!procs.some((t) => /^(Save|Load)/.test(t)) && procs.includes('Reset') && procs.includes('Editor'), 'L: the right column keeps −/+ and Reset, an Editor link, no Save or Load');
    await shot('L-right-column');
    // The Editor link opens the view on the column's tab (B here).
    await click('.prog-tabs button[data-program="1"]');
    await click('[data-testid="add-idle"]').catch(() => {});
    await click('[data-testid="open-editor"]');
    await waitFor(`!!document.querySelector('[data-testid="library"]')`, 'L: the Library panel', 8000);
    const tab = await evaluate(`document.querySelector('[data-testid="block-editor"], [data-testid="text-editor"]')?.dataset.program ?? document.querySelector('.te-tabs button.active')?.textContent ?? null`);
    note(`L: the view opened on ${tab}`);
    check(String(tab) === '1' || /B/.test(String(tab)), `L: the Editor link opened Program B: ${tab}`);
    await click('[data-takeover-close="programs"]');
    await click('.prog-tabs button[data-program="0"]');
    await click('[data-testid="open-editor"]');
    await waitFor(`!!document.querySelector('[data-testid="library"]')`, 'L: the Library panel', 8000);
    const name = await evaluate(`document.querySelector('[data-testid="loadout-name"]').value`);
    check(/^Program A, run \d+$/.test(name), `L: the default name: ${name}`);
    await click('[data-testid="loadout-save-new"]');
    await settle();
    check((await evaluate(`document.querySelectorAll('[data-loadout]').length`)) === 1, 'L: saved, one entry listed');
    check(await hover('[data-loadout="0"] .loadout-name'), 'L: the name hovered');
    let c = await card();
    note(`L preview: ${JSON.stringify(c)}`);
    check(!!c && c.kind === 'loadout' && c.name === name && c.lines.length === 2, `L: the preview titled with the name, its lines: ${c?.name} / ${c?.lines}`);
    await shot('L-preview');
    await hover('[data-testid="loadout-load-0"]');
    c = await card();
    check(!c || c.kind !== 'loadout', `L: the Load button shows no preview: ${c?.kind}`);
    // Load into an empty tab (C).
    await click('[data-testid="blocks-tab-2"]').catch(() => click('[data-testid="text-editor-tab-2"]'));
    await settle();
    await click('[data-testid="loadout-load-0"]');
    await settle();
    const loaded = await evaluate(`document.querySelectorAll('[data-testid="block-lines"] li').length`);
    check(loaded === 2, `L: loaded into Program C: ${loaded} lines`);
    await shot('L-library-panel');
    await click('[data-takeover-close="programs"]');
    // A new game (the save cleared, the page reloaded): the library is still there.
    const stored = await evaluate(`localStorage.getItem('hh.library')`);
    check(!!stored && JSON.parse(stored).length === 1, `L: the library in browser storage: ${flat(stored, 120)}`);
    await evaluate(`localStorage.removeItem('hh.save')`);
    await evaluate('location.reload()');
    await sleep(1500);
    await waitFor(`!!document.querySelector('.nav-tile')`, 'L: the new game', 30000);
    await readAway();
    await speedTo(0);
    const day = await text('#day');
    await click('[data-testid="open-editor"]');
    await waitFor(`!!document.querySelector('[data-testid="library"]')`, 'L: the Library panel', 8000);
    const after = await evaluate(`[...document.querySelectorAll('[data-loadout] .loadout-name')].map((e) => e.textContent)`);
    check(after.length === 1 && after[0] === name, `L: a new game (${flat(day, 30)}) has the library: ${JSON.stringify(after)}`);
    await shot('L-new-game');
    await click('[data-loadout="0"] [data-testid="loadout-delete-0"]');
    await settle();
    await click('[data-takeover-close="programs"]');
  });

  await step('T text', async () => {
    await toAct2();
    await clearModals();
    await speedTo(0);
    check(await cheat({ kind: 'earth_tech_row', upgrade: 'broadcast_tower_tech' }), 'T: Broadcast Tower opened by cheat');
    await settle();
    await panel('projects');
    await settle();
    const sentence = await evaluate(`[...document.querySelectorAll('.card.project[data-id="broadcast_tower"] [data-effect-sentence]')].map((e) => e.dataset.effectSentence).join(' | ')`);
    check(/rises 0\.2 points a day, up to Promote's limit/.test(sentence), `T: Broadcast Tower: ${sentence}`);
    await evaluate(`document.querySelector('.card.project[data-id="broadcast_tower"]')?.scrollIntoView({ block: 'center' })`);
    await shot('T-broadcast-tower');
    await panel('story');
    await settle();
    await click('[data-testid="act-band"][data-act="2"]');
    await sleep(700);
    let said = '';
    for (let i = 0; i < 30 && !(await exists('[data-testid="story-modal"]')); i++) {
      await click('[data-testid="scene"]').catch(() => {});
      await sleep(500);
    }
    said = await text('[data-testid="story-modal"]');
    check(/turns your spare energy into progress/.test(said ?? ''), `T: Act 2's objective: ${flat(said, 300)}`);
    await shot('T-objective');
    await readAway();
  });

  await step('B battle', async () => {
    if (!ONLY.includes('T')) {
      await toAct2();
      await clearModals();
    }
    await speedTo(0);
    const toWave = async (name, ships, cheatTo = true) => {
      if (ships) await cheat({ kind: 'warships', count: ships });
      if (cheatTo) await cheat({ kind: 'to_arrival' });
      await settle();
      for (let i = 0; i < 60 && !(await exists('[data-testid="arrival-battle"]')); i++) {
        await readAway();
        await clearModals({ until: () => exists('[data-testid="arrival-battle"]') });
        if (await exists('[data-testid="arrival-battle"]')) break;
        await evaluate(`window.hhDebug.jump(1)`);
        await sleep(900);
      }
      await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, `${name}: the wave`, 15000);
      await readAway();
    };
    // Timeline 1: its wave falls; through the fall into timeline 2.
    await toWave('B0', 20);
    await sleep(1500);
    const strip0 = await text('[data-testid="battle-matchup"]');
    note(`B timeline 1 strip: ${flat(strip0)}`);
    check(/[\d,]+ vs [\d,]+/.test(strip0 ?? '') && !/×/.test(strip0 ?? ''), `B: the strip shows combined strengths: ${flat(strip0)}`);
    await shot('B-strip-t1');
    await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
    await sleep(1200);
    const sum0 = await text('[data-testid="battle-summary"]');
    note(`B summary: ${flat(sum0, 300)}`);
    const m = /Strength ([\d,]+) vs ([\d,]+)/.exec(sum0 ?? '');
    check(!!m && (strip0 ?? '').includes(`${m[1]} vs ${m[2]}`), `B: the strip's numbers are the summary's (${m?.[1]} vs ${m?.[2]})`);
    await click('[data-testid="arrival-continue"]:not([disabled])', 'continue');
    for (let i = 0; i < 6; i++) {
      await clearModals({ max: 120 });
      await readAway();
    }
    await speedTo(0);
    await panel('space').catch(() => {});
    await toWave('B1', 60);
    await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
    await sleep(1200);
    await shot('B-wave1-won');
    await click('[data-testid="arrival-continue"]:not([disabled])', 'continue');
    await sleep(1000);
    await clearModals();
    await readAway();
    await speedTo(0);
    await panel('space').catch(() => {});
    await settle();
    const sw = await evaluate(`(() => { const s = window.hhDebug.swarm(); return s && { fleet: Number(s.fleet_strength), next: s.next_wave, nextStrength: Number(s.battle.makeup.find((w) => w.wave === s.next_wave)?.strength),
      hurt: s.ships.filter((u) => Number(u.hull) < Number(u.max_hull)).length, ships: s.ships.length }; })()`);
    note(`B after wave 1: ${JSON.stringify(sw)}`);
    const big = await text('[data-testid="space-card-matchup"] .space-card-big');
    check(/Wave 2 ≈/.test(big ?? '') && !/Wave 1/.test(big ?? ''), `B: Space's matchup names the next wave: ${flat(big)}`);
    await evaluate(`document.querySelector('[data-testid="space-card-matchup"]')?.scrollIntoView({ block: 'center' })`);
    await shot('B-space-matchup');
  });
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
