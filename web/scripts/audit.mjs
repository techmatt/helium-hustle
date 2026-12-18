// The in-page checks qa.mjs runs at each moment (its header lists them: overflow, hidden,
// text, assets...), and the frame-gap recorder. Shared with item scripts (252's drive.mjs):
// `evaluate(AUDIT)` returns `[{ kind, what }]`; `evaluate(FRAMES)` once, then read
// `window.__qaFrames.worst` (ms) and zero it.
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
/** The building cards' pictures (`src/assets/buildings/<id>.webp`). */
export const artIds = readdirSync(resolve(here, '../src/assets/buildings')).filter((f) => f.endsWith('.webp')).map((f) => f.slice(0, -5));
/** Cards with no picture drawn yet (placeholder art, not a finding): content buildings with
 * no WebP. A card whose picture exists but isn't shown still is. */
const NO_ART = JSON.parse(readFileSync(resolve(here, '../../content/buildings.json'), 'utf-8')).map((b) => b.id).filter((id) => !artIds.includes(id));
/** Each finding on screen now: `{ kind, what }`. */
export const AUDIT = `(() => {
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
    // 399: a name titled as the pointer enters, only while cut (the nav tiles, 398), counts.
    const tooltip = (el.closest('[title],[data-tip]')?.dataset.tip ?? el.closest('[title]')?.getAttribute('title') ?? el.closest('[data-hover-title]')?.dataset.hoverTitle ?? el.closest('[data-help-note]')?.dataset.helpNote) ?? '';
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
    // 399: Text mode's colored copy (aria-hidden) scrolls under the text area by design: a
    // long line runs past its clip as the text area's own does.
    if (el.closest('[data-testid="text-editor-colors"]')) continue;
    if (![...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue;
    const r = el.getBoundingClientRect();
    for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
      const o = getComputedStyle(p).overflowX;
      if (o !== 'hidden' && o !== 'clip') continue;
      const pr = p.getBoundingClientRect();
      const inner = pr.left + p.clientLeft + p.clientWidth;
      // 399: as for a box's own clip, a tooltip carrying the whole text makes the cut fine.
      const hover = ((el.closest('[title],[data-tip]')?.dataset.tip ?? el.closest('[title]')?.getAttribute('title')) ?? '').toLowerCase();
      const own = (el.textContent ?? '').trim().toLowerCase();
      if (own && hover.includes(own)) break;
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
    // Text cut by the name's ellipsis still has rects past its box (341): clip to the box.
    const nb = name.getBoundingClientRect();
    for (const r of range.getClientRects()) if (r.width && a.left < Math.min(r.right, nb.right) - 0.5 && a.right > Math.max(r.left, nb.left) + 0.5 && a.top < r.bottom - 0.5 && a.bottom > r.top + 0.5) { out.push({ kind: 'hidden', what: 'a dot over the tile name: ' + label(d.parentElement) }); break; }
  }
  // A takeover's strip dated unlike the status bar under it (292: "Year 1, day 32" over
  // "2120, day 32").
  const stripDay = document.querySelector('.takeover-day');
  const barDay = document.getElementById('day');
  if (stripDay && barDay && shown(stripDay) && stripDay.textContent.trim() !== barDay.textContent.trim())
    out.push({ kind: 'text', what: 'the takeover strip dated "' + stripDay.textContent.trim() + '", the status bar "' + barDay.textContent.trim() + '"' });
  // A signed number colored against its sign: a "−3" in green, a "+3" in red.
  for (const el of document.querySelectorAll('.pos, .neg')) {
    // Boredom rising is bad news: its rate reads red by design. An effect line's item is
    // colored by whether it helps the player (289: "−30% Ideology fade" green), not its sign.
    if (!shown(el) || el.children.length || el.closest('[data-res="boredom"], [data-breakdown="boredom"], .effect-item')) continue;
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
  for (const s of document.querySelectorAll('[data-card-status][data-tip]')) {
    const a = s.textContent.match(/(<?\\d+)%/), b = s.dataset.tip.match(/(<?\\d+)%/);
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
  // Text drawn over other text (252: Earth Tech's node labels at 1280 ran into each other,
  // "seen in timelinseen in timeline 1"). Each text node's glyph boxes, against every other
  // element's; overlays meant to sit over the page (a modal, a scene, a key-beat banner, a
  // hover card, a tooltip) count only against text in the same overlay. A pair counts only
  // where one of the two is on top there (nothing opaque between them and the eye).
  const OVERLAY = '.modal-back, .modal, [role="dialog"], [data-testid="scene"], .kbeats, .et-card, .et-popup, .tl-card, .cx-tip, [role="tooltip"], .tooltip';
  const boxes = [];
  // What of an element shows: the window cut by every clipping (scrolling) ancestor.
  const clipCache = new Map();
  const clipOf = (el) => {
    if (!el || el === document.body) return { left: 0, top: 0, right: W, bottom: H };
    if (clipCache.has(el)) return clipCache.get(el);
    const up = clipOf(el.parentElement);
    const cs = getComputedStyle(el);
    let c = up;
    if (cs.overflowX !== 'visible' || cs.overflowY !== 'visible') {
      const r = el.getBoundingClientRect();
      c = { left: Math.max(up.left, r.left), top: Math.max(up.top, r.top), right: Math.min(up.right, r.right), bottom: Math.min(up.bottom, r.bottom) };
    }
    // A fixed element (a banner, the status bar) is cut by the window only.
    if (cs.position === 'fixed') c = { left: 0, top: 0, right: W, bottom: H };
    clipCache.set(el, c);
    return c;
  };
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    const el = n.parentElement;
    // SVG text counts (the Timeline view's Now and Arrival labels, 252); an icon's <title> isn't drawn.
    if (!el || !n.textContent.trim() || el.closest('canvas, script, style, option, select, textarea, title, desc, defs')) continue;
    // A closed dropdown's body isn't drawn.
    const det = el.closest('details');
    if (det && !det.open && !el.closest('summary')) continue;
    const cs = getComputedStyle(el);
    if (cs.visibility === 'hidden' || Number(cs.opacity) === 0) continue;
    const clip = clipOf(el);
    const range = document.createRange();
    range.selectNodeContents(n);
    for (const g of range.getClientRects()) {
      const r = { left: Math.max(g.left, clip.left), top: Math.max(g.top, clip.top), right: Math.min(g.right, clip.right), bottom: Math.min(g.bottom, clip.bottom), height: g.height };
      if (r.right - r.left < 2 || r.bottom - r.top < 2) continue;
      boxes.push({ el, r, layer: el.closest(OVERLAY) });
    }
  }
  if (boxes.length < 6000) {
    const seen = new Set();
    for (let i = 0; i < boxes.length; i++) {
      const a = boxes[i];
      for (let j = i + 1; j < boxes.length; j++) {
        const b = boxes[j];
        if (a.el === b.el || a.el.contains(b.el) || b.el.contains(a.el) || a.layer !== b.layer) continue;
        const w = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left);
        const h = Math.min(a.r.bottom, b.r.bottom) - Math.max(a.r.top, b.r.top);
        // More than a sliver: a few pixels each way and a third of the smaller line's height.
        if (w < 3 || h < Math.min(a.r.height, b.r.height) / 3) continue;
        const x = Math.max(a.r.left, b.r.left) + w / 2, y = Math.max(a.r.top, b.r.top) + h / 2;
        const top = document.elementFromPoint(x, y);
        if (!top || !(a.el.contains(top) || top.contains(a.el) || b.el.contains(top) || top.contains(b.el))) continue;
        const key = label(a.el) + '|' + label(b.el);
        if (seen.has(key)) continue;
        seen.add(key);
        out.push({ kind: 'overlap', what: 'text over text at ' + Math.round(x) + ',' + Math.round(y) + ': ' + label(a.el) + ' and ' + label(b.el) });
      }
    }
  }
  return out;
})()`;

/** Frame gaps: a rAF loop that keeps the worst gap since the last read (visible page only). */
export const FRAMES = `(() => {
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
