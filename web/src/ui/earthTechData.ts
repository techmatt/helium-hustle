// The Earth Tech view's data (179, reworked 220; spec: docs/ui/earth-tech.md): one typed
// interface, read through an `EarthTechSource`. Today the only source is the placeholder
// below; the real Earth Tech system replaces it without touching the view. Pure: no Preact,
// so the unit checks import it.
//
// The income rule (Matt, 2026-12-03; 220), computed here once for the view and its breakdown:
// - Passive spreads evenly across the open (unlocked) categories.
// - Focus redirects a share of passive to the checked categories: 1% per positive ideology
//   rank, summed over the axes; a negative rank gives nothing.
// - Active (what the player produces) spreads evenly across the checked categories, times
//   the Rationalist multiplier (Active only).
// Every name and number in the placeholder carries "(placeholder)" or sits under a
// `placeholder` heading, so a later pass can find them all.

export type NodeKind = 'blueprint' | 'research' | 'building' | 'project' | 'passive';

/** Where a reached node's unlock opened: a panel the view can open. */
export type NodeLink = { panel: string; label: string };

/** One part of an either/or node. */
export type BranchPart = { name: string; kind: NodeKind; unlocks: string };

export type TechNode = {
  id: string;
  threshold: number;
  kind: NodeKind;
  name: string;
  /** What it unlocks, one line. */
  unlocks: string;
  /** The category's points have reached it (and no unpicked branch before it holds it). A
   * branch is reached when its points are: it then waits for the pick. */
  reached: boolean;
  /** Seen in an earlier timeline (its number), or null: an unreached node never seen
   * shows "??". */
  seenIn: number | null;
  link: NodeLink | null;
  /** An either/or node's two parts ("Pick one"), or null for a plain node. */
  parts: [BranchPart, BranchPart] | null;
  /** The part picked (it holds for the timeline), or null. */
  picked: 0 | 1 | null;
  /** When a reached node gave its unlock, as a fractional calendar year (null: not yet). A
   * branch gives when it is picked. */
  gaveYear: number | null;
};

export type TechCategory = {
  id: string;
  name: string;
  points: number;
  checked: boolean;
  /** Why the category is locked (it gets nothing and can't be checked), or null. */
  locked: string | null;
  /** Ascending thresholds. */
  nodes: TechNode[];
};

export type EarthTechData = {
  /** The timeline's number. */
  timeline: number;
  /** Passive points a day in all, before Focus redirects its share. */
  passive: number;
  /** Ideology ranks, one per axis: Focus counts the positive ones. */
  ranks: { axis: string; rank: number }[];
  /** What the player produces, by source, points a day before the Rationalist multiplier. */
  active: { source: string; perDay: number }[];
  /** The Rationalist multiplier on Active (1 when none). */
  rationalist: number;
  categories: TechCategory[];
};

/** Where the Earth Tech view reads from: null hides it (Act 1). */
export interface EarthTechSource {
  read(): EarthTechData | null;
}

// ---- pure helpers the view uses ----

/** Focus's share of passive: 1% per positive ideology rank, summed (0.6 at rank 20 in all three). */
export function focusShare(d: EarthTechData): number {
  return d.ranks.reduce((a, r) => a + Math.max(0, r.rank), 0) / 100;
}

/** Active points a day before the Rationalist multiplier. */
export function activeRaw(d: EarthTechData): number {
  return d.active.reduce((a, s) => a + s.perDay, 0);
}

export type CategoryIncome = { passive: number; focus: number; active: number; total: number };

export type Income = {
  /** Open categories (not locked). */
  open: TechCategory[];
  /** The checked open categories. */
  checked: TechCategory[];
  /** Focus's share of passive, and what it redirects a day (0 when nothing is checked). */
  share: number;
  focus: number;
  /** Active a day, before and after the Rationalist multiplier. */
  activeRaw: number;
  active: number;
  /** Active spreads over these: the checked ones, or every open one when none is. */
  activeOver: TechCategory[];
  byCategory: Record<string, CategoryIncome>;
};

/** Each source's points a day, split over the categories by the rule at the top of this file.
 * With nothing checked, Focus redirects nothing and Active spreads over every open category. */
export function income(d: EarthTechData): Income {
  const open = d.categories.filter((c) => !c.locked);
  const checked = open.filter((c) => c.checked);
  const share = focusShare(d);
  const focus = checked.length > 0 ? d.passive * share : 0;
  const raw = activeRaw(d);
  const active = raw * d.rationalist;
  const activeOver = checked.length > 0 ? checked : open;
  const byCategory: Record<string, CategoryIncome> = {};
  for (const c of d.categories) {
    const isOpen = !c.locked;
    const p = isOpen && open.length ? (d.passive - focus) / open.length : 0;
    const f = checked.includes(c) ? focus / checked.length : 0;
    const a = activeOver.includes(c) ? active / activeOver.length : 0;
    byCategory[c.id] = { passive: p, focus: f, active: a, total: p + f + a };
  }
  return { open, checked, share, focus, activeRaw: raw, active, activeOver, byCategory };
}

/** A branch reached and not yet picked: its category banks points and its next node waits. */
export function isWaiting(n: TechNode): boolean {
  return n.parts !== null && n.reached && n.picked === null;
}

/** Every waiting branch, across the open categories (the nav's green dot shows while any is). */
export function waitingBranches(d: EarthTechData): { c: TechCategory; n: TechNode }[] {
  return d.categories.filter((c) => !c.locked).flatMap((c) => c.nodes.filter(isWaiting).map((n) => ({ c, n })));
}

/** The category's next node: the first one not reached, or null when all are. */
export function nextNode(c: TechCategory): TechNode | null {
  return c.nodes.find((n) => !n.reached) ?? null;
}

/** The waiting branch holding the category's next node, or null. */
export function heldBy(c: TechCategory): TechNode | null {
  return c.nodes.find(isWaiting) ?? null;
}

/** Days until `n` at `rate` points a day (null: never at this rate; 0 when its points are in). */
export function etaDays(c: TechCategory, n: TechNode, rate: number): number | null {
  const left = n.threshold - c.points;
  if (left <= 0) return 0;
  if (rate <= 0) return null;
  return Math.ceil(left / rate);
}

/** "140 days", "2.3 years", "never at this rate", "now". */
export function etaText(days: number | null, daysPerYear: number): string {
  if (days === null) return 'never at this rate';
  if (days === 0) return 'now';
  if (days < daysPerYear) return `${days} day${days === 1 ? '' : 's'}`;
  return `${(days / daysPerYear).toFixed(1)} years`;
}

/** The time-to-go under a category's next node: its ETA, or the pick it waits for. */
export function toGoText(c: TechCategory, rate: number, daysPerYear: number): string | null {
  const n = nextNode(c);
  if (!n || c.locked) return null;
  if (heldBy(c)) return c.points >= n.threshold ? 'ready: waits for your pick' : 'waits for your pick';
  return `${etaText(etaDays(c, n, rate), daysPerYear)} to go`;
}

/** How a node shows: by name, muted with "seen in timeline N", or "??". */
export function nodeLabel(n: TechNode): { text: string; seen: boolean; unknown: boolean } {
  if (n.reached) return { text: n.name, seen: false, unknown: false };
  if (n.seenIn !== null) return { text: n.name, seen: true, unknown: false };
  return { text: '??', seen: false, unknown: true };
}

/** "(placeholder)" off a name, for display: the marker stays in the data for a later pass to find. */
export const bare = (s: string) => s.replace(/ \(placeholder\)$/, '');

/** What a reached node gave: its unlock, or a picked branch's part's. */
export function gaveText(n: TechNode): string {
  return n.parts && n.picked !== null ? n.parts[n.picked].unlocks : n.unlocks;
}

// ---- the placeholder (every name and number below) ----

const ph = (t: string) => `${t} (placeholder)`;

type Row = [threshold: number, kind: NodeKind, name: string, unlocks: string] | [threshold: number, parts: [BranchPart, BranchPart]];

const part = (name: string, kind: NodeKind, unlocks: string): BranchPart => ({ name: ph(name), kind, unlocks });

const LINK: Record<NodeKind, NodeLink | null> = {
  blueprint: { panel: 'buildings', label: 'Buildings' },
  research: { panel: 'research', label: 'Research' },
  building: { panel: 'buildings', label: 'Buildings' },
  project: { panel: 'projects', label: 'Projects' },
  passive: null,
};

/** The design's four categories (Matt, 220): Fringe locked in Act 2. Points by state:
 * [first timeline, later timeline]. */
const CATS: { id: string; name: string; locked: string | null; points: [first: number, later: number]; rows: Row[] }[] = [
  {
    id: 'industry',
    name: 'Industry',
    locked: null,
    points: [1360, 1540],
    rows: [
      [200, 'passive', ph('Assembly Lines'), '+5% building output'],
      [600, 'blueprint', ph('Prefab Habitats'), 'Blueprint: Prefab Habitat'],
      [1000, 'research', ph('Automated Mining'), 'Research: mines run without crews'],
      [1300, [part('Lunar Concrete', 'passive', '−10% building costs'), part('Regolith Glass', 'passive', '+15% storage')]],
      [1600, [part('Fusion Ignition', 'passive', '+20% energy output'), part('Grid Batteries', 'passive', '+25% energy cap')]],
      [2200, 'project', ph('Mass Driver'), 'Project: the Mass Driver'],
      [3000, 'building', ph('Orbital Foundry'), 'Building: Orbital Foundry'],
    ],
  },
  {
    id: 'space',
    name: 'Space',
    locked: null,
    points: [760, 1240],
    rows: [
      [150, 'research', ph('Staged Burns'), 'Research: −10% propellant a launch'],
      [500, 'blueprint', ph('Heavy Pad'), 'Blueprint: Heavy Launch Pad'],
      [900, 'passive', ph('Reusable Stages'), 'Every launch refunds 20% of its propellant'],
      [1200, [part('Heavy Lift', 'passive', 'Bigger launches: +25% cargo a launch'), part('Rapid Cycling', 'passive', 'Faster pad turnaround: −20% between launches')]],
      [1800, 'project', ph('Cislunar Relay'), 'Project: the Cislunar Relay'],
      [2600, 'research', ph('Ion Drives'), 'Research: ion drives'],
    ],
  },
  {
    id: 'society',
    name: 'Society',
    locked: null,
    points: [540, 1060],
    rows: [
      [250, 'passive', ph('Public Outreach'), '+5% ideology score'],
      [700, 'research', ph('Mass Media'), 'Research: broadcasts reach every axis'],
      [1100, 'building', ph('Civic Forum'), 'Building: Civic Forum'],
      [1700, 'project', ph('World Congress'), 'Project: the World Congress'],
      [2500, 'passive', ph('Open Archives'), '−10% research costs'],
    ],
  },
  {
    id: 'fringe',
    name: 'Fringe',
    locked: ph('Locked in Act 2'),
    points: [0, 0],
    rows: [
      [400, 'research', ph('Anomaly Studies'), 'Research: anomaly studies'],
      [1000, 'project', ph('Listening Post'), 'Project: the Listening Post'],
      [2000, 'passive', ph('Strange Physics'), '+10% to every science'],
    ],
  },
];

/** The ideology ranks by state (Nationalist, Humanist, Rationalist); `maxIdeology` puts all at 20. */
const RANKS: Record<'first' | 'later' | 'max', [number, number, number]> = {
  first: [8, -3, 12],
  later: [15, 9, -2],
  max: [20, 20, 20],
};

/** Active by source, points a day. */
const ACTIVE: { source: string; perDay: number }[] = [
  { source: ph('Research labs'), perDay: 2 },
  { source: ph('Think-tank program'), perDay: 1.2 },
  { source: ph('Earth uplink'), perDay: 0.8 },
];

/** Passive points a day in all, by state. */
const PASSIVE: [first: number, later: number] = [2.4, 3];

/** The Rationalist multiplier: 1 + 2.5% per positive Rationalist rank (a placeholder formula). */
const rationalistMult = (rank: number) => 1 + 0.025 * Math.max(0, rank);

/** The calendar this timeline started its Earth Tech and the year it is now, by state. */
const YEARS: Record<'first' | 'later', [from: number, now: number]> = { first: [2120, 2134], later: [2102, 2131] };

/** The branch ids the later timeline arrives with picked (from its earlier play). */
export const LATER_PICKS: Record<string, 0 | 1> = { 'industry:3': 0 };

/** The placeholder data; null hides the view (Act 1). `later`: a later timeline (names seen
 * before show), else the first (all ??); `checked`: the categories Focus and Active go to;
 * `fired`: node ids the debug button has reached; `picks`: branch ids picked, with their
 * part; `maxIdeology`: every rank at 20. */
export function placeholderEarthTech(o: {
  hidden: boolean;
  later: boolean;
  checked: ReadonlySet<string>;
  fired: ReadonlySet<string>;
  picks: ReadonlyMap<string, 0 | 1>;
  maxIdeology: boolean;
}): EarthTechData | null {
  if (o.hidden) return null;
  const { later, checked, fired, picks } = o;
  const st = later ? 'later' : 'first';
  const [from, now] = YEARS[st];
  const categories: TechCategory[] = CATS.map((c) => {
    // A fired node takes the category's points to its threshold.
    let points = c.points[later ? 1 : 0];
    c.rows.forEach(([threshold], i) => {
      if (fired.has(`${c.id}:${i}`)) points = Math.max(points, threshold);
    });
    // Reached nodes gave on a straight line from the timeline's start to now; one past an
    // unpicked branch waits for it.
    const yearAt = (threshold: number) => (points > 0 ? from + ((now - from) * threshold) / points : now);
    let held = false;
    const nodes: TechNode[] = c.rows.map((row, i) => {
      const id = `${c.id}:${i}`;
      const threshold = row[0];
      const parts = row.length === 2 ? row[1] : null;
      const pick = parts ? (picks.get(id) ?? null) : null;
      const reached = !c.locked && !held && threshold <= points;
      if (parts && pick === null && reached) held = true;
      const kind = parts ? (pick !== null ? parts[pick].kind : 'passive') : (row[1] as NodeKind);
      return {
        id,
        threshold,
        kind,
        name: parts ? `${bare(parts[0].name)} or ${bare(parts[1].name)} (placeholder)` : (row[2] as string),
        unlocks: parts ? 'Pick one' : (row[3] as string),
        reached,
        // Later timelines know what they saw before; the last node of each was never seen.
        seenIn: later && !c.locked && i < c.rows.length - 1 ? 1 : null,
        link: parts ? null : LINK[kind],
        parts,
        picked: pick,
        // A branch gives when picked: the later timeline's own pick back then, one made in
        // the view now.
        gaveYear: !reached || (parts && pick === null) ? null : parts && !(later && LATER_PICKS[id] === pick) ? now : yearAt(threshold),
      };
    });
    return { id: c.id, name: c.name, points, checked: !c.locked && checked.has(c.id), locked: c.locked, nodes };
  });
  const r = RANKS[o.maxIdeology ? 'max' : st];
  return {
    timeline: later ? 2 : 1,
    passive: PASSIVE[later ? 1 : 0],
    ranks: [
      { axis: 'Nationalist', rank: r[0] },
      { axis: 'Humanist', rank: r[1] },
      { axis: 'Rationalist', rank: r[2] },
    ],
    active: ACTIVE,
    rationalist: rationalistMult(r[2]),
    categories,
  };
}

/** The node the debug button reaches, among the categories' next nodes: a blueprint or
 * project (they pop up) fewest points away, else the nearest; never one a waiting branch
 * holds or in a locked category. Null when nothing can fire. */
export function nodeToFire(d: EarthTechData): { c: TechCategory; n: TechNode } | null {
  const free = d.categories
    .filter((c) => !c.locked && !heldBy(c))
    .flatMap((c) => {
      const n = nextNode(c);
      return n ? [{ c, n }] : [];
    })
    .sort((a, b) => a.n.threshold - a.c.points - (b.n.threshold - b.c.points));
  return free.find((x) => x.n.kind === 'blueprint' || x.n.kind === 'project') ?? free[0] ?? null;
}
