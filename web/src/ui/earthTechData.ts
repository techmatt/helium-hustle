// The Earth Tech view's data (179; spec: docs/ui/earth-tech.md): one typed interface,
// read through an `EarthTechSource`. Today the only source is the placeholder below; the
// real Earth Tech system replaces it without touching the view. Pure: no Preact, so the
// unit checks import it.

export type NodeKind = 'blueprint' | 'research' | 'building' | 'project' | 'passive';

/** Where a reached node's unlock opened: a panel the view can open. */
export type NodeLink = { panel: string; label: string };

export type TechNode = {
  id: string;
  threshold: number;
  kind: NodeKind;
  name: string;
  /** What it unlocks, one line. */
  unlocks: string;
  reached: boolean;
  /** Seen in an earlier timeline (its number), or null: an unreached node never seen
   * shows "??". */
  seenIn: number | null;
  link: NodeLink | null;
};

export type TechCategory = {
  id: string;
  name: string;
  points: number;
  /** Passive points a day. */
  passive: number;
  checked: boolean;
  /** Ascending thresholds. */
  nodes: TechNode[];
};

export type EarthTechData = {
  /** The timeline's number. */
  timeline: number;
  /** Active points a day before the Rationalist multiplier. */
  active: number;
  /** The Rationalist multiplier on active output (1 when none). */
  rationalist: number;
  categories: TechCategory[];
  /** Recent unlocks, newest first. */
  feed: { id: string; year: number; text: string }[];
};

/** Where the Earth Tech view reads from: null hides it (Act 1). */
export interface EarthTechSource {
  read(): EarthTechData | null;
}

// ---- pure helpers the view uses ----

/** Active points a day reaching each category: evenly over the checked ones, or over all
 * when none is checked. */
export function activeShare(d: EarthTechData, c: TechCategory): number {
  const checked = d.categories.filter((x) => x.checked);
  const over = checked.length > 0 ? checked : d.categories;
  if (!over.includes(c)) return 0;
  return (d.active * d.rationalist) / over.length;
}

/** A category's points a day: its passive rate plus its share of active output. */
export function categoryRate(d: EarthTechData, c: TechCategory): number {
  return c.passive + activeShare(d, c);
}

export function totals(d: EarthTechData): { points: number; passive: number } {
  return {
    points: d.categories.reduce((a, c) => a + c.points, 0),
    passive: d.categories.reduce((a, c) => a + c.passive, 0),
  };
}

/** The first unreached node, or null when all are reached. */
export function nextNode(c: TechCategory): TechNode | null {
  return c.nodes.find((n) => !n.reached) ?? null;
}

/** Days until `n` at `rate` points a day (null: never at this rate; 0 when reached). */
export function etaDays(c: TechCategory, n: TechNode, rate: number): number | null {
  const left = n.threshold - c.points;
  if (left <= 0) return 0;
  if (rate <= 0) return null;
  return Math.ceil(left / rate);
}

/** "in 140 days", "in 2.3 years", "never at this rate", "reached". */
export function etaText(days: number | null, daysPerYear: number): string {
  if (days === null) return 'never at this rate';
  if (days === 0) return 'reached';
  if (days < daysPerYear) return `in ${days} day${days === 1 ? '' : 's'}`;
  return `in ${(days / daysPerYear).toFixed(1)} years`;
}

/** How a node shows: by name, muted with "seen in timeline N", or "??". */
export function nodeLabel(n: TechNode): { text: string; seen: boolean; unknown: boolean } {
  if (n.reached) return { text: n.name, seen: false, unknown: false };
  if (n.seenIn !== null) return { text: n.name, seen: true, unknown: false };
  return { text: '??', seen: false, unknown: true };
}

// ---- the placeholder ----

type Row = [threshold: number, kind: NodeKind, name: string, unlocks: string];

const LINK: Record<NodeKind, NodeLink | null> = {
  blueprint: { panel: 'buildings', label: 'Buildings' },
  research: { panel: 'research', label: 'Research' },
  building: { panel: 'buildings', label: 'Buildings' },
  project: { panel: 'projects', label: 'Projects' },
  passive: null,
};

const CATS: { id: string; name: string; passive: number; points: [first: number, later: number]; rows: Row[] }[] = [
  {
    id: 'materials',
    name: 'Materials',
    passive: 0.8,
    points: [460, 940],
    rows: [
      [150, 'passive', 'Alloy Tables', '+5% building output from refineries'],
      [400, 'blueprint', 'Regolith Sintering', 'Blueprint: Sintering Kiln, cheaper habitat walls'],
      [800, 'research', 'Lattice Metals', 'Research: lighter launch frames'],
      [1300, 'building', 'Orbital Foundry', 'Building: Orbital Foundry'],
      [2000, 'project', 'Mass Driver', 'Project: the Mass Driver'],
      [2900, 'passive', 'Self-healing Alloys', '−10% building upkeep'],
    ],
  },
  {
    id: 'energy',
    name: 'Energy',
    passive: 0.6,
    points: [210, 610],
    rows: [
      [120, 'research', 'Grid Coupling', 'Research: pads share power'],
      [450, 'passive', 'Cold Storage', '+15% Energy cap'],
      [900, 'blueprint', 'Fusion Cell', 'Blueprint: Fusion Cell'],
      [1600, 'project', 'Polar Array', 'Project: the Polar Array'],
      [2500, 'research', 'Superconductor Mesh', 'Research: no transmission losses'],
    ],
  },
  {
    id: 'computing',
    name: 'Computing',
    passive: 0.9,
    points: [520, 1120],
    rows: [
      [200, 'passive', 'Error Correction', '+1 program step a day'],
      [500, 'building', 'Neural Lattice', 'Building: Neural Lattice'],
      [1000, 'research', 'Predictive Markets', 'Research: sell at the day\'s best price'],
      [1700, 'blueprint', 'Cold Core', 'Blueprint: Cold Core server racks'],
      [2600, 'project', 'Oracle Engine', 'Project: the Oracle Engine'],
    ],
  },
  {
    id: 'spaceflight',
    name: 'Spaceflight',
    passive: 0.3,
    points: [90, 330],
    rows: [
      [180, 'research', 'Staged Burns', 'Research: −10% propellant a launch'],
      [600, 'blueprint', 'Heavy Pad', 'Blueprint: Heavy Launch Pad'],
      [1200, 'project', 'Cislunar Relay', 'Project: the Cislunar Relay'],
      [2100, 'passive', 'Reusable Stages', 'Every launch refunds 20% of its propellant'],
    ],
  },
];

/** The placeholder data; null hides the view (Act 1). `later`: a later timeline (names
 * seen before show), else the first (all ??); `checked`: the categories active output
 * goes to; `fired`: node ids the debug button has reached. */
export function placeholderEarthTech(o: { hidden: boolean; later: boolean; checked: ReadonlySet<string>; fired: ReadonlySet<string> }): EarthTechData | null {
  if (o.hidden) return null;
  const { later, checked, fired } = o;
  const timeline = later ? 2 : 1;
  const categories: TechCategory[] = CATS.map((c) => {
    // A fired node takes the category's points to its threshold, reaching those before it.
    let points = c.points[later ? 1 : 0];
    c.rows.forEach(([threshold], i) => {
      if (fired.has(`${c.id}:${i}`)) points = Math.max(points, threshold);
    });
    const nodes: TechNode[] = c.rows.map(([threshold, kind, name, unlocks], i) => {
      const id = `${c.id}:${i}`;
      return {
        id,
        threshold,
        kind,
        name,
        unlocks,
        reached: threshold <= points,
        // Later timelines know what they saw before; the last node of each was never seen.
        seenIn: later && i < c.rows.length - 1 ? 1 : null,
        link: LINK[kind],
      };
    });
    return { id: c.id, name: c.name, points, passive: c.passive, checked: checked.has(c.id), nodes };
  });
  const year = later ? 2141 : 2134;
  const feed = categories
    .flatMap((c) => c.nodes.filter((n) => n.reached).map((n) => ({ c, n })))
    // Fired ones first (they are today's), then the rest, highest first.
    .sort((a, b) => Number(fired.has(b.n.id)) - Number(fired.has(a.n.id)) || b.n.threshold - a.n.threshold)
    .slice(0, 6)
    .map(({ c, n }, i) => ({
      id: n.id,
      year: fired.has(n.id) ? year : year - 1 - i * 2,
      text: `${c.name} reached ${n.threshold.toLocaleString('en-US')}: ${n.name} (${n.kind})`,
    }))
    .sort((a, b) => b.year - a.year);
  return { timeline, active: 4, rationalist: 1.3, categories, feed };
}

/** The node the debug button reaches: the unreached blueprint or project (they pop up)
 * fewest points away, else the first category's next node; null when everything is
 * reached. */
export function nodeToFire(d: EarthTechData): { c: TechCategory; n: TechNode } | null {
  const popping = d.categories
    .flatMap((c) => c.nodes.filter((n) => !n.reached && (n.kind === 'blueprint' || n.kind === 'project')).map((n) => ({ c, n })))
    .sort((a, b) => a.n.threshold - a.c.points - (b.n.threshold - b.c.points));
  if (popping.length) return popping[0];
  for (const c of d.categories) {
    const n = nextNode(c);
    if (n) return { c, n };
  }
  return null;
}
