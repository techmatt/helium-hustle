// 596's browser check, against a `vite preview` (HH_URL), from the repo root (~1 min; HH_PART=hunt,
// cards or earth runs one part, so the three can run side by side):
//   HH_URL=http://localhost:<port>/ node experiments/results/596_space_view_scout_hunts_and_cards/check.mjs
// hunt:  two scouts, two ships: each ship reaches its scout inside two weeks, then that scout's hull
//        falls every day, through its darts, until it is gone; no label says "staged", and each is
//        its card's number and hull.
// cards: one Cutter on short output has the slowed line, and not once output covers it; the scouts
//        card first while any is here; the strength in one place; no number said twice.
// earth: Earth's map moves while its lit edge doesn't, at one pace at 1x and 200x, and stands while
//        paused (skipped when the Earth commit is reverted: `hhDebug.earth` is gone).
import { open, sleep } from './page.mjs';
import { space } from './states.mjs';

const PART = process.env.HH_PART;
let failed = 0;
const check = (name, ok, detail = '') => {
  if (!ok) failed++;
  console.log(ok ? 'PASS' : 'FAIL', name, typeof detail === 'string' ? detail : JSON.stringify(detail));
};
const wants = (p) => !PART || PART === p;
const page = await open(`check-${PART ?? 'all'}`);
const { evaluate, d } = page;
const cards = () => evaluate(`[...document.querySelectorAll('.space-cards > [data-testid^="space-card-"]')].map((e) => e.dataset.testid)`);

/** Every day's swarm as the page's view gives it, with the field's labels and the cards' words
 * at the same moment: sampled in the page on each frame until \`until\` holds or \`ms\` pass. */
const record = async (until, ms, speed) => {
  await evaluate(
    `(() => {
      window.__rec = null;
      const done = (x) => { window.__rec = x; };
      const out = []; const t0 = performance.now(); let last = -1;
      const until = ${until};
      // How far the middle of each firing ship's craft is from its scout, field units.
      const far = (f) => (f?.ships ?? []).filter((w) => w.firing && w.craft.length).map((w) => {
        const s = f.scouts.find((x) => x.number === w.target);
        const mid = (k) => w.craft.reduce((n, c) => n + c[k], 0) / w.craft.length;
        return s ? Math.hypot(mid('x') - s.x, mid('y') - s.y) : 0;
      });
      const step = () => {
        const sw = window.hhDebug.swarm(); const f = window.hhDebug.field();
        if (sw && sw.day !== last) {
          last = sw.day;
          const card = {};
          for (const s of sw.scouts) card[s.number] = document.querySelector('[data-testid="space-scout-' + s.number + '"]')?.innerText.replace(/\\s+/g, ' ') ?? null;
          out.push({ day: sw.day, scouts: sw.scouts.map((s) => ({ n: s.number, hull: Number(s.hull), here: s.ships_here, darting: s.land > sw.day, at: s.at })), ships: sw.ships.map((w) => ({ t: w.target, land: w.land })), labels: f?.labels ?? [], far: far(f), card });
        }
        if (until(sw) || performance.now() - t0 > ${ms}) done({ out, staged: /staged/i.test(document.body.innerText) });
        else requestAnimationFrame(step);
      };
      step();
    })()`,
  );
  // Polled: one call may wait 30 s at most. A story page (The First Kill) holds the clock: read
  // away, the speed set again.
  for (;;) {
    await sleep(1000);
    if ((await evaluate('window.hhDebug.screens()')).pages > 0 || (await evaluate('window.hhDebug.screens().speed')) !== speed) {
      await d.clearModals();
      await d.speed(speed);
    }
    if (await evaluate('!!window.__rec')) return evaluate('window.__rec');
  }
};

try {
  if (wants('hunt')) {
    // A third of the hull, so a lone Cutter's hunt fits a minute at 10x.
    await page.serve(space({ hull: 0.33 }));
    const first = await page.swarm();
    await d.speed(10);
    const { out, staged } = await record('(sw) => sw.scouts.length === 0', 75000, 10);
    const days = out.map((x) => x.day);
    for (const n of [1, 2]) {
      const reach = out.find((x) => x.scouts.find((s) => s.n === n)?.here > 0);
      check(`scout #${n}: a ship reaches it inside two weeks`, !!reach && reach.day - first.day <= 14, `day ${reach && reach.day - first.day}`);
      const rows = out.filter((x) => reach && x.day >= reach.day).map((x) => ({ day: x.day, ...x.scouts.find((s) => s.n === n) })).filter((x) => x.n);
      // One Cutter's fire a day; a frame that skipped days must show each skipped day's too.
      const a_day = Math.min(...rows.slice(1).map((x, i) => (rows[i].hull - x.hull) / (x.day - rows[i].day)));
      const most = Math.max(...rows.slice(1, 40).map((x, i) => (rows[i].hull - x.hull) / (x.day - rows[i].day)));
      const still = a_day > 0.99 * most && a_day > 0 ? [] : rows.slice(1).filter((x, i) => rows[i].hull - x.hull < 0.99 * most * (x.day - rows[i].day));
      const moved = new Set(rows.map((x) => JSON.stringify(x.at))).size - 1;
      check(`scout #${n}: its hull falls every day until it is gone`, rows.length > 20 && still.length === 0 && out.at(-1).scouts.length === 0, `${rows.length} days seen, ${still.length} short of a day's fire (${most.toFixed(2)}), ${moved} darts, ${rows.filter((x) => x.darting).length} days under way`);
    }
    const far = out.flatMap((x) => x.far).sort((a, b) => a - b);
    const mid = far[far.length >> 1];
    check('the ships drawn firing are round their scout: half the days inside an Earth radius (299 units)', mid < 299, `median ${Math.round(mid)}`);
    console.log(`  ${days.length} of ${days.at(-1) - days[0]} days sampled`);
    check('no "staged" on the page', !staged);
    // At rest, so the canvas's label and the card are of one moment.
    await page.serve(space());
    await d.speed(10);
    let same = 0;
    for (let i = 0; i < 4; i++) {
      await sleep(1500);
      await d.speed(0);
      await sleep(200);
      const labels = (await page.field()).labels;
      const words = await page.text('space-scouts');
      const pairs = labels.map((l) => l.match(/^(.+ #\d+) · (\d+%)$/));
      if (labels.length && pairs.every((m) => m && new RegExp(`${m[1]} .*?hull ${m[2]} `).test(words))) same++;
      else console.log('  labels', labels, 'cards', words);
      if (i === 3) await page.shot('fight');
      await d.speed(10);
    }
    check('each label is its card\'s name, number and hull', same === 4, `${same} of 4 moments`);
  }
  if (wants('cards')) {
    const yards = async (o, name) => {
      await page.serve(space(o));
      await d.speed(1);
      await sleep(1500);
      await d.speed(0);
      await page.shot(name);
      return { slowed: await page.text('space-keel-slowed'), all: await page.text('space-view'), cards: await cards(), strength: await page.text('space-fleet-strength') };
    };
    const short = await yards({ keels: [['cutter', 9000]], alert: 0.3 }, 'short');
    check('one Cutter on short output: the slowed line', short.slowed === "Slowed: the yards can't fund it at full speed.", short.slowed);
    check('scouts first while any is here', short.cards[0] === 'space-card-scouts', short.cards);
    check('the strength in one place', /^Our fleet \d+, \d+ with ships being built$/.test(short.strength) && !(await evaluate(`!!document.querySelector('.space [data-testid="fleet-mix"]')`)), short.strength);
    check('uneven colors say so', short.all.includes('Uneven colors lower the total.'));
    check('light ships: the wings line', !!(await page.text('space-wings')), await page.text('space-wings'));
    const covered = await yards({ scouts: 0, keels: [['cutter', 9000]], alert: 1, production: 12000 }, 'covered');
    check('output covers it: no slowed line', covered.slowed === null, covered.slowed ?? 'none');
    check('no scouts: the card in its usual place, last', covered.cards.at(-1) === 'space-card-scouts', covered.cards);
    check('wave 1 said once', (covered.all.match(/Wave 1\b/g) ?? []).length === 1, covered.all.match(/Wave 1[^.]{0,12}/g));
    // Its breakdown open too.
    await evaluate(`[...document.querySelectorAll('[data-testid="space-card-production"] summary, [data-testid="space-card-production"] button')].forEach((e) => e.click())`);
    await sleep(300);
    await page.shot('production-open');
    const output = await page.text('space-card-production');
    const n = output.match(/[\d,.]+K?(?= ship points)/)?.[0];
    check('full alert: the output said once', !!n && output.split(n).length === 2, output);
    const none = await yards({ scouts: 0 }, 'none-building');
    check('nothing being built: the fleet alone', /^Our fleet \d+$/.test(none.strength), none.strength);
  }
  if (wants('earth') && (await (async () => (await page.serve(space()), evaluate('!!window.hhDebug.earth')))())) {
    const { earth } = await import('./earth/check.mjs');
    await earth(page, check);
  }
  check('no page errors', page.b.errors.length === 0, page.b.errors);
} finally {
  await page.b.close();
}
console.log(failed ? `${failed} FAILED` : 'all pass');
process.exit(failed ? 1 : 0);
