// 267's browser check against a `vite preview` build (HH_URL): an over-cap purchase is
// refused in the game. A new game, cheats on, credits plenty and circuits and titanium at
// their caps (10 and 20): the second Data Center costs 12 circuits and 30 titanium, past
// both caps, so its card is gray with the hint "Needs more Circuit Boards and Titanium
// storage", and a click buys nothing. Screenshots to SHOTS (default out/267_over_cap_stock/shots).
//   HH_URL=http://localhost:<port>/ node experiments/results/267_over_cap_stock/check.mjs
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const OUT = 'out/267_over_cap_stock';
const SHOTS = resolve(process.env.SHOTS ?? `${OUT}/shots`);
mkdirSync(SHOTS, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { load, readStory, cheats, grant, panel, speed, click } = d;
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const amount = (res) => evaluate(`Number(document.querySelector('tr[data-res="${res}"]')?.dataset.amount ?? 'NaN')`);
const card = (id) =>
  evaluate(`(() => {
    const c = document.querySelector('[data-testid="buy-${id}"]');
    return c && { owned: Number(c.dataset.owned), buyable: c.classList.contains('can-buy'),
      hint: c.querySelector('.buy-hint')?.textContent ?? '',
      shortCosts: [...c.querySelectorAll('.cost-item.short')].length };
  })()`);

await load(url);
await readStory();
await speed(0);
await cheats();
await grant('credits', 2000);
await grant('circuits', 10);
await grant('titanium', 20);
await panel('buildings');
await sleep(500);
check((await amount('titanium')) === 20 && (await amount('circuits')) === 10, 'titanium and circuits at their caps');
const before = await card('data_center');
check(before && before.owned === 1 && !before.buyable, `the second Data Center is not buyable: ${JSON.stringify(before)}`);
check(/Needs more Circuit Boards and Titanium storage/.test(before?.hint ?? ''), `its hint names the storage: "${before?.hint}"`);
check((before?.shortCosts ?? 0) >= 2, 'both over-cap costs are marked');
await capture(b, resolve(SHOTS, '267_over_cap_card.png'));
await click('[data-testid="buy-data_center"]', 'the Data Center card');
await sleep(500);
const after = await card('data_center');
check(after.owned === 1, `a click buys nothing: owned ${after.owned}`);
check((await amount('titanium')) === 20 && (await amount('credits')) >= 2000, 'nothing paid');
await b.close?.();
const failed = results.filter((r) => r.startsWith('FAIL'));
console.log(failed.length ? `${failed.length} failed` : 'all passed');
process.exit(failed.length ? 1 : 0);
