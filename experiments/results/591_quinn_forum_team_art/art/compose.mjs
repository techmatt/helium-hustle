// 591: the picker for round quinn_forum_r2, each candidate as the game shows it: Scene.tsx's markup under
// the real web/src/style.css (whose `object-fit: cover` makes the crop), with the slide's text from
// content/scenes.json, at 1600 x 900. Writes art/pickers/quinn_forum_r2/: one JPEG per option of
// captions.json and manifest.json, options in the captions' order (first = the one in the game now).
// Needs web/node_modules (the game's font) and no server. Run from anywhere:
//   node experiments/results/591_quinn_forum_team_art/art/compose.mjs
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { capture, launch, sleep } from '../../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, '../../../..');
const ROUND = 'quinn_forum_r2';
const raw = resolve(repo, 'art', ROUND, 'raw');
const out = resolve(repo, 'art/pickers', ROUND);
const work = resolve(repo, 'out/591_quinn_forum_team_art/compose');
mkdirSync(out, { recursive: true });
mkdirSync(work, { recursive: true });

const { title, intro, row } = JSON.parse(readFileSync(resolve(here, 'captions.json'), 'utf8'));
const find = (v) => {
  if (v === null || typeof v !== 'object') return undefined;
  if (v.id === row.id && typeof v.text === 'string') return v.text;
  for (const x of Object.values(v)) {
    const t = find(x);
    if (t !== undefined) return t;
  }
  return undefined;
};
const text = find(JSON.parse(readFileSync(resolve(repo, 'content/scenes.json'), 'utf8')));
if (!text) throw new Error(`compose: no slide ${row.id} in content/scenes.json`);

const escape = (s) => s.replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]);
// The page's text font (main.tsx imports it), then its styles.
const styles = ['web/node_modules/@fontsource/ibm-plex-sans/400.css', 'web/src/style.css'].map((f) => {
  if (!existsSync(resolve(repo, f))) throw new Error(`compose: missing ${f} (npm ci in web/)`);
  return `<link rel="stylesheet" href="${pathToFileURL(resolve(repo, f)).href}">`;
});
const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve(work, 'profile') });
const options = [];
try {
  for (const [key, label] of Object.entries(row.options)) {
    const png = resolve(raw, `${row.id}-${key}.png`);
    if (!existsSync(png)) throw new Error(`compose: missing ${png}`);
    const page = resolve(work, `${key}.html`);
    writeFileSync(
      page,
      `<!doctype html><html data-theme="light"><meta charset="utf-8">${styles.join('')}
<div class="scene" style="animation:none"><img class="scene-art" src="${pathToFileURL(png).href}" alt="">
<div class="scene-band">${text.split('\n\n').map((t) => `<p class="scene-text">${escape(t)}</p>`).join('')}</div></div></html>\n`,
    );
    await b.send('Page.navigate', { url: pathToFileURL(page).href });
    let ready = false;
    for (let i = 0; i < 50 && !ready; i++) {
      await sleep(200);
      ready = await b.evaluate(
        `document.fonts.ready.then(() => { const i = document.querySelector('.scene-art'); return !!i && location.href.endsWith(${JSON.stringify(`/${key}.html`)}) && i.complete && i.naturalWidth > 0 && getComputedStyle(i).objectFit === 'cover'; })`,
      );
    }
    if (!ready) throw new Error(`compose: ${key} did not render`);
    const image = `${row.id}-${key}.jpg`;
    await capture(b, resolve(out, image), { format: 'jpeg', quality: 90 });
    options.push({ key, image, label });
  }
} finally {
  b.close();
}
const manifest = { name: ROUND, title, intro, rows: [{ id: row.id, label: row.label, options }] };
writeFileSync(resolve(out, 'manifest.json'), `${JSON.stringify(manifest, null, 1)}\n`);
console.log(`${options.length} options -> ${out}`);
process.exit(0);
