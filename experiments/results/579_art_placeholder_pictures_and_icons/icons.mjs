// 579: the two code-drawn rows of picker placeholders_r1: Priority Scheduling's chip glyph
// (`speed_200`) and the six ship classes' battle icons in their track's hue (`ship_icons`).
//
// `node experiments/results/579_art_placeholder_pictures_and_icons/icons.mjs` (repo root) writes
//   art/placeholders_r1/glyphs/speed_200-<key>.svg   the bare glyph, as src/assets/research/ ships it
//   art/placeholders_r1/ship_icons.json              each option's colors, by ship and by old color
//   art/pickers/placeholders_r1/<row>-<key>.png      the picker images
//
// The icons are drawn by the game's own web/src/ui/battleDraw.ts (its types stripped): shapes can't
// drift, only the colors set on the canvas are swapped. Cards, marks and themes are the game's
// style.css; the chip is icons.tsx's ChipSvg, the marks EarthTechNode.tsx's emblems.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { stripTypeScriptTypes } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, launch, sleep } from '../../../web/scripts/cdp.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, '..', '..', '..');
const SET = path.join(REPO, 'art', 'placeholders_r1');
const PICK = path.join(REPO, 'art', 'pickers', 'placeholders_r1');
const read = (f) => readFile(path.join(REPO, f), 'utf8');

// ---------- Priority Scheduling ----------

export const GLYPHS = {
  rows: '<path d="M1.5 1.5 9 6.4 1.5 11.3zM8.5 1.5 16 6.4 8.5 11.3zM15.5 1.5 23 6.4 15.5 11.3zM1.5 12.7 9 17.6 1.5 22.5zM8.5 12.7 16 17.6 8.5 22.5zM15.5 12.7 23 17.6 15.5 22.5z"/>',
  growing: '<path d="M.5 8.6 5 12 .5 15.4zM5.6 5.4 12.6 12 5.6 18.6zM13 .8 23.8 12 13 23.2z"/>',
  streak: '<path d="M12.2 1.5 23.6 12 12.2 22.5z"/><rect x="4.4" y="3.6" width="6" height="2.6" rx="1.1"/><rect x=".4" y="8.3" width="10" height="2.6" rx="1.1"/><rect x=".4" y="13.1" width="10" height="2.6" rx="1.1"/><rect x="4.4" y="17.8" width="6" height="2.6" rx="1.1"/>',
  disc: '<circle cx="12" cy="12" r="11.8"/><path fill="BG" d="M3.4 6.6 9.8 12l-6.4 5.4zM9.4 6.6 15.8 12l-6.4 5.4zM15.4 6.6 21.8 12l-6.4 5.4z"/>',
};

// ---------- the ship icons ----------

const TRACKS = [
  ['industry', 'Industry', 'tender', 'dreadnought'],
  ['space', 'Aerospace', 'hornet', 'ranger'],
  ['society', 'Society', 'cutter', 'carrier'],
];
/** What each part of a ship's drawing is colored today: LOOK's color and trim, then battleDraw.ts's own. */
const PARTS = {
  tender: { hull: '#6fe08a', trim: '#e0ffe8', cross: '#0b3d1a' },
  dreadnought: { hull: '#b8c6dc', trim: '#ffffff', spine: '#5b6b84', turrets: '#e8f6ff' },
  hornet: { hull: '#ffd35f', trim: '#fff2c4', pods: '#ff9a3d' },
  ranger: { hull: '#c39bff', trim: '#f0e6ff' },
  cutter: { hull: '#5fb0ff', trim: '#d8ecff', lens: '#ffffff' },
  carrier: { hull: '#4f8ff0', trim: '#cfe2ff', deck: '#0d1f3d', bays: '#ffd35f' },
};
export const SETS = {
  current: PARTS,
  // Lights in the track's own hue (style.css's dark --et-*), heavies in a deep shade with a bright rim.
  deep: {
    tender: { hull: '#f5a524', trim: '#fff0cf', cross: '#4a2a00' },
    dreadnought: { hull: '#a85f00', trim: '#ffc861', spine: '#4a2a00', turrets: '#ffe6b5' },
    hornet: { hull: '#8ab4f8', trim: '#eaf2ff', pods: '#3f78d8' },
    ranger: { hull: '#2f66c4', trim: '#a9c8ff' },
    cutter: { hull: '#62d98b', trim: '#e2ffec', lens: '#ffffff' },
    carrier: { hull: '#1f8a4c', trim: '#8ef0b0', deck: '#06301a', bays: '#d6ffe3' },
  },
  // Heavies in the track's own hue, lights a pale tint of it with a rim in the hue.
  pale: {
    tender: { hull: '#ffe2ad', trim: '#f5a524', cross: '#a85f00' },
    dreadnought: { hull: '#f5a524', trim: '#fff0cf', spine: '#7a4500', turrets: '#ffffff' },
    hornet: { hull: '#dbe8ff', trim: '#8ab4f8', pods: '#8ab4f8' },
    ranger: { hull: '#8ab4f8', trim: '#c9dcfd' },
    cutter: { hull: '#cdf6db', trim: '#62d98b', lens: '#1f8a4c' },
    carrier: { hull: '#62d98b', trim: '#e2ffec', deck: '#0b4a26', bays: '#ffffff' },
  },
  // Heavies solid in the track's own hue, lights hollow: a dim hull outlined in the hue.
  outline: {
    tender: { hull: '#5c3a00', trim: '#f5a524', cross: '#f5a524' },
    dreadnought: { hull: '#f5a524', trim: '#fff0cf', spine: '#7a4500', turrets: '#ffffff' },
    hornet: { hull: '#2c4f8f', trim: '#8ab4f8', pods: '#8ab4f8' },
    ranger: { hull: '#8ab4f8', trim: '#c9dcfd' },
    cutter: { hull: '#17683a', trim: '#62d98b', lens: '#62d98b' },
    carrier: { hull: '#62d98b', trim: '#e2ffec', deck: '#0b4a26', bays: '#ffffff' },
  },
};

for (const [key, set] of Object.entries(SETS))
  for (const [ship, parts] of Object.entries(PARTS))
    if (Object.keys(parts).join() !== Object.keys(set[ship]).join()) throw new Error(`icons: ${key}: ${ship}'s parts differ`);

const draw = await read('web/src/ui/battleDraw.ts');
const look = await read('web/src/ui/battleData.ts');
for (const [ship, parts] of Object.entries(PARTS)) {
  const row = look.match(new RegExp(`^  ${ship}: \\{ color: '(#\\w+)', trim: '(#\\w+)'`, 'm'));
  if (row?.[1] !== parts.hull || row?.[2] !== parts.trim) throw new Error(`icons: ${ship}'s LOOK row has moved: ${row?.[0]}`);
  const block = draw.slice(draw.indexOf(`case '${ship}'`)).split('break;')[0];
  for (const [part, c] of Object.entries(parts).slice(2)) if (!block.includes(c)) throw new Error(`icons: battleDraw.ts no longer paints ${ship}'s ${part} ${c}`);
}
const drawJs = stripTypeScriptTypes(draw).replace(/^import .*$/gm, '').replace(/^export /gm, '');
const css = await read('web/src/style.css');
const node = await read('web/src/ui/EarthTechNode.tsx');
const cortex = await read('web/src/ui/cortexGlyphs.ts');
const EMBLEM = Object.fromEntries(
  TRACKS.map(([id]) => {
    const key = node.match(new RegExp(`${id}: GLYPHS\\['([^']+)'\\]`))[1];
    return [id, cortex.match(new RegExp(`'${key.replace('.', '\\.')}': '(.*)',`))[1]];
  }),
);
const FILL = (await read('web/src/ui/icons.tsx')).match(/'Self-Maintenance': '(#\w+)'/)[1];
const fast = (await read('web/src/assets/research/accelerated_scheduling.svg')).replace(/^<svg[^>]*>|<\/svg>\s*$/g, '');
const today = (await read('web/src/assets/research/priority_scheduling.svg')).replace(/^<svg[^>]*>|<\/svg>\s*$/g, '');

const chip = (glyph, size) =>
  `<svg viewBox="0 0 24 24" width="${size}" height="${size}" style="color:#fff;flex:none"><rect x="0.5" y="0.5" width="23" height="23" rx="3" fill="${FILL}" stroke="rgb(0 0 0 / 18%)" stroke-width="1"/><g fill="#fff" transform="translate(3.6 3.6) scale(0.7)">${glyph.replaceAll('"BG"', `"${FILL}"`)}</g></svg>`;
const mark = (id, size) =>
  `<svg class="fleet-mark" viewBox="-12 -12 24 24" width="${size}" height="${size}" style="color:var(--et-${id})"><g class="et-glyph" transform="translate(-12 -12)">${EMBLEM[id]}</g></svg>`;

const LOCAL = `
  body { margin: 0; background: #18181c; width: max-content; height: auto; overflow: visible; }
  #shot { padding: 12px; width: max-content; display: flex; flex-direction: column; gap: 10px; }
  .pane { background: var(--card); color: var(--text); padding: 12px; border-radius: 6px; font: 14px sans-serif; }
  .side, .stack { display: flex; gap: 10px; } .stack { flex-direction: column; } .row { display: flex; align-items: center; gap: 12px; }
  .big { width: 150px; height: 104px; background: #04060c; border-radius: 6px; display: block; }
  .rs { display: flex; align-items: center; gap: 6px; font-weight: 600; padding: 8px 0; }
`;
const page = (theme, body) => `<div class="themed" data-t="${theme}">${body}</div>`;

const glyphHtml = (g) =>
  `<div class="side">${page('dark', `<div class="pane row">${chip(fast, 96)}${chip(g, 160)}</div>`)}</div><div class="side">${['dark', 'light']
    .map((t) => page(t, `<div class="pane"><div class="row">${chip(fast, 44)}${chip(g, 44)}</div><div class="rs">${chip(fast, 22)} Accelerated Scheduling</div><div class="rs">${chip(g, 22)} Priority Scheduling</div></div>`))
    .join('')}</div>`;

const shipHtml = () => {
  const big = TRACKS.map(
    ([id, name, light, heavy]) =>
      `<div class="row"><span style="width:110px">${mark(id, 22)} <b>${name}</b></span><canvas class="big" data-ship="${light}"></canvas><canvas class="big" data-ship="${heavy}"></canvas></div>`,
  ).join('<div style="height:8px"></div>');
  const strip = `<div class="space" style="min-height:0;height:auto"><div class="space-card space-card-earth" style="width:300px"><div class="space-strip-types">${TRACKS.flatMap(([id, , light, heavy]) => [[light, id], [heavy, id]])
    .map(([ship, id]) => `<span class="space-strip-type"><canvas class="battle-icon" data-ship="${ship}"></canvas>${mark(id, 12)}</span>`)
    .join('')}</div></div></div>`;
  return `<div class="side">${page('dark', `<div class="pane">${big}</div>`)}<div class="stack">${['dark', 'light'].map((t) => page(t, `<div class="pane">${strip}</div>`)).join('')}</div></div>`;
};

await mkdir(path.join(SET, 'glyphs'), { recursive: true });
await mkdir(PICK, { recursive: true });
const b = await launch({ width: 1200, height: 1000, profileRoot: path.join(REPO, 'out', '579_art_placeholder_pictures_and_icons', 'profile') });
// The game's themes hang off :root; here both show on one page, so each pane carries its own.
const scoped = css.replace(/:root\[data-theme='(\w+)'\]/g, ".themed[data-t='$1']").replaceAll(':root', '.themed');

async function shoot(name, html, set) {
  await b.evaluate(`document.documentElement.innerHTML = ${JSON.stringify(`<head><style>${scoped}</style><style>${LOCAL}</style></head><body><div id="shot">${html}</div></body>`)}; 1`);
  await sleep(200);
  if (set)
    await b.evaluate(
      `(${({ js, set, parts }) => {
        const DEFS = Object.keys(parts).map((id) => ({ id, big: ['dreadnought', 'ranger', 'carrier'].includes(id), boss: false }));
        const LOOK = Object.fromEntries(Object.entries(parts).map(([id, p]) => [id, { color: p.hull, trim: p.trim }]));
        const game = new Function('DEFS', 'LOOK', `${js}\nreturn { drawIcon, drawUnit };`)(DEFS, LOOK);
        const unknown = new Set();
        const recolored = (ctx, ship) => {
          // A color two parts share is told apart by nothing here, so they must be recolored alike.
          const to = new Map(Object.entries(parts[ship]).map(([part, c]) => [c, set[ship][part]]));
          return new Proxy(ctx, {
            get: (t, k) => (typeof t[k] === 'function' ? t[k].bind(t) : t[k]),
            set: (t, k, v) => {
              if ((k === 'fillStyle' || k === 'strokeStyle') && !to.has(v)) unknown.add(`${ship} ${v}`);
              t[k] = k === 'fillStyle' || k === 'strokeStyle' ? (to.get(v) ?? v) : v;
              return true;
            },
          });
        };
        for (const c of document.querySelectorAll('canvas')) {
          const ship = c.dataset.ship;
          const at = DEFS.findIndex((d) => d.id === ship);
          const ctx = c.getContext('2d');
          if (c.classList.contains('battle-icon')) {
            c.getContext = () => recolored(ctx, ship);
            game.drawIcon(c, at);
          } else {
            c.width = c.clientWidth;
            c.height = c.clientHeight;
            ctx.translate(c.width / 2 - (ship === 'ranger' ? 14 : 0), c.height / 2);
            ctx.scale(6, 6); // the 22 px icon's drawing, six times as large
            game.drawUnit(recolored(ctx, ship), at, DEFS[at].big ? 7 : 6.5, 0.6, 0, 1);
          }
        }
        if (unknown.size) throw new Error(`colors not in PARTS: ${[...unknown].join(', ')}`);
        return 1;
      }})(${JSON.stringify({ js: drawJs, set, parts: PARTS })})`,
    );
  const { w, h } = await b.evaluate(`(() => { const r = document.getElementById('shot').getBoundingClientRect(); return { w: Math.ceil(r.width), h: Math.ceil(r.height) }; })()`);
  await capture(b, path.join(PICK, name), { captureBeyondViewport: true, clip: { x: 0, y: 0, width: w, height: h, scale: 1 } });
  console.log(name);
}

for (const [key, g] of Object.entries({ current: today, ...GLYPHS })) {
  if (key !== 'current') await writeFile(path.join(SET, 'glyphs', `speed_200-${key}.svg`), `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">${g}</svg>\n`);
  await shoot(`speed_200-${key}.png`, glyphHtml(g));
}
for (const [key, set] of Object.entries(SETS)) await shoot(`ship_icons-${key}.png`, shipHtml(), set);
const { current: _, ...options } = SETS;
await writeFile(path.join(SET, 'ship_icons.json'), `${JSON.stringify({ today: PARTS, options }, null, 1)}\n`);
await b.close();
