// 176's browser check, against a `vite preview` (HH_URL): Story's act bands show their act's
// card image (content/scenes.json's card slide, src/assets/scenes/<image>.webp), the same file
// the scene's card slide shows.
//   1. A new game: skip Act 1's scene. Cheats on, so Act 2's band shows before it is reached.
//   2. Story: the Act 1 band's painting is a1_card, the Act 2 band's a2_card.
//   3. The Act 2 band plays its scene; Enter walks it to its card slide, whose image is the
//      band's file.
// Shots (HH_SHOTS, default out/176_act2_card_round_and_story_bands/shots/): the bands.
// Run from web/: HH_URL=http://localhost:60364/ node ../experiments/results/176_act2_card_round_and_story_bands/check.mjs
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, '../../..');
const url = pageUrl('check');
const out = resolve(repo, 'out/176_act2_card_round_and_story_bands');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const scenes = JSON.parse(readFileSync(resolve(repo, 'content/scenes.json'), 'utf8'));
const cardOf = Object.fromEntries(scenes.map((s) => [s.act, s.slides.find((x) => x.card)?.image]));

const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { exists, click, load, panel, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const settle = () => sleep(700);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const bandArt = (act) =>
  evaluate(`(() => { const e = document.querySelector('[data-testid="act-band"][data-act="${act}"]');
    return e ? { art: e.classList.contains('has-art'), bg: getComputedStyle(e).backgroundImage } : null; })()`);

try {
  await load();
  await settle();
  await key('Escape');
  await settle();
  if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
  await settle();
  await cheats();
  await panel('story');
  await settle();

  for (const act of [1, 2]) {
    const band = await bandArt(act);
    const stem = cardOf[act];
    check(band?.art && new RegExp(`/${stem}[-.]`).test(band.bg), `Act ${act} band shows ${stem}: ${band?.bg}`);
    await evaluate(`document.querySelector('[data-testid="act-band"][data-act="${act}"]').scrollIntoView({ block: 'center' })`);
    await settle();
    await capture(b, resolve(shots, `176_act${act}_band.png`));
  }

  // The Act 2 band's scene: click through to its card slide and compare its image.
  const bandBg = (await bandArt(2))?.bg ?? '';
  await click('[data-testid="act-band"][data-act="2"]');
  await settle();
  let cardBg = null;
  for (let i = 0; i < 10 && !cardBg; i++) {
    const html = await evaluate(`document.querySelector('[data-testid="scene"][data-slide="a2_card"] img')?.src ?? null`);
    if (html) cardBg = html;
    else {
      await key('Enter');
      await settle();
    }
  }
  const file = (s) => (s ?? '').match(/a2_card[^/")]*\.webp/)?.[0];
  check(cardBg && file(cardBg) === file(bandBg), `Act 2 card slide shows the band's file: ${file(cardBg)} vs ${file(bandBg)}`);
} finally {
  await b.close();
}
console.log(failures.length ? `FAILED: ${failures.length}` : 'all ok');
process.exitCode = failures.length ? 1 : 0;
