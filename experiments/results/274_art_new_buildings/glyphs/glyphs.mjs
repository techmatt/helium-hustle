// 274's glyph candidates in 026/098's chip style: a 24-unit grid drawn by hand, solid fills, a
// stroked part in `currentColor` (the chip's ink), `BG` a knock-out filled with the chip's own
// color. Research glyphs (keys `<research id>.<n>`) for the research items with none, and chip
// glyphs (keys `<resource id>.<n>`) for the resources whose chip is a plain square.
//
// `node experiments/results/274_art_new_buildings/glyphs/glyphs.mjs` writes, for every key:
//   art/new_buildings_art_r1/glyphs/<id>.<n>.svg   the bare glyph, as src/assets/research/ ships it
//   art/pickers/new_buildings_art_r1/<id>-<n>.svg  the picker image: the chip at 96, 44, 22 and 14 px
//                                                  on the dark card and 44 and 22 px on the light
import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, '..', '..', '..', '..');

const S = (d, w = 2.2) => `<path d="${d}" fill="none" stroke="currentColor" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;
const rot = (inner, deg, cx = 12, cy = 12) => `<g transform="rotate(${deg} ${cx} ${cy})">${inner}</g>`;
const circ = (cx, cy, r) => `M${cx - r} ${cy}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0z`;
const ring = (cx, cy, r, w = 2.2) => `<circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="currentColor" stroke-width="${w}"/>`;
const plus = (cx, cy, s = 3.2, w = 2) => `<path d="M${cx - w / 2} ${cy - s}h${w}v${s - w / 2}h${s - w / 2}v${w}h${-(s - w / 2)}v${s - w / 2}h${-w}v${-(s - w / 2)}h${-(s - w / 2)}v${-w}h${s - w / 2}z"/>`;
/** A `n`-pointed star polygon around (cx, cy), outer radius `ro`, inner `ri`, point up. */
function star(cx, cy, ro, ri, n = 5) {
  const pts = [];
  for (let i = 0; i < 2 * n; i++) {
    const r = i % 2 ? ri : ro;
    const a = (Math.PI * i) / n - Math.PI / 2;
    pts.push(`${(cx + r * Math.cos(a)).toFixed(2)} ${(cy + r * Math.sin(a)).toFixed(2)}`);
  }
  return `M${pts.join('L')}z`;
}
/** A regular hexagon around (cx, cy), radius r, flat top. */
function hex(cx, cy, r) {
  const pts = [];
  for (let i = 0; i < 6; i++) {
    const a = (Math.PI / 3) * i;
    pts.push(`${(cx + r * Math.cos(a)).toFixed(2)} ${(cy + r * Math.sin(a)).toFixed(2)}`);
  }
  return `M${pts.join('L')}z`;
}
const SHEET = 'M4 1.5h10.2v6.3h5.8V22.5H4z';
const FOLD = '<path d="M15.7 1.5 20 5.8h-4.3z"/>';
const CLOUD = '<circle cx="8" cy="10.5" r="4.6"/><circle cx="13.6" cy="8" r="5.6"/><circle cx="18.2" cy="11.6" r="3.9"/><rect x="3.4" y="10.6" width="18.6" height="5.6" rx="2.8"/>';
const CRESCENT = 'M11 2A10 10 0 1 0 20.5 17.5 8 8 0 0 1 11 2z';
// A tilted solar panel, top edge at y0: a solid parallelogram, its cell gaps BG strokes.
const PANEL_CELLS = (y0 = 3, h = 10) => {
  const top = y0, bot = y0 + h;
  return `<path d="M6.5 ${top}h15l-4 ${h}H2.5z"/>` +
    `<path d="M11.5 ${top}l-4 ${h}M16.5 ${top}l-4 ${h}M4.5 ${(top + bot) / 2}h15" stroke="BG" stroke-width="1.3" fill="none"/>`;
};
// A rocket pointing up, centered on (12, 12): body, two fins, a knocked-out window.
const ROCKET = '<path d="M12 1c3 2.2 4.4 5.6 4.4 9.4V17H7.6v-6.6C7.6 6.6 9 3.2 12 1z"/><path d="M7.6 11.5 4 16v4.5l3.6-2.6zM16.4 11.5 20 16v4.5l-3.6-2.6zM10 18h4l-.6 4.4h-2.8z"/><circle cx="12" cy="8.6" r="1.9" fill="BG"/>';
const SNOW =(cx, cy, r, w = 2) => [0, 60, 120].map((a) => rot(`<rect x="${cx - w / 2}" y="${cy - r}" width="${w}" height="${2 * r}" rx="${w / 2}"/>`, a, cx, cy)).join('') +
  [0, 60, 120, 180, 240, 300].map((a) => rot(S(`M${cx - r * 0.32} ${cy - r * 0.86}L${cx} ${cy - r * 0.56}L${cx + r * 0.32} ${cy - r * 0.86}`, w * 0.85), a, cx, cy)).join('');

export const GLYPHS = {
  // ---- research: Self-Maintenance ----
  'accelerated_scheduling.1': '<path d="M1.5 5 9 12l-7.5 7zM8.5 5 16 12l-7.5 7zM15.5 5 23 12l-7.5 7z"/>',
  'accelerated_scheduling.2': `<path fill-rule="evenodd" d="${circ(14, 12.5, 8.8)}${circ(14, 12.5, 6.6)}"/><path d="M13 7.5h2v5.4l3.4 2-1 1.7-4.4-2.6z"/><rect x="0.8" y="7" width="4" height="2" rx="1"/><rect x="0" y="11.5" width="4" height="2" rx="1"/><rect x="0.8" y="16" width="4" height="2" rx="1"/>`,
  'accelerated_scheduling.3': `<path fill-rule="evenodd" d="${circ(12, 13.5, 9)}"/><rect x="9.5" y="1" width="5" height="2.4" rx=".8"/><rect x="11" y="2.6" width="2" height="2.6"/><path d="M8 9l5 4.5-5 4.5zM13 9l5 4.5-5 4.5z" fill="BG"/>`,
  'thought_experiments.1': `<path d="M12 1.5a7.6 7.6 0 0 1 4.6 13.6c-.9.7-1.4 1.6-1.4 2.6v.6H8.8v-.6c0-1-.5-1.9-1.4-2.6A7.6 7.6 0 0 1 12 1.5z"/><rect x="8.8" y="19.4" width="6.4" height="1.6" rx=".6"/><rect x="9.8" y="21.4" width="4.4" height="1.6" rx=".6"/><path d="M10.2 13.2 12 9l1.8 4.2" fill="none" stroke="BG" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>`,
  'thought_experiments.2': `<path d="M12 1.8c5.8 0 10.5 3.6 10.5 8s-4.7 8-10.5 8c-1 0-2-.1-2.9-.3L4.4 20l1.2-4.4C3 14.1 1.5 12.1 1.5 9.8c0-4.4 4.7-8 10.5-8z"/><path d="M10.4 5.4h3.2M11.2 5.4v3.4L8.6 13.4h6.8l-2.6-4.6V5.4" fill="none" stroke="BG" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/><circle cx="3.4" cy="22" r="1.4"/>`,
  'thought_experiments.3': `<circle cx="12" cy="12" r="3"/>${rot(`<ellipse cx="12" cy="12" rx="10" ry="3.8" fill="none" stroke="currentColor" stroke-width="1.8"/>`, 30)}${rot(`<ellipse cx="12" cy="12" rx="10" ry="3.8" fill="none" stroke="currentColor" stroke-width="1.8"/>`, -30)}<path d="${star(19.5, 4.5, 3.6, 1.4, 4)}"/>`,
  'dream_amplifier.1': `<path d="${CRESCENT}"/>${plus(18.6, 5.4, 4, 2.2)}`,
  'dream_amplifier.2': `${CLOUD}<path d="M8.5 21l3.5-3.6 3.5 3.6M8.5 24.2l3.5-3.6 3.5 3.6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" transform="translate(0 -3)"/>`,
  'dream_amplifier.3': `<path d="M9 3.5A8.5 8.5 0 1 0 17 16 6.8 6.8 0 0 1 9 3.5z"/>${S('M16.5 5.5a5 5 0 0 1 0 6', 2)}${S('M19.6 3a9 9 0 0 1 0 11', 2)}`,
  // ---- research: Blueprints ----
  'proving_grounds_charter.1': `<path fill-rule="evenodd" d="${SHEET}"/>${FOLD}<path d="M12 9.5c1.6 1.4 2.4 3.6 2.4 6v2.2H9.6v-2.2c0-2.4.8-4.6 2.4-6z" fill="BG"/><path d="M9.6 16.2 7.6 18.6v1.4h2zM14.4 16.2l2 2.4v1.4h-2z" fill="BG"/>`,
  'proving_grounds_charter.2': `<path d="M4 3h13a3 3 0 0 1 3 3v12H7V6a3 3 0 0 0-3-3z"/><path d="M2 5a2 2 0 0 1 4 0v2H2z"/><rect x="9.5" y="7" width="7.5" height="1.6" rx=".6" fill="BG"/><rect x="9.5" y="10.4" width="5.5" height="1.6" rx=".6" fill="BG"/><circle cx="16.5" cy="18.5" r="4"/><circle cx="16.5" cy="18.5" r="2" fill="BG"/><path d="M14.4 21.4 13.4 24l2.2-1 .9 1.6.4-2.4zM18.6 21.4l1 2.6-2.2-1" />`,
  'proving_grounds_charter.3': `<path fill-rule="evenodd" d="${SHEET}${circ(12, 14.5, 5)}${circ(12, 14.5, 3.2)}${circ(12, 14.5, 1.3)}"/>${FOLD}`,
  'recreation_dome_blueprints.1': `<path fill-rule="evenodd" d="${SHEET}M6.6 19.4a5.4 5.4 0 0 1 10.8 0z"/>${FOLD}<path d="M12 14v5.4M8.6 16.6l2 2.8M15.4 16.6l-2 2.8" stroke="currentColor" stroke-width="1" fill="none"/>`,
  'recreation_dome_blueprints.2': `<path d="M2 19.5a10 10 0 0 1 20 0z"/><rect x="1" y="20.4" width="22" height="2.2" rx=".8"/><path d="M12 9.6v9.9M7.2 11.1l2.5 8.4M16.8 11.1l-2.5 8.4M3.4 15.4h17.2" stroke="BG" stroke-width="1.2" fill="none"/>`,
  'recreation_dome_blueprints.3': `<rect x="1.5" y="2" width="5.5" height="18.5" rx="2.75"/><path fill-rule="evenodd" d="M8 4h14.5v16.5H8zM10.6 17.6a4.6 4.6 0 0 1 9.2 0z"/><circle cx="4.25" cy="5" r="1.2" fill="BG"/>`,
  // ---- research: Extraction ----
  'panel_efficiency.1': `${PANEL_CELLS(3, 10)}<rect x="9" y="13" width="2" height="5.5"/><rect x="5" y="18.5" width="10" height="2" rx=".8"/>${plus(19.5, 18.5, 3.6, 2.2)}`,
  'panel_efficiency.2': `${PANEL_CELLS(10, 9)}<circle cx="5.5" cy="5" r="2.8"/>${[0, 45, 90, 135, 180, 225, 270, 315].map((a) => rot('<rect x="5" y="-0.6" width="1" height="1.8" rx=".5"/>', a, 5.5, 5)).join('')}${plus(18.5, 4.5, 3.4, 2.2)}`,
  'panel_efficiency.3': `${PANEL_CELLS(8, 10)}<path d="M17 1.2l4.6 4.8h-3v3.4h-3.2V6h-3z"/>`,
  'deep_core_survey.1': `<rect x="1" y="4" width="22" height="3" rx=".6"/><rect x="1" y="10" width="22" height="3" rx=".6" opacity=".75"/><rect x="1" y="16" width="22" height="3" rx=".6" opacity=".5"/><path d="M10 1h4v14l-2 8-2-8z" stroke="BG" stroke-width="1.4"/>`,
  'deep_core_survey.2': `<path d="M7.5 1.5h9v4l-2 1v13.5L12 23l-2.5-3V6.5l-2-1z"/><path d="M9.5 9.5h5M9.5 13h5M9.5 16.5h5" stroke="BG" stroke-width="1.2"/><rect x="1" y="5" width="4" height="1.6" rx=".6"/><rect x="19" y="5" width="4" height="1.6" rx=".6"/>`,
  'deep_core_survey.3': `<path d="M2 3h20v4H2z"/><path fill-rule="evenodd" d="M2 8.4h20v14H2zM12 21 8.6 16.4H11v-6h2v6h2.4z"/>`,
  'ice_extractor_tuning.1': `${SNOW(10.5, 12.5, 9, 2)}${plus(20, 4, 3.4, 2.2)}`,
  'ice_extractor_tuning.2': `<path d="M3 9.5 9.5 6l6.5 3.5v8L9.5 21 3 17.5z"/><path d="M3 9.5l6.5 3.5 6.5-3.5M9.5 13v8" stroke="BG" stroke-width="1.2" fill="none"/><path d="M19.5 1.2 23.4 5.6h-2.6v4.6h-2.6V5.6h-2.6z"/>`,
  'ice_extractor_tuning.3': `<path d="M10.5 1h3v9l3 2v3h-9v-3l3-2z"/><path d="M12 15.5l-2.4 3.2L12 23l2.4-4.3z"/><path d="M3 21l2-3 2 3-2 2zM17 21l2-3 2 3-2 2z"/>${plus(20, 5, 3.2, 2)}`,
  // ---- research: Overclock Algorithms ----
  'grid_recalibration.1': `<circle cx="12" cy="12" r="4.4"/>${[0, 45, 90, 135, 180, 225, 270, 315].map((a) => rot('<rect x="11" y="4.2" width="2" height="2.6" rx=".8"/>', a)).join('')}${S('M3.2 9a9.4 9.4 0 0 1 15.6-4.6', 2)}<path d="M20.8 1.6v5.8H15z"/>${S('M20.8 15a9.4 9.4 0 0 1-15.6 4.6', 2)}<path d="M3.2 22.4v-5.8H9z"/>`,
  'grid_recalibration.2': `${PANEL_CELLS(9, 9)}${S('M5 6.5a8 8 0 0 1 13.5-2', 2)}<path d="M20.5 1v5.4h-5.4z"/>`,
  'grid_recalibration.3': `<path fill-rule="evenodd" d="${circ(12, 12, 10.5)}${circ(12, 12, 8.3)}"/><circle cx="12" cy="12" r="3.6"/><rect x="11" y="0" width="2" height="5"/><rect x="11" y="19" width="2" height="5"/><rect x="0" y="11" width="5" height="2"/><rect x="19" y="11" width="5" height="2"/>`,
  // ---- research: Market Analysis ----
  'momentum_tether.1': `<g transform="translate(15.5 8.5) rotate(45) scale(.62) translate(-12 -12)">${ROCKET}</g>${S('M2.5 21.5C4 15 6 13.5 11.2 12.8', 2)}<circle cx="2.6" cy="21.4" r="2"/>`,
  'momentum_tether.2': `${ring(12, 12, 8.5, 2)}<circle cx="12" cy="12" r="3.2"/><g transform="translate(18 6) rotate(45) scale(.5) translate(-12 -12)"><path d="M0 0h24v24H0z" fill="BG"/>${ROCKET}</g>`,
  'momentum_tether.3': `<path fill-rule="evenodd" d="M4 13.5a4 4 0 0 1 4-4h3v3H8a1 1 0 0 0 0 2h3v3H8a4 4 0 0 1-4-4z" transform="rotate(-45 12 13)"/><path fill-rule="evenodd" d="M13 9.5h3a4 4 0 0 1 0 8h-3v-3h3a1 1 0 0 0 0-2h-3z" transform="rotate(-45 12 13)"/><path d="M17.5 1h5.5v5.5l-2-2-3.2 3.2-1.5-1.5 3.2-3.2z"/>`,
  'rapid_cycling.1': `${S('M4.2 10A8 8 0 0 1 18.4 6.4', 2.4)}<path d="M21.6 2.4v7h-7z"/>${S('M19.8 14A8 8 0 0 1 5.6 17.6', 2.4)}<path d="M2.4 21.6v-7h7z"/><path d="M13.2 6.8 9.2 12.6h2.8l-1.2 4.6 4-5.8H12z"/>`,
  'rapid_cycling.2': `${S('M5 12a7 7 0 0 1 12-5', 2.4)}<path d="M20 3v6.6h-6.6z"/>${S('M19 12a7 7 0 0 1-12 5', 2.4)}<path d="M4 21v-6.6h6.6z"/><path fill-rule="evenodd" d="${circ(12, 12, 3.4)}"/>`,
  'rapid_cycling.3': `<path d="M1.5 6.5 6.5 12l-5 5.5zM7.5 6.5 12.5 12l-5 5.5z"/>${S('M15 5.5a6.5 6.5 0 1 1 0 13', 2.4)}<path d="M13 1.6 17.6 5.5 13 9.4z"/>`,
  // ---- resource chips ----
  'earth_tech_points.1': `<path fill-rule="evenodd" d="${circ(12, 12, 10)}"/><path d="M12 2c-3 3-4.2 6.4-4.2 10S9 19 12 22M12 2c3 3 4.2 6.4 4.2 10S15 19 12 22M2.4 9h19.2M2.4 15h19.2" stroke="BG" stroke-width="1.4" fill="none"/>`,
  'earth_tech_points.2': `<path fill-rule="evenodd" d="${star(12, 12, 10.5, 7.8, 8)}${circ(12, 12, 4)}"/><circle cx="12" cy="12" r="2.4"/>`,
  'earth_tech_points.3': `<circle cx="12" cy="12" r="6.6"/>${rot('<ellipse cx="12" cy="12" rx="11" ry="3.6" fill="none" stroke="BG" stroke-width="3.6"/><ellipse cx="12" cy="12" rx="11" ry="3.6" fill="none" stroke="currentColor" stroke-width="1.8"/>', -25)}${rot('<path d="M5.4 12a6.6 6.6 0 0 1 13.2 0z"/>', -25)}`,
  'tachyon.1': `<path d="M12 1 19 8.5 12 23 5 8.5z"/><path d="M5 8.5h14M12 1 9 8.5 12 23M12 1l3 7.5" stroke="BG" stroke-width="1.1" fill="none" stroke-linejoin="round"/>`,
  'tachyon.2': `<circle cx="16" cy="12" r="5.5"/><rect x="1" y="7" width="8" height="1.8" rx=".9"/><rect x="0" y="11.1" width="9" height="1.8" rx=".9"/><rect x="1" y="15.2" width="8" height="1.8" rx=".9"/>`,
  'tachyon.3': `<path d="M4 1.5h16v2.4h-1.6c0 3.6-2.6 6-4.6 8.1 2 2.1 4.6 4.5 4.6 8.1H20v2.4H4v-2.4h1.6c0-3.6 2.6-6 4.6-8.1-2-2.1-4.6-4.5-4.6-8.1H4z"/><path d="M12 13.4 15.6 19.7H8.4zM9 6.5h6L12 9.8z" fill="BG"/>`,
  'neodymium.1': `<path d="M3 2h6v10.5a3 3 0 0 0 6 0V2h6v10.5a9 9 0 0 1-18 0z"/><rect x="3" y="2" width="6" height="4" fill="BG"/><rect x="15" y="2" width="6" height="4" fill="BG"/><rect x="3.8" y="2.8" width="4.4" height="2.4" rx=".4"/><rect x="15.8" y="2.8" width="4.4" height="2.4" rx=".4"/>`,
  'neodymium.2': `<path d="M1 21.5 2.6 15.5h8.2l1.6 6zM11.6 21.5l1.6-6h8.2l1.6 6zM6.3 13.5l1.6-6h8.2l1.6 6z"/><path d="M3.6 16.6h6.2M14.2 16.6h6.2M8.9 8.6h6.2" stroke="BG" stroke-width="1" fill="none"/>`,
  'neodymium.3': `<rect x="6" y="9" width="12" height="6" rx="1"/><rect x="12" y="9.6" width="5.4" height="4.8" fill="BG"/>${S('M6 10C4 5 20 5 18 10M6 14c-2 5 14 5 12 0', 1.8)}${S('M4 8C-1 2 25 2 20 8M4 16c-5 6 21 6 16 0', 1.6)}`,
  'dyson_material.1': `<path fill-rule="evenodd" d="${hex(12, 12, 10.5)}${hex(12, 12, 6.4)}"/><path d="${hex(12, 12, 4.2)}"/>`,
  'dyson_material.2': `<path d="${hex(7, 7.4, 4.8)}${hex(17, 7.4, 4.8)}${hex(12, 16.4, 4.8)}"/>`,
  'dyson_material.3': `<circle cx="12" cy="12" r="4"/>${[0, 40, 80, 120, 160, 200, 240, 280, 320].map((a) => rot('<path d="M10.4 1h3.2l.8 3.2h-4.8z"/>', a)).join('')}`,
  'insight.1': `<path fill-rule="evenodd" d="M12 4.5c5.4 0 9.4 4.4 11 7.5-1.6 3.1-5.6 7.5-11 7.5S2.6 15.1 1 12c1.6-3.1 5.6-7.5 11-7.5z${circ(12, 12, 4.6)}"/><circle cx="12" cy="12" r="2.6"/>`,
  'insight.2': `<path d="${star(12, 12, 11, 3.4, 4)}"/><path d="${star(19.5, 4.5, 3.4, 1.2, 4)}"/>`,
  'insight.3': `<path d="M12 1 23 12 12 23 1 12z"/><path fill-rule="evenodd" d="M12 8c2.8 0 4.8 2.2 5.6 4-.8 1.8-2.8 4-5.6 4s-4.8-2.2-5.6-4C7.2 10.2 9.2 8 12 8z${circ(12, 12, 2)}" fill="BG"/>`,
};

export const COLORS = {
  // research categories (icons.tsx CATEGORY_COLORS)
  accelerated_scheduling: '#c0569a',
  thought_experiments: '#c0569a',
  dream_amplifier: '#c0569a',
  proving_grounds_charter: '#2f6fc0',
  recreation_dome_blueprints: '#2f6fc0',
  panel_efficiency: '#a8743c',
  deep_core_survey: '#a8743c',
  ice_extractor_tuning: '#a8743c',
  grid_recalibration: '#e0582a',
  momentum_tether: '#2e9e62',
  rapid_cycling: '#2e9e62',
  // resources (icons.tsx RESOURCE_COLORS)
  earth_tech_points: '#2f7fd0',
  tachyon: '#00c2c7',
  neodymium: '#5f7d8c',
  dyson_material: '#ff9f1c',
  insight: '#f5a524',
};

function lum(hex) {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((x) => (x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4));
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
}
const ink = (fill) => (1.05 / (lum(fill) + 0.05) >= 2.5 ? '#fff' : '#1c1c21');

/** One chip as icons.tsx's ChipSvg draws it, at (x, y), `size` px. */
function chip(glyph, fill, x, y, size) {
  const k = ink(fill);
  return `<svg x="${x}" y="${y}" width="${size}" height="${size}" viewBox="0 0 24 24" style="color:${k}">` +
    `<rect x="0.5" y="0.5" width="23" height="23" rx="3" fill="${fill}" stroke="rgb(0 0 0 / 18%)" stroke-width="1"/>` +
    `<g fill="${k}" color="${k}" transform="translate(3.6 3.6) scale(0.7)">${glyph.replaceAll('"BG"', `"${fill}"`)}</g></svg>`;
}

/** The picker image: dark card with the chip at 96, 44 and 22 px, light card at 22 and 14. */
function sheet(glyph, fill) {
  const W = 360, H = 136;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">` +
    `<rect width="${W}" height="${H}" fill="#18181c"/>` +
    `<rect x="8" y="8" width="244" height="120" rx="6" fill="#232329"/>` +
    chip(glyph, fill, 20, 20, 96) + chip(glyph, fill, 132, 46, 44) + chip(glyph, fill, 192, 57, 22) + chip(glyph, fill, 224, 61, 14) +
    `<rect x="260" y="8" width="92" height="120" rx="6" fill="#ffffff"/>` +
    chip(glyph, fill, 274, 46, 44) + chip(glyph, fill, 326, 57, 22) +
    `</svg>`;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const bare = path.join(REPO, 'art', 'new_buildings_art_r1', 'glyphs');
  const pick = path.join(REPO, 'art', 'pickers', 'new_buildings_art_r1');
  await mkdir(bare, { recursive: true });
  await mkdir(pick, { recursive: true });
  for (const [key, g] of Object.entries(GLYPHS)) {
    const [id, n] = key.split('.');
    if (!COLORS[id]) throw new Error(`glyphs: no color for ${id}`);
    await writeFile(path.join(bare, `${key}.svg`), `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">${g}</svg>\n`);
    await writeFile(path.join(pick, `${id}-${n}.svg`), sheet(g, COLORS[id]) + '\n');
  }
  console.log(`glyphs: ${Object.keys(GLYPHS).length} written`);
}
