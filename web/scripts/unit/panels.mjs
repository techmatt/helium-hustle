// Where cards, tiles and dots go: pads, help cards, the nav grid, speeds, Buildings, news dots. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { navSlots, pictureTiles } from '../../src/ui/navSlots.ts';
import { grownSizes, packSections } from '../../src/ui/sectionPack.ts';
import { bestColumns, holeOf, packColumns } from '../../src/ui/columnPack.ts';
import { sentenceTone } from '../../src/ui/effectTone.ts';
import { padState, padsShortOfFuel, shortOfFuelText, tileFlags } from '../../src/ui/padState.ts';
import { besideList, placeCard } from '../../src/ui/helpPlace.ts';
import { isSpeed, offeredSpeed, speedsOffered } from '../../src/speeds.ts';
import { content } from '../content.mjs';
import { tally } from './setup.mjs';

// Pads full but short of propellant (140): counted for the yellow Launch Pad card and dot.
{
  const pad = (o = {}) => ({ active: true, paused: false, good: 'he3', ready: false, fueled: false, powered: true, cargo: '80', capacity: '80', cooldown: 0, ...o });
  assert.equal(padState(pad()), 'blocked');
  assert.equal(padState(pad({ fueled: true, powered: false })), 'blocked', '405: short of a launch\'s energy');
  assert.equal(padState(pad({ fueled: true, powered: false, cargo: '79' })), 'loading', 'not full');
  assert.equal(padState(pad({ fueled: true, ready: true })), 'ready');
  assert.equal(padState(pad({ cargo: '79' })), 'loading', 'not full');
  assert.equal(padState(pad({ paused: true })), 'paused');
  // 403: a launched pad returns, empty, for its cooldown: it reads Returning, paused or not.
  assert.equal(padState(pad({ cargo: '0', cooldown: 20 })), 'returning');
  assert.equal(padState(pad({ cargo: '0', cooldown: 3, paused: true })), 'returning');
  assert.equal(padsShortOfFuel([pad(), pad(), pad({ fueled: true, cooldown: 2 }), pad({ active: false })]), 2);
  assert.equal(shortOfFuelText(2), '2 pads full, short of propellant or energy');
  assert.equal(shortOfFuelText(1), '1 pad full, short of propellant or energy');
  // The nav tiles' dots (349: each with its own hover).
  const flags = tileFlags({ pads: [pad({ fueled: true, ready: true }), pad({ good: null })], earth_tech: { waiting: true }, cortex: null, chorus: { spendable: true } });
  assert.deepEqual(flags, { padReady: true, padNoCargo: true, padsNoFuel: 0, etWaiting: true, cortexPoint: false, coreFree: true });
  assert.deepEqual(tileFlags({ pads: [], earth_tech: null, cortex: null, chorus: null }), { padReady: false, padNoCargo: false, padsNoFuel: 0, etWaiting: false, cortexPoint: false, coreFree: false });
}

// 334: the instruction panel's card goes beside the list, never over it, inside the window,
// a tall one near the bottom shifted up.
{
  const list = { left: 900, top: 100, right: 1200, bottom: 760 };
  for (const [row, w, h] of [
    [{ top: 120, bottom: 140 }, 400, 300],
    [{ top: 720, bottom: 740 }, 400, 500],
    [{ top: 400, bottom: 420 }, 400, 900],
  ]) {
    const p = besideList(list, row, w, h, 1280, 768);
    assert.ok(p.left + w <= list.left, `over the list: ${JSON.stringify([row, p])}`);
    assert.ok(p.top >= 0 && (h > 768 - 8 || p.top + h <= 768), `out of the window: ${JSON.stringify([row, p])}`);
  }
  assert.equal(besideList({ left: 10, top: 0, right: 300, bottom: 700 }, { top: 0, bottom: 20 }, 400, 300, 1280, 768).side, 'right');
}
// 302: a help card goes below its target, else above, else beside; never over it, never
// out of the window.
{
  const t = (left, top, w = 40, h = 20) => ({ left, top, right: left + w, bottom: top + h });
  const overlaps = (p, b, w, h) => p.left < b.right && p.left + w > b.left && p.top < b.bottom && p.top + h > b.top;
  const inside = (p, w, h, vw, vh) => p.left >= 0 && p.top >= 0 && p.left + w <= vw && p.top + h <= vh;
  for (const [b, w, h, side] of [
    [t(10, 10), 200, 100, 'below'],
    [t(10, 700), 200, 100, 'above'],
    [t(990, 380), 200, 100, 'below'],
    [t(10, 200, 40, 500), 200, 300, 'right'],
    [t(900, 200, 120, 500), 200, 300, 'left'],
  ]) {
    const p = placeCard(b, w, h, 1024, 768);
    assert.equal(p.side, side, JSON.stringify(b));
    assert.ok(!overlaps(p, b, w, h), `covers its target: ${JSON.stringify([b, p])}`);
    assert.ok(inside(p, w, h, 1024, 768), `out of the window: ${JSON.stringify([b, p])}`);
  }
  tally.n += 5;
}

// The nav grid's tiles (Matt, 2026-11-26): the open ones packed in content order, no blank
// cells; the utility tiles are nav.json's last rows, so they follow the last open play tile.
{
  const t = (id, visible) => ({ id, visible });
  const ids = (tiles) => navSlots(tiles).map((c) => c.id);
  assert.deepEqual(ids([t('a', true), t('b', false), t('c', true), t('d', false)]), ['a', 'c']);
  assert.deepEqual(ids([t('a', false)]), []);
  const nav = content('nav.json');
  // 603: a system card's picture: two rows either side of its tile, the tiles shown and its own only.
  {
    const open = (ids) => nav.map((t) => ({ ...t, visible: ids === 'all' || ids.includes(t.id) }));
    const mid = pictureTiles(open('all'), 'adversaries');
    assert.equal(mid.tiles.length, 10);
    assert.deepEqual([Math.floor(mid.tiles.findIndex((t) => t.id === 'adversaries') / 2), mid.right], [2, false]);
    const early = pictureTiles(open(['buildings', 'research', 'commands', 'story', 'stats', 'menu']), 'ideologies');
    assert.deepEqual(early.tiles.map((t) => t.id), ['buildings', 'research', 'commands', 'ideologies', 'story', 'stats', 'menu']);
    assert.deepEqual([early.name, early.right], ['Ideologies', true]);
    const last = pictureTiles(open('all'), 'stats');
    assert.equal(last.tiles.at(-1).id, 'menu');
    assert.equal(last.tiles.length, nav.length % 2 ? 9 : 10, 'the last five rows');
  }
  // Read row by row in two columns (Matt, 124): Buildings, Research / Commands, Programs /
  // Launch Pads, Projects / ... / Achievements, Story / Stats, Menu.
  const head = ['buildings', 'research', 'commands', 'programs', 'launch_pads', 'projects'];
  const utility = ['achievements', 'story', 'stats', 'menu'];
  assert.deepEqual(nav.slice(0, 6).map((n) => n.id), head, 'the play tiles lead in their order');
  assert.deepEqual(nav.slice(-4).map((n) => n.id), utility, 'the utility tiles are the last rows');
  const early = nav.map((n) => t(n.id, n.visible.type === 'always'));
  // 337: Achievements opens with Act 2.
  assert.deepEqual(ids(early), ['buildings', 'commands', ...utility.slice(1)], 'a new game packs its open tiles');
}
// 563: 50x and 200x each wait for a research; a faster speed drops to the fastest open.
// 398: the speeds are the view's (`game_speeds`, `speed_max`).
const sv = (speed_max) => ({ game_speeds: [0, 1, 3, 10, 50, 200], speed_max });
assert.deepEqual(speedsOffered(sv(10)), [0, 1, 3, 10]);
assert.deepEqual(speedsOffered(sv(50)), [0, 1, 3, 10, 50]);
assert.deepEqual(speedsOffered(sv(200)), [0, 1, 3, 10, 50, 200]);
assert.deepEqual([offeredSpeed(sv(10), 200), offeredSpeed(sv(50), 200), offeredSpeed(sv(10), 3), offeredSpeed(sv(200), 200)], [10, 50, 3, 200]);
assert.deepEqual([isSpeed(sv(10), 3), isSpeed(sv(10), 2000), isSpeed(sv(10), '3')], [true, false, false]);
tally.n += 5;

// The Buildings view's rows (144): sections packed by fit, sizes that only grow.
{
  const rows = (secs, cols) => packSections(secs.map(([cat, size]) => ({ cat, size })), cols).map((r) => r.cats.join('+'));
  // Early run 1 at 3 columns: Core (Data Center, Solar Panel) with Capacity (Storage Depot),
  // then Extraction, Processing and Trade (one each); a section with nothing shown is skipped.
  const early = [['core', 2], ['capacity', 1], ['extraction', 1], ['processing', 1], ['trade', 1], ['science', 0]];
  assert.deepEqual(rows(early, 3), ['core+capacity', 'extraction+processing+trade']);
  // A narrower window splits sooner.
  assert.deepEqual(rows(early, 2), ['core', 'capacity+extraction', 'processing+trade']);
  // An unlock that overflows a row splits it; the earlier row keeps its key.
  assert.deepEqual(rows([['core', 2], ['capacity', 2], ['extraction', 1]], 3), ['core', 'capacity+extraction']);
  assert.equal(packSections([{ cat: 'core', size: 2 }, { cat: 'capacity', size: 2 }], 3)[0].key, 'core');
  // A section wider than a row stands alone; nothing joins its last line.
  assert.deepEqual(rows([['processing', 4], ['trade', 1], ['science', 1]], 3), ['processing', 'trade+science']);
  // Sizes only grow: a building no longer shown still counts for the run.
  const seen = new Map();
  grownSizes(seen, [{ id: 'battery', category: 'capacity' }, { id: 'storage_depot', category: 'capacity' }]);
  assert.equal(grownSizes(seen, [{ id: 'storage_depot', category: 'capacity' }]).get('capacity'), 2);
  tally.n += 6;
}

// 535: Stats' cards packed by height into columns.
{
  // Matt's picture: Energy long, the rest short. Four columns level out, the usual order kept
  // across the top, every card in one column once.
  const heights = [520, 250, 170, 170, 170, 170, 170, 200, 120];
  const four = packColumns(heights, 4, 8);
  assert.deepEqual(four.flat().sort((a, b) => a - b), heights.map((_, i) => i));
  assert.deepEqual(four.map((c) => c[0]), [0, 1, 2, 3]);
  assert.ok(four.every((c) => c.every((x, i) => i === 0 || c[i - 1] < x)), 'a column keeps the order');
  assert.ok(holeOf(four, heights, 8) <= 80, `the columns end together: ${holeOf(four, heights, 8)}`);
  // The most columns that leave no real hole; one long card and little else takes fewer.
  assert.equal(bestColumns([200, 200, 200, 200], 1, 4, 8).length, 4);
  assert.equal(bestColumns([600, 150, 150, 150, 150], 1, 4, 8).length, 2);
  assert.deepEqual(bestColumns([200], 2, 4, 8), [[0]], 'never an empty column');
  tally.n += 7;
}

// 341: a project card's merged sentence mixing a gain and a cost takes neither color.
{
  const it = (good, form = 'add') => ({ good, form });
  assert.equal(sentenceTone({ items: [it(true), it(true, 'name')] }), 'pos');
  assert.equal(sentenceTone({ items: [it(false)] }), 'neg');
  assert.equal(sentenceTone({ items: [it(true), it(false)] }), 'mixed');
  assert.equal(sentenceTone({ items: [it(false, 'name'), it(false)] }), 'neg');
  tally.n += 4;
}

// 431: a tab's dot is on only for what its panel can show. A research bought (or a project
// completed) before it was looked at is no news, so its marker goes: behind "Hide completed"
// no hover could clear it. A new timeline's run 1 is another run than the last one's run 1.
{
  const { revealedKeys, runKey, trackKeys } = await import('../../src/freshKeys.ts');
  const view = (research, projects = [], run = 1, timeline = 4) => ({
    run,
    saga: { timeline: timeline === null ? null : { number: timeline } },
    nav: [{ id: 'research', visible: true }],
    buildings: [],
    commands: [],
    resources: [],
    research,
    projects,
  });
  const card = (id, visible, done) => ({ id, visible, done });
  const baseline = new Set();
  const fresh = new Set();
  let run = trackKeys(view([card('a', true, false)]), true, '', baseline, fresh);
  assert.equal(run, '4:1');
  assert.deepEqual([...fresh], [], 'what a run starts with is not new');
  run = trackKeys(view([card('a', true, false), card('b', true, false)]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], ['research:b'], 'a card revealed mid-run is new');
  run = trackKeys(view([card('a', true, false), card('b', true, true)]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], [], 'bought by a program before it was looked at: no marker left');
  run = trackKeys(view([card('a', true, false), card('b', true, true), card('c', true, true)]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], [], 'revealed already bought: never new');
  run = trackKeys(view([card('a', true, false)], [{ id: 'p', unlocked: true, completed: false }]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], ['project:p']);
  run = trackKeys(view([card('a', true, false)], [{ id: 'p', unlocked: true, completed: true }]), false, run, baseline, fresh);
  assert.deepEqual([...fresh], [], 'a project completed unseen: no marker left');
  // Another timeline's run 1: a new baseline, nothing fresh carried.
  fresh.add('research:a');
  run = trackKeys(view([card('a', true, false)], [], 1, 5), false, run, baseline, fresh);
  assert.equal(run, '5:1');
  assert.deepEqual([...fresh], []);
  assert.equal(runKey(view([], [], 3, null)), '0:3', 'Act 1 has no timeline');
  assert.deepEqual(revealedKeys(view([card('a', false, true)])), ['nav:research'], 'a hidden card is not revealed');
  tally.n += 11;
}
