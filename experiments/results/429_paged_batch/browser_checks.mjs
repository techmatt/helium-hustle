// 429 helper: browser checks against `vite preview` (HH_URL). Sections by SECTIONS env
// (comma list; default all): H1 B1 K1 A1 R1 T1 D1 L S1 S2.
//   HH_URL=http://localhost:57521/ node out/429_paged_batch/browser_checks.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q, pageUrl } from '../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const outDir = resolve(here, 'bc');
mkdirSync(outDir, { recursive: true });
const url = pageUrl('browser_checks');
const want = (process.env.SECTIONS ?? 'H1,B1,K1,A1,R1,T1,D1,L,S1,S2').split(',');
const results = [];
const allErrors = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (id, ok, evidence) => {
  results.push({ id, pass: !!ok, evidence: typeof evidence === 'string' ? evidence : JSON.stringify(evidence) });
  say(ok ? 'PASS' : 'FAIL', id, evidence);
};

async function session(width, height, fn, { files = false } = {}) {
  const b = await launch({ width, height, emulate: true, profileRoot: resolve(here, 'profile') });
  const d = driver(b, { url, settle: 700 });
  if (files) {
    await b.send('Page.addScriptToEvaluateOnNewDocument', {
      source: `window.__files = []; { const make = URL.createObjectURL; URL.createObjectURL = (x) => { try { x.text().then((t) => window.__files.push(t)); } catch {} return make.call(URL, x); }; }
window.__downloads = []; { const c = HTMLAnchorElement.prototype.click; HTMLAnchorElement.prototype.click = function () { const name = this.download; const href = this.href; if (name) { fetch(href).then((r) => r.text()).then((t) => window.__downloads.push({ name, text: t })).catch((e) => window.__downloads.push({ name, err: String(e) })); return; } return c.call(this); }; }`,
    });
    await b.send('Page.setInterceptFileChooserDialog', { enabled: true });
    await b.send('DOM.enable');
  }
  try {
    await d.load();
    await d.clearModals();
    await fn(b, d);
  } catch (e) {
    say('SECTION ERROR', String(e?.stack ?? e));
    results.push({ id: 'section-error', pass: false, evidence: String(e?.message ?? e) });
  } finally {
    allErrors.push(...b.errors.map((x) => `[${width}] ${x}`));
    b.close();
  }
}

const view = (b, expr) => b.evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);

// ---------------------------------------------------------------- H1 hands-off header
async function headerRead(b) {
  return b.evaluate(`(() => {
    const bar = document.querySelector('[data-takeover="programs"] .te-bar');
    if (!bar) return null;
    const r = (el) => { const x = el.getBoundingClientRect(); return { top: Math.round(x.top), bottom: Math.round(x.bottom), left: Math.round(x.left), right: Math.round(x.right), h: Math.round(x.height) }; };
    const m = bar.querySelector('.hands-off');
    const tabs = [...bar.querySelectorAll('.te-tabs [role=tab]')].map((t) => ({ text: t.textContent.trim(), ...r(t) }));
    const kids = [...bar.children].map((c) => ({ cls: c.className, ...r(c), sw: c.scrollWidth, cw: c.clientWidth }));
    const lineH = m ? parseFloat(getComputedStyle(m).lineHeight) || null : null;
    return {
      vw: window.innerWidth, docSW: document.documentElement.scrollWidth,
      bar: { ...r(bar), sw: bar.scrollWidth, cw: bar.clientWidth },
      marker: m ? { text: m.textContent, title: m.getAttribute('title') ?? m.dataset.tip ?? null, ...r(m), sw: m.scrollWidth, cw: m.clientWidth, lineH, ws: getComputedStyle(m).whiteSpace } : null,
      tabs, kids,
      overflowers: [...bar.querySelectorAll('*')].filter((e) => e.getBoundingClientRect().right > window.innerWidth + 0.5).map((e) => e.className || e.tagName),
    };
  })()`);
}

async function H1() {
  for (const width of [1280, 1600]) {
    await session(width, 900, async (b, d) => {
      await d.namedCheckpoint('act2_start');
      await d.clearModals();
      await d.speed(0);
      const v0 = await view(b, `({ n: v.programs.length, hands: v.achievements.hands_off_days, fixed: v.achievements.program_fixed, day: document.getElementById('day').textContent })`);
      say('H1 state', width, v0);
      await d.panel('programs');
      await sleep(400);
      if (!(await d.exists('[data-takeover="programs"] .hands-off')) && v0.hands == null) {
        // Play a few days hands off.
        await d.speed(10);
        await sleep(3000);
        await d.clearModals();
        await d.speed(0);
      }
      const h = await headerRead(b);
      const v1 = await view(b, `({ n: v.programs.length, hands: v.achievements.hands_off_days })`);
      await capture(b, resolve(outDir, `h1_${width}.png`), { clip: { x: 0, y: 0, width, height: 200, scale: 1 } });
      writeFileSync(resolve(outDir, `h1_${width}.json`), JSON.stringify({ v0, v1, h }, null, 1));
      if (!h || !h.marker) return check(`H1@${width}`, false, `no marker: view ${JSON.stringify(v1)}; bar ${JSON.stringify(h?.kids)}`);
      const e = h.tabs.find((t) => /Program E/.test(t.text));
      const tops = h.tabs.map((t) => t.top);
      const oneRow = e && Math.max(...tops) - Math.min(...tops) < 4 && Math.abs(e.top - h.marker.top) < 12;
      const oneLine = h.marker.h <= (h.marker.lineH ?? 20) + 4 && h.marker.sw <= h.marker.cw + 1;
      const noOverflow = h.docSW <= h.vw && h.overflowers.length === 0 && h.bar.sw <= h.bar.cw + 1;
      check(`H1@${width}`, v1.n === 5 && oneRow && oneLine && noOverflow,
        `programs=${v1.n} hands_off_days=${v1.hands}; marker "${h.marker.text}" (title "${h.marker.title}") top ${h.marker.top} h ${h.marker.h} right ${h.marker.right} ws ${h.marker.ws}; tabs ${h.tabs.map((t) => `${t.text.slice(0, 12)}@top${t.top}[${t.left}-${t.right}]`).join(', ')}; bar sw/cw ${h.bar.sw}/${h.bar.cw}, doc scrollWidth ${h.docSW} vs vw ${h.vw}; overflowing: ${JSON.stringify(h.overflowers)}`);
      // Extra reads: Text mode, and a long hands-off count.
      const brief = (h, tag) => {
        if (!h?.marker) return `${tag}: no marker`;
        const tops = h.tabs.map((t) => t.top);
        return `${tag}: marker "${h.marker.text}" h ${h.marker.h} top ${h.marker.top}; tab tops ${tops.join('/')} (rows ${new Set(tops).size}); bar sw/cw ${h.bar.sw}/${h.bar.cw}; doc sw ${h.docSW}; overflow ${h.overflowers.length}; kids ${h.kids.map((k) => `${k.cls}[${k.left}-${k.right}]`).join(' ')}`;
      };
      await d.click('[data-testid="mode-text"]', 'text mode');
      await sleep(400);
      say('H1x', width, brief(await headerRead(b), 'text mode'));
      await d.click('[data-testid="mode-blocks"]', 'blocks mode');
      await b.evaluate(`document.querySelector('.takeover-close, [data-testid="takeover-close"]')?.click()`);
      await d.heldJump(1300);
      await d.clearModals();
      await d.speed(0);
      await d.panel('programs');
      await sleep(400);
      const hl = await headerRead(b);
      await capture(b, resolve(outDir, `h1_${width}_long.png`), { clip: { x: 0, y: 0, width, height: 200, scale: 1 } });
      say('H1x', width, brief(hl, `after a 1300-day jump (hands_off_days ${await view(b, 'v.achievements.hands_off_days')})`));
      await d.click('[data-testid="mode-text"]', 'text mode');
      await sleep(400);
      const ht = await headerRead(b);
      say('H1x', width, brief(ht, 'text mode, long count'));
      check(`H1text@${width}`, new Set(ht.tabs.map((t) => t.top)).size === 1 && ht.overflowers.length === 0, brief(ht, 'text mode, long count'));
      await d.click('[data-testid="mode-blocks"]', 'blocks mode');
      await b.evaluate(`document.querySelector('.takeover-close, [data-testid="takeover-close"]')?.click()`);
      await d.panel('achievements').catch(() => null);
      say('H1x', width, 'achievements marker:', await d.text('[data-panel="achievements"] .hands-off'));
    });
  }
}

// ---------------------------------------------------------------- B1 break card
async function B1() {
  await session(1600, 900, async (b, d) => {
    await d.panel('programs');
    await sleep(500);
    await d.click('[data-testid="mode-blocks"]', 'blocks');
    await sleep(300);
    const found = await b.evaluate(`(() => { const el = [...document.querySelectorAll('.ins-item')].find((x) => x.dataset.instruction === 'breakpoint'); if (!el) return null; el.dispatchEvent(new MouseEvent('mouseenter')); return el.dataset.shape; })()`);
    await sleep(400);
    const card = await b.evaluate(`document.querySelector('[data-testid="instruction-card"]')?.innerText ?? null`);
    // the load { } card too
    const loadEl = await b.evaluate(`(() => { const el = [...document.querySelectorAll('.ins-item')].find((x) => /^load \\{/.test(x.dataset.instruction)); if (!el) return [...document.querySelectorAll('.ins-item')].map(x=>x.dataset.instruction).filter(s=>/load/.test(s)); el.dispatchEvent(new MouseEvent('mouseenter')); return el.dataset.shape; })()`);
    await sleep(400);
    const loadCard = await b.evaluate(`document.querySelector('[data-testid="instruction-card"]')?.innerText ?? null`);
    const ok = !!card && /at the end of any day a program passes this line/.test(card) && /load/.test(card);
    check('B1', ok, `break entry ${JSON.stringify(found)}; card: ${JSON.stringify(card)} || load entry ${JSON.stringify(loadEl)}; its card: ${JSON.stringify(loadCard)}`);
  });
}

// ---------------------------------------------------------------- K1 Ctrl+S by letter
async function K1() {
  await session(1600, 900, async (b, d) => {
    await b.evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
    await d.panel('programs');
    await sleep(400);
    if (!(await d.exists('[data-testid="loadout-name"]'))) await b.evaluate(`document.querySelector('[data-testid="library"] .fold-head')?.click()`);
    await sleep(300);
    await b.evaluate(`(() => { const el = document.querySelector('[data-testid="loadout-name"]'); el.value = 'K1prog'; el.dispatchEvent(new Event('input', { bubbles: true })); })()`);
    await d.click('[data-testid="loadout-save-new"]', 'save new');
    await sleep(600);
    const src = await b.evaluate(`document.querySelector('[data-testid="blocks-tab-0"], [data-testid="text-editor-tab-0"]')?.dataset.source ?? null`);
    const ev = `((key, code) => { const e = new KeyboardEvent('keydown', { key, code, ctrlKey: true, bubbles: true, cancelable: true }); document.dispatchEvent(e); return e.defaultPrevented; })`;
    const flashWatch = `(() => { window.__flash = 0; const mo = new MutationObserver(() => { if (document.querySelector('li[data-loadout].saved-flash')) window.__flash++; }); mo.observe(document.body, { subtree: true, attributes: true, attributeFilter: ['class'], childList: true }); window.__mo = mo; })()`;
    await sleep(2500); // let the save-new flash end
    await b.evaluate(flashWatch);
    const noSave = await b.evaluate(`${ev}('o','KeyS')`);
    await sleep(500);
    const flashA = await b.evaluate('window.__flash');
    await b.evaluate('window.__flash = 0');
    const save = await b.evaluate(`${ev}('s','KeyO')`);
    await sleep(300);
    const flashB = await b.evaluate('window.__flash');
    const notice = await d.text('#notice');
    check('K1', src === 'K1prog' && noSave === false && flashA === 0 && save === true && flashB > 0,
      `tab A source=${src}; {key:'o',code:'KeyS'} defaultPrevented=${noSave}, saved-flash mutations=${flashA}; {key:'s',code:'KeyO'} defaultPrevented=${save}, saved-flash mutations=${flashB}; notice "${notice}"`);
  });
}

// ---------------------------------------------------------------- A1 Adversaries held order
async function A1() {
  await session(1600, 900, async (b, d) => {
    await d.namedCheckpoint('act2_timeline4');
    await d.clearModals();
    await d.speed(0);
    await d.click('.nav-tile[data-nav="adversaries"]', 'adversaries');
    await d.waitFor(`!!document.querySelector('[data-panel="adversaries"]')`, 'adv panel');
    const order = () => b.evaluate(`[...document.querySelectorAll('[data-panel="adversaries"] > .adv-card')].map((c) => c.dataset.testid + ':' + (c.dataset.count ?? c.dataset.acted ?? ''))`);
    const keys = (o) => o.map((s) => s.split(':')[0]).join(',');
    const o0 = await order();
    say('A1 o0', o0);
    await b.evaluate(`document.querySelector('[data-panel="adversaries"]').dispatchEvent(new PointerEvent('pointerenter'))`);
    let held = o0, during = [], changedSorted = false, natural = null;
    // Jump days while hovered; the panel redraws each day. Watch for a state change.
    // Land owned past ATLAS's notice mark makes him notice (Act 2): Program A buys land.
    const added = await b.evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
    say('A1 buy_land line added', added, await view(b, 'v.programs[0].processors'));
    for (let i = 0; i < 40; i++) {
      await d.grant('credits', 1e9);
      await d.setBoredom(0);
      await d.jump(5);
      await d.clearModals();
      await d.speed(0);
      if (!(await d.exists('[data-panel="adversaries"]'))) {
        await d.click('.nav-tile[data-nav="adversaries"]', 'adversaries again');
        await b.evaluate(`document.querySelector('[data-panel="adversaries"]').dispatchEvent(new PointerEvent('pointerenter'))`);
        say('A1: panel was closed by a modal; reopened and re-entered at', i);
      }
      const o = await order();
      during.push(o);
      if (o.join() !== o0.join()) {
        // state changed (count/acted); would the sorted order differ? compare with a fresh render via leave/enter later
      }
      // A peek: what the sorted order is now, from the view.
      natural = await view(b, `(() => { const c = []; if (v.swarm) c.push(['adversary-swarm', v.swarm.scouts.length > 0]); if (v.atlas) c.push(['adversary-atlas', v.atlas.noticed]); for (const a of v.adversaries) if (a.seen) c.push(['adversary-' + a.id, a.count > 0]); return [...c.filter((x) => x[1]), ...c.filter((x) => !x[1])].map((x) => x[0]).join(','); })()`);
      if (natural !== keys(o0)) { changedSorted = true; held = o; break; }
    }
    const hoveredKeys = keys(held);
    await b.evaluate(`document.querySelector('[data-panel="adversaries"]').dispatchEvent(new PointerEvent('pointerleave'))`);
    await sleep(400);
    const after = keys(await order());
    // Phase 2: hovered again, an existing card's state change (no new card) while held.
    const natFn = `(() => { const c = []; if (v.swarm) c.push(['adversary-swarm', v.swarm.scouts.length > 0]); if (v.atlas) c.push(['adversary-atlas', v.atlas.noticed]); for (const a of v.adversaries) if (a.seen) c.push(['adversary-' + a.id, a.count > 0]); return [...c.filter((x) => x[1]), ...c.filter((x) => !x[1])].map((x) => x[0]).join(','); })()`;
    let p2 = null;
    {
      const start = keys(await order());
      await b.evaluate(`document.querySelector('[data-panel="adversaries"]').dispatchEvent(new PointerEvent('pointerenter'))`);
      // Stop buying land (ATLAS's notice can fade) and earn credits by selling instead.
      for (let i = 0; i < 60; i++) {
        await d.setBoredom(0);
        await d.jump(10);
        await d.clearModals();
        await d.speed(0);
        if (!(await d.exists('[data-panel="adversaries"]'))) break;
        const nat = await view(b, natFn);
        if (nat !== start && nat.split(',').length === start.split(',').length) {
          const shown = keys(await order());
          await b.evaluate(`document.querySelector('[data-panel="adversaries"]').dispatchEvent(new PointerEvent('pointerleave'))`);
          await sleep(400);
          p2 = { start, wouldSort: nat, shownWhileHovered: shown, afterLeave: keys(await order()), days: (i + 1) * 10 };
          break;
        }
      }
      if (!p2) p2 = { start, note: 'no existing card changed state within 600 days' };
    }
    const prefixKept = hoveredKeys.startsWith(keys(o0));
    check('A1', changedSorted ? prefixKept && hoveredKeys !== natural && after === natural && (!p2.wouldSort || (p2.shownWhileHovered === p2.start && p2.afterLeave === p2.wouldSort)) : false,
      changedSorted
        ? `before hover: ${keys(o0)} (${o0.join(' ')}); Program A buying land with credits granted, days jumped while hovered: ATLAS noticed, the sorted order would be ${natural}, shown ${hoveredKeys} (held places kept, the new card appended); after pointerleave shown ${after}. Phase 2: ${JSON.stringify(p2)}`
        : `no state change that re-sorts within 200 days; order stayed ${keys(o0)}; last states ${JSON.stringify(during.at(-1))}; after leave ${after}`);
  });
}

// ---------------------------------------------------------------- R1 Research header, T1 Retire list, D1 Earth Tech row
async function R1T1D1() {
  await session(1280, 900, async (b, d) => {
    // early state: fresh game
    const intro = async () => {
      await d.panel('research').catch(() => null);
      return b.evaluate(`(() => { const p = document.querySelector('[data-panel="research"]'); if (!p) return null; const h = p.querySelector('[data-testid="panel-help"]'); return { help: h?.textContent ?? null, kept: window.hhDebug.view().research_kept_by ?? null }; })()`);
    };
    const carries = async () => {
      await d.panel('retirement');
      return b.evaluate(`[...document.querySelectorAll('[data-testid="carries-over"] li')].map((l) => l.textContent)`);
    };
    const tiles = () => b.evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav).join(',')`);
    // Early states: an Act 1 checkpoint (retirement open, no Cortex or Earth Tech), then Act 2 start.
    const earlyStates = [];
    for (const [kind, id] of [['quest', 'qdeep_space_telescope'], ['named', 'act2_start']]) {
      try {
        if (kind === 'quest') await d.checkpoint(id);
        else await d.namedCheckpoint(id);
        await d.clearModals();
        await d.speed(0);
        earlyStates.push({ id, tiles: await tiles(), list: await carries().catch((e) => String(e)) });
      } catch (e) {
        earlyStates.push({ id, error: String(e?.message ?? e) });
      }
    }
    say('early', earlyStates);
    // No checkpoint has the Retire panel open with neither Cortex nor Earth Tech (Act 1's has no
    // Retire tile; Act 2 start opens Earth Tech): the early state is the one without the Cortex.
    const early = earlyStates.find((s) => Array.isArray(s.list) && !/(^|,)cortex(,|$)/.test(s.tiles))?.list ?? null;
    await d.namedCheckpoint('act2_timeline4');
    await d.clearModals();
    await d.speed(0);
    const late = await carries().catch((e) => String(e));
    const lateTiles = await b.evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav).join(',')`);
    const has = (arr, re) => Array.isArray(arr) && arr.some((x) => re.test(x));
    const consistent = earlyStates.every((s) => !Array.isArray(s.list) || (has(s.list, /^Cortex points and talents$/) === /(^|,)cortex(,|$)/.test(s.tiles) && has(s.list, /^Earth Tech progress$/) === /earth_lab/.test(s.tiles)));
    check('T1', Array.isArray(early) && !has(early, /Cortex/) && consistent && has(late, /^Cortex points and talents$/) && has(late, /^Earth Tech progress$/) && /cortex/.test(lateTiles) && /earth_lab/.test(lateTiles),
      `early states: ${JSON.stringify(earlyStates)} || act2_timeline4 (nav tiles ${lateTiles}): ${JSON.stringify(late)}`);

    // R1: normal header, then try a keeping project
    const r0 = await intro();
    const proj = () => view(b, `v.projects.filter((p) => p.id === 'blueprint_archive').map((p) => ({ unlocked: p.unlocked, completed: p.completed, costs: p.costs, rates: p.rates, progress: p.progress }))[0] ?? null`);
    const bp0 = await proj();
    say('R1 bp', bp0);
    let r1 = null;
    const steps = {};
    if (bp0?.unlocked && !bp0.completed) {
      steps.costs = await d.cheat({ kind: 'project_costs', project: 'blueprint_archive', costs: { credits: '1', science: '1' } });
      await d.grant('credits', 1000);
      await d.grant('science', 1000);
      await d.panel('projects');
      await sleep(300);
      steps.max = await b.evaluate(`(() => { const c = document.querySelector('.card.project[data-id="blueprint_archive"]'); if (!c) return 'no card'; const bs = [...c.querySelectorAll('button')].filter((x) => x.textContent.trim() === 'Max' && !x.disabled); bs.forEach((x) => x.click()); return bs.length; })()`);
      await sleep(300);
      await d.speed(1);
      await sleep(2500);
      await d.clearModals();
      await d.speed(0);
      steps.after = await proj();
      r1 = await intro();
    }
    const projects = { before: bp0, steps };
    check('R1', /Spend science on blueprints and methods; research resets each run\./.test(r0?.help ?? '') && !!r1 && /will preserve research between runs this timeline\./.test(r1?.help ?? ''),
      `header normally: ${JSON.stringify(r0)}; Blueprint Archive ${JSON.stringify(projects)}; header after: ${JSON.stringify(r1)}`);

    // D1 Earth Tech row: reached by cheat so its name shows (an unknown row reads "??").
    const measure = () => b.evaluate(`(() => {
      const n = document.querySelector('.et-n[data-node="dream_research"]');
      if (!n) return { found: false };
      const r = (el) => { const x = el.getBoundingClientRect(); return { top: Math.round(x.top), bottom: Math.round(x.bottom), left: Math.round(x.left), right: Math.round(x.right), w: Math.round(x.width), h: Math.round(x.height) }; };
      const name = n.querySelector('.et-nname');
      const words = [...name.querySelectorAll('.et-word')].map((w) => ({ t: w.textContent, sw: w.scrollWidth, cw: w.clientWidth }));
      const me = r(n), nm = r(name);
      const others = [...document.querySelectorAll('.et-n')].filter((o) => o !== n).map((o) => ({ id: o.dataset.node, ...r(o.querySelector('.et-nlabel') ?? o) }));
      const lab = r(n.querySelector('.et-nlabel'));
      const overlap = others.filter((s) => s.left < lab.right - 0.5 && s.right > lab.left + 0.5 && s.top < lab.bottom - 0.5 && s.bottom > lab.top + 0.5).map((s) => s.id);
      return { found: true, state: n.dataset.state, text: name.textContent, node: me, label: lab, name: { ...nm, sw: name.scrollWidth, cw: name.clientWidth, sh: name.scrollHeight, ch: name.clientHeight }, words, overlap, vw: innerWidth };
    })()`);
    await d.panel('earth_lab').catch((e) => say('earth_lab', String(e)));
    await sleep(400);
    const before = await measure();
    const reached = await d.cheat({ kind: 'earth_tech_row', upgrade: 'dream_research' });
    await d.clearModals();
    await d.panel('earth_lab').catch(() => null);
    await sleep(500);
    const row = await measure();
    if (row?.found) {
      await b.evaluate(`document.querySelector('.et-n[data-node="dream_research"]').scrollIntoView({ block: 'center' })`);
      await sleep(200);
      const r2 = await measure();
      await capture(b, resolve(outDir, 'd1_1280.png'), { clip: { x: Math.max(0, r2.node.left - 120), y: Math.max(0, r2.node.top - 60), width: 420, height: 220, scale: 1 } }).catch(() => null);
    }
    const noOverflow = row?.found && /Dream/.test(row.text) && row.name.sw <= row.name.cw && row.words.every((w) => w.sw <= w.cw) && row.overlap.length === 0 && row.label.right <= row.vw;
    const unclamped = row?.found && row.name.sh <= row.name.ch + 1;
    check('D1', !!(noOverflow && unclamped), `width fits and no overlap: ${!!noOverflow}; all lines shown (scrollHeight<=clientHeight): ${!!unclamped}. before reach: ${JSON.stringify(before)}; reach cheat ${reached}; after: ${JSON.stringify(row)}`);
  });
}

// ---------------------------------------------------------------- L lists (Library, Talents, Saves)
const tabAway = async (b, rowSel, max = 12) => {
  for (let i = 0; i < max; i++) {
    await b.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
    await b.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
    await sleep(80);
    if (!(await b.evaluate(`!!document.activeElement?.closest(${q(rowSel)})`))) return i + 1;
  }
  return -1;
};
const esc = async (b) => {
  await b.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await b.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await sleep(200);
};
const enter = async (b) => {
  await b.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r' });
  await b.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
  await sleep(250);
};
const typeIn = async (b, sel, value) => b.evaluate(`(() => { const el = document.querySelector(${q(sel)}); el.value = ${q(value)}; el.dispatchEvent(new Event('input', { bubbles: true })); })()`);
const focusClick = (b, sel) => b.evaluate(`(() => { const el = document.querySelector(${q(sel)}); if (!el) return false; el.focus(); el.click(); return true; })()`);

async function L() {
  await session(1600, 900, async (b, d) => {
    const { exists, panel, menuTab, text } = d;
    // --- Library
    await b.evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
    await panel('programs');
    await sleep(300);
    if (!(await exists('[data-testid="loadout-name"]'))) await b.evaluate(`document.querySelector('[data-testid="library"] .fold-head')?.click()`);
    for (const n of ['LibOne', 'LibTwo']) {
      await typeIn(b, '[data-testid="loadout-name"]', n);
      await d.click('[data-testid="loadout-save-new"]', 'save new');
      await sleep(300);
    }
    const lib = {};
    lib.rows = await b.evaluate(`[...document.querySelectorAll('li[data-loadout]')].map((l) => l.dataset.loadout + ':' + l.innerText.split('\\n')[0])`);
    await focusClick(b, '[data-testid="loadout-menu-0"]');
    await sleep(150);
    lib.menuOpen = await b.evaluate(`!!document.querySelector('li[data-loadout="0"] .loadout-menu[role=menu]') && document.querySelector('[data-testid="loadout-menu-0"]').getAttribute('aria-expanded')`);
    lib.tabs = await tabAway(b, 'li[data-loadout="0"]');
    await sleep(150);
    lib.closedByTab = !(await exists('li[data-loadout="0"] .loadout-menu'));
    await focusClick(b, '[data-testid="loadout-menu-0"]');
    await sleep(100);
    await esc(b);
    lib.closedByEsc = !(await exists('li[data-loadout="0"] .loadout-menu'));
    lib.viewAfterEsc = await exists('[data-takeover="programs"]');
    await focusClick(b, '[data-testid="loadout-menu-0"]');
    await sleep(100);
    await focusClick(b, '[data-testid="loadout-rename-0"]');
    await sleep(200);
    lib.renameBox = await b.evaluate(`(() => { const i = document.querySelector('input.loadout-rename[aria-label="New name"]'); return i ? { focused: document.activeElement === i, value: i.value } : null; })()`);
    await typeIn(b, 'input.loadout-rename', 'LibRenamed');
    await enter(b);
    lib.afterRename = await b.evaluate(`document.querySelector('li[data-loadout="0"]')?.innerText.split('\\n')[0]`);
    await focusClick(b, '[data-testid="loadout-menu-0"]');
    await sleep(100);
    await focusClick(b, '[data-testid="loadout-rename-0"]');
    await sleep(150);
    await esc(b);
    lib.renameEscClosed = !(await exists('input.loadout-rename'));
    lib.viewAfterRenameEsc = await exists('[data-takeover="programs"]');
    // overwrite on a non-source row (tab A's source is the last saved: LibTwo = row 1?)
    lib.src = await b.evaluate(`document.querySelector('[data-testid="blocks-tab-0"], [data-testid="text-editor-tab-0"]')?.dataset.source ?? null`);
    const nonSrc = lib.src === 'LibTwo' ? 0 : 1;
    await focusClick(b, `[data-testid="loadout-overwrite-${nonSrc}"]`);
    await sleep(150);
    lib.overwriteArmed = await text(`[data-testid="loadout-overwrite-${nonSrc}"]`);
    await focusClick(b, `[data-testid="loadout-overwrite-${nonSrc}"]`);
    await sleep(300);
    lib.overwriteAfter = await text(`[data-testid="loadout-overwrite-${nonSrc}"]`);
    lib.notice = await text('#notice');
    check('L1', lib.menuOpen === 'true' && lib.tabs > 0 && lib.closedByTab && lib.closedByEsc && lib.viewAfterEsc && lib.renameBox?.focused && /Lib/.test(lib.renameBox?.value ?? '') && /LibRenamed/.test(lib.afterRename ?? '') && lib.renameEscClosed && lib.viewAfterRenameEsc && /Overwrite\?/.test(lib.overwriteArmed ?? ''), lib);

    // --- Talents
    const tal = {};
    try {
      await d.namedCheckpoint('act2_timeline4');
      await d.clearModals();
      await d.speed(0);
      await panel('cortex');
      await sleep(300);
      if (!(await exists('[data-testid="talents-name"]'))) await b.evaluate(`document.querySelector('[data-testid="cortex-talents"] .fold-head, [data-testid="cortex-talents"]')?.click()`);
      await sleep(300);
      for (const n of ['TalOne', 'TalTwo']) {
        await typeIn(b, '[data-testid="talents-name"]', n);
        await d.click('[data-testid="talents-save-new"]', 'talents save');
        await sleep(300);
      }
      tal.rows = await b.evaluate(`[...document.querySelectorAll('[data-testid^="talents-menu-"]')].map((m) => m.closest('li')?.innerText.split('\\n')[0])`);
      const menu = '[data-testid="talents-menu-0"]';
      const open = () => b.evaluate(`!!document.querySelector(${q(menu)})?.closest('li')?.querySelector('[role=menu]')`);
      await focusClick(b, menu); await sleep(100); tal.opens = await open();
      await focusClick(b, menu); await sleep(100); tal.togglesClosed = !(await open());
      await focusClick(b, menu); await sleep(100);
      tal.tabs = await tabAway(b, `li:has(> * ${menu}), li:has(${menu})`); await sleep(100); tal.closedByTab = !(await open());
      await focusClick(b, menu); await sleep(100); await esc(b); tal.closedByEsc = !(await open()); tal.cortexAfterEsc = await exists('[data-takeover="cortex"]');
      await focusClick(b, menu); await sleep(100);
      await b.evaluate(`document.body.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true })); document.body.dispatchEvent(new MouseEvent('mousedown', { bubbles: true })); document.body.click()`);
      await sleep(150); tal.closedByOutside = !(await open());
      await focusClick(b, menu); await sleep(100);
      await focusClick(b, '[data-testid="talents-rename-0"]'); await sleep(150);
      tal.renameFocused = await b.evaluate(`document.activeElement?.tagName === 'INPUT' && document.activeElement.value`);
      await b.evaluate(`(() => { const el = document.activeElement; el.value = 'TalRenamed'; el.dispatchEvent(new Event('input', { bubbles: true })); })()`);
      await enter(b);
      tal.afterRename = await b.evaluate(`document.querySelector(${q(menu)})?.closest('li')?.innerText.split('\\n')[0]`);
      await focusClick(b, menu); await sleep(100);
      await focusClick(b, '[data-testid="talents-rename-0"]'); await sleep(150);
      await esc(b);
      tal.renameEsc = { boxGone: !(await b.evaluate(`document.activeElement?.tagName === 'INPUT' && !!document.activeElement.closest('li')`)), cortex: await exists('[data-takeover="cortex"]') };
      const flashText = () => b.evaluate(`[document.getElementById('cortex-flash')?.textContent ?? null, document.getElementById('notice')?.textContent ?? null]`);
      await focusClick(b, '[data-testid="talents-overwrite-0"]'); await sleep(60);
      tal.overwrite = { rowClass: await b.evaluate(`document.querySelector('[data-testid="talents-overwrite-0"]')?.closest('li')?.className`), flash: await flashText() };
      await sleep(200);
      await focusClick(b, '[data-testid="talents-load-0"]'); await sleep(250);
      tal.load = await flashText();
      const name1 = await b.evaluate(`document.querySelector('[data-testid="talents-menu-1"]')?.closest('li')?.innerText.split('\\n')[0]`);
      await focusClick(b, '[data-testid="talents-menu-1"]'); await sleep(100);
      await focusClick(b, '[data-testid="talents-delete-1"]'); await sleep(300);
      tal.deleteNotice = (await flashText())[0];
      tal.deleted = name1;
      tal.rowsAfter = await b.evaluate(`[...document.querySelectorAll('[data-testid^="talents-menu-"]')].length`);
    } catch (e) {
      tal.error = String(e?.message ?? e);
    }
    check('L2', !tal.error && tal.opens && tal.togglesClosed && tal.closedByTab && tal.closedByEsc && tal.cortexAfterEsc && tal.closedByOutside && /TalRenamed/.test(tal.afterRename ?? '') && tal.renameEsc?.cortex && /^Deleted /.test(tal.deleteNotice ?? ''), tal);

    // --- Saves
    const sv = {};
    try {
      await menuTab('saves');
      await d.waitFor(`document.querySelector('[data-testid="menu-saves"]')?.dataset.ready === '1'`, 'saves list');
      await typeIn(b, '[data-testid="save-name"]', 'X');
      await d.click('[data-testid="save-new"]', 'save X');
      await d.waitFor(`!!document.querySelector('[data-save-name="X"]')`, 'row X');
      const m = 'li[data-save-name="X"] [data-testid="save-menu"]';
      const open = () => exists('li[data-save-name="X"] [role=menu]');
      await focusClick(b, m); await sleep(100); sv.opens = await open();
      sv.tabs = await tabAway(b, 'li[data-save-name="X"]'); await sleep(100); sv.closedByTab = !(await open());
      await focusClick(b, m); await sleep(100);
      await focusClick(b, 'li[data-save-name="X"] [data-testid="save-delete"]'); await sleep(200);
      sv.afterDelete = { menu: await open(), confirm: await exists('.save-confirm'), confirmText: await text('.save-confirm') };
      await b.evaluate(`[...document.querySelectorAll('.save-confirm button')].find((x) => /Cancel/i.test(x.textContent))?.click()`);
      await sleep(200);
      sv.afterCancel = { confirm: await exists('.save-confirm'), row: await exists('li[data-save-name="X"]') };
      await focusClick(b, m); await sleep(100);
      await focusClick(b, 'li[data-save-name="X"] [data-testid="save-delete"]'); await sleep(200);
      await focusClick(b, '[data-testid="save-delete-confirm"]'); await sleep(400);
      sv.afterConfirm = { row: await exists('li[data-save-name="X"]') };
      sv.auto = await b.evaluate(`(() => { const r = document.querySelector('[data-testid="autosaves"] li, [data-testid="autosaves"] [data-save]'); if (!r) return null; const m = r.querySelector('[data-testid="save-menu"]'); m?.click(); return new Promise((ok) => setTimeout(() => ok({ rename: !!r.querySelector('[data-testid="save-rename"]'), export: !!r.querySelector('[data-testid="save-export"]'), del: !!r.querySelector('[data-testid="save-delete"]'), hadMenu: !!m }), 150)); })()`);
    } catch (e) {
      sv.error = String(e?.message ?? e);
    }
    check('L3', !sv.error && sv.opens && sv.closedByTab && !sv.afterDelete?.menu && sv.afterDelete?.confirm && sv.afterCancel?.row && !sv.afterCancel?.confirm && !sv.afterConfirm?.row && sv.auto && !sv.auto.rename && sv.auto.export && sv.auto.del, sv);
  });
}

// ---------------------------------------------------------------- S1 Import everything, failed write
async function S1() {
  await session(1600, 900, async (b, d) => {
    const { menuTab, text, exists } = d;
    const lastFile = async () => {
      await d.waitFor('window.__files.length > 0', 'a file');
      return b.evaluate('window.__files[window.__files.length - 1]');
    };
    // backup game: fresh game, a Library program "BackupProg"
    await b.evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
    await d.panel('programs');
    if (!(await exists('[data-testid="loadout-name"]'))) await b.evaluate(`document.querySelector('[data-testid="library"] .fold-head')?.click()`);
    await typeIn(b, '[data-testid="loadout-name"]', 'BackupProg');
    await d.click('[data-testid="loadout-save-new"]', 'save');
    await sleep(300);
    await menuTab('saves');
    await b.evaluate('window.__files = []');
    await d.click('[data-testid="export-everything"]', 'export everything');
    const backup = await lastFile();
    const path = resolve(outDir, 'backup.json');
    writeFileSync(path, backup);
    const bj = JSON.parse(backup);
    // current game: act2_start, different library
    await d.namedCheckpoint('act2_start');
    await d.clearModals();
    await d.speed(0);
    await b.evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
    await d.panel('programs');
    if (!(await exists('[data-testid="loadout-name"]'))) await b.evaluate(`document.querySelector('[data-testid="library"] .fold-head')?.click()`);
    await typeIn(b, '[data-testid="loadout-name"]', 'CurrentProg');
    await d.click('[data-testid="loadout-save-new"]', 'save');
    await sleep(800);
    const before = { day: await text('#day'), lib: await view(b, 'v.library.map((l) => l.name)') };
    await b.evaluate(`(() => { const o = Storage.prototype.setItem; Storage.prototype.setItem = function (k, v) { if (k === 'hh.save' && !('careerId' in JSON.parse(v))) throw new DOMException('full', 'QuotaExceededError'); return o.call(this, k, v); }; })()`);
    await menuTab('saves');
    await b.evaluate('window.__stale = true');
    await d.click('[data-testid="import-everything"]', 'import');
    const { result } = await b.send('DOM.getDocument', {});
    const node = await b.send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
    await b.send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
    await sleep(500);
    await d.click('[data-testid="backup-replace"]', 'replace');
    for (const end = Date.now() + 30000; Date.now() < end; await sleep(150)) {
      const ok = await b.evaluate(`!window.__stale && !!document.querySelector('.nav-tile') && !!document.getElementById('day')`).catch(() => false);
      if (ok) break;
    }
    await sleep(1000);
    const after = {
      day: await text('#day'),
      paused: await b.evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`),
      notice: await text('#notice'),
      lib: await view(b, 'v.library.map((l) => l.name)'),
      reloadNotice: await b.evaluate(`sessionStorage.getItem('hh.reloadNotice')`),
      libStored: await b.evaluate(`localStorage.getItem('hh.library')`),
      overrideGone: await b.evaluate(`!/careerId/.test(Storage.prototype.setItem.toString())`),
    };
    const backupLib = JSON.stringify(bj.libraries?.programs ?? null);
    const libMatches = (s) => { try { return JSON.stringify(JSON.parse(s)) === JSON.stringify(JSON.parse(backupLib)); } catch { return false; } };
    after.libEqualsBackup = libMatches(after.libStored);
    await d.speed(1);
    await sleep(3000);
    await d.speed(0);
    after.libStillEquals = libMatches(await b.evaluate(`localStorage.getItem('hh.library')`));
    await menuTab('saves');
    after.saves = await b.evaluate(`[...document.querySelectorAll('[data-testid="saves"] [data-save-name]')].map((r) => r.dataset.saveName)`);
    after.autosaves = await b.evaluate(`document.querySelectorAll('[data-testid="autosaves"] [data-save]').length`);
    const want = "Loading a backup file failed (QuotaExceededError: full). The backup's saves, libraries and settings were restored; the game in play goes on, paused.";
    check('S1', after.day === before.day && after.paused === '0' && (after.notice ?? '').replace(/\s*×\s*$/, '').trim() === want && after.reloadNotice === null && after.libEqualsBackup && after.libStillEquals && after.lib.includes('BackupProg') && !after.lib.includes('CurrentProg'),
      { before, after: { ...after, libStored: (after.libStored ?? '').slice(0, 200) }, backupLibraryPrograms: backupLib.slice(0, 200) });
  }, { files: true });
}

// ---------------------------------------------------------------- S2 set-aside export with a gap
async function S2() {
  await session(1600, 900, async (b, d) => {
    await d.speed(1);
    await sleep(2500);
    await d.speed(0);
    const plant = async (withMiddle) => b.evaluate(`(async () => {
      const raw = JSON.parse(localStorage.getItem('hh.save'));
      const db = await new Promise((r, j) => { const q = indexedDB.open('helium-hustle'); q.onsuccess = () => r(q.result); q.onerror = () => j(q.error); });
      const mk = (n, f) => JSON.stringify(Array.from({ length: n }, (_, i) => ({ tick: f + i, action: { type: 'cheat', cheat: { kind: 'grant', resource: 'insight', amount: '1' } } })));
      const t = db.transaction(['actions'], 'readwrite');
      t.objectStore('actions').put(mk(1000, 0), 'gplanted#0000000000');
      ${withMiddle ? "t.objectStore('actions').put(mk(1000, 1000), 'gplanted#0000001000');" : "t.objectStore('actions').delete('gplanted#0000001000');"}
      t.objectStore('actions').put(mk(500, 2000), 'gplanted#0000002000');
      await new Promise((r) => (t.oncomplete = r));
      localStorage.setItem('hh.save.aside', JSON.stringify([{ at: 1, why: 'planted', raw: JSON.stringify({ ...raw, actions: undefined, actionsKey: 'gplanted', actionsStored: 2500, actionsTail: [{ tick: 9999, action: { type: 'cheat', cheat: { kind: 'grant', resource: 'insight', amount: '2' } } }] }) }]));
      db.close();
      return Object.keys(raw).join(' ');
    })()`);
    const keysInDb = () => b.evaluate(`(async () => { const db = await new Promise((r) => { const q = indexedDB.open('helium-hustle'); q.onsuccess = () => r(q.result); }); const ks = await new Promise((r) => { const q = db.transaction(['actions']).objectStore('actions').getAllKeys(); q.onsuccess = () => r(q.result); }); db.close(); return ks.filter((k) => String(k).startsWith('gplanted')); })()`);
    const exportOnce = async () => {
      await d.load();
      await d.clearModals();
      await d.speed(1);
      await sleep(3000);
      await d.speed(0);
      const kept = await keysInDb();
      await d.menuTab('settings');
      await b.evaluate('window.__downloads = []');
      await d.click('[data-testid="aside-saves"] [data-testid="aside-export"]', 'aside export');
      await d.waitFor('window.__downloads.length > 0', 'the download', 10000);
      await sleep(300);
      const dl = await b.evaluate('window.__downloads[0]');
      const j = JSON.parse(dl.text);
      return {
        keptAfterSweep: kept,
        name: dl.name,
        actions: j.actions?.length,
        firstLast: j.actions ? [j.actions[999]?.tick, j.actions[1000]?.tick, j.actions.at(-1)?.tick] : null,
        missing: j.actionsMissing ?? null,
        leftover: ['actionsKey', 'actionsStored', 'actionsTail'].filter((k) => k in j),
        note: await d.text('[data-testid="aside-export-note"]'),
        keptAfterExport: await keysInDb(),
      };
    };
    const rawKeys = await plant(false);
    const gap = await exportOnce();
    const wantNote = 'Exported without stored actions 1000–1999 (of 2500, counted from 0): they are missing from IndexedDB.';
    await plant(true);
    const full = await exportOnce();
    check('S2', gap.name === 'helium-hustle-save-1-partial.json' && gap.actions === 1501 && JSON.stringify(gap.missing) === '[[1000,2000]]' && gap.leftover.length === 0 && (gap.note ?? '').trim() === wantNote && gap.keptAfterSweep.length === 2 && gap.keptAfterExport.length === 2
      && full.name === 'helium-hustle-save-1.json' && full.actions === 2501 && full.note === null,
      { rawKeys, gap, full });
  }, { files: true });
}

const sections = { H1, B1, K1, A1, R1T1D1, L, S1, S2 };
for (const [name, fn] of Object.entries(sections)) {
  if (!want.some((w) => name === w || name.includes(w))) continue;
  say('=== section', name);
  const t0 = Date.now();
  try { await fn(); } catch (e) { say('ERR', name, String(e?.stack ?? e)); }
  say('=== done', name, Math.round((Date.now() - t0) / 1000), 's');
}
check('E1', allErrors.length === 0, allErrors.length ? allErrors.slice(0, 20) : 'no console errors or uncaught exceptions collected');
writeFileSync(resolve(outDir, `result-${want.join('_')}.json`), JSON.stringify(results, null, 1));
say('ALL DONE');
