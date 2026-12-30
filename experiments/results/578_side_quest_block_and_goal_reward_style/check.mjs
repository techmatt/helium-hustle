// 578's browser check, against a `vite preview` (HH_URL): the main quest's and the side quests'
// blocks, the Goal and Reward labels, and the program's Compact window. Shots go to
// out/578_side_quest_block_and_goal_reward_style/shots. Run from web/:
//   HH_URL=http://localhost:54784/ node ../experiments/results/578_side_quest_block_and_goal_reward_style/check.mjs
// HH_BEFORE=1 only measures the quest box (an older build's too).
import { mkdirSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, '../../..');
const out = resolve(repo, 'out/578_side_quest_block_and_goal_reward_style');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const events = JSON.parse(readFileSync(resolve(repo, 'content/events.json'), 'utf8'));

const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check578'), settle: 500 });
let n = 0;
let failed = 0;
const check = (name, ok, note = '') => {
  n++;
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note !== '' ? `: ${typeof note === 'string' ? note : JSON.stringify(note)}` : ''}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const size = async (width, height) => {
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await sleep(250);
};
const theme = (t) => evaluate(`document.documentElement.dataset.theme = '${t}'`);
const mouse = (type, x, y, o = {}) => send('Input.dispatchMouseEvent', { type, x, y, ...o });

await d.load();
await d.namedCheckpoint('act2_start');
await d.clearModals();
await d.speed(0);
await d.cheats();
await d.jump(3);
await sleep(500);
await d.clearModals();
await d.speed(0);
// 40 lines, each with its own count, so a moved row can be told.
await d.writeProgram(0, Array.from({ length: 40 }, (_, i) => `${i + 2}x sell cloud compute`).join('\n'));
await d.closeTakeover('programs');
await d.panel('buildings');

/** The quest box with the panel scrolled to its bottom, as drawn. */
const read = () =>
  evaluate(`(() => {
    const col = document.querySelector('.col-right');
    col.scrollTop = col.scrollHeight;
    const slot = document.querySelector('.quest-slot');
    const main = document.querySelector('[data-testid="quest-pin"]');
    const side = document.querySelector('.side-pin');
    const seen = (e) => {
      const r = e.getBoundingClientRect();
      return [[r.left + 3, r.top + 3], [r.right - 3, r.top + 3], [r.left + 3, r.bottom - 3], [r.right - 3, r.bottom - 3]]
        .every(([x, y]) => e.contains(document.elementFromPoint(x, y)));
    };
    const look = (e) => { if (!e) return null; const s = getComputedStyle(e), l = getComputedStyle(e.querySelector('.quest-pin-label')); return { bg: s.backgroundColor, bar: s.borderLeftColor, w: s.borderLeftWidth, label: e.querySelector('.quest-pin-label').textContent, font: [l.fontFamily, l.fontSize, l.fontWeight, l.color, l.textTransform].join('|') }; };
    const cells = [...document.querySelectorAll('[data-side-quest]')];
    const shell = document.querySelector('.right-shell');
    const quest = document.querySelector('.quest-slot [data-testid="quest"]');
    const box = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return [r.top, r.bottom].map(Math.round); };
    const r = { slot: slot ? slot.offsetHeight : 0, share: slot ? slot.offsetHeight / shell.clientHeight : 0, main: box(main), side: box(side), mainLook: look(main), sideLook: look(side), panel: getComputedStyle(shell).backgroundColor,
      cells: cells.length, cell: cells[0]?.offsetHeight, rows: new Set(cells.map((e) => Math.round(e.getBoundingClientRect().top))).size, cellsSeen: cells.every(seen), questSeen: quest ? seen(quest) : null, scrolled: Math.round(col.scrollTop), questScrolls: !!quest && quest.scrollHeight > quest.clientHeight + 1,
      cut: !!slot && slot.scrollHeight > slot.clientHeight + 1 };
    col.scrollTop = 0;
    return r;
  })()`);

const NINE = `(g) => {
  const c = g.career;
  for (const f of ['act2', 'later_timeline', 'atlas_met', 'retired_in_act2']) if (!c.flags.includes(f)) c.flags.push(f);
  c.flags.sort();
  for (const id of ['qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qfeed_the_yards', 'qletting_go', 'qearths_armada']) if (!c.completed_quests.includes(id)) c.completed_quests.push(id);
  c.completed_quests.sort();
}`;

if (process.env.HH_BEFORE) {
  const row = async (name, sizes) => {
    for (const [w, h] of sizes) {
      await size(w, h);
      const r = await read();
      console.log(`${name} ${w}x${h}: box ${r.slot}px (${(100 * r.share).toFixed(0)}%), a cell ${r.cell}px`);
    }
  };
  await row('three', [[1280, 800], [1600, 900]]);
  await d.editSave(NINE);
  await row('nine', [[1280, 800], [1600, 900], [1280, 600]]);
  await b.close();
  process.exit(0);
}

// ---- the two blocks --------------------------------------------------------------------
const blocks = async (name, open, sizes) => {
  for (const [w, h] of sizes)
    for (const t of ['light', 'dark']) {
      await size(w, h);
      await theme(t);
      const r = await read();
      const at = `${name} ${w}x${h} ${t}`;
      check(`${at}: scrolled to the bottom, main quest and ${open} side quests in view`, r.scrolled > 0 && r.questSeen && r.cells === open && r.cellsSeen, { rows: r.rows });
      check(`${at}: two blocks apart, each its own look and label`, r.side[0] > r.main[1] && r.mainLook.label === 'Main quest' && r.sideLook.label === 'Side quests' && r.mainLook.font === r.sideLook.font && r.mainLook.bar !== r.sideLook.bar && r.sideLook.w === r.mainLook.w && r.sideLook.bg === r.panel && r.mainLook.bg !== r.panel, { gap: r.side[0] - r.main[1] });
      check(`${at}: at most 60% of the panel, nothing cut`, r.share <= 0.601 && !r.cut, `${r.slot}px, ${(100 * r.share).toFixed(0)}%${r.questScrolls ? ", the main quest's text scrolls" : ''}`);
      await shot(`blocks_${at.replace(/ /g, '_')}`);
    }
};
await blocks('three', 3, [[1280, 800], [1600, 900], [1920, 1080], [2560, 1440]]);

// ---- labels ----------------------------------------------------------------------------
await size(1600, 900);
/** The labels in `sel`: text, color, weight, and where each line starts. */
const labels = (sel) =>
  evaluate(`(() => {
    const root = document.querySelector(${JSON.stringify(sel)});
    if (!root) return null;
    const token = (t) => { const e = document.createElement('i'); e.style.color = 'var(' + t + ')'; document.body.append(e); const c = getComputedStyle(e).color; e.remove(); return c; };
    const [amber, green, muted, text] = ['--accent-text', '--pos', '--muted', '--text'].map(token);
    return [...root.querySelectorAll('.mech-key')].map((k) => { const s = getComputedStyle(k), l = getComputedStyle(k.parentElement); return { key: k.textContent, line: k.parentElement.textContent, color: { [amber]: 'amber', [green]: 'green', [muted]: 'muted' }[s.color] ?? s.color, bold: Number(s.fontWeight) >= 600 /* 584: 600, the boldest weight bundled */, plain: l.color === text && Number(l.fontWeight) < 600, y: Math.round(k.getBoundingClientRect().top), x: Math.round(k.getBoundingClientRect().left) }; });
  })()`);
const good = (l, keys) => {
  const by = l?.map((x) => x.key.replace(':', '')) ?? [];
  return keys.every((k) => by.includes(k)) && l.every((x) => (x.key === 'Goal:' ? x.color === 'amber' && x.bold && x.plain : x.key === 'Reward:' ? x.color === 'green' && x.bold && x.plain : x.color === 'muted'));
};
await d.editSave(NINE);
await d.panel('buildings');
for (const t of ['light', 'dark']) {
  await theme(t);
  const at = await evaluate(`(() => { const r = document.querySelector('[data-side-quest="qelectric_sheep"]').getBoundingClientRect(); return { x: r.left + 20, y: r.top + 8 }; })()`);
  await mouse('mouseMoved', 700, 400);
  await sleep(200);
  await mouse('mouseMoved', at.x, at.y);
  await sleep(500);
  const l = await labels('[data-quest-card]');
  if (!l) console.log('     no hover card');
  check(`${t}: a side quest's hover, Goal and Reward`, good(l, ['Goal', 'Reward']) && l[1].y > l[0].y && l[1].line === 'Reward: Your boredom cap is 100 higher in every run.', l?.map((x) => x.line));
  await shot(`hover_${t}`);
  await d.clickAt(at.x, at.y);
  await sleep(400);
  check(`${t}: its intro popup, Goal`, good(await labels('[data-testid="story-modal"]'), ['Goal']));
  await shot(`popup_${t}`);
  await d.clearModals();
  await d.panel('story');
  await sleep(300);
  // Every card open.
  const cards = await evaluate(`(() => { for (const e of document.querySelectorAll('[data-panel="story"] [aria-expanded="false"]')) e.click(); return true; })()`);
  await sleep(400);
  const story = await labels('[data-panel="story"]');
  check(`${t}: Story's cards`, cards && good(story, ['Goal', 'Reward']), story.map((x) => x.line).filter((x) => /^Reward/.test(x)));
  await evaluate(`document.querySelector('[data-side="qelectric_sheep"]')?.scrollIntoView({ block: 'center' })`);
  await mouse('mouseMoved', 700, 500);
  await sleep(300);
  await shot(`story_${t}`);
  await d.panel('achievements');
  await sleep(300);
  const ach = await labels('[data-panel="achievements"]');
  check(`${t}: achievement rows' rewards`, good(ach, ['Reward']), ach?.map((x) => x.line));
  await shot(`achievements_${t}`);
  await d.panel('buildings');
}
await blocks('nine', 9, [[1280, 800], [1600, 900], [1280, 700], [1280, 600]]);

// A side quest finished: its completion popup has both labels.
await size(1600, 900);
await theme('light');
await d.setCheats(true);
await d.grant('land', 400);
await d.jump(1);
await sleep(500);
const fin = await labels('[data-testid="story-modal"]');
check("a finished side quest's popup, Goal and Reward", good(fin, ['Goal', 'Reward']), fin?.map((x) => x.line));
await shot('popup_done');
await d.clearModals();
await d.speed(0);

// ---- Compact ---------------------------------------------------------------------------
const win = () =>
  evaluate(`(() => {
    const w = document.querySelector('[data-testid="prog-window"]'), col = document.querySelector('.col-right'), r = w.getBoundingClientRect(), c = col.getBoundingClientRect();
    const inside = (e) => { const x = e.getBoundingClientRect(); return x.top >= r.top - 1 && x.bottom <= r.bottom + 1; };
    const cur = w.querySelector('.line.current');
    const sees = (sel) => { const e = document.querySelector(sel); if (!e) return null; const x = e.getBoundingClientRect(); return { top: Math.round(x.top - c.top), h: Math.round(x.height), in: x.top >= c.top && x.bottom <= c.bottom + 1 }; };
    const btn = document.querySelector('[data-testid="prog-compact"]');
    const li = [...w.querySelectorAll('li.line')];
    return { compact: w.classList.contains('is-compact'), h: Math.round(r.height), share: r.height / document.querySelector('.right-shell').clientHeight, top: Math.round(w.scrollTop), max: w.scrollHeight - w.clientHeight, lines: li.length, whole: li.filter(inside).length, pitch: li[1] ? Math.round((li[1].getBoundingClientRect().top - li[0].getBoundingClientRect().top) * 10) / 10 : 0,
      row: li[0] ? Math.round(li[0].getBoundingClientRect().width * 10) / 10 : 0, left: li[0] ? Math.round(li[0].getBoundingClientRect().left * 10) / 10 : 0, cur: cur ? { i: li.indexOf(cur), in: inside(cur) } : null, button: btn?.textContent ?? null, col: Math.round(col.scrollTop), colScrolls: col.scrollHeight - col.clientHeight,
      events: sees('[data-testid="events-list"]'), activity: sees('[data-testid="events-activity"]'), list: sees('[data-testid="activity-list"]'), scene: sees('.col-right > .horizon'), rowTop: [...document.querySelectorAll('.prog-procs > *')].map((e) => Math.round(e.getBoundingClientRect().top)), procs: document.querySelector('.prog-procs').scrollWidth <= document.querySelector('.prog-procs').clientWidth };
  })()`);
const toggle = async () => {
  await evaluate(`document.querySelector('[data-testid="prog-compact"]').click()`);
  await sleep(250);
};
const tab = async (i) => {
  await evaluate(`document.querySelector('.prog-tabs [data-program="${i}"]').click()`);
  await sleep(300);
};
await d.load();
await d.namedCheckpoint('act2_start');
await d.clearModals();
await d.speed(0);
await d.cheats();
await d.jump(3);
await sleep(400);
await d.clearModals();
await d.speed(0);
await d.writeProgram(0, Array.from({ length: 40 }, (_, i) => `${i + 2}x sell cloud compute`).join('\n'));
await d.writeProgram(1, ['idle', 'sell cloud compute'].join('\n'));
await d.writeProgram(2, Array.from({ length: 30 }, (_, i) => `${i + 2}x idle`).join('\n'));
await d.programTab?.(0);
await d.closeTakeover('programs');
await d.panel('buildings');
await tab(0);
for (const [w, h] of [[1280, 800], [1600, 900], [1920, 1080], [2560, 1440], [1280, 600]]) {
  await size(w, h);
  const full = await win();
  check(`${w}x${h}: off by default, the button on one line`, full.button === 'Compact' && !full.compact && full.procs && Math.max(...full.rowTop) - Math.min(...full.rowTop) < 12, { tops: full.rowTop });
  await shot(`full_${w}x${h}`);
  await toggle();
  const c = await win();
  check(`${w}x${h}: Compact`, c.compact && c.button === 'Full' && c.share <= 0.334 && c.lines === 40, { h: c.h, whole: c.whole, pitch: c.pitch, share: c.share.toFixed(2) });
  check(`${w}x${h}: rows keep their width and place`, Math.abs(c.row - full.row) <= 1 && c.left === full.left, [full.row, c.row, full.left, c.left]);
  if (h >= 800) check(`${w}x${h}: Events and Recent Activity in view, the panel unscrolled`, c.col === 0 && c.events.in && c.activity.in && c.list.h > 20, { events: c.events, activity: c.activity, list: c.list, scene: c.scene, colScrolls: c.colScrolls });
  await shot(`compact_${w}x${h}`);
  await toggle();
}
await size(1600, 900);
await toggle();
// The running line, far down: processors on A, and days enough to be past the window.
await evaluate(`window.scrollTo(0, 0)`);
const view = await evaluate(`window.hhDebug.view().programs.map((p) => [p.processors, p.running, p.entry])`);
console.log('     programs (processors, running, entry):', JSON.stringify(view));
await d.jump(120);
await sleep(400);
await d.clearModals();
await d.speed(0);
const stay = await win();
check('it does not follow the running line by itself', stay.top === 0 || stay.cur?.in === false, { top: stay.top, cur: stay.cur });
await tab(1);
const short = await win();
check('a tab that fits: natural size, no button', short.button === null && short.max <= 0 && short.compact, { h: short.h, lines: short.lines });
await tab(0);
const back = await win();
check('back on the tab: the running line in view', back.cur?.in === true && back.cur.i > 8 && back.top > 0, { cur: back.cur, top: back.top });
await shot('compact_running_line');
await tab(2);
const idle = await win();
check('a tab with no processors opens at its top', idle.top === 0 && idle.cur === null && idle.max > 0, { cur: idle.cur, top: idle.top });
await tab(0);
await evaluate(`document.querySelector('[data-testid="prog-window"]').scrollTop = 0`);
await d.jump(2);
await sleep(300);
await d.speed(0);
check('scrolled by hand, it stays put over days', (await win()).top === 0);
await toggle();
await toggle();
check('Compact on again: the running line in view', (await win()).cur?.in === true);
// Under the Programs view and back.
await evaluate(`document.querySelector('[data-testid="prog-window"]').scrollTop = 200`);
await d.panel('programs');
await sleep(300);
const inView = await evaluate(`(() => { const e = document.querySelector('.block-lines, .te-area, textarea'); return { any: !!e, compact: !!e?.closest('.prog-window') }; })()`);
await d.closeTakeover('programs');
await sleep(300);
check('the Programs view is not compact; the list keeps its place behind it', inView.any && !inView.compact && (await win()).top === 200, { ...inView, top: (await win()).top });

// Above 10x nothing is framed: still the running line's row.
await d.ownKept?.();
await evaluate(`document.querySelector('.prog-tabs [data-program="1"]').click()`);
await d.speed(50).catch?.(() => {});
await sleep(600);
await tab(0);
const fast = await evaluate(`(() => { const w = document.querySelector('[data-testid="prog-window"]'); return { top: Math.round(w.scrollTop), framed: !!w.querySelector('.current'), entry: window.hhDebug.view().programs[0].entry }; })()`);
console.log('     at 50x:', JSON.stringify(fast));
await d.speed(0);
await sleep(300);
await d.clearModals();
await d.speed(0);

// ---- rows inside the window ---------------------------------------------------------------
const rowAt = (i) => evaluate(`(() => { const e = document.querySelectorAll('.prog-window li.line')[${i}].getBoundingClientRect(); return { x: e.left + 7, y: e.top + e.height / 2, r: e.right }; })()`);
const counts = () => evaluate(`window.hhDebug.program(0).entries.map((e) => e.count)`);
await tab(1);
await tab(0);
await evaluate(`document.querySelector('[data-testid="prog-window"]').scrollTop = 0`);
await sleep(200);
// A drag through the browser's own drag events (a headless browser drops nothing without them): the
// row's grip pressed and moved, the drag held at the window's edge until the list, scrolled by the
// browser, is at its end, then let go on the row there.
await send('Input.setInterceptDrags', { enabled: true });
const dragRow = async (i, to) => {
  const from = await rowAt(i);
  const down = to > i;
  const edge = await evaluate(`(() => { const r = document.querySelector('[data-testid="prog-window"]').getBoundingClientRect(); return { top: r.top, bottom: r.bottom }; })()`);
  const data = { items: [{ mimeType: 'text/plain', data: String(i) }], dragOperationsMask: 1 };
  const over = (type, x, y) => send('Input.dispatchDragEvent', { type, x, y, data });
  await mouse('mouseMoved', from.x, from.y);
  await mouse('mousePressed', from.x, from.y, { button: 'left', buttons: 1, clickCount: 1 });
  for (let k = 1; k <= 6; k++) await mouse('mouseMoved', from.x + k, from.y + (down ? 3 : -3) * k, { button: 'left', buttons: 1 });
  await sleep(200);
  await over('dragEnter', from.x + 10, from.y);
  let ms = 0;
  for (; ms < 15000; ms += 50) {
    await over('dragOver', from.x + 20 + (ms % 100 ? 1 : 0), down ? edge.bottom - 6 : edge.top + 6);
    await sleep(50);
    const w = await win();
    if (down ? w.top >= w.max - 1 : w.top <= 0) break;
  }
  await shot(`drag_${down ? 'down' : 'up'}`);
  const last = await rowAt(to);
  const reached = (await win()).top;
  await over('dragOver', last.x + 20, last.y);
  await over('drop', last.x + 20, last.y);
  await mouse('mouseReleased', last.x + 20, last.y, { button: 'left', buttons: 0, clickCount: 1 });
  await sleep(500);
  return { listScrolledTo: reached, counts: await counts() };
};
const down = await dragRow(0, 39);
check('a row dragged from the first line to the last', down.listScrolledTo > 1000 && down.counts[39] === 2 && down.counts[0] === 3 && down.counts.length === 40, { listScrolledTo: down.listScrolledTo, first: down.counts[0], last: down.counts[39] });
const up = await dragRow(39, 0);
check('and back, from the last line to the first', up.listScrolledTo === 0 && up.counts[0] === 2 && up.counts[1] === 3 && up.counts[39] === 41, { first: up.counts.slice(0, 2), last: up.counts[39] });
await send('Input.setInterceptDrags', { enabled: false });
// Edits: + and × on a row far down.
await evaluate(`document.querySelector('[data-testid="prog-window"]').scrollTop = 9999`);
await sleep(200);
const topBefore = (await win()).top;
await evaluate(`[...document.querySelectorAll('.prog-window li.line')[39].querySelectorAll('button')].find((x) => x.textContent.trim() === '+').click()`);
await sleep(300);
check('a count edited in the window, which stays put', (await counts())[39] === 42 && (await win()).top === topBefore, (await win()).top);
// A hover on a row, drawn whole, outside the window.
const hv = await rowAt(38);
await mouse('mouseMoved', hv.x + 60, hv.y);
await sleep(500);
const card = await evaluate(`(() => { const e = document.querySelector('.help-card')?.getBoundingClientRect(); return e && { w: Math.round(e.width), h: Math.round(e.height), in: e.top >= 0 && e.bottom <= innerHeight && e.left >= 0 }; })()`);
check("a row's hover card shows whole", !!card && card.in && card.h > 20, card);
await shot('compact_hover');
// The wheel past the list's end moves the panel (Show all makes it scroll).
await size(1600, 640);
await sleep(200);
await evaluate(`document.querySelector('[data-testid="prog-window"]').scrollTop = 9999; document.querySelector('.col-right').scrollTop = 0`);
await sleep(300);
const wr = await win();
const wp = await evaluate(`(() => { const r = document.querySelector('[data-testid="prog-window"]').getBoundingClientRect(); return { x: r.left + 60, y: r.top + r.height / 2 }; })()`);
await mouse('mouseMoved', wp.x, wp.y);
await mouse('mouseWheel', wp.x, wp.y, { deltaX: 0, deltaY: 120 });
await sleep(600);
const wheel = await win();
check('the wheel past the end carries on to the panel', wr.colScrolls > 0 && wheel.col > 0, { panelCanScroll: wr.colScrolls, panel: wheel.col });
await size(1600, 900);
await d.load();
await sleep(500);
await d.clearModals();
await d.speed(0);
const again = await win();
check('the choice survives a reload, the running line in view', again.compact && again.button === 'Full' && again.cur?.in === true, { cur: again.cur, top: again.top });

// ---- the box's other states ---------------------------------------------------------------
const done = (ids) => d.editSave(`(g) => { const c = g.career; c.completed_quests = [...new Set([...c.completed_quests, ...${JSON.stringify(ids)}])].sort(); }`);
const old = await evaluate(`localStorage.getItem('hh.save')`);
await done(events.filter((e) => e.category === 'side').map((e) => e.id));
await d.clearModals();
const noSide = await evaluate(`({ side: !!document.querySelector('.side-pin'), slot: document.querySelector('.quest-slot').offsetHeight, main: document.querySelector('[data-testid="quest-pin"]').offsetHeight })`);
check('no side quest open: the main block alone, no space kept', !noSide.side && noSide.slot === noSide.main, noSide);
await d.editSave(`(g) => { const o = JSON.parse(JSON.parse(${JSON.stringify(old)}).state); g.career.completed_quests = o.career.completed_quests; }`);
await done(events.filter((e) => e.category === 'story').map((e) => e.id));
await d.clearModals();
const noMain = await evaluate(`({ main: !!document.querySelector('[data-testid="quest-pin"]'), slot: document.querySelector('.quest-slot').offsetHeight, side: document.querySelector('.side-pin').offsetHeight })`);
check('no main quest: the side block alone, no space kept', !noMain.main && noMain.slot === noMain.side, noMain);
await shot('no_main_quest');

// ---- the built text -------------------------------------------------------------------------
const files = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(resolve(dir, e.name)) : [resolve(dir, e.name)]));
const hits = files(resolve(repo, 'web/dist')).filter((f) => /\.(js|html|css|json|wasm)$/.test(f) && readFileSync(f).includes('(permanent)'));
check('no "(permanent)" in the build', hits.length === 0, hits);
check('no page errors', b.errors.length === 0, b.errors.join(' | '));
console.log(`${n - failed} of ${n} ok`);
await b.close();
process.exit(failed ? 1 : 0);
