// QA checker: drives the game in headless Edge or Chrome over the DevTools protocol (no
// packages) across several seeds and window widths, the way a player would (a fresh game
// at speed, buying, programs, launches, every panel, retirement, the run summary, run 2,
// a reload), captures a screenshot only at meaningful moments (a panel, a story text,
// the run summary, a new quest), and checks each of them:
//   overflow   text clipped by its box with no tooltip holding it (an ellipsis even 1 px over), text past its button or
//              cell, off the right edge or cut off by a clipping column, table cells
//              touching, a word broken across lines, a swatch alone on its line (its label
//              below), a card body shorter than its picture, the page wider than the window
//   hidden     a visible button or input whose center is covered by something else, card
//              text under its picture, the story banner or notice covered
//   text       placeholder or broken text on screen (undefined, NaN, [object ...], {x}), a
//              forced retirement's summary dated unlike the status bar behind it,
//              more than one program line framed, a frame on a program with no processor
//   contrast   text against its solid background under 4.5:1 (3:1 large)
//   text       (also) a program-grammar form the Programs view's Text mode reads red, a block view not
//              holding every applied line, text not reading back as written
//   input      (also) a project rate step the engine refused, a held + from 0 that stopped
//              early or stepped on after release, an Events popup that didn't hold the
//              clock or whose OK's double-click reached under it, an autopilot quest step that
//              never finished or left the quest where it was; the live autoplayer (after run
//              2's play log) refusing an option, playing no day at 10x, a jump with it on
//              short of its days, Off saving no checkpoint or one not listed loadable, a
//              checkpoint loading to another day; the saved debug checkpoints (first pass):
//              one loading off its index row's quest, run or day, unpaused, marked stale or
//              under an earlier quest's popup or a scene; Set current quest's scout letting
//              a speed or Autoplay On through, or Stop during it unsaid
//   text       (also) scenario speculator_crowd played to its first burst: the burst line,
//              the card's count against the tracker, each pool's figure (never "0" above
//              0) on the card against Launch Pads' Markets
//   assets     an image that failed to load; a building card picture missing, not 96 px (76 on a narrow card) or
//              never shown; text in a bundled font at a weight or style it doesn't ship
//   console    any page error or console.error, a failed replay check, a play log that
//              `hh-sim playlog` doesn't reproduce
//   input      a click that took longer than INPUT_MS to show on screen, a probe's wrong
//              count (click-to-buy, the program frame), a double-click on Continue reaching
//              a card; a story modal turning two pages on a double-click or a held Enter,
//              not holding the clock against space and 3, its button without the keyboard,
//              Esc closing a view behind it, or coming over a day after its quest completed
//   frame      a frame gap over FRAME_MS while the page is visible (the won't-fix ones, a
//              debug scenario's start, the ending, the first panel after Story and opening
//              or closing the Cortex, print
//              tagged `known` and don't count toward the exit code)
//   memory     JS heap growth over a pass past HEAP_GROWTH_MB (before the autopilot's
//              Everything; past HEAP_ENDED_MB with its finished career), a save over 2 MB
//   ending     the pass never reached the ending (it stopped, or the autopilot fell short):
//              its summary line says NEVER REACHED THE ENDING, report.json `ended: false`;
//              while the autopilot's fleets don't beat the arrival (232), the end is 2.11 Silenced,
//              where the autopilot is stopped (`ended: "wall"`)
// It writes `<out>/report.json`, one PNG per moment in `<out>/<seed>-<width>-<theme>/`, and
// `<out>/contact-<seed>-<width>-<theme>.png` (a contact sheet of that pass). Exits 1 on any
// counted finding.
//   HH_URL     the page, required: a `vite preview` of a static build (TESTING.md)
//   HH_SEEDS   comma-separated seeds (default 11,12,13)
//   HH_WIDTHS  comma-separated window widths (default 1280,1920): one career per seed, played
//              at one width (cycling over seeds), every moment also audited and shot at the
//              others in the same theme (the theme alternates over seeds and widths)
//   HH_HEIGHT  the window height (default 900)
//   HH_THEMES  themes, alternated over seeds and widths (default light,dark)
//   HH_QA_OUT  output folder (default ../out/qa, wiped first)
//   HH_RUN2    days of run 2 to play (default 150)
//   HH_SPEED   run 1's speed (default 10, Act 1's fastest; 3 for a real-speed pass)
//   HH_SIM     the hh-sim that replays the play log (default target/release/hh-sim)
//   HH_BROWSER a browser off the usual paths
//   HH_ACT2    only: each pass plays only the Act 2 phase (TESTING.md)
//   HH_PACE    <seconds>: instead, a first visit left at 1x that long (story pages turned every 10 s), a shot every 15 s
//              (`<out>/pace/`)
//   HH_AUTOPLAY with HH_LONG, skilled|medium|casual: the live autoplayer plays that career (cheats
//              on), switched Off (a checkpoint) and On every 3 minutes; logs checkpoint storage too
//   HH_LONG    <minutes>: instead, one career that long at 10x (Act 1's fastest), logging heap, DOM size,
//              save size and the worst frame each minute (`<out>/long/`)
// The DevTools harness (launch, waitFor, load, panel...) is scripts/cdp.mjs.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { READY, driver, launch as launchBrowser, pageUrl, q, shortCommand, sleep } from './cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('qa');
const seeds = (process.env.HH_SEEDS ?? '11,12,13').split(',').map((s) => s.trim()).filter(Boolean);
const widths = (process.env.HH_WIDTHS ?? '1280,1920').split(',').map(Number).filter(Boolean);
const outDir = resolve(process.env.HH_QA_OUT ?? resolve(here, '../../out/qa'));
const RUN2_DAYS = Number(process.env.HH_RUN2 ?? 150);
const themes = (process.env.HH_THEMES ?? 'light,dark').split(',').map((s) => s.trim()).filter(Boolean);
const artIds = readdirSync(resolve(here, '../src/assets/buildings')).filter((f) => f.endsWith('.webp')).map((f) => f.slice(0, -5));
/** Cards with no picture drawn yet (placeholder art, not a finding): content buildings with
 * no WebP, and the debug Cheat Fountain. A card whose picture exists but isn't shown still is. */
const NO_ART = [
  'cheat_building',
  ...JSON.parse(readFileSync(resolve(here, '../../content/buildings.json'), 'utf-8')).map((b) => b.id).filter((id) => !artIds.includes(id)),
];
/** Act 1's fastest speed: 50x and 200x wait for Accelerated Scheduling (docs/rulings/game.md,
 * *Speed*), which only scenario everything's career holds. */
const FAST = 10;
/** HH_LONG's player: '' (Sell Cloud Compute in a program) or the live autoplayer's Player
 * (HH_AUTOPLAY=skilled|medium|casual: cheats on, Off and On again every 3 minutes). */
const AUTOPLAY = process.env.HH_AUTOPLAY ?? '';
/** Nav tiles that open a takeover (`[data-takeover]`), not a `data-panel`. */
const TAKEOVER_TILES = ['programs', 'timeline_view', 'earth_lab', 'space'];
/** HH_ACT2=only: each pass plays only the Act 2 phase (227). */
const ACT2_ONLY = process.env.HH_ACT2 === 'only';
/** Run 1's speed: 10x by default; 3 plays it as a person would (about 3 minutes to a shipment). */
const RUN1_SPEED = Number(process.env.HH_SPEED ?? FAST);
/** The quests while Programming is not yet on sale (it goes on sale as 1.5 Friends in High Places starts). */
const BEFORE_PROGRAMMING = ['qpower_boot_sequence', 'qfirst_shipment', 'qfull_load', 'qtrade'];
/** Pad `i`'s cargo pick: Helium-3 when its picker offers it, else the first good offered
 * (Titanium while 1.2 First Shipment allows only that). An expression to evaluate. */
const padGood = (i) =>
  `(() => { const o = [...document.querySelectorAll('.card.pad[data-pad="${i}"] select option')].map((x) => x.value).filter(Boolean); return o.includes('he3') ? 'he3' : o[0] ?? ''; })()`;
/** The content the checks read: the main quests' ids (category `story`). */
const content = {
  quests: new Set(JSON.parse(readFileSync(resolve(here, '../../content/events.json'), 'utf-8')).filter((e) => e.category === 'story').map((e) => e.id)),
};
const INPUT_MS = 300;
const FRAME_MS = 250;
const HEAP_GROWTH_MB = 40;
/** The heap with a finished career in the page (the autopilot's Everything: ~28,000 days,
 * the calendar and its timelines), from the pass's start. */
const HEAP_ENDED_MB = 80;
const HEIGHT = Number(process.env.HH_HEIGHT ?? 900);
/** A program in every form the text grammar writes (program_text::to_text's canonical
 * text, so it must read back unchanged): every verb, every reading, % and amounts, and/or. */
const GRAMMAR = [
  '# every form the grammar writes',
  'sell cloud compute',
  '2x buy ice',
  'build solar panel',
  'build data center up to 5',
  'buy land',
  'if credits > 100',
  '  buy regolith',
  'if helium-3 < 50% and free processors > 0',
  '  load pads all',
  'if energy per day < -5 or days since a purchase > 30',
  '  launch pads helium-3',
  'if free land > 1 or idle pads > 0',
  '  pause smelter',
  'set pads helium-3 up to 2',
  'pause smelter 1',
  'resume smelter all',
  'research process telemetry',
  // Program slots read back as letters (129; a number is still read).
  'assign processors program B all',
  'fund foundation grant 100',
  'load qa program into program B',
  '#',
  'idle',
].join('\n');

rmSync(outDir, { recursive: true, force: true });
mkdirSync(outDir, { recursive: true });

/** A headless browser with one page at `width` x HEIGHT, its failed loads collected too. */
const launch = (width) =>
  launchBrowser({ width, height: HEIGHT, emulate: true, log: true, portBase: 9800, profileRoot: resolve(here, '../../out/qa-profile'), args: ['--enable-precise-memory-info'] });

// ---- the checks, run in the page at each moment ------------------------------------

const AUDIT = `(() => {
  const out = [];
  const W = innerWidth, H = innerHeight;
  const label = (el) => {
    const id = el.id ? '#' + el.id : '';
    const t = el.dataset?.testid ? '[' + el.dataset.testid + ']' : '';
    const cls = typeof el.className === 'string' && el.className ? '.' + el.className.split(' ').filter(Boolean).join('.') : '';
    return el.tagName.toLowerCase() + id + t + cls + ' "' + (el.textContent || el.value || '').trim().slice(0, 40) + '"';
  };
  const shown = (el) => {
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) return false;
    const cs = getComputedStyle(el);
    return cs.visibility !== 'hidden' && cs.display !== 'none';
  };
  if (document.documentElement.scrollWidth > W + 1) out.push({ kind: 'overflow', what: 'page wider than the window: ' + document.documentElement.scrollWidth + ' > ' + W });
  // The page itself never scrolls: something under the app (the boot line, 082) shows below it.
  if (scrollY > 0 || document.getElementById('boot')) out.push({ kind: 'overflow', what: 'the page itself scrolled (' + Math.round(scrollY) + ' px) or kept its boot line' });
  for (const el of document.querySelectorAll('body *')) {
    if (!shown(el) || el.closest('svg')) continue;
    const cs = getComputedStyle(el);
    const hasText = [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
    // Text clipped by its own box (overflow hidden, or an ellipsis).
    // An ellipsis is fine where a tooltip (on it or a parent) carries the whole text.
    const tooltip = el.closest('[title]')?.getAttribute('title') ?? '';
    // Its text as shown: an icon's <title> (a chip's "Credits") is no clipped text.
    const whole = [...el.querySelectorAll('svg')].reduce((t, s) => t.replace(s.textContent, ''), el.textContent || '').trim();
    // An ellipsis drawn shows a cut even one pixel over (134: "Year 1, day 2…" at 101 > 100).
    const slack = cs.textOverflow === 'ellipsis' ? 0 : 1;
    if (hasText && (cs.overflowX !== 'visible' || cs.textOverflow === 'ellipsis') && el.scrollWidth > el.clientWidth + slack &&cs.overflowX !== 'auto' && cs.overflowX !== 'scroll' && !(whole && tooltip.includes(whole)))
      out.push({ kind: 'overflow', what: 'text clipped: ' + label(el) + ' (' + el.scrollWidth + ' > ' + el.clientWidth + ')' });
    // Text spilling past a fixed-size box (buttons, bars, cells, tiles).
    if (hasText && /^(BUTTON|TD|TH|SPAN|DIV|LABEL|STRONG|P|LI|H\\d)$/.test(el.tagName)) {
      const parent = el.parentElement;
      const r = el.getBoundingClientRect();
      if (el.tagName === 'BUTTON' && el.scrollWidth > el.clientWidth + 2) out.push({ kind: 'overflow', what: 'button text wider than the button: ' + label(el) });
      if (r.right > W + 1 && !el.closest('.modal')) out.push({ kind: 'overflow', what: 'off the right edge: ' + label(el) + ' right ' + Math.round(r.right) });
      if (parent && /^(BUTTON|TD)$/.test(parent.tagName)) {
        const p = parent.getBoundingClientRect();
        // A zero-size anchor (Earth Tech's node buttons, 179) hangs its label on purpose.
        if (p.width > 0 && (r.right > p.right + 2 || r.left < p.left - 2)) out.push({ kind: 'overflow', what: 'text past its ' + parent.tagName.toLowerCase() + ': ' + label(el) });
      }
    }
  }
  // Text cut off by a clipping ancestor (a column with overflow-x hidden), not its own box.
  for (const el of document.querySelectorAll('body *')) {
    if (!shown(el) || el.closest('svg')) continue;
    if (![...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue;
    const r = el.getBoundingClientRect();
    for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
      const o = getComputedStyle(p).overflowX;
      if (o !== 'hidden' && o !== 'clip') continue;
      const pr = p.getBoundingClientRect();
      const inner = pr.left + p.clientLeft + p.clientWidth;
      if (r.right > inner + 1 || r.left < pr.left - 1) out.push({ kind: 'overflow', what: 'text cut off by ' + label(p).slice(0, 30) + ': ' + label(el) + ' right ' + Math.round(r.right) + ' > ' + Math.round(inner) });
      break;
    }
    // A bar's figures wrapped onto a second line its bar hides ("285 /" for "285 / 1,000"; 082).
    const lines = (e) => { const g = document.createRange(); g.selectNodeContents(e); return new Set([...g.getClientRects()].map((x) => Math.round(x.top))).size; };
    if (el.classList.contains('bar-label') && lines(el) > 1)
      out.push({ kind: 'overflow', what: 'bar figures wrapped, the bar showing one line: ' + label(el) });
  }
  // Table cells whose texts touch ("43.6 / 50−0.2/day"): under 3 px between them.
  const extent = (el) => {
    const range = document.createRange();
    range.selectNodeContents(el);
    const rs = [...range.getClientRects()].filter((x) => x.width > 0);
    return rs.length ? { left: Math.min(...rs.map((x) => x.left)), right: Math.max(...rs.map((x) => x.right)), top: Math.min(...rs.map((x) => x.top)), bottom: Math.max(...rs.map((x) => x.bottom)) } : null;
  };
  for (const tr of document.querySelectorAll('tr')) {
    if (!shown(tr)) continue;
    const cells = [...tr.children].filter((c) => c.textContent.trim()).map((c) => [c, extent(c)]).filter(([, e]) => e);
    for (let i = 1; i < cells.length; i++) {
      const [a, ea] = cells[i - 1], [b, eb] = cells[i];
      if (eb.left - ea.right < 3 && eb.top < ea.bottom && eb.bottom > ea.top) out.push({ kind: 'overflow', what: 'table cells touch: ' + label(a) + ' | ' + label(b) });
    }
  }
  // A color swatch left alone on a line, its label wrapped under it.
  for (const sq of document.querySelectorAll('.sq')) {
    // A nav tile stacks its icon over its name by design.
    if (!shown(sq) || getComputedStyle(sq.parentElement).flexDirection === 'column') continue;
    let n = sq.nextSibling;
    while (n && n.nodeType === 3 && !n.textContent.trim()) n = n.nextSibling;
    if (!n) n = sq.parentElement?.nextSibling;
    while (n && n.nodeType === 3 && !n.textContent.trim()) n = n.nextSibling;
    if (!n) continue;
    const range = document.createRange();
    range.selectNodeContents(n.nodeType === 3 ? n.parentNode : n);
    if (n.nodeType === 3) { range.setStart(n, n.textContent.search(/\\S/)); range.setEnd(n, n.textContent.search(/\\S/) + 1); }
    const first = [...range.getClientRects()].find((x) => x.width > 0);
    const s = sq.getBoundingClientRect();
    if (first && first.top > s.bottom + 1) out.push({ kind: 'overflow', what: 'swatch alone on its line, its label below: ' + label(sq.parentElement) });
  }
  // A word broken across lines in a control or heading ("Command|s").
  for (const el of document.querySelectorAll('button, button *, h1, h2, h3, th, td, label')) {
    if (!shown(el)) continue;
    for (const n of el.childNodes) {
      if (n.nodeType !== 3) continue;
      // A hyphen is a break of its own ("Meta-|Controller" reads fine): the parts between.
      const re = /[^\\s-]{4,}/g;
      for (let m; (m = re.exec(n.textContent)); ) {
        const range = document.createRange();
        range.setStart(n, m.index);
        range.setEnd(n, m.index + m[0].length);
        const tops = new Set([...range.getClientRects()].filter((x) => x.width > 0).map((x) => Math.round(x.top)));
        if (tops.size > 1) out.push({ kind: 'overflow', what: 'word broken across lines: "' + m[0] + '" in ' + label(el) });
      }
    }
  }
  // Hidden targets: a control whose center (inside the window) is covered.
  for (const el of document.querySelectorAll('button, input, select, .nav-tile')) {
    if (!shown(el)) continue;
    const r = el.getBoundingClientRect();
    const x = r.left + r.width / 2, y = r.top + r.height / 2;
    if (x < 0 || y < 0 || x >= W || y >= H) continue;
    // Scrolled out of its scrolling column: not a target until scrolled to.
    let clipped = false;
    for (let p = el.parentElement; p && !clipped; p = p.parentElement) {
      const o = getComputedStyle(p).overflowY;
      if (o !== 'auto' && o !== 'scroll' && o !== 'hidden') continue;
      const pr = p.getBoundingClientRect();
      // A center on the column's edge (within a pixel) is clipped too: the point
      // there belongs to what lies past the edge (091: the status bar under Options).
      clipped = y < pr.top || y >= pr.bottom - 1 || x < pr.left || x >= pr.right - 1;
    }
    if (clipped) continue;
    const top = document.elementFromPoint(x, y);
    // Under a modal or an act scene (172; it covers the page on purpose) nothing is a target.
    if (top && top !== el && !el.contains(top) && !top.contains(el) && !top.closest('.modal-back') && !document.querySelector('.modal-back, [data-testid="scene"]'))
      out.push({ kind: 'hidden', what: label(el) + ' covered by ' + label(top) });
  }
  // Text that is a placeholder or a broken value.
  const text = document.body.innerText;
  for (const m of text.matchAll(/\\b(undefined|NaN|null|Infinity|TODO|TBD|FIXME|lorem)\\b|\\[object \\w+\\]|\\{[a-z_]+\\}/g)) {
    const at = Math.max(0, m.index - 40);
    out.push({ kind: 'text', what: 'placeholder text "' + m[0] + '" in: ' + text.slice(at, m.index + 40).replace(/\\s+/g, ' ') });
  }
  for (const img of document.images) if (img.complete && img.naturalWidth === 0) out.push({ kind: 'assets', what: 'image failed: ' + img.src });
  // Contrast: each element's own text against the first solid background under it
  // (WCAG: 4.5:1, 3:1 for large text; disabled controls exempt; a gradient or picture
  // behind the text is not judged).
  const rgba = (s) => { const m = s.match(/rgba?\\(([^)]+)\\)/); if (!m) return null; const p = m[1].split(/[ ,/]+/).filter(Boolean).map(Number); return [p[0], p[1], p[2], p.length > 3 ? p[3] : 1]; };
  const lum = ([r, g, b]) => { const f = (c) => { c /= 255; return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
  const ratio = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  for (const el of document.querySelectorAll('body *')) {
    if (!shown(el) || el.closest('svg')) continue;
    if (![...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue;
    if (el.closest(':disabled')) continue;
    const cs = getComputedStyle(el);
    const fg = rgba(cs.color);
    if (!fg || fg[3] < 1 || Number(cs.opacity) < 1) continue;
    let bg = null;
    for (let p = el; p; p = p.parentElement) {
      const ps = getComputedStyle(p);
      if (ps.backgroundImage !== 'none') break;
      const c = rgba(ps.backgroundColor);
      if (c && c[3] >= 1) { bg = c; break; }
      if (c && c[3] > 0) break; // translucent: not judged
    }
    if (!bg) continue;
    const size = parseFloat(cs.fontSize), bold = Number(cs.fontWeight) >= 700;
    const need = size >= 24 || (bold && size >= 18.66) ? 3 : 4.5;
    const r = ratio(fg, bg);
    if (r < need - 0.05) out.push({ kind: 'contrast', what: document.documentElement.dataset.theme + ': ' + label(el) + ' ' + r.toFixed(2) + ':1 (' + cs.color + ' on ' + 'rgb(' + bg.slice(0, 3).join(',') + '))' });
  }
  // Fonts: text in a bundled family at a weight or style it doesn't ship (the browser
  // fakes it: a smeared bold, a slanted roman).
  const faces = new Set([...document.fonts].map((f) => f.family.replace(/["']/g, '') + '|' + f.weight + '|' + f.style));
  const families = new Set([...document.fonts].map((f) => f.family.replace(/["']/g, '')));
  const fakes = new Map();
  for (const el of document.querySelectorAll('body *')) {
    if (!shown(el) || el.closest('svg')) continue;
    if (![...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue;
    const cs = getComputedStyle(el);
    const fam = cs.fontFamily.split(',')[0].trim().replace(/["']/g, '');
    if (!families.has(fam)) continue;
    const key = fam + '|' + cs.fontWeight + '|' + cs.fontStyle;
    if (!faces.has(key) && !fakes.has(key)) fakes.set(key, label(el).replace(/ ".*$/, ''));
  }
  for (const [k, where] of fakes) out.push({ kind: 'assets', what: 'font not bundled, faked by the browser: ' + k.replace(/\\|/g, ' ') + ' at ' + where });
  // Building cards: every card's picture loaded and drawn at 96 px, and the card's body
  // at least as tall as the picture (a short card grows to it, the text never under it).
  for (const c of document.querySelectorAll('.card.building')) {
    if (!shown(c)) continue;
    const img = c.querySelector('img.card-art');
    if (!img) {
      if (!${JSON.stringify(NO_ART)}.includes(c.dataset.id)) out.push({ kind: 'assets', what: 'building card with no picture: ' + c.dataset.id });
      continue;
    }
    const r = img.getBoundingClientRect();
    // 96 px, or 76 on a card whose content box is 280 px wide or less (151's narrow card;
    // style.css's container query reads the content box).
    const cs = getComputedStyle(c);
    const inner = c.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    const px = inner <= 280 ? 76 : 96;
    if (img.complete && (Math.round(r.width) !== px || Math.round(r.height) !== px)) out.push({ kind: 'assets', what: 'card picture not ' + px + ' px: ' + c.dataset.id + ' ' + r.width + 'x' + r.height });
    const body = c.querySelector('.card-body')?.getBoundingClientRect();
    if (body && body.height < 95.5) out.push({ kind: 'overflow', what: 'card body shorter than its picture: ' + c.dataset.id + ' ' + body.height });
    for (const t of c.querySelectorAll('.card-text, .card-actions')) {
      const tr = t.getBoundingClientRect();
      if (tr.left < r.right - 1 && tr.right > r.left + 1 && tr.top < r.bottom - 1 && tr.bottom > r.top + 1 && !t.contains(img)) out.push({ kind: 'hidden', what: 'card text under its picture: ' + c.dataset.id + ' ' + t.className });
    }
  }
  // A marker dot drawn over its tile's name.
  for (const d of document.querySelectorAll('.nav-tile .dot')) {
    const name = d.parentElement.querySelector(':scope > span:not(.dot)');
    if (!shown(d) || !name) continue;
    const a = d.getBoundingClientRect();
    const range = document.createRange();
    range.selectNodeContents(name);
    for (const r of range.getClientRects()) if (r.width && a.left < r.right - 0.5 && a.right > r.left + 0.5 && a.top < r.bottom - 0.5 && a.bottom > r.top + 0.5) { out.push({ kind: 'hidden', what: 'a dot over the tile name: ' + label(d.parentElement) }); break; }
  }
  // A signed number colored against its sign: a "−3" in green, a "+3" in red.
  for (const el of document.querySelectorAll('.pos, .neg')) {
    // Boredom rising is bad news: its rate reads red by design.
    if (!shown(el) || el.children.length || el.closest('[data-res="boredom"], [data-breakdown="boredom"]')) continue;
    const t = el.textContent.trim();
    if ((el.classList.contains('pos') && /^[−-]\\d/.test(t)) || (el.classList.contains('neg') && /^\\+\\d/.test(t)))
      out.push({ kind: 'text', what: 'number colored against its sign: ' + label(el) + ' (' + el.className + ')' });
  }
  // Short, yet reading enough: "needs 150, had 150"; a bar reading "2,000 / 2,000" on an
  // unfinished project or a pad not full.
  for (const n of document.querySelectorAll('.short-note')) {
    const m = n.textContent.match(/needs\\s*([\\d.,KMBT]+), had ([\\d.,KMBT]+)/);
    if (shown(n) && m && m[1] === m[2]) out.push({ kind: 'text', what: 'short but reads equal: ' + label(n) });
  }
  for (const bar of document.querySelectorAll('.card.project .bar, .card.pad .bar')) {
    const m = bar.querySelector('.bar-label')?.textContent.match(/^([\\d.,KMBT]+) \\/ ([\\d.,KMBT]+)$/);
    const fill = parseFloat(bar.querySelector('.fill')?.style.width ?? '0');
    if (shown(bar) && m && m[1] === m[2] && fill < 100) out.push({ kind: 'text', what: 'a bar reads full short of it: ' + label(bar.closest('.card')) });
  }
  // A breakdown row with nothing in any of its number cells.
  for (const tr of document.querySelectorAll('.breakdown-table tbody tr')) {
    if (shown(tr) && [...tr.querySelectorAll('td.num')].every((td) => !td.textContent.trim())) out.push({ kind: 'text', what: 'breakdown row with no numbers: ' + label(tr) });
  }
  // One quantity, two roundings: a card's "running at N%" against its tooltip's.
  for (const s of document.querySelectorAll('[data-card-status][title]')) {
    const a = s.textContent.match(/(<?\\d+)%/), b = s.getAttribute('title').match(/(<?\\d+)%/);
    if (a && b && a[1] !== b[1]) out.push({ kind: 'text', what: 'card status says ' + a[0] + ', its tooltip ' + b[0] + ': ' + label(s.closest('.card')) });
  }
  // Pads: the head's state against the engine's flags it is read from.
  for (const p of document.querySelectorAll('.card.pad')) {
    const st = p.dataset.padState, launch = p.querySelector('[data-testid^="launch-"]');
    if (st === 'ready' && launch?.disabled) out.push({ kind: 'text', what: 'pad reads Ready with Launch disabled: ' + label(p) });
    const bar = p.querySelector('.bar-label')?.textContent.match(/([\\d.,]+)\\s*\\/\\s*([\\d.,]+)/);
    if (st === 'loading' && bar && bar[1] === bar[2]) out.push({ kind: 'text', what: 'a full pad reads loading: ' + label(p) });
  }
  // Unread counts: a section's badge against the items it marks unread.
  for (const sec of document.querySelectorAll('section[data-unread]')) {
    const n = Number(sec.dataset.unread), badge = sec.querySelector('.fold-head .unread');
    if (n > 0 && !badge) out.push({ kind: 'text', what: 'unread count ' + n + ' with no badge: ' + sec.dataset.testid });
    if (badge && Number(badge.textContent) !== n) out.push({ kind: 'text', what: 'unread badge ' + badge.textContent + ' but ' + n + ' unread: ' + sec.dataset.testid });
    const marked = sec.querySelectorAll('.is-unread').length;
    if (sec.querySelector('.fold-body') && marked > n) out.push({ kind: 'text', what: marked + ' items marked unread but the count is ' + n + ': ' + sec.dataset.testid });
  }
  // The main quest has its own slot, and it shows whenever there is a quest.
  if (document.querySelector('[data-testid="quest"]') && !document.querySelector('[data-testid="quest-pin"] [data-testid="quest"]')) out.push({ kind: 'text', what: 'the main quest drawn outside its slot' });
  // The program panel: at most one line framed as the current one.
  // (Shown ones: the right column's stay mounted, hidden, under the Programs view.)
  if ([...document.querySelectorAll('.lines li.current')].filter(shown).length > 1) out.push({ kind: 'text', what: 'more than one program line framed as current' });
  if (/^\\D*0 assigned/.test(document.querySelector('.prog-procs span')?.textContent ?? '') && document.querySelector('.lines li.current')) out.push({ kind: 'text', what: 'a program with no processor frames a line as the one it runs next' });
  // The notice sits over the sky: its text is not covered by the art.
  for (const el of document.querySelectorAll('#notice')) {
    const r = el.getBoundingClientRect();
    for (const [x, y] of [[r.left + 20, r.top + 12], [r.right - 20, r.top + 12], [r.right - 20, r.bottom - 12]]) {
      if (y < 0 || y > H) continue;
      const top = document.elementFromPoint(x, y);
      if (top && !el.contains(top) && !document.querySelector('.modal-back, [data-testid="scene"]')) out.push({ kind: 'hidden', what: label(el) + ' covered at ' + Math.round(x) + ',' + Math.round(y) + ' by ' + label(top) });
    }
  }
  return out;
})()`;

/** Frame gaps: a rAF loop that keeps the worst gap since the last read (visible page only). */
const FRAMES = `(() => {
  if (window.__qaFrames) return;
  window.__qaFrames = { worst: 0, last: performance.now() };
  const f = (t) => {
    const g = window.__qaFrames;
    if (document.visibilityState === 'visible') g.worst = Math.max(g.worst, t - g.last);
    g.last = t;
    requestAnimationFrame(f);
  };
  requestAnimationFrame(f);
})()`;

// ---- one pass: a seed's career, played at one width, captured at every width ---------

const report = { url, seeds, widths, themes, passes: [] };
let failures = 0;
/** A pass's start, for the elapsed times in its progress lines. */
let passStarted = Date.now();
const elapsed = () => {
  const s = Math.round((Date.now() - passStarted) / 1000);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
};

/** One pass per seed (126: a career per seed, not per seed and width, halved the run). The
 * career plays at `width` in `theme`; every moment is also audited and shot at each of the
 * `others` widths, in the same theme. */
async function pass(seed, width, theme, others = []) {
  const tag = `${seed}-${width}-${theme}`;
  const dir = resolve(outDir, tag);
  mkdirSync(dir, { recursive: true });
  passStarted = Date.now();
  /** A progress line: the pass's elapsed time (m:ss) at the start of a phase. */
  const phase = (what) => console.log(`  ${tag} ${elapsed()} ${what}`);
  const b = await launch(width);
  const { evaluate, send } = b;
  const findings = [];
  const shots = [];
  const views = others.map((w) => ({ width: w, theme, shots: [] }));
  for (const v of views) {
    v.tag = `${seed}-${v.width}-${v.theme}`;
    v.dir = resolve(outDir, v.tag);
    mkdirSync(v.dir, { recursive: true });
  }
  const heap = [];
  const seenFindings = new Set();
  const artSeen = new Set();
  let moment = 0;
  /** Heap samples before the autopilot's Everything (all of them until it runs). */
  let heapBeforeEnd = Infinity;
  /** The pass reached the ending (the debug autopilot's Everything showed it). */
  let ended = false;
  /** Clicks and times how long the screen takes to change (a render after the click). */
  const timedClick = async (sel, what = sel) => {
    const ms = await evaluate(`new Promise((done) => {
      const b = document.querySelector(${q(sel)});
      if (!b) return done(-1);
      // Already selected: the click changes nothing, so there is nothing to time.
      if (b.classList.contains('active') || b.getAttribute('aria-selected') === 'true' || b.getAttribute('aria-pressed') === 'true') {
        b.click();
        return done(0);
      }
      const t0 = performance.now();
      const mo = new MutationObserver(() => { mo.disconnect(); done(performance.now() - t0); });
      // From the root: a theme pick changes only <html>'s data-theme.
      mo.observe(document.documentElement, { subtree: true, childList: true, characterData: true, attributes: true });
      b.click();
      // A story modal that came up since the last read refuses the click (a script's
      // click reaches under it): nothing to time.
      if (document.querySelector('[data-testid="story-modal"]') && !b.closest('[data-testid="story-modal"]')) { mo.disconnect(); return done(0); }
      setTimeout(() => { mo.disconnect(); done(0); }, 1000);
    })`);
    if (ms < 0) throw new Error(`nothing to click at ${sel}`);
    if (ms > INPUT_MS) note('input', `${what} took ${Math.round(ms)} ms to show`);
  };
  const page = driver(b, { url, poll: 80, readyMs: 30000, click: timedClick });
  const { waitFor, exists, day, run, click, setValue, speed } = page;
  /** A nav tile's screen: a panel, or the Programs view (a takeover since 071, which has
   * no `data-panel`: every pass stopped at its tile until 082). */
  /** A known won't-fix slow moment (docs/qa-findings.md's won't-fix rows), read at once:
   * the worst frame since the last reading, printed as a finding but not counted in the
   * exit code, then reset so the next capture sees only what follows. */
  const knownFrame = async (what) => {
    const worst = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0; return w; })()`);
    if (worst > FRAME_MS) note('frame', `a ${Math.round(worst)} ms frame gap at ${what}`, "won't fix");
  };
  let storySeen = false;
  const panel = async (id) => {
    if (storySeen === 'pending' && id !== 'story' && id !== 'programs') {
      storySeen = true;
      await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
      await page.panel(id);
      await sleep(200);
      return knownFrame('the first panel after Story');
    }
    if (id === 'story' && !storySeen) storySeen = 'pending';
    // A tile that opens a takeover, not a panel: Programs, Earth Tech (224), and with cheats
    // on the Timeline mock view (179; 204: qa waited for a `timeline_view` panel and its
    // pass stopped there).
    if (!TAKEOVER_TILES.includes(id)) return page.panel(id);
    if (!(await exists(`[data-takeover="${id}"]`))) await click(`.nav-tile[data-nav="${id}"]`, `open ${id}`);
    await waitFor(`!!document.querySelector('[data-takeover="${id}"]')`, `the ${id} view`, 3000);
  };
  const load = async () => {
    await page.load();
    await evaluate(FRAMES);
  };
  const note = (kind, what, known) => {
    const key = `${kind}:${what.replace(/\d+(\.\d+)?/g, '#')}`;
    if (seenFindings.has(key)) return;
    seenFindings.add(key);
    findings.push({ kind, what, moment, day: lastDay, ...(known ? { known } : {}) });
  };
  let lastDay = 0;
  /** A meaningful moment: audit the screen and keep a screenshot. */
  const capture = async (name) => {
    const t0 = Date.now();
    moment++;
    lastDay = await day().catch(() => lastDay);
    for (const f of await evaluate(AUDIT)) note(f.kind, f.what);
    // A Recent Activity line ending in a content id (165: "swarm_overloaded", Earth techs).
    for (const t of await evaluate(`[...document.querySelectorAll('[data-testid="events-activity"] li')].map((li) => li.textContent.trim()).filter((t) => /:\\s*[a-z0-9]+(_[a-z0-9]+)+$/.test(t))`)) note('text', `a raw id in Recent Activity: "${t}"`);
    for (const id of await evaluate(`[...document.querySelectorAll('.card.building img.card-art')].filter((i) => i.complete && i.naturalWidth === 192).map((i) => i.closest('.card').dataset.id)`)) artSeen.add(id);
    const worst = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0; return w; })()`);
    if (worst > FRAME_MS) note('frame', `a ${Math.round(worst)} ms frame gap before "${name}"`);
    while (b.errors.length) note('console', b.errors.shift());
    const h = await send('Runtime.getHeapUsage');
    heap.push(h.result?.usedSize ?? 0);
    // optimizeForSpeed: a faster PNG encoder (126), still lossless.
    const r = await send('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true });
    const file = `${String(moment).padStart(3, '0')}-${name.replace(/[^\w-]+/g, '_')}.png`;
    writeFileSync(resolve(dir, file), Buffer.from(r.result.data, 'base64'));
    shots.push({ file, name, day: lastDay });
    captureMs += Date.now() - t0;
    const t1 = Date.now();
    for (const v of views) await captureAt(v, file, name);
    otherMs += Date.now() - t1;
  };
  /** Time spent in captures at the played width, and at the others (the pass line's). */
  let captureMs = 0;
  let otherMs = 0;
  /** Two frames painted (or 300 ms, for a page that paints none). */
  const frames2 = 'new Promise((r) => { requestAnimationFrame(() => requestAnimationFrame(r)); setTimeout(r, 300); })';
  /** The same moment at another width, in the theme on screen (a theme switched by hand
   * misses the colors the page sets from its theme listeners): the page's metrics switched,
   * audited and shot, then switched back. The resize's own frame gap is dropped; findings
   * name the width. */
  const captureAt = async (v, file, name) => {
    try {
      await send('Emulation.setDeviceMetricsOverride', { width: v.width, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
      await evaluate(frames2);
      for (const f of await evaluate(AUDIT)) note(f.kind, `at ${v.width}: ${f.what}`);
      for (const id of await evaluate(`[...document.querySelectorAll('.card.building img.card-art')].filter((i) => i.complete && i.naturalWidth === 192).map((i) => i.closest('.card').dataset.id)`)) artSeen.add(id);
      const r = await send('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true });
      writeFileSync(resolve(v.dir, file), Buffer.from(r.result.data, 'base64'));
      v.shots.push({ file, name, day: lastDay });
    } finally {
      await send('Emulation.setDeviceMetricsOverride', { width, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
      await evaluate(frames2);
      await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
    }
  };

  /** Real mouse input at a point (modifiers: 8 Shift), clickCount clicks in a row. */
  const mouse = async (x, y, { modifiers = 0, clicks = 1 } = {}) => {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, modifiers });
    for (let n = 1; n <= clicks; n++) {
      await send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', clickCount: n, modifiers });
      await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: n, modifiers });
    }
    await sleep(120);
  };
  const key = async (k, code, modifiers = 0) => {
    const text = k === 'Enter' ? '\r' : k;
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, modifiers, text, windowsVirtualKeyCode: k === 'Enter' ? 13 : k.charCodeAt(0) });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, modifiers, windowsVirtualKeyCode: k === 'Enter' ? 13 : k.charCodeAt(0) });
    await sleep(120);
  };
  /** Where an element is, scrolled into view: its center, or null. */
  const at = (sel) =>
    evaluate(`(() => { const e = document.querySelector(${q(sel)}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  const ownedOf = (id) => evaluate(`Number(document.querySelector('.card.building[data-id="${id}"]')?.dataset.owned ?? -1)`);
  const selection = () => evaluate('String(getSelection())');
  /** Click-to-buy with real input, paused: a click, a Shift-click, a double-click, a
   * click on a card's disabled control, Enter and space on a focused card. Each must buy
   * what it says and select no text; space must not also toggle the clock. */
  const cardProbe = async (when) => {
    await speed(0);
    // A run that just ended: its summary covers the cards until Continue.
    if (await exists('[data-testid="summary"]')) {
      await capture(`summary-before-cards-${when}`);
      await click('[data-testid="continue"]', 'continue');
      await speed(0);
    }
    await panel('buildings');
    // Past the 0.5 s in which cards ignore pointer clicks after a story's OK or Continue
    // (qa-findings #31): a probe right after a story would otherwise report a lost buy.
    await sleep(600);
    // Never the Cheat Fountain (debug, 1 credit): its boredom relief would keep the forced
    // retirement after the late phase from ever coming.
    const card = (sel) => evaluate(`[...document.querySelectorAll(${q(sel)})].find((c) => c.dataset.id !== 'cheat_building')?.dataset.id ?? null`);
    let id = await card('.card.building.can-buy');
    // Every card short of land only (late, rich in credits: 204, 227): buy land first, as a player would.
    if (!id && (await evaluate(`!document.querySelector('[data-testid="buy-land"]')?.disabled`))) {
      await click('[data-testid="buy-land"]', 'buy land');
      id = await card('.card.building.can-buy');
    }
    // Run 2 (research wiped) offers the Solar Panel and Data Center only, both short of
    // titanium or circuits a run doesn't start with (074): nothing to probe there.
    if (!id) return when === 'run2' ? undefined : note('input', `card probe (${when}): no affordable card`);
    const desc = `.card.building[data-id="${id}"] .card-text`;
    let n0 = await ownedOf(id);
    let p = await at(desc);
    await mouse(p.x, p.y);
    if ((await ownedOf(id)) !== n0 + 1) note('input', `card probe (${when}): a click on ${id} bought ${(await ownedOf(id)) - n0}`);
    // Space after a click on a card is the pause key, not a second buy.
    const n1 = await ownedOf(id);
    await key(' ', 'Space');
    const resumed = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`);
    if ((await ownedOf(id)) !== n1 || resumed === '0') note('input', `card probe (${when}): space after a click on ${id} bought ${(await ownedOf(id)) - n1} and left the speed at ${resumed}`);
    await speed(0);
    // The hover state, for the contrast audit.
    await capture(`cards-hover-${when}`);
    id = await card('.card.building.can-buy');
    if (id) {
      n0 = await ownedOf(id);
      p = await at(`.card.building[data-id="${id}"] .card-text`);
      await mouse(p.x, p.y, { modifiers: 8 });
      const got = (await ownedOf(id)) - n0;
      if (got < 1 || got > 10) note('input', `card probe (${when}): a Shift-click on ${id} bought ${got}`);
      if (await selection()) note('input', `card probe (${when}): a Shift-click on a card selected text "${(await selection()).slice(0, 40)}"`);
    }
    id = await card('.card.building.can-buy');
    if (id) {
      n0 = await ownedOf(id);
      p = await at(`.card.building[data-id="${id}"] h3`);
      await mouse(p.x, p.y, { clicks: 2 });
      const got = (await ownedOf(id)) - n0;
      if (got < 1 || got > 2) note('input', `card probe (${when}): a double-click on ${id} bought ${got}`);
      if (await selection()) note('input', `card probe (${when}): a double-click on a card selected text "${(await selection()).slice(0, 40)}"`);
    }
    // A disabled control on a green card: the card must not buy through it.
    id = await card('.card.building.can-buy');
    const dis = id && (await exists(`.card.building[data-id="${id}"] button:disabled`));
    if (dis) {
      n0 = await ownedOf(id);
      p = await at(`.card.building[data-id="${id}"] button:disabled`);
      await mouse(p.x, p.y);
      if ((await ownedOf(id)) !== n0) note('input', `card probe (${when}): a click on ${id}'s disabled control bought ${(await ownedOf(id)) - n0}`);
    }
    // Keyboard: Enter and space on the focused card buy one each; space leaves the clock.
    id = await card('.card.building.can-buy');
    if (id) {
      n0 = await ownedOf(id);
      await evaluate(`document.querySelector('.card.building[data-id="${id}"]').focus()`);
      await key('Enter', 'Enter');
      const afterEnter = await ownedOf(id);
      if (afterEnter !== n0 + 1) note('input', `card probe (${when}): Enter on ${id} bought ${afterEnter - n0}`);
      const now = await ownedOf(id);
      const buyable = await evaluate(`document.querySelector('.card.building[data-id="${id}"]').classList.contains('can-buy')`);
      await key(' ', 'Space');
      const paused = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`);
      if (paused !== '0') note('input', `card probe (${when}): space on a focused card also started the clock (speed ${paused})`);
      if (buyable && (await ownedOf(id)) !== now + 1) note('input', `card probe (${when}): space on ${id} bought ${(await ownedOf(id)) - now}`);
      await evaluate('document.activeElement?.blur()');
    }
    // A gray card says why, and the hint is readable.
    const gray = await card('.card.building.cannot-buy');
    if (gray) {
      n0 = await ownedOf(gray);
      p = await at(`.card.building[data-id="${gray}"] .card-text`);
      await mouse(p.x, p.y);
      const hint = await evaluate(`document.querySelector('.card.building[data-id="${gray}"] .buy-hint').textContent`);
      if ((await ownedOf(gray)) !== n0 || !hint) note('input', `card probe (${when}): gray ${gray}: bought ${(await ownedOf(gray)) - n0}, hint "${hint}"`);
      await capture(`cards-gray-hint-${when}`);
    }
    await evaluate('getSelection().removeAllRanges(); document.querySelector(".col-mid").scrollTop = 0');
  };
  /** The program panel at a speed: below 10x, one line framed (when processors run) and
   * nothing in a line moving as the frame walks; above, no frame and the span note. */
  const frameProbe = async (s, when) => {
    await speed(s);
    const boxes = [];
    let running = false;
    let tinted = 0;
    for (let i = 0; i < 8; i++) {
      await sleep(s >= 50 ? 150 : 400);
      const r = await evaluate(`(() => {
        const p = document.querySelector('.prog-procs span')?.textContent ?? '';
        const lines = [...document.querySelectorAll('.lines li')];
        return { running: !/^\\D*0 assigned/.test(p),
          n: lines.length, cur: lines.map((l, i) => l.classList.contains('current') ? i : -1).filter((i) => i >= 0),
          out: lines.filter((l) => /out-/.test(l.className)).length,
          span: !!document.querySelector('[data-testid="lines-span"]'),
          // Note rows shown (a line keeps its row once a note has shown): a first note
          // may grow its line once; any other move is a finding.
          notes: document.querySelectorAll('.lines .line-why').length,
          box: lines.map((l) => { const a = l.getBoundingClientRect(), b = l.querySelector('.line-name').getBoundingClientRect(); return [a.top, a.height, b.left, b.top].map(Math.round).join(','); }).join(';') };
      })()`);
      if (!r.n) return;
      boxes.push(`${r.notes}#${r.box}`);
      running = r.running;
      tinted = Math.max(tinted, r.out);
      if (s > 10) {
        if (r.cur.length) note('text', `program frame (${when}) at ${s}x: a line framed as current`);
        if (!r.span) note('text', `program lines (${when}) at ${s}x: no "days per redraw" note`);
      } else if (r.running && r.cur.length !== 1) note('text', `program frame (${when}) at ${s}x: ${r.cur.length} lines framed`);
    }
    // Which boxes (line top, height, name left, name top per line) it went through.
    // Moves among samples with the same note rows (a first note's row is allowed).
    const byNotes = new Map();
    for (const k of boxes) {
      const [n, box] = k.split('#');
      byNotes.set(n, (byNotes.get(n) ?? new Set()).add(box));
    }
    if ([...byNotes.values()].some((s) => s.size > 1)) note('overflow', `program lines (${when}) at ${s}x moved as the frame walked: ${[...new Set(boxes)].slice(0, 3).join(' | ')}; why: ${await evaluate(`[...document.querySelectorAll('.lines li')].map((l) => l.className + ' ' + (l.querySelector('[data-line-why]')?.textContent ?? '-')).join(' / ')`)}`);
    if (s > 10 && running && tinted === 0) note('text', `program lines (${when}) at ${s}x: no line tinted with what ran over the redraw`);
    await capture(`program-${s}x-${when}`);
    await speed(0);
  };

  /** Resources' breakdowns, paused: a click on each row opens its breakdown (one at a
   * time; Processors has none) and a second closes it; Stats lists the breakdowns. A shot
   * of Energy's and of the first with a shortfall (the engine test
   * `every_days_breakdown_adds_up_…` checks the numbers). */
  const breakdownProbe = async (when) => {
    await speed(0);
    const ids = await evaluate(`[...document.querySelectorAll('tr.res-row')].map((t) => t.dataset.res)`);
    let shotShort = false;
    for (const id of ids) {
      // Processors' row opens nothing, so there is no change to time.
      if (id === 'processors') await evaluate(`document.querySelector('tr.res-row[data-res="processors"]').click()`);
      else await click(`tr.res-row[data-res="${id}"]`, `resource row ${id}`);
      const r = await evaluate(`(() => {
        const open = [...document.querySelectorAll('tr.res-breakdown')].map((t) => t.dataset.resBreakdown);
        const b = document.querySelector('tr.res-breakdown .breakdown');
        return { open, rows: b ? b.querySelectorAll('tbody tr').length : 0, shorts: b ? b.querySelectorAll('[data-short]').length : 0,
          empty: !!document.querySelector('tr.res-breakdown .breakdown-empty') };
      })()`);
      if (id === 'processors') {
        if (r.open.includes('processors')) note('input', `breakdown (${when}): Processors opened a breakdown`);
        continue;
      }
      if (r.open.length !== 1 || r.open[0] !== id) note('input', `breakdown (${when}): a click on ${id} left open ${JSON.stringify(r.open)}`);
      if (id === 'energy' || (r.shorts && !shotShort)) {
        if (id !== 'energy') shotShort = true;
        await capture(`breakdown-${id}-${when}`);
      }
    }
    if (ids.length) {
      const last = ids.filter((x) => x !== 'processors').at(-1);
      if (last) {
        await click(`tr.res-row[data-res="${last}"]`, `resource row ${last} again`);
        if (await exists('tr.res-breakdown')) note('input', `breakdown (${when}): a second click on ${last} did not close it`);
      }
    }
    // Stats: one breakdown per resource the engine reports, with the average column.
    await panel('stats');
    const stats = await evaluate(`[...document.querySelectorAll('[data-panel="stats"] .breakdown')].map((b) => b.dataset.breakdown)`);
    if (!stats.length) note('text', `breakdown (${when}): Stats shows no resource breakdown`);
    await capture(`stats-breakdown-${when}`);
  };
  /** Launch Pads: a loaded pad switched to another good returns what its tooltip said to
   * the old good's stockpile (a cargo_lost line for the rest), and is empty after. */
  const padProbe = async (when) => {
    await speed(0);
    if (!(await exists('.nav-tile[data-nav="launch_pads"]'))) return;
    await panel('launch_pads');
    const p = await evaluate(`(() => {
      const c = [...document.querySelectorAll('.card.pad')].find((x) => Number(x.dataset.cargo) > 0);
      if (!c) return null;
      const sel = c.querySelector('select');
      const t = c.querySelector('label[title]')?.getAttribute('title') ?? '';
      const m = t.match(/returns ([\\d.,K]+) of the ([\\d.,K]+)/);
      // Another good, not No cargo ('').
      const other = [...sel.options].map((o) => o.value).find((g) => g !== '' && g !== sel.value);
      return { pad: Number(c.dataset.pad), good: sel.value, other, returns: m ? Number(m[1].replace(/,/g, '')) : null, cargo: Number(c.dataset.cargo) };
    })()`);
    // The scenario starts with its pads loading; a played run may have none loaded now.
    if (!p) return when === 'late_unlocks' ? note('input', `pad probe (${when}): no loaded pad to switch`) : undefined;
    if (p.returns === null) return note('text', `pad probe (${when}): a loaded pad's cargo has no switch tooltip`);
    const amt = (g) => evaluate(`Number(document.querySelector('tr[data-res="${g}"]')?.dataset.amount ?? 0)`);
    const lost = () => evaluate(`document.querySelectorAll('[data-testid="events-activity"] li[data-kind="cargo_lost"]').length`);
    const [a0, l0] = [await amt(p.good), await lost()];
    await capture(`pad-before-switch-${when}`);
    await setValue(`.card.pad[data-pad="${p.pad}"] select`, p.other);
    await sleep(200);
    const [a1, l1] = [await amt(p.good), await lost()];
    const cargo = Number(await evaluate(`document.querySelector('.card.pad[data-pad="${p.pad}"]').dataset.cargo`));
    if (Math.abs(a1 - a0 - p.returns) > 0.11) note('input', `pad probe (${when}): switching pad ${p.pad + 1} returned ${(a1 - a0).toFixed(2)} ${p.good}, its tooltip said ${p.returns}`);
    if (cargo !== 0) note('input', `pad probe (${when}): pad ${p.pad + 1} holds ${cargo} after switching`);
    if (p.returns < p.cargo - 0.01 && l1 !== l0 + 1) note('text', `pad probe (${when}): ${(p.cargo - p.returns).toFixed(2)} lost switching, but no cargo_lost line`);
    await capture(`pad-after-switch-${when}`);
    await setValue(`.card.pad[data-pad="${p.pad}"] select`, p.good);
  };

  /** Opens the Programs view from its nav tile in Text mode (the view remembers the mode). */
  const openText = async () => {
    await click('.nav-tile[data-nav="programs"]', 'open Programs');
    await waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
    if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text mode');
  };
  /** The takeover views (scenario everything): the Programs view's Text mode given a
   * program in every form the grammar writes (each line must read, or say why in its gutter
   * note), applied, the block view holding every line, the text reading back as written;
   * each audited and captured. */
  const takeoverProbe = async (when) => {
    const AREA = '[data-testid="text-editor-area"]';
    await speed(0);
    if (!(await exists('.nav-tile[data-nav="programs"]'))) {
      note('input', `${when}: no Programs nav tile`);
      return;
    }
    await openText();
    await waitFor(`!!document.querySelector(${q(AREA)})`, 'the text editor', 3000);
    await setValue(AREA, GRAMMAR);
    await sleep(400); // the debounced parse
    const lines = await evaluate(`(() => {
      const dots = [...document.querySelectorAll('.te-gutter [data-line-status]')];
      const notes = [...document.querySelectorAll('.te-notes .te-row')];
      return document.querySelector(${q(AREA)}).value.split('\\n').map((text, i) => ({ text, status: dots[i]?.dataset.lineStatus ?? '', note: notes[i]?.textContent ?? '' }));
    })()`);
    for (const l of lines) {
      if (l.status === 'red') note('text', `${when}: the text editor reads a written form as red: "${l.text.trim()}" (${l.note})`);
      else if (l.status === 'amber' && !l.note.trim()) note('text', `${when}: an amber line without its reason: "${l.text.trim()}"`);
    }
    await capture(`${when}-text-editor`);
    if (await evaluate(`!document.querySelector('[data-testid="text-editor-apply"]')?.disabled`)) await click('[data-testid="text-editor-apply"]', 'apply');
    await sleep(200);
    await click('[data-takeover-close="programs"]', 'close the Programs view');
    await sleep(200);
    const rows = await evaluate(`document.querySelectorAll('.lines li').length`);
    const written = GRAMMAR.split('\n').filter((l) => l.trim() !== '').length;
    if (rows !== written) note('text', `${when}: the block view shows ${rows} lines of the ${written} applied in the text editor`);
    await capture(`${when}-block-view`);
    await openText();
    await sleep(300);
    const back = (await evaluate(`document.querySelector(${q(AREA)}).value`)).trimEnd().split('\n');
    const want = GRAMMAR.trimEnd().split('\n');
    const differ = want.map((l, i) => [l, back[i] ?? '(none)']).filter(([a, b2]) => a !== b2);
    if (differ.length) note('text', `${when}: text doesn't read back as written: ${differ.slice(0, 3).map(([a, b2]) => `"${a}" -> "${b2}"`).join('; ')}`);
    await click('[data-takeover-close="programs"]', 'close the Programs view');
  };
  /** The Cortex (scenario cortex, its unlock done): opened by its left-column button and
   * closed with Esc (223), audited and captured. */
  const cortexProbe = async (when) => {
    if (!(await exists('[data-takeover-button="cortex"]'))) {
      note('input', `${when}: no Cortex button with the Cortex open`);
      return;
    }
    // Opening it takes one slow frame (a won't-fix row): read at once, not counted (090).
    await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
    await click('[data-takeover-button="cortex"]', 'open the Cortex');
    await sleep(400);
    await knownFrame('opening the Cortex');
    await capture(`${when}-cortex`);
    await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
    await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
    // Closing it takes one slow frame too (the whole page drawn back; 122 found it, earlier
    // counted in rich's known start): read at once, not counted, as the open.
    await sleep(300);
    if (await exists('[data-takeover="cortex"]')) note('input', `${when}: Esc doesn't close the Cortex`);
    await knownFrame('closing the Cortex');
    await capture(`${when}-cortex-closed`);
  };
  /** Projects' rate buttons: on every open project's rows, Max then − steps down to 0, each
   * click taken (a rate the engine refuses, like 0.6666669999999999, stays put). */
  const projectProbe = async (when) => {
    if (!(await exists('.nav-tile[data-nav="projects"]'))) return;
    await speed(0);
    await panel('projects');
    const rows = await evaluate(`[...document.querySelectorAll('.card.project[data-id] .proj-row')].map((r) => r.closest('.card').dataset.id + '|' + r.querySelector('.proj-res').textContent.trim())`);
    const rowSel = (i) => `(document.querySelectorAll('.card.project[data-id] .proj-row')[${i}])`;
    const rate = (i) => evaluate(`${rowSel(i)}?.querySelector('.proj-rate')?.textContent ?? ''`);
    const press = (i, label) => evaluate(`(() => { const b = [...${rowSel(i)}.querySelectorAll('button')].find((x) => x.textContent.trim() === ${q(label)}); if (!b || b.disabled) return false; b.click(); return true; })()`);
    // A real mouse held on the first row's + from 0 for 1.2 s keeps stepping (the first
    // step must not move the button from under the pointer: 122), and stops on release.
    if (rows.length && (await rate(0)).startsWith('0/')) {
      const at = await evaluate(`(() => { const b = [...${rowSel(0)}.querySelectorAll('button')].find((x) => x.textContent.trim() === '+'); b.scrollIntoView({ block: 'center' }); const r = b.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
      await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
      await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: at.x, y: at.y, button: 'left', buttons: 1, clickCount: 1 });
      await sleep(1200);
      await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: at.x, y: at.y, button: 'left', buttons: 0, clickCount: 1 });
      await sleep(150);
      const held = await rate(0);
      await sleep(500);
      const later = await rate(0);
      // The rate set: "12/day", or "0 / 12 per day" when the stock covers less.
      const n = Number((held.match(/([\d.]+)(?:\/day| per day)/) ?? ['', '0'])[1]);
      if (n < 3) note('input', `${when}: project ${rows[0]}: + held 1.2 s from 0 reached only "${held}" (the hold stopped)`);
      if (later !== held) note('input', `${when}: project ${rows[0]}: + kept stepping after release ("${held}" then "${later}")`);
      await capture(`${when}-project-held`);
    }
    for (let i = 0; i < rows.length; i++) {
      await press(i, 'Max');
      await sleep(120);
      for (let k = 0; k < 12; k++) {
        const before = await rate(i);
        if (!(await press(i, '−'))) break;
        await sleep(120);
        const after = await rate(i);
        if (after === before) {
          note('input', `${when}: project ${rows[i]}: − at ${before} wasn't taken (${(await evaluate(`document.getElementById('notice')?.textContent ?? ''`)).slice(0, 80)})`);
          break;
        }
      }
      while (await press(i, '−')) await sleep(60);
    }
  };
  /** The right column's popups (112) under a real mouse, over Options: an Events line
   * clicked opens one popup holding the clock; its OK double-clicked closes it and the
   * second click lands on nothing (122: it opened "Start a new career…"'s confirm). */
  const popupProbe = async (when) => {
    await speed(0);
    await panel('options');
    const at = (sel) => evaluate(`(() => { const e = document.querySelector(${q(sel)}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
    const line = await at('[data-event]');
    if (!line) return note('input', `popup probe (${when}): no Events line to click`);
    await speed(3);
    await mouse(line.x, line.y);
    if (!(await exists('[data-testid="story-modal"]'))) return note('input', `popup probe (${when}): an Events line's click opened no popup`);
    if ((await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) !== '0') note('input', `popup probe (${when}): an Events popup didn't hold the clock`);
    await capture(`popup-${when}`);
    await sleep(600);
    const ok = await at('[data-testid="story-next"]');
    await mouse(ok.x, ok.y, { clicks: 2 });
    await sleep(200);
    if (await exists('[data-testid="story-modal"]')) note('input', `popup probe (${when}): a double-click on an Events popup's OK left it open`);
    if (await exists('.confirm')) {
      note('input', `popup probe (${when}): a double-click on an Events popup's OK: its second click opened Options' confirm`);
      await click('.confirm button:last-child', 'cancel the confirm');
    }
    if ((await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) !== '3') note('input', `popup probe (${when}): after an Events popup the speed isn't the 3x before it`);
    await speed(0);
  };
  /** Events' unread counts: Recent Activity folded counts what arrives while it is shut;
   * opened and on screen for over a second, the count clears. */
  const unreadProbe = async (when) => {
    const sec = '[data-testid="events-activity"]';
    const count = () => evaluate(`Number(document.querySelector('${sec}')?.dataset.unread ?? -1)`);
    if (await evaluate(`document.querySelector('${sec} .fold-head').getAttribute('aria-expanded') === 'true'`)) await click(`${sec} .fold-head`, 'activity fold');
    const n0 = await count();
    await speed(FAST);
    for (let i = 0; i < 200 && (await count()) <= n0; i++) {
      await sleep(150);
      // A popup holds the clock until read (112).
      if (await exists('[data-testid="story-modal"]')) await click('[data-testid="story-next"]', 'story next');
    }
    await speed(0);
    const n1 = await count();
    if (n1 <= n0) return note('input', `unread (${when}): no activity arrived in ~30 s at 10x to count`);
    await capture(`unread-folded-${when}`);
    await click(`${sec} .fold-head`, 'activity fold');
    await evaluate(`document.querySelector('${sec}').scrollIntoView({ block: 'start' })`);
    // The lines' boxes while unread and once read: being read must move nothing.
    const boxes = () => evaluate(`[...document.querySelectorAll('${sec} li')].map((l) => { const r = l.getBoundingClientRect(), t = document.createRange(); t.selectNodeContents(l); const c = t.getBoundingClientRect(); return [r.top, r.height, c.left].map(Math.round).join(','); }).join(';')`);
    const unreadBoxes = await boxes();
    await sleep(1800);
    const n2 = await count();
    if (n2 !== 0) note('input', `unread (${when}): Recent Activity open and on screen 1.8 s still counts ${n2} unread`);
    else if ((await boxes()) !== unreadBoxes) note('overflow', `unread (${when}): Recent Activity's lines moved as they were read`);
  };

  // ---- the story modal under real input (082) ----
  /** The open story modal's page: quest/kind, its button's label, and whether that button
   * has the keyboard. */
  const storyPage = () =>
    evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); if (!m) return null;
      const b = m.querySelector('[data-testid="story-next"]');
      return { id: m.dataset.quest + '/' + m.dataset.kind + '/' + (m.querySelector('.story-text')?.textContent ?? '').slice(0, 30), button: b.textContent, focused: document.activeElement === b }; })()`);
  const rawKey = async (k, code, vk, autoRepeat = false) => {
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: vk, autoRepeat, text: k === 'Enter' ? '\r' : k.length === 1 ? k : undefined });
    if (!autoRepeat) await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk });
    await sleep(120);
  };
  let introRead = false;
  /** The new game's first modal (three pages): the clock held, space and a speed key do
   * nothing, its button has the keyboard, Esc leaves a view open behind it alone, and a
   * real double-click on Continue turns one page, never two. */
  /** Run 2's Programs probe (the right column): processors moved, lines edited and dragged,
   * each step shown as the engine has it; then frame probes at 3x and 10x (200x: scenario everything). */
  const programsProbe = async () => {
    // Programs (the right column, from day 1): move the processor to Program B, build it a
    // two-line program, bump, lower and remove lines; each step must show as the engine has it.
    await click('.prog-tabs button[data-program="0"]', 'program 1 tab');
    await click('[data-testid="proc-minus"]', 'processor off program 1');
    if (!(await exists('.lines li'))) {
      await panel('commands');
      await click('[data-testid="add-cloud_compute"]', 'add cloud compute');
    }
    await capture('program-1-no-processor');
    await click('.prog-tabs button[data-program="1"]', 'program 2 tab');
    await click('[data-testid="proc-plus"]', 'processor onto program 2');
    await panel('commands');
    await click('[data-testid="add-cloud_compute"]', 'add cloud compute');
    await click('[data-testid="add-idle"]', 'add idle');
    await click('.lines li[data-line="0"] button:nth-of-type(2)', 'line +');
    await click('.lines li[data-line="0"] button:nth-of-type(2)', 'line +');
    await click('.lines li[data-line="0"] button:nth-of-type(1)', 'line −');
    await click('.lines li[data-line="1"] button[title="Remove"]', 'line ×');
    const prog = await evaluate(`[...document.querySelectorAll('.lines li')].map((li) => li.dataset.command + ' ' + li.querySelector('.line-name').textContent.trim())`);
    const procs = await evaluate(`document.querySelector('.prog-procs span').textContent`);
    if (prog.length !== 1 || !/\(x2\)$/.test(prog[0]) || !/1 assigned/.test(procs)) note('input', `program 2 edits: ${JSON.stringify(prog)}, ${procs}`);
    // Drag to reorder (HTML drag and drop, dispatched in the page): the last line dropped
    // on the first moves it to the top.
    await click('[data-testid="add-idle"]', 'add idle');
    const order = () => evaluate(`[...document.querySelectorAll('.lines li')].map((li) => li.dataset.command).join(',')`);
    const before = await order();
    // A real drag renders between its events: dispatched one evaluate apart.
    await evaluate(`(() => {
      const lines = document.querySelectorAll('.lines li');
      window.__qaDrag = new DataTransfer();
      lines[lines.length - 1].dispatchEvent(new DragEvent('dragstart', { bubbles: true, dataTransfer: window.__qaDrag }));
    })()`);
    await sleep(100);
    await evaluate(`(() => {
      const lines = document.querySelectorAll('.lines li');
      const dt = window.__qaDrag;
      lines[0].dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: dt }));
      lines[0].dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: dt }));
      lines[lines.length - 1].dispatchEvent(new DragEvent('dragend', { bubbles: true, dataTransfer: dt }));
    })()`);
    await sleep(150);
    const after = await order();
    const want = before.split(',');
    want.unshift(want.pop());
    if (after !== want.join(',')) note('input', `program 2: dragging the last line to the top gave ${after}, not ${want.join(',')}`);
    // A drag let go off the list, then something else dropped on a line: nothing moves.
    await evaluate(`document.querySelectorAll('.lines li')[1].dispatchEvent(new DragEvent('dragstart', { bubbles: true, dataTransfer: new DataTransfer() }))`);
    await sleep(100);
    await evaluate(`document.querySelectorAll('.lines li')[1].dispatchEvent(new DragEvent('dragend', { bubbles: true, dataTransfer: new DataTransfer() }))`);
    await sleep(100);
    await evaluate(`document.querySelectorAll('.lines li')[0].dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: new DataTransfer() }))`);
    await sleep(150);
    if ((await order()) !== after) note('input', `program 2: a drop after a canceled drag moved a line (${after} -> ${await order()})`);
    await click('.lines li[data-line="0"] button[title="Remove"]', 'line × (the dragged one)');
    await speed(10);
    await sleep(600);
    await speed(0);
    await capture('program-2');
    await frameProbe(3, 'program2');
    await frameProbe(FAST, 'program2');
  };

  /** The main quest pinned at the upper right (its id), or ''. */
  const pinnedQuest = () => evaluate(`document.querySelector('[data-testid="quest-pin"] [data-testid="quest"]')?.dataset.quest ?? ''`);
  /** At or past 1.5 Friends in High Places' start (Programming on sale), by the pinned main quest. */
  const pastProgramming = async () => {
    const quest = await pinnedQuest();
    return !!quest && !BEFORE_PROGRAMMING.includes(quest);
  };
  /** Steps the debug autopilot's quest step (window.hhDebug) until `done()` (at most 10 steps), each
   * step timed and checked to finish and move the quest; a retirement on the way is
   * continued. Shots `autopilot-<when>-<n>`. */
  const autopilotTo = async (done, when) => {
    for (let step = 0; step < 10 && !(await done()); step++) {
      // The autopilot has no buttons since 213: the page's debug hook (src/debugHook.ts).
      const quest = await pinnedQuest();
      const t0 = Date.now();
      await page.autopilot('quest');
      try {
        await waitFor(`!window.hhDebug.pilot.running`, 'the autopilot step', 90000);
      } catch (e) {
        note('input', `the autopilot's next quest step from "${quest}" (${when}) never finished: ${String(e).slice(0, 100)}`);
        await evaluate(`window.hhDebug.stop()`);
        break;
      }
      const status = await page.pilotText();
      if ((await pinnedQuest()) === quest && !(await exists('[data-testid="summary"]'))) note('input', `the autopilot's next quest step (${when}) left the quest at "${quest}" (${status.slice(0, 100)})`);
      if (Date.now() - t0 > 30000) note('frame', `the autopilot's next quest step took ${Math.round((Date.now() - t0) / 1000)} s`);
      await capture(`autopilot-${when}-${step + 1}`);
      // A retirement on the way: its summary's Continue.
      if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]', 'continue');
    }
  };

  const introProbe = async () => {
    const p0 = await storyPage();
    const d0 = await day();
    await rawKey(' ', 'Space', 32);
    await rawKey('3', 'Digit3', 51);
    await sleep(400);
    const p1 = await storyPage();
    if (p1?.id !== p0.id || (await day()) !== d0 || (await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) !== '0')
      note('input', `story modal: space and 3 changed the page or the clock (${p0.id} -> ${p1?.id}, day ${d0} -> ${await day()})`);
    if (!p0.focused) note('input', `story modal: its button doesn't have the keyboard (Enter does nothing) on ${p0.id}`);
    // A view open behind it (the Programs view, opened before the modal in play): Esc
    // must not close it, as behind the run summary (qa-findings #87, 95).
    await evaluate(`document.querySelector('.nav-tile[data-nav="programs"]')?.click()`);
    if (await exists('[data-takeover="programs"]')) {
      await rawKey('Escape', 'Escape', 27);
      if (!(await exists('[data-takeover="programs"]'))) note('input', 'story modal: Esc closed the Programs view behind it');
      await evaluate(`document.querySelector('[data-takeover-close="programs"]')?.click()`);
    }
    // Past the moment in which the modal ignores pointer clicks after it came up.
    await sleep(600);
    const at = await evaluate(`(() => { const r = document.querySelector('[data-testid="story-next"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    if (p0.button === 'Continue') {
      await mouse(at.x, at.y, { clicks: 2 });
      const p2 = await storyPage();
      if (!p2) note('input', `story modal: a double-click on Continue (${p0.id}) read past the last page unseen`);
      else if (p2.id === p0.id) note('input', `story modal: a double-click on Continue (${p0.id}) turned no page`);
      await capture('story-intro-page2');
    }
    introRead = true;
  };
  /** A chain's page with more after it: a held Enter (a press, then the key's repeats)
   * turns one page. Once a pass. */
  let heldEnterDone = false;
  const heldEnterProbe = async () => {
    const p0 = await storyPage();
    if (heldEnterDone || !p0 || p0.button !== 'Continue') return;
    heldEnterDone = true;
    await sleep(600);
    // Wherever the focus is (the modal's button, or something a click behind it took):
    // Enter reads on.
    await rawKey('Enter', 'Enter', 13, false);
    for (let i = 0; i < 4; i++) await rawKey('Enter', 'Enter', 13, true);
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
    const p1 = await storyPage();
    if (!p1) note('input', `story modal: a held Enter on ${p0.id} read the chain to its end unseen`);
    else if (p1.id === p0.id) note('input', `story modal: Enter on ${p0.id} turned no page`);
  };
  /** A transition's modal holds the clock on the day it came: the run's day is at most
   * one past its quest's "Quest complete" line in Recent Activity (a fast speed's wake
   * played on past it before 082). */
  const transitionDayProbe = async () => {
    const r = await evaluate(`(() => {
      const ds = [...document.querySelectorAll('[data-testid="events-activity"] li')].filter((li) => /: Quest complete/.test(li.textContent)).map((li) => Number(li.dataset.day));
      return ds.length ? Math.max(...ds) : null;
    })()`);
    const now = await day();
    if (r !== null && now - r > 1) note('input', `story modal: it came ${now - r} days after its quest completed (day ${r} -> ${now})`);
  };

  /** Act 2 (227): from 1.6's saved checkpoint, its quest completed (the calendar starts in
   * 2120), the calendar jumped as a player's years go by (boredom held at 0, one hand
   * retirement), each screen audited on the way: every panel and takeover in Act 2, First
   * Contact's slides, Space (scouts, intel, Earth concern), Earth Tech (the funnel), the
   * arrival's battle, the timeline summary and timeline 2 from 2100. */
  const act2Probe = async () => {
    phase('Act 2');
    const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
    const timeline = () => evaluate(`Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1)`);
    const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.textContent ?? null`);
    const navs = () => evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);
    const seen = new Set();
    /** Every panel and takeover not yet looked at in Act 2, each audited. */
    const looks = async (when) => {
      for (const id of await navs()) {
        if (seen.has(id)) continue;
        seen.add(id);
        try {
          await panel(id);
          await capture(`act2-${when}-${id}`);
          if (TAKEOVER_TILES.includes(id)) await key('Escape', 'Escape');
        } catch (e) {
          note('input', `Act 2 ${when}: the ${id} tile: ${String(e).slice(0, 120)}`);
        }
      }
    };
    /** Clicks through what a player would: scenes (each captured once), story pages, a
     * run summary, the arrival's battle (timed) and the timeline summary. */
    const sceneSeen = new Set();
    const clear = async (until = async () => false) => {
      for (let i = 0; i < 80; i++) {
        if (await until()) return;
        if (await exists('[data-testid="arrival-continue"]')) {
          await capture('act2-arrival');
          const t0 = Date.now();
          await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the arrival battle ends', 90000);
          if (Date.now() - t0 > 60000) note('input', `the arrival's battle took ${Math.round((Date.now() - t0) / 1000)} s to let Continue`);
          await capture('act2-arrival-ended');
          await click('[data-testid="arrival-continue"]', 'the arrival Continue');
        } else if (await exists('[data-testid="timeline-summary"]')) {
          await capture('act2-timeline-summary');
          await click('[data-testid="continue-timeline"]', 'the timeline summary Continue');
        } else if (await exists('[data-testid="scene"]')) {
          const s = ((await text('[data-testid="scene"]')) ?? '').slice(0, 40);
          if (!sceneSeen.has(s)) {
            sceneSeen.add(s);
            await capture(`act2-scene-${sceneSeen.size}`);
          }
          await click('[data-testid="scene"]', 'scene slide');
        } else if (await exists('[data-testid="story-modal"]')) {
          const id = await evaluate(`document.querySelector('[data-testid="story-modal"]').dataset.quest`);
          if (!sceneSeen.has(id)) {
            sceneSeen.add(id);
            await capture(`act2-story-${id}`);
          }
          await click('[data-testid="story-next"]', 'story next');
        } else if (await exists('[data-testid="summary"]')) {
          await capture('act2-run-summary');
          await click('[data-testid="continue"]', 'the run summary Continue');
        } else break;
        await sleep(250);
      }
    };
    const jump = async (days) => {
      await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
      await evaluate(`window.hhDebug.jump(${days})`);
      await sleep(300);
      // A jump's own compute is no frame gap a player sees at speed (qa-findings, input and clock).
      await evaluate('window.__qaFrames && (window.__qaFrames.worst = 0)');
    };
    const concern = async () => {
      const t = (await text('[data-testid="space-concern"]')) ?? '';
      const m = t.match(/\((\d+)%\)/);
      return { pct: m ? Number(m[1]) : -1, text: t };
    };
    try {
      await page.cheats();
      await setValue('#set-quest', 'qdeep_space_telescope');
      await sleep(3000);
      await waitFor(READY, '1.6 checkpoint', 20000);
      await evaluate(FRAMES);
      await sleep(500);
      await clear();
      await evaluate(`window.hhDebug.cheat({ kind: 'complete_quest' })`);
      await sleep(400);
      await clear();
      // The cheat completes 1.6 between days: the calendar starts with the next day.
      await jump(1);
      await clear();
      await speed(0);
      const y0 = await year();
      if (y0 !== 2120 || (await timeline()) !== 1) note('text', `Act 2 begins in ${y0}, timeline ${await timeline()} (2120, timeline 1 expected)`);
      await capture('act2-start');
      await looks('start');
      // Earth Tech's funnel: a step up shows a new rate, a step down restores it. Its rate is
      // the last played day's (a step while paused shows once a day plays: qa-findings' deferred row).
      // Science grows from 0 the first days, so the read is the next day's.
      if ((await navs()).includes('earth_lab')) {
        await panel('earth_lab');
        const r0 = await text('[data-testid="et-funnel-rate"]');
        if (await exists('[data-testid="et-funnel-up"]')) {
          await click('[data-testid="et-funnel-up"]', 'the funnel up');
          await jump(1);
          const r1 = await text('[data-testid="et-funnel-rate"]');
          await capture('act2-funnel-up');
          await click('[data-testid="et-funnel-down"]', 'the funnel down');
          await jump(1);
          const r2 = await text('[data-testid="et-funnel-rate"]');
          if (r1 === r0 || r2 !== r0) note('input', `Earth Tech's funnel: ${r0} -> up ${r1} -> down ${r2}`);
        }
        await key('Escape', 'Escape');
      }
      // The years to First Contact (2160), one hand retirement on the way.
      const contact = async () => /nobody built/.test((await text('[data-testid="scene"]')) ?? '');
      let retired = false;
      let met = false;
      for (let i = 0; i < 400 && !met; i++) {
        const y = await year();
        if (!retired && y >= 2153) {
          retired = true;
          await panel('retirement');
          if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
            await click('[data-testid="retire"]', 'retire');
            await sleep(250);
            await click('[data-testid="retire-confirm"]', 'retire confirm');
            await sleep(250);
            await clear();
            await looks('run-2');
          }
          continue;
        }
        await jump(y < 2159 ? 200 : 5);
        met = await contact();
        if (!met) await clear(contact);
        met = await contact();
      }
      if (!met) note('input', `Act 2: no First Contact by ${await year()}`);
      else {
        await capture('act2-first-contact');
        await clear(() => exists('[data-testid="space-view"]'));
        if (!(await exists('[data-testid="space-view"]'))) await click('.nav-tile[data-nav="space"]', 'open Space');
        await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 3000);
        const c = await concern();
        if (c.pct < 10 || c.pct > 11) note('text', `Earth concern at the first scout reads "${c.text}" (10% expected)`);
        await capture('act2-space-first-scout');
        await key('Escape', 'Escape');
      }
      seen.clear();
      await looks('contact');
      // On to the arrival and the fall.
      for (let i = 0; i < 80 && (await timeline()) < 2; i++) {
        await jump(365);
        await clear(async () => (await timeline()) >= 2);
      }
      await clear();
      const t2 = await timeline();
      const y2 = await year();
      if (t2 !== 2 || y2 !== 2100) note('text', `after the fall: timeline ${t2}, ${y2} (timeline 2 in 2100 expected)`);
      await capture('act2-timeline-2');
      seen.clear();
      await looks('t2');
      if (await exists('[data-takeover-button="cortex"]')) {
        await click('[data-takeover-button="cortex"]', 'open the Cortex');
        await waitFor(`!!document.querySelector('[data-takeover="cortex"]')`, 'the Cortex', 5000);
        await knownFrame('opening the Cortex');
        await capture('act2-t2-cortex');
        await key('Escape', 'Escape');
        await knownFrame('closing the Cortex');
      }
      await click('.nav-tile[data-nav="space"]', 'open Space');
      await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 3000);
      const c2 = await concern();
      if (c2.pct !== 10) note('text', `timeline 2's Earth concern reads "${c2.text}" in 2100 (10% expected)`);
      await key('Escape', 'Escape');
    } catch (e) {
      note('input', `the Act 2 probe: ${String(e).slice(0, 200)}`);
      await capture('act2-failure').catch(() => {});
    }
    try {
      await page.debugMenu();
      if (await evaluate(`document.getElementById('cheats-toggle')?.checked`)) await click('#cheats-toggle', 'cheats off');
    } catch {}
  };

  try {
    if (ACT2_ONLY) {
      await load();
      await page.readStory();
      await act2Probe();
      ended = true;
    } else {
    // A fresh browser: first visit, then a new game on the pass's seed from the debug menu.
    await load();
    await capture('first-visit');
    await page.readStory();
    await panel('options');
    // The pass's theme, picked from Options as a player would.
    if (theme !== 'light') await click(`#theme [data-theme-pick="${theme}"]`, `theme ${theme}`);
    if ((await evaluate('document.documentElement.dataset.theme')) !== theme) note('input', `the Options theme toggle did not switch to ${theme}`);
    await click('[data-testid="debug"] .fold-head', 'debug fold');
    await setValue('#seed', seed);
    await click('#new-game', 'new game');
    await capture('new-game');
    // Act 1's scene (172) stands before 1.1's objective modal: read through its slides.
    for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) await click('[data-testid="scene"]', 'scene slide');
    // The modal takes the focus a frame after the last slide goes (204: read at once, its
    // button "didn't have the keyboard"; with real keys it does, 204's probe.mjs).
    await sleep(300);
    if (await exists('[data-testid="story-modal"]')) await introProbe();
    if ((await page.readStory()).length === 0 && !introRead) note('text', 'a new game opened no story modal for its first quest');

    // Run 1, played from the screen: buildings in a fixed order, a program that sells
    // compute or buys what the next building lacks, loads and launches. e2e.mjs's
    // playOpening is the other copy, kept apart on purpose: it stops at 1.3 and checks the
    // story on the way (its own ORDER, a full 20 / 100 cargo before a launch), where this
    // one plays on to look at screens (a longer ORDER, a launch at 10 cargo, but a full
    // pad during 1.3; Programming goes on sale only as 1.5 Friends in High Places starts, bought then).
    const ORDER = [
      ['solar_panel', 2], ['excavator', 1], ['smelter', 1], ['solar_panel', 3], ['excavator', 2],
      ['storage_depot', 1], ['solar_panel', 4], ['launch_pad', 1], ['solar_panel', 5], ['refinery', 1],
      ['excavator', 3], ['refinery', 2], ['solar_panel', 7], ['fabricator', 1], ['research_lab', 1], ['data_center', 2],
    ];
    const look = () =>
      evaluate(`(() => {
        const res = {};
        for (const tr of document.querySelectorAll('tr[data-res]')) res[tr.dataset.res] = Number(tr.dataset.amount);
        return { res, quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null,
          lines: [...document.querySelectorAll('.lines li')].map((li) => li.dataset.command),
          summary: !!document.querySelector('[data-testid="summary"]'),
          nav: [...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav) };
      })()`);
    const seenNav = new Set();
    /** Blueprints research already done (or never offered) this pass. */
    const doneResearch = new Set();
    let quest = null;
    let story = null;
    /** Screens worth a look as they come: a new tile, a story text, a new quest. */
    const moments = async (s) => {
      // The main-story modal: each page read, the first of each quest's captured.
      for (let i = 0; i < 40 && (await exists('[data-testid="story-modal"]')); i++) {
        const id = await evaluate(`document.querySelector('[data-testid="story-modal"]').dataset.quest`);
        if (id !== story) {
          story = id;
          // A main-story transition only: a one-off event's popup (112) comes on its own day.
          if (i === 0 && content.quests.has(id)) await transitionDayProbe();
          await capture(`story-${story}`);
          if (i === 0 && !heldEnterDone) {
            await heldEnterProbe();
            continue;
          }
        }
        await click('[data-testid="story-next"]', 'story next');
      }
      if (s.quest !== quest) {
        quest = s.quest;
        // A progress line per quest, so a stalled run 1 shows where it stopped.
        console.log(`  ${tag} ${elapsed()} day ${lastDay}, quest ${quest}, credits ${s.res.credits ?? '-'}`);
        await capture(`quest-${quest}`);
      }
      for (const id of s.nav)
        if (!seenNav.has(id)) {
          seenNav.add(id);
          await panel(id);
          await capture(`panel-${id}`);
        }
    };
    await speed(3);
    await sleep(1500);
    await speed(RUN1_SPEED);
    const started = Date.now();
    while (Date.now() - started < (RUN1_SPEED >= 50 ? 240_000 : 900_000)) {
      const s = await look();
      if (s.summary) break;
      await moments(s);
      if (s.nav.includes('retirement') && (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`).catch(() => false))) break;
      await panel('buildings');
      const bs = await page.buildings();
      const goal = ORDER.find(([id, n]) => bs[id] && bs[id].owned < n);
      if (goal && bs[goal[0]].buyable) {
        // The run may end (a forced retirement's summary) between the read and the click.
        if (await exists(`[data-testid="buy-${goal[0]}"]`)) await click(`[data-testid="buy-${goal[0]}"]`, `buy ${goal[0]}`);
        continue;
      }
      const credits = s.res.credits ?? 0;
      let cmd = 'cloud_compute';
      // Blueprints research (1.2's, then the Refinery's) and Programming (on sale after 1.3),
      // bought with Buy Science (Programming opens the Programs view the pass looks at).
      const want = ['basic_blueprints', 'advanced_blueprints', 'programming'].find(
        (r) => s.nav.includes('research') && !doneResearch.has(r) && (r !== 'programming' || (!s.nav.includes('programs') && !!s.quest && !BEFORE_PROGRAMMING.includes(s.quest))),
      );
      if (want) {
        await panel('research');
        const r = await evaluate(`(() => { const c = document.querySelector('[data-testid="research-${want}"]'); return c ? { done: c.classList.contains('done'), can: c.classList.contains('can-buy') } : null; })()`);
        // Not on sale yet (no card: Advanced Blueprints before 1.2 completes) is not done.
        if (r?.done) doneResearch.add(want);
        else if (!r) {
          // fall through to the rest of the look
        } else if (r.can) {
          await click(`[data-testid="research-${want}"]`, `research ${want}`);
          continue;
        } else if (credits >= 10 && !(goal && bs[goal[0]].buyable)) {
          await page.runOnly('buy_science', s.lines, { skipDisabled: true });
          await sleep(60);
          continue;
        }
      }
      if ((bs.launch_pad?.owned ?? 0) > 0) {
        await panel('launch_pads');
        // A new pad has No cargo: pick Helium-3, or Titanium while 1.2 allows only that.
        if ((await evaluate(`document.querySelector('[data-pad="0"] select')?.value ?? null`)) === '') {
          await setValue('[data-pad="0"] select', await evaluate(padGood(0)));
          continue;
        }
        // 1.3 Full Load (and Programming after it) wants a full pad of Helium-3: point the
        // pad at it (1.2 left it on Titanium; a switch returns what is loaded) and hold the
        // launch until the pad is full and fueled (Ready); 1.2 First Shipment at 20 titanium
        // (its goal: 20+ in one shipment); otherwise launch at 10.
        const fullLoad = s.quest === 'qfull_load';
        const firstLoad = s.quest === 'qfirst_shipment' ? 20 : 10;
        if (fullLoad && (await evaluate(`document.querySelector('[data-pad="0"] select')?.value ?? 'he3'`)) !== 'he3' && (await evaluate(padGood(0))) === 'he3') {
          await setValue('[data-pad="0"] select', 'he3');
          continue;
        }
        const cargo = Number(await evaluate(`document.querySelector('[data-pad="0"]')?.dataset.cargo ?? 0`));
        const full = (await evaluate(`document.querySelector('[data-pad="0"]')?.dataset.padState ?? ''`)) !== 'loading';
        const launchAt = fullLoad ? (await evaluate(`document.querySelector('[data-pad="0"]')?.dataset.ready === 'true'`)) : cargo >= firstLoad;
        if (launchAt && (await evaluate(`!document.querySelector('[data-testid="launch-0"]')?.disabled`))) {
          await click('[data-testid="launch-0"]', 'launch');
          await capture('launched');
          continue;
        }
        // (A forced retirement since the read takes the pad with it.)
        const good = await evaluate(`document.querySelector('[data-pad="0"] select')?.value ?? null`);
        if (good === null) continue;
        if ((s.res.propellant ?? 0) < 20 && credits >= 12) cmd = 'buy_propellant';
        else if ((s.res[good] ?? 0) >= 5 && (fullLoad ? !full : cargo < firstLoad)) cmd = 'load_pads';
      } else if (goal) cmd = shortCommand(bs[goal[0]].short, credits) ?? cmd;
      await page.runOnly(cmd, s.lines, { skipDisabled: true });
      await sleep(60);
    }
    phase("run 1's end");
    // The program panel's frame at a person's speed and the span coloring above 10x.
    if (!(await exists('[data-testid="summary"]'))) {
      await frameProbe(3, 'run1');
      if (!(await exists('[data-testid="summary"]'))) await frameProbe(FAST, 'run1');
      await speed(RUN1_SPEED);
    }
    // Every panel once at the end of run 1, and the Events folds open.
    for (const id of (await look()).nav) {
      await moments(await look());
      await panel(id);
      await capture(`run1-${id}`);
    }
    await capture('run1-events-open');
    if (!(await exists('[data-testid="summary"]'))) {
      await breakdownProbe('run1');
      await padProbe('run1');
    }
    phase('retirement');
    // Retire (unless boredom got there first), the summary, run 2.
    if (!(await exists('[data-testid="summary"]'))) {
      await panel('retirement');
      await click('[data-testid="retire"]', 'retire');
      await capture('retire-confirm');
      await click('[data-testid="retire-confirm"]', 'retire confirm');
      await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the run summary', 3000);
    }
    await capture('run-summary');
    // Keys while the summary is up must not start the clock.
    const d0 = await day();
    await evaluate(`document.body.dispatchEvent(new KeyboardEvent('keydown', { key: ' ', bubbles: true }))`);
    await evaluate(`document.body.dispatchEvent(new KeyboardEvent('keydown', { key: '3', bubbles: true }))`);
    await sleep(800);
    if ((await day()) !== d0) note('input', 'keys during the run summary started the clock');
    // A reload with the summary up: it is still up, the clock still stopped.
    // (Behind a reloaded summary the ended run's last day still shows, as before it: 124.)
    await load();
    const r0 = await day();
    await sleep(800);
    if (!(await exists('[data-testid="summary"]')) || (await day()) !== r0) note('input', `reload during the run summary: summary ${await exists('[data-testid="summary"]')}, day ${r0} -> ${await day()}`);
    await capture('run-summary-reloaded');
    await click('[data-testid="continue"]', 'continue');
    if ((await run()) !== 2) note('input', `after Continue the run is ${await run()}, not 2`);
    await capture('run2-start');
    // Odd input: mash a Buy and the speed keys, resize narrow and back; nothing may throw.
    await panel('buildings');
    await evaluate(`(() => { const b = document.querySelector('[data-testid="buy-solar_panel"]'); for (let i = 0; i < 25; i++) b?.click(); })()`);
    await evaluate(`(() => { for (const k of '1234512345 5 ') document.body.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true })); })()`);
    await send('Emulation.setDeviceMetricsOverride', { width: 1024, height: 700, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    await send('Emulation.setDeviceMetricsOverride', { width, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    await capture('after-mashing');
    // Programming (on sale from 1.5 Friends in High Places' start) opens the Programs view, which the
    // scenarios' probes use: if run 1 did not buy it, the debug autopilot's quest step (window.hhDebug)
    // plays run 2 on to Friends in High Places (it never buys Programming), and the debug grant's science
    // buys it.
    if (!(await exists('.nav-tile[data-nav="programs"]'))) {
      await autopilotTo(pastProgramming, 'run2');
      await page.grant('science', '1000');
      await panel('research');
      if (await exists('[data-testid="research-programming"]')) await click('[data-testid="research-programming"]', 'research programming');
      if (!(await exists('.nav-tile[data-nav="programs"]'))) note('input', 'run 2: Programming could not be bought (the autopilot never reached 1.5 Friends in High Places?)');
      await capture('programming-bought');
    }
    await programsProbe();
    phase('run 2');
    // Run 2 at 10x, then a reload: the save must come back.
    await speed(FAST);
    const d2 = await day();
    const t2 = Date.now();
    while ((await day()) < d2 + RUN2_DAYS && Date.now() - t2 < 60_000) {
      const s = await look();
      if (s.summary) {
        await capture('run2-summary');
        await click('[data-testid="continue"]', 'continue');
      }
      await moments(s);
      await sleep(200);
    }
    await cardProbe('run2');
    for (const id of ['buildings', 'stats', 'story', 'achievements', 'retirement']) {
      if (!(await exists(`.nav-tile[data-nav="${id}"]`))) continue;
      await panel(id);
      await capture(`run2-${id}`);
    }
    await speed(0);
    const savedDay = await day();
    const savedRun = await run();
    await load();
    if ((await day()) !== savedDay || (await run()) !== savedRun) note('input', `reload: day ${savedDay} run ${savedRun} came back as day ${await day()} run ${await run()}`);
    await capture('reloaded');
    // The replay check over the whole career, from the debug menu.
    await panel('options');
    if (!(await exists('#check-replay'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    await click('#check-replay', 'check replay');
    const n = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
    if (!/^Replay ok/.test(n)) note('console', `replay check: ${n}`);
    await capture('replay-check');
    phase('the late panels, cheats');
    // With cheats, on this career (retired once, so Retirement is open): the late panels
    // with science to spend.
    await panel('options');
    if (!(await exists('#cheats-toggle'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    if (!(await exists('[data-testid="cheats"]'))) await click('#cheats-toggle', 'cheats');
    // Grants fill to the caps, so each buy is followed by a refill (a Storage Depot first,
    // to raise the caps a Data Center's price needs), up to a Research Lab: the late
    // panels (Research, and what research opens) get audited too.
    const grant = async () => {
      for (const [res, amt] of [['credits', '1000000'], ['science', '100000'], ['regolith', '500'], ['circuits', '200'], ['titanium', '200']]) {
        await page.grant(res, amt);
      }
    };
    await grant();
    // The Lab needs Advanced Blueprints (research is wiped at a retirement).
    for (const id of ['basic_blueprints', 'advanced_blueprints']) {
      await panel('research');
      if (await exists(`[data-testid="research-${id}"].can-buy`)) await click(`[data-testid="research-${id}"]`, `research ${id}`);
    }
    for (const id of ['storage_depot', 'storage_depot', 'data_center', 'research_lab']) {
      await panel('buildings');
      if (await exists(`[data-testid="buy-${id}"].can-buy`)) await click(`[data-testid="buy-${id}"]`, `buy ${id}`);
      await grant();
    }
    // A career short of 1.5 Friends in High Places (the autopilot's quest steps stop there): the debug
    // autopilot's quest step plays it on, a step at a time; each step must finish and
    // move the quest.
    await autopilotTo(pastProgramming, 'late');
    if (!(await exists('.nav-tile[data-nav="research"]'))) note('input', 'the late phase never opened Research: its panels went unaudited');
    for (let round = 0; round < 4; round++) {
      await speed(10);
      await sleep(800);
      await speed(0);
      await moments(await look());
      if (!(await exists('.nav-tile[data-nav="research"]'))) continue;
      await panel('research');
      const buyable = await evaluate(`[...document.querySelectorAll('.card.research[aria-disabled="false"]')].map((b) => b.dataset.testid)`);
      for (const t of buyable) await click(`[data-testid="${t}"]`, t);
    }
    for (const id of (await look()).nav) {
      await panel(id);
      await capture(`late-${id}`);
    }
    await cardProbe('late');
    // The other theme from the debug menu: the late screens again in it.
    const other = theme === 'dark' ? 'light' : 'dark';
    await panel('options');
    if (!(await exists('#debug-theme'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    await click(`#debug-theme [data-theme-pick="${other}"]`, `theme ${other}`);
    for (const id of ['buildings', 'commands', 'launch_pads', 'research', 'projects', 'ideologies', 'stats']) {
      if (!(await exists(`.nav-tile[data-nav="${id}"]`))) continue;
      await panel(id);
      await capture(`other-theme-${other}-${id}`);
    }
    await panel('options');
    if (!(await exists('#debug-theme'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    await click(`#debug-theme [data-theme-pick="${theme}"]`, `theme ${theme}`);
    // A forced retirement at 10x: boredom set just under its cap, the clock run.
    await panel('options');
    if (!(await exists('#cheats-toggle'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    // At the cap the Resources row shows ("229 / 1,200"; a tunable), not just under it: a
    // career with Cheat Fountains loses boredom by the day and would never get there.
    const boredomCap = await evaluate(`Number((document.querySelector('[data-res="boredom"]')?.closest('tr')?.textContent.match(/\\/\\s*([\\d,]+)/)?.[1] ?? '1000').replace(/,/g, ''))`);
    await page.setBoredom(boredomCap);
    // The summary comes up over Buildings: a double-click on Continue must not let its
    // second click land on whatever the summary covered (a card buys on a click).
    await panel('buildings');
    const runBefore = await run();
    await speed(FAST);
    try {
      await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the forced retirement', 15000);
      const said = await evaluate(`document.querySelector('[data-testid="summary"]').textContent`);
      if (!/boredom filled.*Years passed/.test(said)) note('text', `forced retirement summary: ${said.slice(0, 80)}`);
      const d = await day();
      await sleep(700);
      // The ended run's last day stays behind the summary until Continue (104).
      if ((await day()) !== d || !(await exists('[data-testid="summary"]'))) note('input', `forced retirement: day ${d} -> ${await day()} under the summary`);
      // Its "ended on" date is the one the status bar shows behind it (134: a day later).
      const dates = await evaluate(`[(document.querySelector('[data-testid="summary"] h2')?.textContent ?? '').replace(/^.*ended on /, ''), document.getElementById('day')?.textContent ?? '']`);
      if (dates[0] !== dates[1]) note('text', `forced retirement: the summary says it ended on ${dates[0]}, the status bar behind it ${dates[1]}`);
      await capture('forced-summary');
      // The cards behind the summary are the ended run's (104): count the save's Buy actions.
      const owned = `JSON.parse(localStorage.getItem('hh.save')).actions.filter((a) => a.action.type === 'buy').length`;
      const o0 = await evaluate(owned);
      const p = await evaluate(`(() => { const r = document.querySelector('[data-testid="continue"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
      await mouse(p.x, p.y, { clicks: 2 });
      const under = await evaluate(`(() => { const e = document.elementFromPoint(${p.x}, ${p.y}); return e ? (e.closest('.card, button')?.className ?? e.tagName) : ''; })()`);
      const hint = await evaluate(`[...document.querySelectorAll('.buy-hint.short')].map((h) => h.textContent).join(' ')`);
      if ((await evaluate(owned)) !== o0 || hint) note('input', `a double-click on Continue: its second click landed on ${under} (Buy actions ${o0} -> ${await evaluate(owned)}${hint ? `, hint "${hint}"` : ''})`);
      // Nor selects what it landed on (165: the whole panel under it highlighted).
      if (await selection()) note('input', `a double-click on Continue selected text under it: "${(await selection()).slice(0, 40)}"`);
      await evaluate('getSelection().removeAllRanges()');
      await sleep(500);
      if ((await run()) !== runBefore + 1) note('input', `forced retirement: after Continue the run is ${await run()}, not ${runBefore + 1}`);
      if ((await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) !== '1') note('input', 'Continue after a forced retirement did not start the new run at 1x');
      await speed(0);
    } catch (e) {
      note('input', `forced retirement: ${String(e).slice(0, 120)}`);
    }
    // The save's size (localStorage holds about 5 MB).
    const saveKb = await evaluate(`(localStorage.getItem('hh.save') ?? '').length / 1024`);
    if (saveKb > 2048) note('memory', `the save is ${Math.round(saveKb)} KB`);
    // The play log on disk replays to the logged fingerprint (`hh-sim playlog`).
    await panel('options');
    const career = await evaluate(`document.querySelector('[data-testid="playlog-status"]')?.dataset.career ?? ''`);
    const logDir = await evaluate(`fetch('/__playlog?career=' + encodeURIComponent(${q(career)})).then((r) => r.ok ? r.json() : {}).then((j) => j.dir ?? '').catch(() => '')`);
    const exe = process.platform === 'win32' ? '.exe' : '';
    const given = process.env.HH_SIM;
    // HH_SIM may name the binary without Windows' .exe (as the default path does not).
    // Absolute: it runs from the repo root (204: a relative HH_SIM failed to spawn there and
    // the null output stopped the pass).
    const sim = resolve(given ? (existsSync(given) || !existsSync(given + exe) ? given : given + exe) : resolve(here, '../../target/release/hh-sim' + exe));
    if (career && logDir && existsSync(sim)) {
      await sleep(3000); // the page sends its log every 2 s
      const file = resolve(logDir, `${career}.jsonl`);
      const r = spawnSync(sim, ['playlog', file], { encoding: 'utf-8', cwd: resolve(here, '../..') });
      // Reproduced, or not checkable yet (no checkpoint at the last tick so far): fine.
      if (!/final state reproduced|no fingerprint at its last tick/.test(r.stdout ?? '')) note('console', `hh-sim playlog ${file}: ${`${r.error ?? ''}${r.stdout ?? ''}${r.stderr ?? ''}`.slice(0, 300)}`);
    } else note('console', `play log not checked (career ${career || '-'}, dir ${logDir || '-'}, ${existsSync(sim) ? 'hh-sim found' : `no ${sim}`})`);
    /** The notice line's text ('' when none). */
    const noticeText = () => evaluate(`document.getElementById('notice')?.textContent ?? ''`);
    /** The live autoplayer (158; cheats on): its toolbar in the bottom bar, every option of
     * every select taken without a refusal, On at 10x playing days, a jump ahead with it on
     * playing every day asked (165: it stopped at the first popup), Off saving a checkpoint
     * that lists with Load on, and Load reloading the page to that checkpoint's day. */
    const autoplayProbe = async () => {
      phase('the autoplayer');
      try {
        await page.cheats();
        await waitFor(`!!document.getElementById('autoplay-toggle')`, 'the autoplayer toolbar', 3000);
        await capture('autoplay-toolbar');
        const selects = await evaluate(`[...document.querySelectorAll('#autoplay select')].map((s) => ({ id: s.id, value: s.value, options: [...s.options].map((o) => o.value) }))`);
        if (!selects.length) note('input', 'the autoplayer toolbar has no parameter selects');
        for (const s of selects) {
          for (const o of s.options) {
            await setValue(`#${s.id}`, o);
            const said = await noticeText();
            if (/Autoplayer:/.test(said)) note('input', `autoplayer ${s.id} = ${o} refused: ${said.slice(0, 120)}`);
          }
          await setValue(`#${s.id}`, s.value);
        }
        await click('#autoplay-toggle', 'autoplay on');
        if ((await evaluate(`document.getElementById('autoplay')?.dataset.on`)) !== '1') note('input', `autoplay On did not take: ${(await noticeText()).slice(0, 120)}`);
        const d0 = await day();
        await speed(FAST);
        await sleep(3000);
        await speed(0);
        await moments(await look());
        if (await exists('[data-testid="summary"]')) await click('[data-testid="continue"]', 'continue');
        const d1 = await day();
        if (d1 === d0) note('input', `the autoplayer at ${FAST}x played no day in 3 s (day ${d0})`);
        // A jump ahead with it on plays every day asked, unless a retirement ends the run.
        const r0 = await run();
        await page.jump(60);
        await sleep(300);
        const d2 = await day();
        if ((await run()) === r0 && !(await exists('[data-testid="summary"]')) && d2 !== d1 + 60) note('input', `a 60-day jump with the autoplayer on went day ${d1} -> ${d2}`);
        await moments(await look());
        if (await exists('[data-testid="summary"]')) await click('[data-testid="continue"]', 'continue');
        await capture('autoplay-on');
        await page.cheats();
        await click('#autoplay-toggle', 'autoplay off');
        const said = await noticeText();
        const name = (said.match(/saved checkpoint "([^"]+)"/) ?? [])[1];
        if (!name) note('input', `autoplay Off saved no checkpoint: "${said.slice(0, 120)}"`);
        await page.debugMenu();
        const rows = await evaluate(`[...document.querySelectorAll('[data-testid="checkpoints"] .checkpoint')].map((p) => ({ text: p.textContent, off: p.querySelector('.checkpoint-load')?.disabled ?? true }))`);
        await capture('autoplay-checkpoints');
        const row = rows.find((r) => name && r.text.includes(name));
        if (name && !row) note('input', `checkpoint "${name}" not listed in Options`);
        else if (row?.off) note('input', `checkpoint "${name}" listed with its Load off`);
        if (row && !row.off) {
          const want = await day();
          await click('[data-testid="checkpoints"] .checkpoint .checkpoint-load', 'load checkpoint');
          await sleep(1500);
          await waitFor(READY, 'the page after a checkpoint load', 30000);
          await evaluate(FRAMES);
          await moments(await look());
          if ((await day()) !== want) note('input', `a checkpoint loaded to day ${await day()}, saved on day ${want}`);
        }
      } catch (e) {
        note('input', `autoplayer probe: ${String(e).slice(0, 160)}`);
      }
      try {
        await page.debugMenu();
        if (await evaluate(`document.getElementById('cheats-toggle')?.checked`)) await click('#cheats-toggle', 'cheats off');
      } catch {}
    };
    /** Scenario speculator_crowd (162): five speculators, played on to their first burst
     * (10-day jumps): the Recent Activity line names the target and the splash, the card's
     * count, the tracker's and the burst's pools agree, each market's pool reads the same
     * on the card and in Launch Pads' Markets (with Market Awareness), and no pool reads 0
     * while above 0 (165: "<0.1"). */
    const speculatorProbe = async (when) => {
      const burst = `!!document.querySelector('[data-testid="events-activity"] li[data-kind="speculator_burst"]')`;
      try {
        // One good a pad, as the scenario says: four pads on Helium-3 never fill from its stock,
        // so nothing launches and no burst comes.
        await panel('launch_pads');
        const goods = ['he3', 'titanium', 'circuits', 'propellant'];
        for (let i = 0; i < goods.length; i++) if (await exists(`.card.pad[data-pad="${i}"] select`)) await setValue(`.card.pad[data-pad="${i}"] select`, goods[i]);
        for (let i = 0; i < 45 && !(await evaluate(burst)); i++) {
          await page.jump(10);
          await sleep(150);
          await page.readStory();
          if (await exists('[data-testid="summary"]')) break;
        }
        if (!(await evaluate(burst))) return note('input', `${when}: no speculator burst by day ${await day()}`);
        const line = await evaluate(`document.querySelector('[data-testid="events-activity"] li[data-kind="speculator_burst"]').textContent`);
        // After its date; the chip's SVG title repeats the good's name in the text, unseen.
        if (!/^Year \d+, day \d+: Speculator surge: [\d.,KM]+ speculators target .+, [\d.,KM]+ more spill onto the other markets$/.test(line.trim())) note('text', `${when}: the burst line reads "${line}"`);
        await panel('adversaries');
        await capture(`scenario-${when}-burst`);
        const card = await evaluate(`(() => {
          const c = document.querySelector('[data-testid="adversary-speculators"]');
          const pools = Object.fromEntries([...document.querySelectorAll('[data-testid="speculator-pools"] tr')].map((tr) => [tr.children[0].textContent.trim(), tr.children[1].textContent.trim()]));
          return { count: c?.dataset.count ?? null, name: c?.querySelector('[data-testid="adversary-count-speculators"]')?.textContent ?? '',
            tracker: document.querySelector('[data-testid="adversary-tracker"] [data-adversary="speculators"] .adv-row-count')?.textContent ?? null, pools };
        })()`);
        if (card.name !== `Speculators: ${card.count}`) note('text', `${when}: the card reads "${card.name}" with ${card.count} speculators`);
        if (card.tracker !== null && card.tracker !== card.count) note('text', `${when}: the tracker reads ${card.tracker}, the card ${card.count}`);
        const pools = Object.entries(card.pools);
        if (!pools.length) note('text', `${when}: no speculator pools on the card after a burst`);
        for (const [good, t] of pools) if (!/^Speculators: (<0\.1|[\d.,KM]+)$/.test(t) || t === 'Speculators: 0') note('text', `${when}: ${good}'s pool reads "${t}"`);
        await panel('launch_pads');
        const markets = await evaluate(`(() => {
          const t = document.querySelector('[data-panel="launch_pads"] .grid-table');
          const heads = [...(t?.querySelectorAll('thead th') ?? [])].map((th) => th.textContent.trim());
          const col = heads.indexOf('Speculators');
          return col < 0 ? null : Object.fromEntries([...t.querySelectorAll('tbody tr')].map((tr) => [tr.children[0].textContent.trim(), tr.children[col].textContent.trim()]));
        })()`);
        if (markets) for (const [good, t] of pools) if (markets[good] !== undefined && `Speculators: ${markets[good]}` !== t) note('text', `${when}: ${good}'s pool reads "${t}" on the card, "${markets[good]}" in Markets`);
        await capture(`scenario-${when}-markets`);
      } catch (e) {
        note('input', `${when}: speculator probe: ${String(e).slice(0, 160)}`);
      }
    };
    /** The saved debug checkpoints (193; 204, first pass only, ~25 s): each Act 1 one
     * through Set current quest, and each named one through Start from, lands on its
     * index row's quest, run and day, paused, with no popup from an earlier quest and no
     * scene; then a quest with no checkpoint (the chain's last): while its scout plays,
     * a speed and Autoplay On are refused, and Stop ends it, said so. */
    const savedCheckpointProbe = async () => {
      phase('the saved checkpoints');
      const where = () =>
        evaluate(`({ quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null, day: Number(document.getElementById('day')?.dataset.day),
          run: document.getElementById('run')?.textContent ?? '', speed: document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null,
          popup: document.querySelector('[data-testid="story-modal"]')?.dataset.quest ?? null, scene: !!document.querySelector('[data-testid="scene"]') })`);
      const reloaded = async (go, what) => {
        await evaluate('window.__stale = true');
        await go();
        await waitFor('!window.__stale', `the reload to ${what}`, 15000);
        await waitFor(READY, `the page at ${what}`, 15000);
        await sleep(600);
        await evaluate(FRAMES);
      };
      try {
        await page.cheats();
        const index = await evaluate(`fetch('checkpoints/index.json').then((r) => r.json())`);
        for (const c of index) {
          await page.debugMenu();
          if (c.named) await reloaded(() => click(`.saved-checkpoint[data-checkpoint="${c.id}"]`, `start from ${c.id}`), c.id);
          else {
            const label = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === ${q(c.quest)})?.textContent ?? ''`);
            if (!/checkpoint/.test(label) || /stale/.test(label)) note('input', `Set current quest's ${c.quest} reads "${label}" (a checkpoint, not stale, expected)`);
            await reloaded(() => setValue('#set-quest', c.quest), c.id);
          }
          const w = await where();
          await capture(`checkpoint-${c.id}`);
          if ((!c.named && w.quest !== c.quest) || w.day !== c.day || !w.run.includes(String(c.run)))
            note('input', `checkpoint ${c.id} loaded at ${w.quest} run "${w.run}" day ${w.day} (its index: ${c.quest}, run ${c.run}, day ${c.day})`);
          if (w.speed !== '0') note('input', `checkpoint ${c.id} loaded unpaused (${w.speed})`);
          if ((w.popup && w.popup !== c.quest) || w.scene) note('text', `checkpoint ${c.id} loaded under ${w.scene ? 'a scene' : `${w.popup}'s popup`}`);
          await page.readStory();
          await page.cheats();
        }
        await page.debugMenu();
        const last = await evaluate(`[...document.querySelectorAll('#set-quest option')].filter((o) => o.value && !/checkpoint/.test(o.textContent)).at(-1)?.value ?? null`);
        if (last) {
          await setValue('#set-quest', last);
          await sleep(300);
          if ((await evaluate(`document.getElementById('pilot-status')?.dataset.running`)) === '1') {
            await evaluate(`document.querySelector('#speeds button[data-speed="10"]').click(); document.getElementById('autoplay-toggle')?.click()`);
            await sleep(300);
            const w = await where();
            const on = await evaluate(`document.getElementById('autoplay')?.dataset.on`);
            if (w.speed !== '0' || on !== '0') note('input', `Set current quest's scout (${last}) let a speed or Autoplay On through (speed ${w.speed}, autoplay ${on})`);
            await click('#pilot-stop', 'stop the scout');
            await waitFor(`document.getElementById('pilot-status')?.dataset.running === '0'`, 'the scout stopped', 10000);
            if (!/stopped/.test(await noticeText())) note('input', `Stop during Set current quest's scout: "${(await noticeText()).slice(0, 120)}"`);
          } else note('input', `Set current quest (${last}): no scout showed running`);
        }
      } catch (e) {
        note('input', `saved checkpoints probe: ${String(e).slice(0, 160)}`);
      }
      try {
        await page.debugMenu();
        if (await evaluate(`document.getElementById('cheats-toggle')?.checked`)) await click('#cheats-toggle', 'cheats off');
      } catch {}
    };
    await autoplayProbe();
    if (seed === seeds[0]) await savedCheckpointProbe();
    await act2Probe();
    phase('the debug scenarios');
    // Every debug-menu scenario, every panel it shows, a few days played. The list is in
    // the Debug fold, closed again once Options remounts: open it before reading.
    await panel('options');
    if (!(await exists('#scenario'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    // story_acts first: the autopilot's Everything below plays on from the last one, and
    // story_acts' chain quests are marked done with no game behind them (no ending in
    // three minutes; 082).
    const scenarios = (await evaluate(`[...document.querySelectorAll('#scenario option')].map((o) => o.value)`)).sort(
      (a, b) => (b === 'story_acts') - (a === 'story_acts'),
    );
    if (!scenarios.length) note('input', 'the debug menu listed no scenarios: none audited');
    for (const sc of scenarios) {
      await panel('options');
      if (!(await exists('#scenario'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
      await setValue('#scenario', sc);
      await click('#start-scenario', `start ${sc}`);
      await sleep(300);
      await knownFrame(`the debug scenario ${sc}'s start`);
      // A day-0 scenario is a new game: Act 1's scene plays first (Skip intro is off under
      // the harness). Read through it, or it holds the clock: no day played, no breakdown,
      // and the autopilot's Everything refused (204).
      await capture(`scenario-${sc}-start`);
      for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) await click('[data-testid="scene"]', 'scene slide');
      await moments(await look());
      // A scenario's pads start with No cargo: point each at Helium-3 so they load.
      if (await exists('.nav-tile[data-nav="launch_pads"]')) {
        await panel('launch_pads');
        const empty = await evaluate(`[...document.querySelectorAll('.card.pad select')].map((x, i) => (x.value === '' ? i : -1)).filter((i) => i >= 0)`);
        for (const i of empty) await setValue(`.card.pad[data-pad="${i}"] select`, await evaluate(padGood(i)));
      }
      await speed(10);
      await sleep(1500);
      await speed(0);
      // A popup that came meanwhile (late_unlocks' Burnout at day 300) refuses every action
      // until read (112): read it before the probes.
      await moments(await look());
      for (const id of (await look()).nav) {
        await panel(id);
        await capture(`scenario-${sc}-${id}`);
      }
      // Every scenario's breakdowns (at_cap's lost-to-cap rows, rich's spending); the late
      // panels' scenario also switches cargo on its loaded pads and reads unread counts.
      await breakdownProbe(sc);
      if (sc === 'everything') {
        // Its career holds Accelerated Scheduling's flag: the program frame above 10x.
        await frameProbe(200, sc);
        await takeoverProbe(sc);
        await projectProbe(sc);
      }
      if (sc === 'cortex') await cortexProbe(sc);
      if (sc === 'speculator_crowd') await speculatorProbe(sc);
      if (sc === 'late_unlocks') {
        await padProbe(sc);
        await unreadProbe(sc);
        await popupProbe(sc);
      }
    }
    phase("the autopilot's Everything");
    // The later acts (the Saga draft): the debug autopilot's "Everything" plays this game
    // to the ending, then every panel it opened is audited (16 tiles and the calendar in
    // the left column).
    try {
      heapBeforeEnd = heap.length;
      const t0 = Date.now();
      await page.autopilot('end');
      // The autopilot's fleets don't beat the arrival's three waves (232): 2.11 Silenced is the
      // wall the autopilot plays against until its budget (~8 minutes of falls in the page;
      // 227). Reaching it is the game's end for now: the autopilot is stopped there.
      const WALL = 'qsilenced';
      const atWall = `document.querySelector('[data-testid="quest"]')?.dataset.quest === ${q(WALL)}`;
      await waitFor(`!window.hhDebug.pilot.running || ${atWall}`, 'the autopilot to the end', 180000);
      const walled = await evaluate(atWall);
      if (walled) {
        await evaluate('window.hhDebug.stop()');
        await waitFor(`!window.hhDebug.pilot.running`, 'the autopilot stopped', 30000);
        await sleep(500);
        while (await exists('[data-testid="arrival-continue"], [data-testid="timeline-summary"], [data-testid="scene"], [data-testid="story-modal"], [data-testid="summary"]')) {
          if (await exists('[data-testid="arrival-continue"]')) {
            await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 120000);
            await click('[data-testid="arrival-continue"]', 'the arrival Continue');
          } else if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]', 'the timeline summary Continue');
          else if (await exists('[data-testid="summary"]')) await click('[data-testid="continue"]', 'the run summary Continue');
          else await page.readStory();
          await sleep(300);
        }
      }
      if (Date.now() - t0 > 60000) note('frame', `the autopilot's Everything took ${Math.round((Date.now() - t0) / 1000)} s`);
      // The outcome shows in the Dyson panel once won (no Ending modal since 170: Matt, 165).
      if ((await look()).nav.includes('dyson')) await panel('dyson');
      if (walled) ended = 'wall';
      else if (!(await exists('[data-testid="ending"]'))) note('input', `the autopilot's Everything ended without the ending: ${(await page.pilotText()).slice(0, 120)}`);
      else ended = true;
      await knownFrame("the debug autopilot's ending");
      // The outcome is the Epilogue's story, not Saga.tsx's stand-in (165: Overload's setup, then the stand-in).
      const endText = await evaluate(`document.querySelector('[data-testid="ending"]')?.textContent ?? ''`);
      const epilogue = JSON.parse(readFileSync(resolve(here, '../../content/events.json'), 'utf-8')).find((e) => e.id === 'qepilogue')?.story ?? '';
      if (ended === true && !endText.startsWith(epilogue.split('\n')[0].trim())) note('text', `the Ending reads "${endText.slice(0, 80)}", not the Epilogue's outcome`);
      await capture('ending');
      await sleep(300);
      await moments(await look());
      for (const id of (await look()).nav) {
        await panel(id);
        await capture(`saga-${id}`);
      }
    } catch (e) {
      note('input', `the autopilot to the end: ${String(e).slice(0, 160)}`);
    }
    // A second tab on the same save: the first stands down with a notice.
    if (seed === seeds[0] && width === widths[0]) {
      const t = await send('Target.createTarget', { url });
      // The new tab must load and save before this one hears of it: up to 10 s on a
      // loaded box.
      let told = '';
      for (let i = 0; i < 20 && !/another tab/.test(told); i++) {
        await sleep(500);
        told = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
      }
      if (!/another tab/.test(told)) note('input', `a second tab on the same game: the first was not told (${told})`);
      // Close it first: a headless background tab never paints, so no screenshot.
      await send('Target.closeTarget', { targetId: t.result?.targetId });
      await sleep(500);
      // It sat behind the other tab meanwhile (headless keeps it "visible"): no frames is no gap.
      await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
      await capture('second-tab');
    }
    // Site data blocked (every localStorage touch throws): the game still loads and plays,
    // and says nothing is being kept. First pass only.
    if (seed === seeds[0] && width === widths[0]) {
      const s = await send('Page.addScriptToEvaluateOnNewDocument', {
        source: `Object.defineProperty(window, 'localStorage', { get() { throw new DOMException('blocked', 'SecurityError'); } });`,
      });
      try {
        await evaluate('window.__stale = true');
        await send('Page.navigate', { url });
        await waitFor('!window.__stale', 'the navigation');
        await waitFor(READY, 'the page with storage blocked', 15000);
        await speed(10);
        await sleep(1200);
        await speed(0);
        const said = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
        if (!/Autosave failed/.test(said)) note('text', `storage blocked: no autosave notice (notice "${said.slice(0, 80)}")`);
        await capture('storage-blocked');
      } catch (e) {
        note('console', `storage blocked: ${String(e).slice(0, 160)}`);
      }
      await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: s.result?.identifier });
      while (b.errors.length) b.errors.shift(); // the blocked page's own warnings are expected
      await load(); // storage back: the steps below write to it
    }
    phase("every building's card");
    // Every building's card (`?all-cards`), in both themes, screen by screen: the pictures
    // all load at 96 px and nothing on a card overflows or sits under its picture.
    const allUrl = url + (url.includes('?') ? '&' : '?') + 'all-cards';
    for (const t of [theme, theme === 'dark' ? 'light' : 'dark']) {
      await evaluate(`localStorage.setItem('hh.theme', ${q(t)})`);
      await evaluate('window.__stale = true');
      await send('Page.navigate', { url: allUrl });
      await waitFor('!window.__stale', 'the navigation');
      await waitFor(READY, 'the page', 30000);
      await speed(0);
      await panel('buildings');
      await waitFor(`[...document.images].every((i) => i.complete)`, 'the card pictures');
      const screens = await evaluate(`Math.ceil(document.querySelector('.col-mid').scrollHeight / document.querySelector('.col-mid').clientHeight)`);
      for (let i = 0; i < screens; i++) {
        await evaluate(`document.querySelector('.col-mid').scrollTop = ${i} * document.querySelector('.col-mid').clientHeight`);
        await sleep(150);
        await capture(`all-cards-${t}-${i + 1}`);
      }
      const missing = artIds.filter((id) => !artSeen.has(id));
      if (missing.length) note('assets', `card pictures never shown loaded (${t}): ${missing.join(', ')}`);
    }
    await evaluate(`localStorage.setItem('hh.theme', ${q(theme)})`);
    }
  } catch (e) {
    note('console', `the pass stopped: ${String(e).slice(0, 300)}`);
    await capture('failure').catch(() => {});
  }
  const grown = (Math.max(...heap.slice(0, heapBeforeEnd)) - heap[0]) / 1e6;
  if (grown > HEAP_GROWTH_MB) note('memory', `JS heap grew ${grown.toFixed(1)} MB over the pass`);
  const grownEnded = (Math.max(...heap) - heap[0]) / 1e6;
  if (grownEnded > HEAP_ENDED_MB) note('memory', `JS heap grew ${grownEnded.toFixed(1)} MB with the finished career`);
  // A pass that never reached the ending is its own kind: 071-082 stalled unnoticed.
  if (!ended) note('ending', `the pass never reached the ending (last moment ${shots.at(-1)?.name ?? 'none'})`);
  // A contact sheet per width: its screenshots on one page, captured whole.
  for (const v of [{ dir, tag, shots }, ...views]) {
    const sheet = resolve(v.dir, 'contact.html');
    writeFileSync(
      sheet,
      `<!doctype html><style>body{margin:0;font:12px sans-serif;display:grid;grid-template-columns:repeat(4,1fr);gap:4px;width:2400px}figure{margin:0}img{width:100%;border:1px solid #888}</style>` +
        v.shots.map((s) => `<figure><img src="${s.file}"><figcaption>${s.file} (day ${s.day})</figcaption></figure>`).join(''),
      { encoding: 'utf-8' },
    );
    try {
      await send('Emulation.setDeviceMetricsOverride', { width: 2400, height: 1200, deviceScaleFactor: 1, mobile: false });
      await send('Page.navigate', { url: pathToFileURL(sheet).href });
      await sleep(1500);
      const r = await send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: true });
      writeFileSync(resolve(outDir, `contact-${v.tag}.png`), Buffer.from(r.result.data, 'base64'));
    } catch {}
  }
  b.close();
  const heapMb = heap.map((h) => Math.round(h / 1e5) / 10);
  const art = artIds.filter((id) => artSeen.has(id));
  const also = views.map((v) => ({ width: v.width, theme: v.theme, moments: v.shots.length }));
  report.passes.push({ seed, width, theme, also, ended, moments: shots.length, heapMb, art: art.length, findings, seconds: Math.round((Date.now() - passStarted) / 1000) });
  // Known won't-fix rows print but don't fail the run.
  const counted = findings.filter((f) => !f.known).length;
  failures += counted;
  console.log(`${tag}${also.map((a) => ` (+${a.width} ${a.theme})`).join('')}: ${elapsed()} (captures ${Math.round(captureMs / 1000)} s${views.length ? `, at the other widths ${Math.round(otherMs / 1000)} s` : ''}), ${ended === 'wall' ? 'reached 2.11 Silenced (the arrival not beaten)' : ended ? 'reached the ending' : 'NEVER REACHED THE ENDING'}, ${shots.length} moments, heap ${heapMb[0]}..${Math.max(...heapMb)} MB, card art ${art.length}/${artIds.length} seen, ${counted} findings${findings.length > counted ? ` (+${findings.length - counted} known)` : ''}`);
  for (const f of findings) console.log(`  ${f.kind.padEnd(8)} m${f.moment} d${f.day} ${f.what}${f.known ? ` [known: ${f.known}]` : ''}`);
}

/** HH_PACE=<seconds>: a first visit left at 1x for that long, untouched but for a story
 * page turned every 10 s, a screenshot every 15 s and the day each time: what a new
 * player sees while reading, at real speed. */
async function pace(seconds) {
  const dir = resolve(outDir, 'pace');
  mkdirSync(dir, { recursive: true });
  const b = await launch(widths[0]);
  await b.send('Page.navigate', { url });
  const t0 = Date.now();
  const days = [];
  // The opening's story modal holds the clock (074): a page turned every 10 s, as a reader
  // would, so the clock gets to run (before 090 it sat at Day 0 throughout).
  let lastTurn = Date.now();
  for (let i = 0; Date.now() - t0 < seconds * 1000; i++) {
    while (Date.now() - t0 < i * 15_000) {
      await sleep(1000);
      if (Date.now() - lastTurn >= 10_000) {
        lastTurn = Date.now();
        await b.evaluate(`document.querySelector('[data-testid="story-next"]')?.click()`).catch(() => {});
      }
    }
    const d = await b.evaluate(`document.getElementById('day')?.textContent ?? ''`).catch(() => '');
    days.push(`${Math.round((Date.now() - t0) / 1000)} s: ${d}`);
    const r = await b.send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(resolve(dir, `${String(i).padStart(2, '0')}.png`), Buffer.from(r.result.data, 'base64'));
  }
  const errs = b.errors.splice(0);
  b.close();
  console.log(`pace: ${days.join(', ')}${errs.length ? `; errors: ${errs.join(' | ')}` : ''}`);
  failures += errs.length;
  report.pace = { days, errors: errs };
}

/** HH_LONG=<minutes>: one career played that long at 10x (Sell Cloud Compute in Program
 * 1, every summary continued, a reload every 2 minutes, the theme flipped every 3): each
 * minute the JS heap, the DOM size, the save's size and the worst frame gap; a finding
 * on heap or DOM growth past the first minute's, a frame gap, a save over 2 MB or an error. */
async function longRun(minutes) {
  const dir = resolve(outDir, 'long');
  mkdirSync(dir, { recursive: true });
  const b = await launch(widths[0]);
  const { evaluate, send } = b;
  const findings = [];
  const rows = [];
  const until = async (expr, ms = 30000) => {
    for (const end = Date.now() + ms; Date.now() < end; await sleep(100)) if (await evaluate(expr)) return true;
    return false;
  };
  const js = (s) => evaluate(`(() => { ${s} })()`);
  const open = async () => {
    await evaluate('window.__stale = true');
    await send('Page.navigate', { url });
    await until('!window.__stale');
    await until(READY);
    await evaluate(FRAMES);
  };
  await open();
  await js(`for (let i = 0; i < 40; i++) document.querySelector('[data-testid="story-next"]')?.click()`);
  if (AUTOPLAY) {
    // Cheats on (the toolbar's gate), the player picked; the loop below keeps it On.
    await js(`document.querySelector('.nav-tile[data-nav="options"]').click()`);
    await sleep(200);
    await js(`document.querySelector('[data-testid="debug"] .fold-head')?.click()`);
    await sleep(200);
    await js(`const c = document.getElementById('cheats-toggle'); if (c && !c.checked) c.click();`);
    await sleep(200);
    await js(`const s = document.getElementById('autoplay-player'); if (s) { s.value = ${q(AUTOPLAY)}; s.dispatchEvent(new Event('change', { bubbles: true })); }`);
  } else {
    await js(`document.querySelector('.nav-tile[data-nav="commands"]').click()`);
    await sleep(200);
    await js(`document.querySelector('[data-testid="add-cloud_compute"]')?.click()`);
  }
  await js(`document.querySelector('#speeds button[data-speed="${FAST}"]').click()`);
  const t0 = Date.now();
  let lastReload = t0;
  let lastTheme = t0;
  let minute = 0;
  while (Date.now() - t0 < minutes * 60_000) {
    await sleep(2000);
    // Story texts, summaries and an empty program after a new run: as a player would.
    await js(`for (let i = 0; i < 40; i++) document.querySelector('[data-testid="story-next"]')?.click();
      document.querySelector('[data-testid="continue"]')?.click();
      if (${!AUTOPLAY}) {
        if (!document.querySelector('.lines li') && document.querySelector('[data-panel="commands"]')) document.querySelector('[data-testid="add-cloud_compute"]')?.click();
        if (!document.querySelector('[data-panel="commands"]')) document.querySelector('.nav-tile[data-nav="commands"]')?.click();
      } else if (document.getElementById('autoplay')?.dataset.on === '0') document.getElementById('autoplay-toggle')?.click();
      if (document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed !== '${FAST}') document.querySelector('#speeds button[data-speed="${FAST}"]').click();`);
    if (Date.now() - lastTheme > 180_000) {
      lastTheme = Date.now();
      await js(`localStorage.setItem('hh.theme', document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark'); document.documentElement.dataset.theme = localStorage.getItem('hh.theme')`);
      // The autoplayer Off (a checkpoint saved) and the loop's next pass On again.
      if (AUTOPLAY) await js(`document.getElementById('autoplay-toggle')?.click()`);
    }
    if (Date.now() - lastReload > 120_000) {
      lastReload = Date.now();
      await open();
    }
    if (Date.now() - t0 < (minute + 1) * 60_000) continue;
    minute++;
    await send('HeapProfiler.collectGarbage').catch(() => {});
    const heap = (await send('Runtime.getHeapUsage')).result?.usedSize ?? 0;
    const row = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0;
      return { day: document.getElementById('day').textContent, run: document.getElementById('run').textContent,
        nodes: document.getElementsByTagName('*').length, saveKb: Math.round((localStorage.getItem('hh.save') ?? '').length / 1024),
        checkpointsKb: Math.round((localStorage.getItem('hh.checkpoints') ?? '').length / 1024), autoplay: document.getElementById('autoplay')?.dataset.on ?? '-',
        notice: (document.getElementById('notice')?.textContent ?? '').slice(0, 80), worstFrame: Math.round(w) }; })()`);
    rows.push({ minute, heapMb: Math.round(heap / 1e5) / 10, ...row });
    const r = await send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(resolve(dir, `${String(minute).padStart(2, '0')}.png`), Buffer.from(r.result.data, 'base64'));
    console.log(`long: ${JSON.stringify(rows.at(-1))}`);
  }
  const errs = b.errors.splice(0);
  b.close();
  const first = rows[0];
  const last = rows.at(-1);
  if (first && last) {
    if (last.heapMb - first.heapMb > HEAP_GROWTH_MB / 2) findings.push(`heap grew ${first.heapMb} -> ${last.heapMb} MB`);
    if (last.nodes > first.nodes * 2 + 200) findings.push(`DOM grew ${first.nodes} -> ${last.nodes} elements`);
    if (last.saveKb > 2048) findings.push(`the save is ${last.saveKb} KB`);
    // localStorage holds about 5 MB (UTF-16: ~2.5 M characters on some browsers).
    for (const r of rows) if (r.saveKb + r.checkpointsKb > 4096) findings.push(`minute ${r.minute}: the save and checkpoints hold ${r.saveKb + r.checkpointsKb} KB`);
    for (const r of rows) if (/could not|failed/i.test(r.notice)) findings.push(`minute ${r.minute}: notice "${r.notice}"`);
    if (AUTOPLAY && rows.every((r) => r.day === first.day && r.run === first.run)) findings.push('the autoplayer never moved the day');
    for (const r of rows) if (r.worstFrame > FRAME_MS) findings.push(`minute ${r.minute}: a ${r.worstFrame} ms frame gap`);
  }
  for (const e of errs) findings.push(`console: ${e}`);
  report.long = { rows, findings };
  failures += findings.length;
  for (const f of findings) console.log(`  long: ${f}`);
}

if (process.env.HH_PACE) await pace(Number(process.env.HH_PACE));
else if (process.env.HH_LONG) await longRun(Number(process.env.HH_LONG));
else {
  // One career per seed (126), each moment audited and shot at every width in the seed's
  // theme. The played width j and the theme cycle so that, with the defaults, the probes
  // meet every width and every width meets each theme: 11 at 1280 light, 12 at 1920 light,
  // 13 at 1920 dark (a pass's late screens again in the other theme, as before).
  for (const [i, seed] of seeds.entries()) {
    const j = (i + Math.floor(i / widths.length)) % widths.length;
    await pass(seed, widths[j], themes[(i + j) % themes.length], widths.filter((_, k) => k !== j));
  }
}
writeFileSync(resolve(outDir, 'report.json'), JSON.stringify(report, null, 1), { encoding: 'utf-8' });
const short = report.passes.filter((p) => !p.ended).length;
if (short) console.log(`qa: ${short} of ${report.passes.length} passes NEVER REACHED THE ENDING`);
console.log(`qa: ${failures} findings over ${report.passes.length} passes; ${outDir}`);
process.exit(failures ? 1 : 0);
