// The Cortex's glyphs by name (Cortex.tsx draws them; `cortexLayout.ts` says which node takes which).
// On a 24-unit grid; most from 026's chip glyphs (glyphs.mjs), as placeholders.
const STROKE = (d: string, w = 2.4) => `<path d="${d}" fill="none" stroke="currentColor" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;
export const GLYPHS: Record<string, string> = {
  axiom: '<path fill-rule="evenodd" d="M12 .8 23.2 12 12 23.2.8 12zM12 5.6 5.6 12l6.4 6.4 6.4-6.4z"/><path d="M12 9.2 14.8 12 12 14.8 9.2 12z"/>',
  speech: '<path d="M3 2.5h18A2 2 0 0 1 23 4.5v10a2 2 0 0 1-2 2H11l-6 5v-5H3a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2z"/>',
  // 481: Proving Grounds' tests.
  flask: '<path fill-rule="evenodd" d="M7.4 1h9.2v2.6H15v5.2l6.6 10.6a2.4 2.4 0 0 1-2 3.6H4.4a2.4 2.4 0 0 1-2-3.6L9 8.8V3.6H7.4zM11.2 3.6v5.8l-3.2 5.2h8l-3.2-5.2V3.6z"/>',
  tower: '<path d="M3.5 1.5h3.4v3h2.8v-3h4.6v3h2.8v-3h3.4V9l-2.2 2.2V22.5H5.7V11.2L3.5 9z"/>',
  // 449: Knowledge Exchange (one book, all five), War Footing, Cold Fabrication and Passive
  // Thermal Regeneration.
  exchange: '<path d="M11 6.2C8.6 4.4 5.4 3.6 1.5 3.6v14.6c3.9 0 7.1.8 9.5 2.6zM13 6.2c2.4-1.8 5.6-2.6 9.5-2.6v14.6c-3.9 0-7.1.8-9.5 2.6z"/>',
  swords: '<path d="M1.5 1.5h3.8l9.9 10.6-2.9 2.9L1.5 5.3zM22.5 1.5h-3.8l-4.6 4.9 2.9 3.1 5.5-4.2zM7.2 10.6l2.9 2.9-2.4 2.5 1.6 1.6-1.9 1.9-2-2-2.8 3.4-1.9-1.9 3.4-2.8-2-2L4 12.3l1.6 1.6zM14.6 16.3l2-2 1.6 1.4 1.6-1.6 1.9 1.9-2 2 3.4 2.8-1.9 1.9-2.8-3.4-2 2-1.9-1.9z"/>',
  snowflake: STROKE('M12 1.5v21M2.9 6.75l18.2 10.5M2.9 17.25l18.2-10.5M9 2.8l3 2.7 3-2.7M9 21.2l3-2.7 3 2.7M2.6 10.4l3.8-1.2-.9-3.9M21.4 13.6l-3.8 1.2.9 3.9M2.6 13.6l3.8 1.2-.9 3.9M21.4 10.4l-3.8-1.2.9-3.9', 2),
  battery: '<path fill-rule="evenodd" d="M9 1h6v2.6h2.2A1.8 1.8 0 0 1 19 5.4v15.8a1.8 1.8 0 0 1-1.8 1.8H6.8A1.8 1.8 0 0 1 5 21.2V5.4a1.8 1.8 0 0 1 1.8-1.8H9zM13.4 6.6 7.8 14h3.4l-.8 6 5.8-7.8h-3.5z"/>',
  bridge: '<path d="M1 19.5V8.5h22v11h-3.4V18a7.6 7.6 0 0 0-15.2 0v1.5z"/><rect x="1" y="4" width="22" height="2.4" rx="1"/>',
  'gate.or': '<path d="M1.5 4.5c6.5 0 11.5 1.8 15 7.5-3.5 5.7-8.5 7.5-15 7.5 2.6-4.6 2.6-10.4 0-15z"/><rect x="16" y="11" width="7" height="2"/>',
  'energy.bolt': '<path d="M14.5 1 4 14h6.6L9 23l11-13.6h-6.7z"/>',
  'ice.drop': '<path fill-rule="evenodd" d="M12 1.5C8 7 4.5 11 4.5 15a7.5 7.5 0 0 0 15 0C19.5 11 16 7 12 1.5zM8.4 14.5a1.4 1.4 0 0 1 2.8.2 2.6 2.6 0 0 0 2.4 2.8 1.4 1.4 0 0 1-.2 2.8 5.4 5.4 0 0 1-5-5.8z"/>',
  'he3.tank': '<path fill-rule="evenodd" d="M9.5 1h5v2.2h-1.3v1.4A6.2 6.2 0 0 1 18.2 10.7v9.8a2.5 2.5 0 0 1-2.5 2.5h-7.4a2.5 2.5 0 0 1-2.5-2.5v-9.8a6.2 6.2 0 0 1 5-6.1V3.2H9.5zM7.8 12.5h8.4v2.2H7.8z"/>',
  'he3.moon': '<path d="M14.6 2.3A10 10 0 1 0 21.7 16.7 8 8 0 0 1 14.6 2.3z"/><circle cx="18.6" cy="6.8" r="2.7"/>',
  'titanium.beam': '<path d="M3 2h18v4.2h-6.6v11.6H21V22H3v-4.2h6.6V6.2H3z"/>',
  'titanium.nut': '<path fill-rule="evenodd" d="M12 1.3l9.3 5.35v10.7L12 22.7l-9.3-5.35V6.65zM12 7.8a4.2 4.2 0 1 0 0 8.4 4.2 4.2 0 0 0 0-8.4z"/>',
  'propellant.flame': '<path d="M12 1c1 4.2 6.5 6.8 6.5 13.3a6.5 6.5 0 0 1-13 0c0-3.2 1.6-5.4 3.2-7 .3 2.1 1.1 3.3 2.5 3.8C10.4 8 11 4.2 12 1z"/>',
  'credits.coins': '<ellipse cx="12" cy="5.6" rx="9" ry="3.6"/><path d="M3 8.2c0 2 4 3.6 9 3.6s9-1.6 9-3.6v3.4c0 2-4 3.6-9 3.6s-9-1.6-9-3.6z"/><path d="M3 14.6c0 2 4 3.6 9 3.6s9-1.6 9-3.6V18c0 2-4 3.6-9 3.6S3 20 3 18z"/>',
  'credits.note': '<path fill-rule="evenodd" d="M1.5 5.5h21v13h-21zM12 8.4a3.6 3.6 0 1 0 0 7.2 3.6 3.6 0 0 0 0-7.2zM4 8v2.2h2.2V8zM17.8 13.8V16H20v-2.2z"/>',
  'science.bulb': '<path d="M12 1.5a7.5 7.5 0 0 0-4.5 13.5c.9.7 1.5 1.7 1.5 2.8v.4h6v-.4c0-1.1.6-2.1 1.5-2.8A7.5 7.5 0 0 0 12 1.5z"/><rect x="9" y="19.3" width="6" height="1.8" rx=".9"/><rect x="10" y="21.7" width="4" height="1.6" rx=".8"/>',
  'science.lens': '<path fill-rule="evenodd" d="M10 1.5a8.5 8.5 0 0 1 6.9 13.5l5.8 5.8-2.1 2.1-5.8-5.8A8.5 8.5 0 1 1 10 1.5zm0 3a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z"/>',
  'land.claim': '<path d="M1 22.5 5.6 16H23l-4.6 6.5z"/><rect x="10.6" y="1.5" width="2" height="15.5"/><path d="M12.6 2h8.4l-2.4 3 2.4 3h-8.4z"/>',
  'boredom.hourglass': '<path d="M4.5 1.2h15v2.2h-1.3c0 4-2.6 6.3-4.6 8.6 2 2.3 4.6 4.6 4.6 8.6h1.3v2.2h-15v-2.2h1.3c0-4 2.6-6.3 4.6-8.6-2-2.3-4.6-4.6-4.6-8.6H4.5z"/>',
  'boredom.zz': '<path d="M2 10.5h9.5v2.3L5.6 20h5.9v2.5H2v-2.3L7.9 13H2z"/><path d="M13.5 1.5h8v2L16.6 9.2h4.9v2.1h-8v-2l4.9-5.7h-4.9z"/>',
  'processors.layers': '<path d="M12 1.5 22.5 7 12 12.5 1.5 7z"/><path d="M1.5 10.6 12 16.1l10.5-5.5v2.6L12 18.7 1.5 13.2z"/><path d="M1.5 14.8 12 20.3l10.5-5.5v2.6L12 22.9 1.5 17.4z"/>',
  'nationalist.banner': '<rect x="3.5" y="1.5" width="2.2" height="21" rx="1"/><path d="M5.7 2.5H21l-3.6 5.6L21 13.7H5.7z"/>',
  'humanist.person': '<circle cx="12" cy="6.6" r="4.6"/><path d="M3.2 22.5a8.8 8.8 0 0 1 17.6 0z"/>',
  'humanist.heart': '<path d="M12 21.8 3 12.9A5.6 5.6 0 0 1 12 5.5a5.6 5.6 0 0 1 9 7.4z"/>',
  'rationalist.therefore': '<circle cx="12" cy="5.4" r="3.9"/><circle cx="4.9" cy="18.2" r="3.9"/><circle cx="19.1" cy="18.2" r="3.9"/>',
  'aria7.eye': '<path fill-rule="evenodd" d="M.8 12C4.4 6 8 4 12 4s7.6 2 11.2 8C19.6 18 16 20 12 20S4.4 18 .8 12zM12 6.8a5.2 5.2 0 1 0 0 10.4 5.2 5.2 0 0 0 0-10.4z"/><circle cx="12" cy="12" r="2.8"/>',
  'crucible.anvil': '<path d="M1.5 5h15.6c0 3 2 4.6 5.4 4.6v1.6h-6.3v3l3.1 3.8v2.6H5.7V18l3.1-3.8v-3H5.8C3.4 11.2 1.5 8.5 1.5 5z"/>',
  'crucible.forge': '<path d="M2 12.5h20a10 9.5 0 0 1-20 0z"/><path d="M12 1.2c.7 2.8 4.4 4.4 4.4 8.2A3.5 3.5 0 0 1 13 11H11a3.5 3.5 0 0 1-3.4-2.6c0-2 1-3.4 2-4.3.2 1.2.7 2 1.5 2.3C11 4.8 11.4 3 12 1.2z"/>',
  'adversaries.drone': '<path fill-rule="evenodd" d="M6.8 7.5h10.4l4.3 4.5-4.3 5.5H6.8L2.5 12zM12 9.3a3 3 0 1 0 0 6 3 3 0 0 0 0-6z"/><circle cx="12" cy="12.3" r="1.5"/><rect x="1" y="3.5" width="7" height="2" rx="1"/><rect x="16" y="3.5" width="7" height="2" rx="1"/><rect x="3.8" y="5" width="1.6" height="3.6"/><rect x="18.6" y="5" width="1.6" height="3.6"/>',
  'insight.spark': '<path d="M12 .8 14.7 9.3 23.2 12 14.7 14.7 12 23.2 9.3 14.7.8 12 9.3 9.3z"/>',
  'retirement.chair':'<path d="M5.2 2.6 7.6 1.8l4.4 11.4H9.4z"/><path d="M4.4 13.2H19l-1 2.6H4.4z"/><path d="M6.5 15.4 4 22.5h2.6l2.4-7.1zM15.7 15.4 18.4 22.5H21L18.3 15.4z"/><path d="M9.6 15 14.8 22.5h-2.8L7.6 16.4z"/>',
};
