// What the game tells the player, as text: each open panel's own text and every hover card in it,
// one file a panel, for an audit, a text pass or a "does the game say this" question. The two
// side columns, the same beside every panel, go in one file of their own. Against a `vite preview`:
//   HH_URL=http://localhost:<port>/ node web/scripts/panels.mjs [START] [--cheats-off] [--out DIR]
// START: a named checkpoint (act2_timeline4, the default; act2_start), a quest id with a saved
// checkpoint (qpower_boot_sequence) or a scenario (late_unlocks). --cheats-off switches Cheats
// off once there (what Cheats already granted stays). Out: out/panels/<START>/<panel>.txt, a
// hover as "[its target] card text", each text once a file. Exits 1 when a panel had no text.
// It reads what is drawn: a list behind a dropdown, a popup, or a card's other pick isn't in it.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { driver, launch, pageUrl, sleep, TAKEOVER_TILES } from './cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const args = process.argv.slice(2);
const cheatsOff = args.includes('--cheats-off');
const outAt = args.indexOf('--out');
const start = args.find((a, i) => !a.startsWith('--') && (outAt < 0 || i !== outAt + 1)) ?? 'act2_timeline4';
const out = outAt >= 0 ? resolve(args[outAt + 1]) : resolve(root, 'out/panels', start);
mkdirSync(out, { recursive: true });

const url = pageUrl('panels', 'node web/scripts/panels.mjs');
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(root, 'out/panels/profile') });
const d = driver(b, { url, readyMs: 60000 });

/** The shown text of `sel`'s element, then each hover card in it, pointed at in the page. */
const read = (sel) =>
  b.evaluate(`(async () => {
    const wait = (ms) => new Promise((r) => setTimeout(r, ms));
    const el = document.querySelector(${JSON.stringify(sel)});
    if (!el) return null;
    const tidy = (s) => s.split('\\n').map((l) => l.replace(/\\s+/g, ' ').trim()).filter(Boolean).join('\\n');
    // Every fold open first.
    for (const h of el.querySelectorAll('.fold-head[aria-expanded="false"]')) h.click();
    await wait(200);
    const text = tidy(el.innerText);
    const cards = new Map();
    for (const t of el.querySelectorAll('[data-help], [data-tip]')) {
      if (!t.isConnected || !t.getClientRects().length) continue;
      const key = (t.dataset.help ?? '') + '|' + (t.dataset.tip ?? '') + '|' + (t.dataset.helpNote ?? '');
      if (cards.has(key)) continue;
      t.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }));
      let card = null;
      for (let i = 0; i < 40 && !card; i++) {
        await wait(15);
        if (t.getAttribute('aria-describedby') === 'help-card') card = document.getElementById('help-card');
      }
      if (card) cards.set(key, '[' + (tidy(t.innerText || t.getAttribute('aria-label') || '').split('\\n')[0] || t.dataset.help || 'icon') + '] ' + tidy(card.innerText).replace(/\\n/g, ' / '));
    }
    document.dispatchEvent(new MouseEvent('mouseout', { bubbles: true, relatedTarget: null }));
    return { text, cards: [...new Set(cards.values())] };
  })()`);

/** Reads `sel` into `<name>.txt`; false when it had no text. */
async function dump(name, sel) {
  const r = await read(sel);
  if (!r?.text) return false;
  writeFileSync(resolve(out, `${name}.txt`), `${r.text}\n\n== hovers\n${r.cards.join('\n')}\n`);
  console.log(`${name}: ${r.text.length} characters, ${r.cards.length} hovers`);
  return true;
}

const failed = [];
try {
  await d.load();
  await d.autoStory();
  await d.setCheats(true);
  const named = JSON.parse(readFileSync(resolve(root, 'web/public/checkpoints/index.json'), 'utf-8'));
  if (named.some((c) => c.id === start && c.named)) await d.namedCheckpoint(start);
  else if (existsSync(resolve(root, `scenarios/${start}.json`))) await d.startScenario(start);
  else await d.checkpoint(start);
  await d.clearModals();
  if (cheatsOff) await d.setCheats(false);
  await d.speed(0);
  await d.clearModals();
  for (const side of ['left', 'right']) if (!(await dump(`side-${side}`, `.col-${side}`))) failed.push(side);
  const tiles = await b.evaluate(`[...document.querySelectorAll('.nav-tile[data-nav]')].map((t) => t.dataset.nav)`);
  for (const id of tiles) {
    if (id === 'menu') {
      for (const tab of ['saves', 'settings', 'about']) {
        await d.menuTab(tab);
        if (!(await dump(`menu-${tab}`, '[data-panel="menu"]'))) failed.push(`menu-${tab}`);
      }
      continue;
    }
    await d.panel(id);
    await sleep(400);
    const takeover = TAKEOVER_TILES.includes(id);
    if (!(await dump(id, takeover ? `[data-takeover="${id}"]` : `[data-panel="${id}"]`))) failed.push(id);
    if (takeover) await d.closeTakeover(id);
  }
} finally {
  await b.close();
}
console.log(failed.length ? `no text: ${failed.join(', ')}` : `written to ${out}`);
if (failed.length || b.errors.length) {
  for (const e of b.errors) console.log(`page error: ${e}`);
  process.exit(1);
}
