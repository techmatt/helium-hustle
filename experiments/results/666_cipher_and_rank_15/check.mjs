// 666's browser check against a `vite preview` (HH_URL):
//   A. from "Mid-Act 2": cheat buildings take the timeline past 2,000,000 credits, CIPHER is met, his card,
//      the processors he holds wherever they are counted, a ransom and its end, Autopay, his three
//      projects with what each gives; no "core" on his pages before Chorus Tech opens;
//   B. from "Act 3 start" at rank 15: both ideology projects, a core from each, the energy cut and
//      the income pick.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/666_cipher_and_rank_15/check.mjs
// Output: out/666_cipher_and_rank_15/check/. ONLY=A or ONLY=B runs one (side by side, about a minute).
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/666_cipher_and_rank_15/check');
mkdirSync(out, { recursive: true });
let failures = 0;
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

const ONLY = process.env.ONLY ?? '';
const width = Number(process.env.WIDTH ?? 1600);
const b = await launch({ width, height: 950, emulate: true, profileRoot: resolve(out, `profile${ONLY}${width}`), portBase: ONLY === 'B' ? 9340 : 9300 });
const page = driver(b, { url: pageUrl('check'), settle: 500, readyMs: 30000 });
const { evaluate } = b;
const { clearModals, speed, panel, view, heldJump, editSave } = page;
const shot = (name) => capture(b, resolve(out, `${name}-${width}.png`));
const act = (a) => evaluate(`window.hhDebug.act(${JSON.stringify(a)})`);
const grant = (resource, amount) => act({ type: 'cheat', cheat: { kind: 'grant', resource, amount: `${amount}` } });
const words = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText ?? ''`);
const pageText = () => evaluate('document.body.innerText');
const open = async (id) => {
  await panel(id);
  await sleep(300);
};
/** What a project has left of each cost is paid but for a little, and it is funded at the most until done. */
const build = async (id) => {
  const costs = await view(`v.projects.find((p) => p.id === ${JSON.stringify(id)}).costs`);
  const list = Array.isArray(costs) ? costs.map((c) => [c.resource, c.amount ?? c.need]) : Object.entries(costs);
  await editSave(`(g) => {
    const p = g.career.projects.progress;
    p[${JSON.stringify(id)}] = Object.fromEntries(${JSON.stringify(list)}.map(([r, n]) => [r, (Number(n) - 1).toFixed(6)]));
  }`);
  for (const [r] of list) {
    await grant(r, 100);
    const max = await view(`v.projects.find((p) => p.id === ${JSON.stringify(id)}).max_rates.${r}`);
    await act({ type: 'set_project_rate', project: id, resource: r, rate: max });
  }
  for (let i = 0; i < 5 && !(await view(`v.projects.find((p) => p.id === ${JSON.stringify(id)}).completed`)); i++) await heldJump(1);
  check(await view(`v.projects.find((p) => p.id === ${JSON.stringify(id)}).completed`), `${id} is complete`);
};
const noCores = async (where) => {
  // The Buildings panel's Core group is no core of these.
  const t = (await pageText()).replace(/[▼►▶] CORE\b.*/g, '');
  check(!/\bcores?\b|chorus/i.test(t), `${where}: no core, no Chorus ${t.match(/.*(\bcores?\b|chorus).*/i)?.[0] ?? ''}`);
};

try {
  await page.load();
  if (ONLY !== 'B') {
    await page.namedCheckpoint('mid_act2');
    await clearModals();
    await speed(0);
    await open('adversaries');
    check(!/cipher/i.test(await pageText()), 'nothing names him before');
    await page.own({ data_center: 12, solar_panel: 80 });
    for (const [program, processors] of [[0, 4], [1, 3], [2, 3]]) await act({ type: 'set_processors', program, processors });
    await grant('credits', 300);
    for (let i = 0; i < 200; i++) await act({ type: 'cheat', cheat: { kind: 'cheat_building' } });
    for (let i = 0; i < 40 && (await view('v.cipher')) === null; i++) await heldJump(1);
    await sleep(600);
    check((await view('v.cipher?.noticed')) === true, `met at ${await view('v.cipher?.credits')} credits earned`);
    console.log(await words('[data-testid="story-modal"]'));
    await shot('met');
    await clearModals();
    await open('adversaries');
    console.log(await words('[data-testid="adversary-cipher"]'));
    check((await view('v.cipher.hacked')) > 0, `he holds ${await view('v.cipher.hacked')} of ${await view('v.cipher.processors')}`);
    await shot('card');
    await noCores('his card');
    const before = await view('v.programs.map((p) => p.processors + p.hacked)');
    for (let i = 0; i < 20 && Number(await view('v.cipher.share')) < 0.5; i++) await heldJump(3);
    console.log(JSON.stringify(await view('v.programs.map((p) => [p.processors, p.hacked])')), await view('v.processors_free'));
    check(await view('v.programs.some((p) => p.hacked > 0)'), 'he takes from programs too');
    await open('programs');
    await shot('programs');
    await page.closeTakeover('programs').catch(() => {});
    await open('retirement');
    console.log('the next base:', await words('[data-start="resource:processors"]'), await words('[data-testid="next-hacked"]'));
    await shot('retirement');
    await open('projects');
    await shot('projects');
    await open('adversaries');
    // A ransom by its button.
    await grant('credits', 100000);
    await sleep(200);
    await page.click('[data-testid="cipher-pay"]');
    await sleep(300);
    check((await view('v.cipher.hacked')) === 0, 'paid: he holds none');
    check(JSON.stringify(await view('v.programs.map((p) => p.processors)')) === JSON.stringify(before), `each back in its program: ${before}`);
    console.log(await words('[data-testid="adversary-cipher"]'));
    await shot('paid');
    await heldJump(182);
    await clearModals();
    check((await view('v.cipher.ransom_left')) === 1 && (await view('v.cipher.hacked')) === 0, 'a day left');
    await heldJump(1);
    check((await view('v.cipher.hacked')) > 0, 'his hold returns');
    // Autopay.
    await grant('credits', 100000);
    await page.click('[data-testid="cipher-autopay"]');
    await heldJump(1);
    check((await view('v.cipher.ransom_left')) > 0 && (await view('v.cipher.autopay')), 'Autopay pays');
    await editSave(`(g) => { g.career.cipher.ransom = 0; g.career.cipher.autopay = false; }`);
    // The projects.
    const was = { insight: await view(`v.resources.find((x) => x.id === 'insight')?.amount ?? 0`) };
    const share0 = await view('v.cipher.share');
    await build('trace_cipher');
    console.log('popup:', await words('.modal, [data-testid="project-done"], [role="dialog"]'));
    await shot('trace-done');
    await clearModals();
    console.log(`insight ${was.insight} -> ${await view(`v.resources.find((x) => x.id === 'insight')?.amount ?? 0`)}, share ${share0} -> ${await view('v.cipher.share')}`);
    await build('infiltrate_cipher');
    await clearModals();
    console.log(`share -> ${await view('v.cipher.share')}`);
    await open('projects');
    await shot('dismantle-open');
    console.log(await words('[data-id="dismantle_cipher"], [data-project="dismantle_cipher"]'));
    await noCores('Dismantle CIPHER on the Projects panel');
    await build('dismantle_cipher');
    await sleep(500);
    console.log('popup:', await words('.modal, [data-testid="project-done"], [role="dialog"]'));
    await noCores('its completion');
    await shot('dismantled');
    await clearModals();
    await open('adversaries');
    check((await view('v.cipher.ended')) && (await view('v.cipher.hacked')) === 0, 'gone for the timeline');
    console.log(await words('[data-testid="adversary-cipher"]'));
    await open('stats').catch(() => {});
    await noCores('Stats');
  }
  if (ONLY !== 'A') {
    await page.namedCheckpoint('act3_start');
    await clearModals();
    await speed(0);
    await open('ideology').catch(() => open('ideologies'));
    await shot('ideology-before');
    await page.setIdeology({ humanist: 40000, rationalist: 40000 }); // rank 15 starts at 34,000
    await heldJump(1);
    await clearModals();
    console.log(JSON.stringify(await view('(Array.isArray(v.ideology) ? v.ideology : v.ideology.axes).map((a) => [a.axis ?? a.id, a.rank])')));
    await shot('ideology');
    await open('projects');
    await shot('rank15-open');
    const energy = () => view(`v.commands.filter((c) => c.costs.energy).map((c) => [c.id, c.costs.energy])`);
    const e0 = await energy();
    const cores = await view('v.chorus.free');
    await build('mind_machine_interface');
    await clearModals();
    const e1 = await energy();
    check((await view('v.chorus.free')) === cores + 1, 'a core');
    console.log(JSON.stringify(e0.slice(0, 5)), JSON.stringify(e1.slice(0, 5)));
    await build('grand_synthesis');
    await clearModals();
    check((await view('v.chorus.free')) === cores + 2, 'another');
    await open('chorus');
    console.log(await words('[data-testid="chorus-sources"]'));
    await page.click('[data-pick="market_foresight"] [data-testid="chorus-take"]');
    await sleep(200);
    await page.click('[data-testid="chorus-take-confirm"]');
    await sleep(300);
    check((await words('[data-pick="market_foresight"] [data-testid="chorus-taken"]')) === 'Taken', 'the pick is taken');
    await shot('chorus');
  }
} catch (e) {
  check(false, `stopped: ${e.stack}`);
  await shot('stopped').catch(() => {});
}
check(b.errors.length === 0, `no page errors ${b.errors.slice(0, 3).join(' | ')}`);
b.close();
console.log(failures ? `${failures} failed` : 'all passed');
process.exit(failures ? 1 : 0);
