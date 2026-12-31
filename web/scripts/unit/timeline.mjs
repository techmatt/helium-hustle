// The Timeline and Earth Tech views' data, and a battle replay's end. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { andList, calendarDateText } from '../../src/format.ts';
import {
  clusterPins,
  headerParts,
  outcomeText,
  passesDown,
  pointAt,
  recordSource,
  timelineFromView,
  valuesOf,
  waveBonusText,
} from '../../src/ui/timelineData.ts';
import {
  dayTotals,
  etaDays,
  etaText,
  newlyReached,
  nextUpgrade,
  reachedIds,
  slotsOf,
  targetNames,
  toGoText,
  upgradeLabel,
} from '../../src/ui/earthTechData.ts';
import { asRecorded } from '../../src/ui/battleReplay.ts';
import { tally } from './setup.mjs';

// The Timeline view's data from the engine's view (243): a hand-built `View.saga` with a
// chronicle in timeline 1 (an Act 1 run, a gap, a calendar run) and one past timeline.
{
  const dpy = 365;
  const rec = (value, timeline, waves, bonus) => ({ value, timeline, waves, bonus });
  const records = { credits: rec('33700', 2, 2, '1.2'), credit_mult: '1.02', insight: rec('0', 0, 0, '1'), insight_carry: '0.1', insight_carry_from: [], insight_start: '0', earth_tech: rec('500', 1, 0, '1'), focus_base: '0.0012', wave_step: '0.1', axes: [{ axis: 'humanist', invested: rec('0', 0, 0, '1'), rank: 0, cross_factor: '1' }] };
  const run = (r, start, end, o = {}) => ({ run: r, start, end, days: 100, credits: '500', he3: '20', shipments: 4, best_launch: '90', peak_energy: '3', buildings: 10, ended: end ? 'retired' : null, ...o });
  const t1 = {
    act1_days: 200,
    runs: [run(1, { day: 0, act1: true }, { day: 100, act1: true }), run(2, { day: 150, act1: true }, { day: 7300 + 365 }), run(3, { day: 7300 + 365 * 6 }, null)],
    samples: [
      { day: 7300, earth_tech: '0', fleet: '0', credits: '0', ideology: { humanist: '10' } },
      { day: 7665, earth_tech: '40', fleet: '0', credits: '900', ideology: { humanist: '50' } },
      { day: 7665 + 730, earth_tech: '60', fleet: '0', credits: '900' },
      { day: 7300 + 365 * 6, earth_tech: '80', fleet: '0', credits: '900', ideology: { humanist: '20' } },
    ],
    pins: [
      { at: { day: 50, act1: true }, kind: 'quest', id: 'q1' },
      { at: { day: 7400 }, kind: 'earth_tech', id: 'e1' },
      { at: { day: 7500 }, kind: 'research', id: 'r1' },
      { at: { day: 7600 }, kind: 'achievement', id: 'a1' },
    ],
  };
  const pastEnd = { number: 1, days: 36500, year: 2200, outcome: 'fell', credits_earned: '33700', battles: [{ wave: 1 }], chronicle: { runs: [run(1, { day: 0 }, { day: 36500 }, { ended: 'fell' })], samples: [], pins: [] } };
  const view = (number, chronicle, history = []) => ({
    day: 12,
    career: { retirements: 2 },
    ideology: [{ axis: 'humanist' }],
    run_stats: { credits_earned: '77', shipments: 1, best_launch: '5', shipped: { he3: '3' } },
    saga: {
      timeline: { number, day: 7300 + 365 * 7, chronicle },
      year: 2127, arrival_year: 2200, start_year: 2100, act2_year: 2120, days_per_year: dpy, retire_years: '5',
      back_online_year: 2132, credits_earned: '950', records, ended: history.length, history,
      pins: { 'quest:q1': { name: 'Quest One', opened: 'a goal' }, 'earth_tech:e1': { name: 'Prefab', opened: 'a thing' } },
      chart_now: { day: 0, earth_tech: '90', fleet: '4', credits: '950', ideology: { humanist: '25' } },
    },
  });
  const d = timelineFromView(view(1, t1));
  assert.equal(timelineFromView({ saga: { timeline: null, year: null } }), null, 'hidden before the reveal');
  assert.equal(headerParts(d, false).join(' · '), '2127 · 73 years until the swarm arrives · 2 retirements · retire now: back online 2132');
  assert.equal(headerParts(d, true).join(' · '), '2127 → 2132 · 68 years until the swarm arrives · 3 retirements · back online 2132');
  assert.equal(headerParts({ ...d, backOnline: null }, false)[3], 'no retirement now');
  assert.equal(headerParts({ ...d, now: 2199.5, retirements: 1, backOnline: null }, false).slice(1, 3).join(' · '), '1 year until the swarm arrives · 1 retirement');
  // The axis ends at the arrival; past it, playing through the waves, the header says so.
  assert.equal(d.end, 2200);
  assert.equal(headerParts({ ...d, now: 2201.3, backOnline: null }, false).slice(0, 2).join(' · '), '2201 · the swarm arrived in 2200');
  // Act 1's band is 2100-2120, its days spread over it; the calendar runs from 2120.
  assert.deepEqual(d.current.act1, { from: 2100, to: 2120 });
  const segs = d.current.segments;
  assert.deepEqual(segs.map((s) => s.kind), ['run', 'gap', 'run', 'gap', 'run']);
  assert.equal(segs[0].end, 2110, "Act 1's run 1 ends at its day 100 of 200");
  assert.equal(segs[1].years, null, "Act 1's gap: before the calendar");
  assert.equal(segs[3].years, 5);
  assert.equal(segs[2].ended, 'Retired');
  // The current run: open, its figures live, ending now.
  const cur = segs[4];
  assert.ok(cur.current && cur.ended === null);
  assert.deepEqual([cur.end, cur.credits, cur.he3, cur.days], [2127, 77, 3, 12]);
  // A gap's card: Earth Tech and each axis's score at its two ends (the fade).
  assert.deepEqual(segs[3].held.map((h) => [h.label, h.from, h.to]), [['Earth Tech', 40, 80], ['Humanist', 50, 20]]);
  // Pins: milestone kinds only, named from the engine; achievements don't pin.
  assert.deepEqual(d.current.pins.map((p) => [p.kind, p.name, p.act1]), [['quest', 'Quest One', true], ['earth', 'Prefab', false], ['research', 'r1', false]]);
  // The chart: samples, then the live point; ideology null inside a gap.
  assert.equal(d.current.points.length, 5);
  assert.equal(d.current.points[2].ideology, null);
  assert.deepEqual(valuesOf(d.current.points[2], 'ideology', d.axes), [null]);
  assert.deepEqual(valuesOf(d.current.points[4], 'tech', d.axes), [90]);
  assert.equal(pointAt(d.current.points, 2121.2).year, 2121);
  // Before any end nothing passes down; after, the records in plain words.
  assert.deepEqual(d.passesDown, []);
  // 324: each record names its source timeline and wave bonus, in full sentences.
  assert.deepEqual(passesDown(records, 1).map((x) => x.text), [
    'Each arrival wave won in a timeline makes its records count 10% more. Each record below is the timeline whose boosted effect is best.',
    "Your credits record is Timeline 2's 33.7K credits, boosted ×1.2 by its 2 waves won: every new timeline gets ×1.02 credits.",
    "Your Earth Tech record is Timeline 1's 500 Earth Tech made (×1: no waves won): Focus starts at 0.12% in every new timeline.",
  ]);
  // 329: one decimal when the step isn't a whole percent (0.025 read "3% more").
  assert.match(passesDown({ ...records, wave_step: '0.025' }, 1)[0].text, /count 2\.5% more/);
  assert.deepEqual(passesDown(records, 1, { credits: 'c', axis: 'a', earth_tech: 'e' }).map((x) => x.hint), [undefined, 'c', 'e'], '489: how each levels off');
  assert.equal(waveBonusText(rec('1', 3, 2, '1.2')), '×1.2 (2 waves)');
  assert.equal(waveBonusText(rec('1', 3, 1, '1.1')), '×1.1 (1 wave)');
  assert.equal(recordSource(rec('1', 3, 0, '1')), 'Timeline 3, ×1 (no waves)');
  assert.equal(recordSource(rec('0', 0, 0, '1')), 'none yet');
  // A later timeline: no band, the past one faded with its outcome
  // and the best for Compare.
  const later = timelineFromView(view(2, { runs: [run(1, { day: 0 }, null)], samples: [], pins: [] }, [pastEnd]));
  assert.equal(later.current.act1, null);
  // 598: the chart starts at the first year it draws. A past timeline from 2100 keeps its years.
  assert.deepEqual([later.current.from, later.past[0].from, later.start], [2100, 2100, 2100], 'one begun from 2100');
  const from2120 = timelineFromView(view(2, { runs: [run(1, { day: 7300 }, null)], samples: [], pins: [] }, [pastEnd]));
  assert.deepEqual([from2120.current.from, from2120.past[0].from, from2120.start], [2120, 2100, 2100]);
  assert.deepEqual([d.current.from, d.start], [2100, 2100], "timeline 1 draws Act 1's years");
  assert.equal(later.past[0].outcome, 'fell to wave 1, 2200');
  assert.equal(later.best.number, 1);
  assert.equal(later.past[0].segments[0].ended, 'Earth fell');
  assert.equal(outcomeText({ ...pastEnd, outcome: 'won', battles: [{ wave: 3 }], year: 2201 }), 'won at wave 3, 2201');
  // Pins: crowded ones merge; a cluster's width merges marks that would still overlap.
  const pin = (id, year) => ({ id, kind: 'research', name: id, opened: '', effects: [], year, act1: false });
  const x = (y) => (y - 2100) * 10;
  const m = clusterPins([pin('a', 2100), pin('b', 2101), pin('c', 2110), pin('d', 2111.5), pin('e', 2114)], x, 20);
  assert.deepEqual(m.map((k) => k.pins.length), [2, 2, 1]);
  assert.deepEqual(clusterPins([pin('a', 2100), pin('b', 2101), pin('c', 2103.2)], x, 20, 40).map((k) => k.pins.length), [3]);
  tally.n += 30;
}
{
  // Earth Tech's data shaping over the engine's view (224): a hand-built `View.earth_tech`,
  // every field of engine.ts's EarthTechUpgradeView and EarthTechTrackView given (tsc doesn't
  // check this file: a field added there is added here by hand).
  const up = (id, threshold, o = {}) => ({
    id, row: 1, threshold, name: id, description: `${id} does a thing.`, placeholder: true,
    reached: false, reached_day: null, held: false, waiting: false, seen_in: null, capstone: false, addon: null,
    known: false, parts: [], effects: [], addon_effects: [], ...o,
  });
  const part = (id, picked = false) => ({ id, name: id, description: '', picked, picked_day: null, seen_in: null, effects: [] });
  const track = (id, points, rate, upgrades, o = {}) => ({
    id, name: id[0].toUpperCase() + id.slice(1), description: '', locked: null, hidden: false, passive: true, points, ticked: false, rate,
    from_passive: '0.5', from_focus: '0', from_funnel: '0', from_proving_grounds: '0', from_project: '0', from_funds: '0',
    lever_text: '', lever_rows: 0, lever: '1', upgrades, ...o,
  });
  // Industry's 1,300 pick waits, and holds up nothing (293): its 1,600 comes at its points.
  const ind = track('industry', '1500', '5', [
    up('a', '200', { reached: true, held: true, reached_day: 400 }),
    up('pick', '1300', { reached: true, waiting: true, parts: [part('x'), part('y')] }),
    up('c', '1600'),
  ], { ticked: true });
  const sp = track('space', '100', '2', [up('d', '150', { seen_in: 1 }), up('e', '500')]);
  const fr = track('fringe', '0', '0', [up('f', '400')], { locked: 'Not open yet', passive: false });
  const v = {
    funnel: 50, funnel_step: 10, passive: '1', own_sources: [], gains: [], gap: null, from_funnel: '6', from_proving_grounds: '2', made: '100',
    targets: ['industry'], waiting: true, tracks: [ind, sp, fr],
  };
  // Next past the waiting pick; ETA at the track's rate.
  assert.equal(nextUpgrade(ind).id, 'c');
  assert.equal(toGoText(ind, 365), '20 days to go');
  assert.equal(nextUpgrade(sp).id, 'd');
  assert.equal(etaDays(sp, nextUpgrade(sp), 2), 25);
  assert.equal(etaDays(sp, nextUpgrade(sp), 0), null);
  assert.equal(toGoText(sp, 365), '25 days to go');
  assert.equal(toGoText(fr, 365), null);
  // An open track gaining nothing (Fringe unticked, 252): not "never at this rate to go".
  assert.equal(toGoText({ ...sp, rate: '0' }, 365), 'not growing now');
  assert.equal(etaText(100, 365), '100 days');
  assert.equal(etaText(730, 365), '2.0 years');
  // Labels: reached by name, seen before muted, else ??.
  assert.deepEqual(upgradeLabel(ind.upgrades[0]), { text: 'a', seen: false, unknown: false });
  assert.equal(upgradeLabel(sp.upgrades[0]).seen, true);
  assert.equal(upgradeLabel(sp.upgrades[1]).text, '??');
  // A calendar day: the start year plus whole years.
  assert.equal(calendarDateText(400, 2100, 365), '2101, day 36');
  // Where the funnel's and Proving Grounds' go: the engine's targets, by name.
  assert.deepEqual(targetNames(v), ['Industry']);
  assert.deepEqual(targetNames({ ...v, targets: ['industry', 'space'] }), ['Industry', 'Space']);
  // Names as prose (368), and the top's totals from the tracks' parts (a locked track's none).
  assert.equal(andList([]), '');
  assert.equal(andList(['Industry']), 'Industry');
  assert.equal(andList(['Industry', 'Fringe']), 'Industry and Fringe');
  assert.equal(andList(['Industry', 'Aerospace', 'Society']), 'Industry, Aerospace, and Society');
  const tot = dayTotals([{ ...ind, from_focus: '0.25', from_funnel: '3', from_proving_grounds: '1' }, sp, { ...fr, from_passive: '9' }]);
  assert.deepEqual(tot, { own: 1.25, directed: 4, total: 5.25, funnel: 3, provingGrounds: 1 });
  // The popup's news: nothing on the first look, then what was reached since.
  assert.deepEqual(newlyReached(null, v), []);
  const before = reachedIds(v);
  assert.deepEqual([...before].sort(), ['a', 'pick']);
  const after = { ...v, tracks: [ind, { ...sp, upgrades: [up('d', '150', { reached: true }), sp.upgrades[1]] }, fr] };
  assert.deepEqual(newlyReached(before, after).map((x) => x.u.id), ['d']);
  // The shared rows (268): a track's slots by row, an empty row a null slot.
  const rowed = track('fringe', '0', '0', [up('r1', '1', { row: 1 }), up('r3', '3', { row: 3 })]);
  assert.deepEqual(slotsOf(rowed, 4).map((u) => u && u.id), ['r1', null, 'r3', null]);
  tally.n += 28;
}

// 252: an arrival wave the engine's fight left unfinished at its tick limit ends in the replay
// at the record's last tick, lost; a finished one plays as stepped.
{
  const unfinished = { outcome: 'unfinished', ticks: 6000 };
  const frame = (tick, outcome = null) => ({ tick, outcome, ended_at: null });
  assert.equal(asRecorded(frame(5999), unfinished).outcome, null);
  assert.deepEqual(asRecorded(frame(6000), unfinished), { tick: 6000, outcome: 'lost', ended_at: 6000 });
  assert.equal(asRecorded(frame(6400), unfinished).outcome, 'lost');
  assert.equal(asRecorded(frame(9000), { outcome: 'won', ticks: 900 }).outcome, null);
  assert.equal(asRecorded(frame(900, 'won'), { outcome: 'won', ticks: 900 }).outcome, 'won');
  tally.n += 5;
}
