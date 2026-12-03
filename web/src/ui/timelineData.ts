// The Timeline view's data (179; spec: docs/ui/timeline.md): one typed interface, read
// through a `TimelineSource`. Today the only source is the placeholder below; the real
// calendar replaces it without touching the view. Years are fractional calendar years
// (2134.4); the view shows whole years only. Pure: no Preact, so the unit checks import it.

/** A run: a solid segment on the axis. */
export type RunSeg = {
  kind: 'run';
  id: string;
  /** The run's number in this timeline, from 1. */
  number: number;
  start: number;
  /** The current run's end is the current year. */
  end: number;
  /** Placed in the first timeline's Act 1 band (proportional to its days). */
  act1: boolean;
  current: boolean;
  days: number;
  /** Credits earned over the run. */
  credits: number;
  /** Helium-3 shipped over the run. */
  he3: number;
  /** Energy production capacity at its peak (it steps up through the run, 0 in a gap). */
  energy: number;
  best: { label: string; value: string }[];
  /** Why it ended; null for the current run. */
  ended: string | null;
};

/** A retirement gap: hatched, labeled with its years. */
export type GapSeg = {
  kind: 'gap';
  id: string;
  start: number;
  end: number;
  /** Its length in calendar years (Act 1's are before the calendar: null). */
  years: number | null;
  act1: boolean;
  /** What held through it. */
  held: string[];
  /** Still growing (mid-retirement). */
  live: boolean;
};

export type Segment = RunSeg | GapSeg;

/** A milestone's lane: an Earth Tech unlock, a research, a project (the things that carry
 * across retirements and timelines). */
export type PinKind = 'earth' | 'research' | 'project';

/** The milestone lanes, top to bottom. */
export const PIN_LANES: { kind: PinKind; name: string }[] = [
  { kind: 'earth', name: 'Earth Tech unlocks' },
  { kind: 'research', name: 'Research' },
  { kind: 'project', name: 'Projects' },
];

/** A milestone pin in its lane under the axis. */
export type Pin = { id: string; kind: PinKind; name: string; year: number; opened: string };

/** The resources lane's series: cumulative totals over the timeline, or a step line. */
export type ResourceSeries = { id: 'credits' | 'he3' | 'energy'; name: string; shape: 'cumulative' | 'step'; unit: string };

export const RESOURCE_SERIES: ResourceSeries[] = [
  { id: 'credits', name: 'Credits earned', shape: 'cumulative', unit: 'credits' },
  { id: 'he3', name: 'Helium-3 shipped', shape: 'cumulative', unit: 'He-3' },
  { id: 'energy', name: 'Energy capacity', shape: 'step', unit: 'energy/day' },
];

/** Earth Tech points by category at one year (cumulative, one value per category). */
export type TechSample = { year: number; values: number[] };

export type VaultDeposit = { year: number; what: string };

export type TimelineRow = {
  /** The timeline's number, from 1. */
  number: number;
  current: boolean;
  segments: Segment[];
  /** The first timeline's Act 1 band (before the calendar), else null. */
  act1: { from: number; to: number } | null;
  pins: Pin[];
  tech: TechSample[];
  deposits: VaultDeposit[];
  /** How a past timeline ended; null for the current one. */
  outcome: string | null;
};

export type TimelineData = {
  /** Where the axis starts: every timeline begins in this year. */
  start: number;
  /** The swarm's arrival: one absolute year, the same in every timeline. */
  arrival: number;
  /** HELIOS's estimate is right from the start; only its wording changes. */
  arrivalBasis: 'extrapolated' | 'observed';
  /** The current year. */
  now: number;
  /** What one retirement costs, in exact years. */
  retireYears: number;
  /** Retirements in the current timeline. */
  retirements: number;
  /** Mid-retirement: back online in this year; null while a run is on. */
  backOnline: number | null;
  /** The retirement's gap has run its length: the finished run's id (its summary pins in
   * the detail pane until Continue); null otherwise. */
  retired: string | null;
  categories: { id: string; name: string }[];
  resourceSeries: ResourceSeries[];
  /** One per timeline, oldest first; exactly one is current. */
  rows: TimelineRow[];
};

/** Where the Timeline view reads from: null hides it (Act 1). */
export interface TimelineSource {
  read(): TimelineData | null;
}

// ---- pure helpers the view uses ----

/** Year to x across [x0, x1]. */
export function yearX(year: number, from: number, to: number, x0: number, x1: number): number {
  return x0 + ((year - from) / (to - from)) * (x1 - x0);
}

/** "2134 · 86 years to arrival (extrapolated) · 3 retirements · retire now: back online 2139";
 * with `preview` (hovering Retire), the figures as they would be after retiring now. While
 * the retirement's gap grows the year ticks on toward "retiring: back online 2139"; once it
 * has run, the year is the one the next run starts in, "back online 2139". */
export function headerParts(d: TimelineData, preview: boolean): string[] {
  const now = Math.floor(d.now);
  const plural = (n: number, w: string) => `${n} ${w}${n === 1 ? '' : 's'}`;
  if (d.backOnline !== null && d.retired !== null) {
    const back = Math.floor(d.backOnline);
    return [`${back}`, `${plural(d.arrival - back, 'year')} to arrival (${d.arrivalBasis})`, plural(d.retirements, 'retirement'), `back online ${back}`];
  }
  if (d.backOnline !== null) {
    return [
      `${now}`,
      `${plural(d.arrival - now, 'year')} to arrival (${d.arrivalBasis})`,
      plural(d.retirements, 'retirement'),
      `retiring: back online ${Math.floor(d.backOnline)}`,
    ];
  }
  const back = now + d.retireYears;
  if (preview) {
    return [
      `${now} → ${back}`,
      `${plural(d.arrival - back, 'year')} to arrival (${d.arrivalBasis})`,
      plural(d.retirements + 1, 'retirement'),
      `back online ${back}`,
    ];
  }
  return [
    `${now}`,
    `${plural(d.arrival - now, 'year')} to arrival (${d.arrivalBasis})`,
    plural(d.retirements, 'retirement'),
    `retire now: back online ${back}`,
  ];
}

/** Pins (or merged pins) as drawn: a cluster holds two or more. */
export type PinMark = { x: number; pins: Pin[] };

/** Merges crowded pins into clusters, left to right: a pin joins the group while it is
 * within `minGap` px of the group's last pin. A cluster draws at its pins' mean x,
 * `clusterW` px wide (a pin `minGap` wide), so marks that would still overlap merge too,
 * until none do. `x` maps a year to px. */
export function clusterPins(pins: Pin[], x: (year: number) => number, minGap: number, clusterW = minGap): PinMark[] {
  const sorted = [...pins].sort((a, b) => a.year - b.year || a.id.localeCompare(b.id));
  let groups: { xs: number[]; pins: Pin[] }[] = [];
  for (const p of sorted) {
    const px = x(p.year);
    const last = groups[groups.length - 1];
    if (last && px - last.xs[last.xs.length - 1] < minGap) {
      last.xs.push(px);
      last.pins.push(p);
    } else groups.push({ xs: [px], pins: [p] });
  }
  const mean = (g: { xs: number[] }) => g.xs.reduce((a, b) => a + b, 0) / g.xs.length;
  const half = (g: { pins: Pin[] }) => (g.pins.length > 1 ? clusterW : minGap) / 2;
  for (let merged = true; merged; ) {
    merged = false;
    const next: typeof groups = [];
    for (const g of groups) {
      const last = next[next.length - 1];
      if (last && mean(g) - mean(last) < half(g) + half(last)) {
        last.xs.push(...g.xs);
        last.pins.push(...g.pins);
        merged = true;
      } else next.push({ xs: [...g.xs], pins: [...g.pins] });
    }
    groups = next;
  }
  return groups.map((g) => ({ x: mean(g), pins: g.pins }));
}

/** The sample at or before `year` (the first one if none is). */
export function sampleAt(tech: TechSample[], year: number): TechSample | null {
  let best: TechSample | null = null;
  for (const t of tech) if (t.year <= year) best = t;
  return best ?? tech[0] ?? null;
}

/** The resources lane's values at `year`, in `RESOURCE_SERIES` order: credits earned and
 * Helium-3 shipped so far in the timeline (each run's total spread evenly over its years,
 * flat through gaps), and energy capacity then (stepping up in six steps over a run's first
 * 80%, 0 in a gap). */
export function resourcesAt(segments: Segment[], year: number): number[] {
  let credits = 0;
  let he3 = 0;
  let energy = 0;
  for (const s of segments) {
    if (s.kind !== 'run' || year <= s.start) continue;
    const len = Math.max(1e-9, s.end - s.start);
    const f = Math.min(1, (year - s.start) / len);
    credits += s.credits * f;
    he3 += s.he3 * f;
    if (year <= s.end) energy = s.energy * Math.min(1, Math.ceil((f / 0.8) * 6) / 6);
  }
  return [Math.round(credits), Math.round(he3), energy];
}

/** Spreads `days` of a timeline's runs and gaps over [from, to] in proportion (Act 1's
 * band); returns each piece's start and end year. */
export function proportional(days: number[], from: number, to: number): [number, number][] {
  const total = days.reduce((a, b) => a + b, 0);
  let at = from;
  return days.map((d) => {
    const s = at;
    at += ((to - from) * d) / total;
    return [s, at];
  });
}

// ---- the placeholder ----

// Earth Tech's four categories (220, as earthTechData.ts); Fringe is locked in Act 2, so its
// points stay 0 here.
const CATEGORIES = [
  { id: 'industry', name: 'Industry' },
  { id: 'space', name: 'Space' },
  { id: 'society', name: 'Society' },
  { id: 'fringe', name: 'Fringe' },
];

const ARRIVAL = 2220;
/** The placeholder's retirement cost in years. */
export const RETIRE_YEARS = 5;
const START = 2100;
const ACT1_END = 2120;

const GAP_HELD = [
  'Research kept (◆ legacy)',
  'Earth Tech kept accruing at its passive rate',
  'Saved programs and loadouts',
  'Ideology ranks',
];

function run(
  id: string,
  number: number,
  start: number,
  end: number,
  o: { act1?: boolean; current?: boolean; days: number; credits: number; he3: number; energy: number; ended: string | null; best: [string, string][] },
): RunSeg {
  return {
    kind: 'run',
    id,
    number,
    start,
    end,
    act1: o.act1 ?? false,
    current: o.current ?? false,
    days: o.days,
    credits: o.credits,
    he3: o.he3,
    energy: o.energy,
    best: o.best.map(([label, value]) => ({ label, value })),
    ended: o.ended,
  };
}

function gap(id: string, start: number, end: number, years: number | null, act1 = false, live = false): GapSeg {
  return { kind: 'gap', id, start, end, years, act1, held: GAP_HELD, live };
}

/** Earth Tech from `from` to `to`, a sample a year, each category on its own curve. */
function techSamples(from: number, to: number, seed: number): TechSample[] {
  const out: TechSample[] = [];
  const rates = [9, 6, 11, 0].map((r, i) => (r ? r + ((seed * (i + 3)) % 5) : 0));
  for (let y = from; y <= to + 1e-9; y += 1) {
    const t = y - from;
    out.push({ year: y, values: rates.map((r, i) => Math.round(r * t + 0.35 * r * t * t * (i === 2 ? 1.3 : 1))) });
  }
  if (out.length && out[out.length - 1].year < to) {
    const t = to - from;
    out.push({ year: to, values: rates.map((r, i) => Math.round(r * t + 0.35 * r * t * t * (i === 2 ? 1.3 : 1))) });
  }
  return out;
}

/** The first timeline: Act 1 fills 2100-2120 (proportional to its runs' days), the
 * Telescope completes in 2120, then the calendar runs. `retiringFor`: years into a
 * retirement begun at `now` (mid-retirement), else null. */
function firstTimeline(now: number, retiringFor: number | null, past = false): TimelineRow {
  if (past) now = ARRIVAL;
  // Act 1's three runs and two gaps, by their real days; run 3 completes the Telescope in
  // 2120 and runs on into the calendar.
  const act1Days = [410, 90, 620, 90, 900];
  const [r1, g1, r2, g2, r3a] = proportional(act1Days, START, ACT1_END);
  const segs: Segment[] = [
    run('t1r1', 1, r1[0], r1[1], { act1: true, days: 410, credits: 182_000, he3: 3_200, energy: 60, ended: 'Boredom cap', best: [['Peak He-3', '14/day'], ['Buildings', '46'], ['Quests', '1.1–1.3']] }),
    gap('t1g1', g1[0], g1[1], null, true),
    run('t1r2', 2, r2[0], r2[1], { act1: true, days: 620, credits: 540_000, he3: 11_500, energy: 140, ended: 'Retired (chose to)', best: [['Peak He-3', '31/day'], ['Buildings', '88'], ['Quests', '1.4–1.5']] }),
    gap('t1g2', g2[0], g2[1], null, true),
    run('t1r3', 3, r3a[0], 2125.6, { days: 900 + 5.6 * 140, credits: 2_310_000, he3: 38_000, energy: 310, ended: 'Boredom cap', best: [['Peak He-3', '58/day'], ['Buildings', '141'], ['Telescope', 'completed 2120']] }),
    gap('t1g3', 2125.6, 2130.6, RETIRE_YEARS),
  ];
  const retiring = retiringFor !== null;
  const runEnd = now;
  segs.push(
    run('t1r4', 4, 2130.6, runEnd, {
      current: !retiring && !past,
      days: Math.round((runEnd - 2130.6) * 140),
      credits: 980_000,
      he3: 21_000,
      energy: 290,
      ended: past ? 'The swarm arrived' : retiring ? 'Retired (chose to)' : null,
      best: [['Peak He-3', '64/day'], ['Buildings', '132'], ['Earth Tech', '+410 pts this run']],
    }),
  );
  if (retiring) segs.push(gap('t1g4', now, now + retiringFor, RETIRE_YEARS, false, retiringFor < RETIRE_YEARS));
  const at = (days: number) => START + ((ACT1_END - START) * days) / act1Days.reduce((a, b) => a + b, 0);
  const pins: Pin[] = [
    { id: 'r1', kind: 'research', name: 'Regolith Processing', year: at(180), opened: 'Better drills, kept (legacy)' },
    { id: 'r2', kind: 'research', name: 'Programming', year: at(700), opened: 'The Programs view' },
    { id: 'r3', kind: 'research', name: 'Efficient Dreaming', year: at(980), opened: 'Cheaper Dream, kept (legacy)' },
    { id: 'r4', kind: 'research', name: 'Shipping Efficiency', year: 2123.1, opened: 'Lighter pad loads' },
    { id: 'r5', kind: 'research', name: 'Process Telemetry', year: 2132.9, opened: 'Program readings' },
    { id: 'p1', kind: 'project', name: 'Foundation Grant', year: at(1150), opened: 'Credits each run (global)' },
    { id: 'p2', kind: 'project', name: 'Lunar Cartography', year: at(1420), opened: 'Survey bonus (global)' },
    { id: 'tel', kind: 'project', name: 'Deep Space Telescope', year: ACT1_END, opened: 'The swarm sighted; the calendar starts' },
    { id: 'p3', kind: 'project', name: 'Blueprint Archive', year: 2129.4, opened: 'Blueprints kept across timelines' },
    { id: 'e1', kind: 'earth', name: 'Prefab Habitats', year: 2124.2, opened: 'An Industry blueprint' },
    { id: 'e2', kind: 'earth', name: 'Staged Burns', year: 2131.7, opened: 'A Space research' },
    { id: 'e3', kind: 'earth', name: 'Mass Media', year: 2132.4, opened: 'A Society research' },
  ];
  return {
    number: 1,
    current: !past,
    segments: segs,
    act1: { from: START, to: ACT1_END },
    pins,
    tech: techSamples(ACT1_END, now, 1),
    deposits: past ? [{ year: 2152, what: 'Vault: 25 circuits' }, { year: 2188, what: 'Vault: Regolith Sintering kept' }] : [],
    outcome: past ? 'The swarm arrived (2220)' : null,
  };
}

/** A later timeline: begins in 2100 with nothing built; no Act 1 band. */
function laterTimeline(number: number, now: number, retiringFor: number | null, past = false): TimelineRow {
  const current = !past;
  const o = number * 0.7;
  const segs: Segment[] = [
    run(`t${number}r1`, 1, START, 2108 + o, { days: Math.round((8 + o) * 140), credits: 3_100_000, he3: 52_000, energy: 380, ended: 'Boredom cap', best: [['Peak He-3', '72/day'], ['Buildings', '160'], ['Telescope', 'rebuilt 2104']] }),
    gap(`t${number}g1`, 2108 + o, 2113 + o, RETIRE_YEARS),
    run(`t${number}r2`, 2, 2113 + o, 2124 + o, { days: Math.round(11 * 140), credits: 4_800_000, he3: 81_000, energy: 520, ended: 'Retired (chose to)', best: [['Peak He-3', '95/day'], ['Buildings', '204'], ['Earth Tech', '+1,120 pts']] }),
    gap(`t${number}g2`, 2124 + o, 2129 + o, RETIRE_YEARS),
  ];
  const end = current ? now : ARRIVAL;
  segs.push(
    run(`t${number}r3`, 3, 2129 + o, end, {
      current: current && retiringFor === null,
      days: Math.round((end - 2129 - o) * 140),
      credits: 2_200_000,
      he3: 44_000,
      energy: 470,
      ended: past ? 'The swarm arrived' : retiringFor !== null ? 'Retired (chose to)' : null,
      best: [['Peak He-3', '88/day'], ['Buildings', '190'], ['Earth Tech', '+960 pts this run']],
    }),
  );
  if (current && retiringFor !== null) segs.push(gap(`t${number}g3`, now, now + retiringFor, RETIRE_YEARS, false, retiringFor < RETIRE_YEARS));
  const pins: Pin[] = [
    { id: `t${number}p1`, kind: 'project', name: 'Deep Space Telescope rebuilt', year: 2104 + o / 2, opened: 'Its bonus again' },
    { id: `t${number}r1`, kind: 'research', name: 'Programming', year: 2101.2, opened: 'The Programs view (kept knowledge: fast)' },
    { id: `t${number}e1`, kind: 'earth', name: 'Prefab Habitats', year: 2106 + o, opened: 'An Industry blueprint' },
    { id: `t${number}r2`, kind: 'research', name: 'Speculator Analysis', year: 2115.3 + o, opened: 'The speculators read' },
    { id: `t${number}p2`, kind: 'project', name: 'Universal Research Archive', year: 2117 + o, opened: 'Research kept across timelines' },
    { id: `t${number}e2`, kind: 'earth', name: 'Heavy Pad', year: 2121.5 + o, opened: 'A Space blueprint' },
    { id: `t${number}e3`, kind: 'earth', name: 'Lunar Concrete', year: 2122.1 + o, opened: 'An Industry pick' },
    { id: `t${number}e4`, kind: 'earth', name: 'Civic Forum', year: 2122.6 + o, opened: 'A Society building' },
    { id: `t${number}r3`, kind: 'research', name: 'Geopolitical Intelligence', year: 2131.8 + o, opened: 'Earth news in the feed' },
    { id: `t${number}p3`, kind: 'project', name: 'Microwave Power Initiative', year: 2136 + o, opened: 'Energy bonus (global)' },
  ];
  const deposits: VaultDeposit[] =
    number === 3 ? [] : [{ year: 2123 + o, what: 'Vault: 40 circuits' }, { year: 2141 + o, what: 'Vault: Grid Coupling kept' }];
  return {
    number,
    current,
    segments: segs,
    act1: null,
    pins: pins.filter((p) => p.year <= end),
    tech: techSamples(START + 2, end, number),
    deposits: deposits.filter((d) => d.year <= end),
    outcome: current ? null : 'The swarm arrived (2220)',
  };
}

/** The placeholder data; null hides the view (Act 1). `later`: a later timeline (else the
 * first); `retiringFor`: years the mid-retirement gap has run, null while a run is on;
 * `threeTimelines`: Act 4's rows (the debug toggle), the current timeline third, under the
 * first (with its Act 1 band) and a later one, both run to the arrival. A `retiringFor` at
 * or past the cost is a finished retirement: `retired` names the run it ended. */
export function placeholderTimeline(o: { hidden: boolean; later: boolean; retiringFor: number | null; threeTimelines: boolean }): TimelineData | null {
  if (o.hidden) return null;
  const threeTimelines = o.threeTimelines;
  const later = o.later || threeTimelines;
  const retiring = o.retiringFor !== null;
  const now = later ? 2141.3 : 2134.4;
  const rf = o.retiringFor === null ? null : Math.max(0, Math.min(o.retiringFor, RETIRE_YEARS));
  const current: TimelineRow = later ? laterTimeline(threeTimelines ? 3 : 2, now, rf) : firstTimeline(now, rf);
  const rows = threeTimelines ? [firstTimeline(now, null, true), laterTimeline(2, now, null, true), current] : [current];
  const gaps = current.segments.filter((g) => g.kind === 'gap').length;
  const runs = current.segments.filter((s) => s.kind === 'run');
  return {
    start: START,
    arrival: ARRIVAL,
    arrivalBasis: later ? 'observed' : 'extrapolated',
    now: rf !== null ? now + rf : now,
    retireYears: RETIRE_YEARS,
    retirements: gaps,
    backOnline: retiring ? now + RETIRE_YEARS : null,
    retired: rf !== null && rf >= RETIRE_YEARS ? runs[runs.length - 1].id : null,
    categories: CATEGORIES,
    resourceSeries: RESOURCE_SERIES,
    rows,
  };
}
