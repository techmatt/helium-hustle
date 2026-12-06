// Writes out/274_art_new_buildings/glyph_sheet.html: every glyph candidate's picker image, one
// row per id, for a look in a browser (or headless Chromium's --screenshot).
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { GLYPHS } from './glyphs.mjs';

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..', '..');
const pick = path.join(REPO, 'art', 'pickers', 'new_buildings_art_r1');
const ids = [...new Set(Object.keys(GLYPHS).map((k) => k.split('.')[0]))];
let html = '<html><body style="background:#111;margin:0;color:#ccc;font:12px sans-serif">';
for (const id of ids) {
  html += `<div style="display:flex;gap:6px;align-items:center"><span style="width:110px">${id}</span>`;
  for (const k of Object.keys(GLYPHS).filter((k) => k.startsWith(`${id}.`))) {
    html += await readFile(path.join(pick, `${id}-${k.split('.')[1]}.svg`), 'utf8');
  }
  html += '</div>';
}
await mkdir(path.join(REPO, 'out', '274_art_new_buildings'), { recursive: true });
await writeFile(path.join(REPO, 'out', '274_art_new_buildings', 'glyph_sheet.html'), html + '</body></html>');
