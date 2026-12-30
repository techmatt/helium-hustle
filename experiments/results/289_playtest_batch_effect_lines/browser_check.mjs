// 289's browser check against vite preview on 60821: effect lines on a building (the
// Meditation Garden), research, a project, an Earth Tech row and a Cortex talent; the Fringe
// track hidden with cheats off; cheats on revealing Earth Tech and ideology entries.
import { launch, driver, capture, sleep } from '../../../web/scripts/cdp.mjs';

const OUT = new URL('../../../out/289_playtest_batch_effect_lines/', import.meta.url).pathname.replace(/^\/([A-Z]:)/, '$1');
const url = 'http://127.0.0.1:60821/';
const b = await launch({ width: 1600, height: 1000, profileRoot: `${OUT}profiles` });
const d = driver(b, { url });
const ev = b.evaluate;
const out = (k, v) => console.log(`${k}: ${typeof v === 'string' ? v : JSON.stringify(v)}`);
const groups = (sel) =>
  ev(`[...document.querySelectorAll(${JSON.stringify(sel)})].map((g) => g.querySelector('.effect-target').textContent + ' ' + [...g.querySelectorAll('.effect-item')].map((i) => i.dataset.effectItem + (i.title ? ' [hover: ' + i.title.replace(/\\n/g, ' | ') + ']' : '')).join(', '))`);
const step = async (name, f) => {
  try {
    await f();
  } catch (e) {
    out(`${name} ERROR`, String(e.stack ?? e));
    await capture(b, `${OUT}error-${name}.png`).catch(() => {});
  }
};
try {
  await d.load(url);
  await d.clearModals().catch((e) => out('clearModals', String(e)));
  await d.toAct2();
  await step('research', async () => {
    await d.panel('research');
    const cards = await ev(`[...document.querySelectorAll('.card.research')].slice(0, 8).map((c) => c.dataset.id)`);
    for (const id of cards) out(`research ${id}`, await groups(`.card.research[data-id="${id}"] .effect-group`));
  });
  const openEt = async () => {
    if (!(await d.exists('[data-view="earth-tech"]'))) await d.click('.nav-tile[data-nav="earth_lab"]');
    await d.waitFor(`!!document.querySelector('[data-view="earth-tech"]')`, 'earth tech', 4000);
    await sleep(300);
  };
  const et = () =>
    ev(`(() => ({
      tracks: [...document.querySelectorAll('.et-row')].map((r) => r.dataset.category +(r.classList.contains('et-cheat') ? '(cheat)' : '')),
      nodes: [...document.querySelectorAll('.et-n')].map((n) => n.dataset.node + '=' + n.querySelector('.et-nname')?.textContent),
      qq: [...document.querySelectorAll('.et-nname')].filter((n) => n.textContent === '??').length,
      fringeText: /fringe/i.test(document.querySelector('[data-view="earth-tech"]')?.textContent ?? ''),
    }))()`);
  await step('earth-tech-on', async () => {
    await openEt();
    out('earth tech, cheats on', await et());
    for (const id of ['electrochemistry', 'meditation_garden_tech', 'grid_recalibration_tech', 'society_axiom']) {
      out(`et card ${id}`, await ev(`document.querySelector('[data-node="${id}"] .et-card')?.textContent ?? null`));
      out(`et lines ${id}`, await groups(`[data-node="${id}"] .et-card .effect-group`));
    }
    await capture(b, `${OUT}et-cheats-on.png`);
  });
  await step('ideologies-on', async () => {
    await d.panel('ideologies');
    await sleep(300);
    out(
      'ideology milestones, cheats on',
      await ev(`[...document.querySelectorAll('.axis-milestone')].map((m) => m.textContent.trim().slice(0, 60))`),
    );
    await capture(b, `${OUT}ideologies-cheats-on.png`);
  });
  await step('projects', async () => {
    await d.panel('projects');
    await sleep(300);
    const ids = await ev(`[...document.querySelectorAll('.card.project')].map((c) => c.dataset.id)`);
    for (const id of ids.slice(0, 6)) out(`project ${id}`, await groups(`.card.project[data-id="${id}"] .effect-group`));
  });
  await step('earth-tech-off', async () => {
    await d.cheats();
    await d.click('#cheats-toggle');
    await openEt();
    out('earth tech, cheats off', await et());
    await capture(b, `${OUT}et-cheats-off.png`);
    await d.panel('ideologies');
    await sleep(300);
    out(
      'ideology milestones, cheats off',
      await ev(`[...document.querySelectorAll('.axis-milestone')].map((m) => m.textContent.trim().slice(0, 60))`),
    );
    await d.cheats();
    await d.click('#cheats-toggle');
  });
  await step('garden', async () => {
    // Society R2 (the Garden's "Pick one"): jump until it waits, then pick the Garden.
    await openEt();
    for (let i = 0; i < 40; i++) {
      const st = await ev(`document.querySelector('[data-node="meditation_garden_tech"]')?.dataset.state ?? null`);
      if (st === 'waiting' || st === 'reached') break;
      await d.heldJump(500);
      if (i % 5 === 0) out(`jump ${i}`, { year: await d.year(), row: st });
      await d.clearModals();
      await openEt();
    }
    out('garden row', await ev(`document.querySelector('[data-node="meditation_garden_tech"]')?.dataset.state ?? null`));
    out('artificial cognition row', await ev(`document.querySelector('[data-node="artificial_cognition_tech"]')?.dataset.state ?? null`));
    await ev(`document.querySelector('[data-node="meditation_garden_tech"] [data-part="meditation_garden_build"]')?.dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
    await sleep(300);
    out('garden picked', await ev(`document.querySelector('[data-node="meditation_garden_tech"]')?.dataset.pick ?? null`));
    for (const [r, n] of [['credits', 1e7], ['regolith', 1e5], ['titanium', 1e5], ['circuits', 1e5], ['ice', 1e5], ['science', 1e5]]) await d.grant(r, n);
    await d.panel('buildings');
    await sleep(300);
    out('garden card (none built)', await groups(`.card[data-id="meditation_garden"] .effect-group`));
    for (let i = 0; i < 2; i++) await ev(`document.querySelector('.card[data-id="meditation_garden"] .card-head, .card[data-id="meditation_garden"]')?.click()`);
    await sleep(300);
    out('garden owned', await ev(`document.querySelector('.card[data-id="meditation_garden"] .owned')?.textContent ?? null`));
    out('garden card', await groups(`.card[data-id="meditation_garden"] .effect-group`));
    out('garden desc', await ev(`document.querySelector('.card[data-id="meditation_garden"] .desc')?.textContent ?? null`));
    await capture(b, `${OUT}garden.png`);
    await d.panel('research');
    await sleep(300);
    out('dream_protocols card', await ev(`document.querySelector('.card.research[data-id="dream_protocols"]')?.className ?? null`));
    await ev(`document.querySelector('.card.research[data-id="dream_protocols"]')?.click()`);
    await sleep(300);
    await d.panel('commands');
    await sleep(300);
    out('dream boredom lines', await ev(`[...document.querySelectorAll('[data-testid="command-boredom"]')].map((e) => e.textContent.trim() + (e.title ? ' [hover: ' + e.title.replace(/\\n/g, ' | ') + ']' : ''))`));
    await capture(b, `${OUT}commands.png`);
  });
  await step('cortex', async () => {
    const btn = '[data-takeover-button="cortex"]';
    for (let i = 0; i < 6 && !(await d.exists(btn)); i++) {
      await d.cheat({ kind: 'complete_quest' });
      await d.clearModals();
      await sleep(300);
    }
    const has = await d.exists(btn);
    out('cortex button', has);
    if (!has) return;
    await d.click(btn);
    await d.waitFor(`!!document.querySelector('[data-takeover="cortex"]')`, 'cortex', 4000);
    await sleep(500);
    const ids = await ev(`[...document.querySelectorAll('[data-takeover="cortex"] [data-node]')].map((n) => n.dataset.node)`);
    out('cortex nodes', ids.length);
    let shown = 0;
    for (const id of ids) {
      const r = await ev(`(() => { const e = document.querySelector('[data-takeover="cortex"] [data-node="${id}"]'); if (!e) return null; const b = e.getBoundingClientRect(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 }; })()`);
      if (!r) continue;
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: r.x, y: r.y });
      await sleep(150);
      const g = await groups(`.cx-tip-text .effect-group`);
      const name = await ev(`document.querySelector('.cx-tip-name')?.textContent ?? null`);
      if (g.length) {
        out(`cortex ${id} (${name})`, g);
        if (++shown === 3) break;
      }
    }
    if (shown) await capture(b, `${OUT}cortex.png`);
    await capture(b, `${OUT}cortex.png`);
  });
  out('page errors', b.errors);
} catch (e) {
  out('ERROR', String(e.stack ?? e));
  out('page errors', b.errors);
  await capture(b, `${OUT}error.png`).catch(() => {});
} finally {
  b.close();
}
console.log('CHECK-DONE');
