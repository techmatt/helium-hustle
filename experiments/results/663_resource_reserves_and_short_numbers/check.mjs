// 663's browser check, against a served `vite preview`: the Reserve panel at 1280 and 1600 px, a project
// at Max stopping at a Credits reserve, and the new lines in Text. HH_URL is the page, HH_SHOTS a folder.
//   HH_URL=http://localhost:55727/ HH_SHOTS=out/<item> node experiments/results/663_resource_reserves_and_short_numbers/check.mjs
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const shots = process.env.HH_SHOTS;
let red = 0;
const check = (ok, what) => {
  console.log(`${ok ? 'ok ' : 'RED'} ${what}`);
  if (!ok) red += 1;
};

async function at(width) {
  const b = await launch({ width, height: 900, profileRoot: resolve(here, '../../../out/663-profile') });
  const d = driver(b, { url: pageUrl('check663') });
  const shot = async (name) => shots && (await capture(b, resolve(shots, `${name}-${width}.png`)));
  try {
    await d.load();
    await d.startScenario('everything');
    await d.cheats(true).catch(() => {});
    await d.clearModals();
    await d.speed(0);
    await d.panel('projects');
    await sleep(300);
    const wide = (sel) => b.evaluate(`(() => { const e = document.querySelector(${q(sel)}); return e.scrollWidth - e.clientWidth; })()`);
    await shot('closed');
    await d.click('[data-testid="reserves-open"]');
    await sleep(200);
    check((await wide('[data-testid="reserves"]')) <= 0, `${width}: the open panel fits its width`);
    const type = async (id, text) => {
      const at = await b.evaluate(`(() => { const r = document.querySelector('[data-reserve="${id}"] .reserve-number').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
      await d.clickAt(...at);
      await b.send('Input.insertText', { text });
      await d.press('Enter');
      await sleep(200);
    };
    const set = (id) => b.evaluate(`JSON.stringify(window.hhDebug.view().reserves.rows.find((x) => x.id === '${id}').set)`);
    await type('credits', '1.5k');
    await type('titanium', '35%');
    check((await set('credits')) === '{"n":1500}' && (await set('titanium')) === '{"percent":35}', `${width}: typed numbers set them`);
    await type('credits', '5B');
    await type('titanium', 'junk');
    check((await set('credits')) === '{"n":1500}' && (await set('titanium')) === '{"percent":35}', `${width}: a number too large, or none, puts the old one back`);
    await shot('open');
    await d.click('[data-testid="reserves-switch"]');
    await shot('off');
    check((await set('credits')) === '{"n":1500}', `${width}: off, the numbers stay`);
    await d.click('[data-testid="reserves-switch"]');
    await type('titanium', '0');
    await d.click('[data-testid="reserves-open"]');
    // Text: the new lines read.
    await d.openText();
    await b.evaluate(`(() => { const el = document.querySelector('[data-testid="text-editor-area"]'); el.focus(); el.select(); })()`);
    await b.send('Input.insertText', { text: 'if credits < 1M:\n  reserve credits 50k\nload pads above 25%\n' });
    await sleep(900);
    await shot('text');
    const read = await b.evaluate('document.body.innerText');
    check(/1 line can't be read/.test(read) && /write reserve <resource> 25%/.test(read), `${width}: if credits < 1M and reserve credits 50k read; the old ending points to reserve`);
    check(b.errors.length === 0, `${width}: no page errors ${b.errors.join('; ')}`);
  } finally {
    await b.close?.();
  }
}

for (const width of [1280, 1600]) await at(width);
process.exit(red ? 1 : 0);
