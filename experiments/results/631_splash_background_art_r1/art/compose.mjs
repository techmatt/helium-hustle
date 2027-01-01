// 631: the picker for a splash background round. Writes art/pickers/<round>/ (the round is captions.json's):
//   index.html      splash.html made self-contained: every candidate filling the window under the mock
//                   title and menu, through the real splash's dark layer, with the switch that hides
//                   them (opens straight from disk)
//   <key>.jpg       each painting bare, 2560 x 1440
//   <key>-menu.jpg  as the splash would show it in a 2560 x 1330 window (the conductor picker's image)
//   manifest.json   one keep-or-drop row, options in captions.json's order
// and, for checking only, out/<item>/shots/<key>-1280.jpg: the same at 1280 x 720.
// Needs finish.py's finals and web/node_modules (the fonts); no server. Run from anywhere, with the
// recipe folder of a later round (default: this one, round 1):
//   node experiments/results/631_splash_background_art_r1/art/compose.mjs [experiments/results/<item>/art]
// A captions.json `from` names a painting outside the round's final/: { <key>: <path under art/> }.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { capture, launch, sleep } from '../../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, '../../../..');
const recipe = process.argv[2] ? resolve(repo, process.argv[2]) : here;
const { round: ROUND, title, intro, row, from = {} } = JSON.parse(readFileSync(resolve(recipe, 'captions.json'), 'utf8'));
const finals = resolve(repo, 'art', ROUND, 'final');
const out = resolve(repo, 'art/pickers', ROUND);
const work = resolve(repo, 'out', basename(dirname(recipe)));
const shots = resolve(work, 'shots');
mkdirSync(out, { recursive: true });
mkdirSync(shots, { recursive: true });

const options = Object.entries(row.options).map(([key, label]) => ({ key, label, image: `${key}.jpg` }));
const painting = (key) => (from[key] ? resolve(repo, 'art', from[key]) : resolve(finals, `${key}.png`));
for (const o of options) if (!existsSync(painting(o.key))) throw new Error(`compose: missing ${painting(o.key)} (finish.py)`);

const jpegs = spawnSync(
  'python',
  ['-c', 'import sys; from PIL import Image\nfor src, dst in zip(sys.argv[1::2], sys.argv[2::2]): Image.open(src).save(dst, quality=93, subsampling=0)', ...options.flatMap((o) => [painting(o.key), resolve(out, o.image)])],
  { encoding: 'utf8' },
);
if (jpegs.status !== 0) throw new Error(`compose: ${jpegs.stderr}`);

// The game's styles with its fonts inlined, so index.html needs nothing beside it but the paintings.
const fonts = ['rajdhani/600', 'rajdhani/700', 'ibm-plex-sans/400', 'ibm-plex-sans/600'].map((f) => {
  const css = resolve(repo, `web/node_modules/@fontsource/${f}.css`);
  if (!existsSync(css)) throw new Error(`compose: missing ${css} (npm ci in web/)`);
  const latin = readFileSync(css, 'utf8').split('/* ').find((s) => /^\S*-latin-\d+-normal \*\//.test(s));
  if (!latin) throw new Error(`compose: no latin face in ${css}`);
  return `/* ${latin}`.replace(/src:[^;]*;/, (src) => {
    const file = resolve(dirname(css), src.match(/url\(([^)]*\.woff2)\)/)[1]);
    return `src: url(data:font/woff2;base64,${readFileSync(file).toString('base64')}) format('woff2');`;
  });
});
const style = readFileSync(resolve(repo, 'web/src/style.css'), 'utf8');
const html = readFileSync(resolve(here, 'splash.html'), 'utf8')
  .replace('<!--TITLE-->', () => title)
  .replace('<!--STYLES-->', () => `<style>${fonts.join('\n')}\n${style}</style>`)
  .replace('/*OPTIONS*/[]', () => JSON.stringify(options).replaceAll('<', '\\u003c'));
const page = resolve(out, 'index.html');
writeFileSync(page, html);

async function shoot(width, height, file) {
  const b = await launch({ width, height, emulate: true, profileRoot: resolve(work, 'profile') });
  try {
    for (const o of options) {
      await b.send('Page.navigate', { url: 'about:blank' });
      await b.send('Page.navigate', { url: `${pathToFileURL(page).href}#${o.key},shot` });
      let ready = false;
      for (let i = 0; i < 50 && !ready; i++) {
        await sleep(100);
        ready = await b.evaluate(
          `document.fonts.ready.then(() => { const i = document.querySelector('.bg'); return !!i && i.src.endsWith(${JSON.stringify(`/${o.image}`)}) && i.complete && i.naturalWidth === 2560 && document.fonts.check('700 40px Rajdhani') && ((s) => s.fontFamily.includes('Rajdhani') && parseFloat(s.fontSize) >= 40)(getComputedStyle(document.querySelector('.splash-title'))); })`,
        );
      }
      if (!ready) throw new Error(`compose: ${o.key} did not render at ${width}`);
      await capture(b, file(o.key), { format: 'jpeg', quality: 92 });
    }
    if (b.errors.length) throw new Error(`compose: page errors: ${b.errors.join('; ')}`);
  } finally {
    b.close();
  }
}
await Promise.all([
  shoot(2560, 1330, (k) => resolve(out, `${k}-menu.jpg`)),
  shoot(1280, 720, (k) => resolve(shots, `${k}-1280.jpg`)),
]);

const manifest = {
  name: ROUND,
  title,
  intro,
  rows: [{ id: row.id, label: row.label, note: row.note, kind: 'many', options: options.map((o) => ({ key: o.key, image: `${o.key}-menu.jpg`, label: o.label })) }],
};
writeFileSync(resolve(out, 'manifest.json'), `${JSON.stringify(manifest, null, 1)}\n`);
console.log(`${options.length} options -> ${out}`);
process.exit(0);
