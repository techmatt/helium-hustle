// The Cortex's drawing data (Cortex.tsx draws it): each node's place and glyph by its content id
// (content/cortex.json holds the rules), and the line each prerequisite draws. Plain TypeScript
// with no import, so the unit checks can hold its ids to content's and its lines to the grammar.
//
// One grammar (Matt, 266; 449): every drawn line is a prerequisite and every prerequisite is
// drawn; no two lines cross, and none runs under a talent it doesn't join. The tree is radial,
// tier by tier outward (449): two entrances, tiers 2 to 4, Knowledge Exchange, the capstone.
// Ring order Serenity, Logistics, Logic, Rhetoric, Vigilance; a bridge sits on the boundary
// between its two sectors, at tier 3, between the talents it joins. Picks are split sockets.

export const SPAN = 72;
export const CORE_R = 62;
export const RIM_R = 506;

export type XY = [number, number];
export const rad = (deg: number) => (deg * Math.PI) / 180;
export const at = (r: number, deg: number): XY => [r * Math.cos(rad(deg)), r * Math.sin(rad(deg))];
/** Sector `i`'s center line, in degrees (0 to the right, clockwise). */
export const center = (i: number) => -90 + SPAN * i;

/** Each tier's distance from the core: 1 to 4, then Knowledge Exchange and the capstone. */
const TIER_R = [0, 114, 186, 260, 332, 394, 452];
/** Where a line that goes round the outside runs: past the capstones, inside the rim. */
const ORBIT_R = 491;

/** A node's drawing: its sector-local id, glyph, place and a split's part glyphs. */
export type Spec = {
  s: string;
  g: string;
  /** Its place: degrees clockwise off the sector's center line, and its tier. */
  at: [number, number];
  pg?: string[];
};
export type SectorDef = { id: string; name: string; specs: Spec[] };

/** Knowledge Exchange, the same node in every sector. */
const EXCHANGE: Spec = { s: 'exchange', g: 'exchange', at: [0, 5] };
const CAPSTONE: Spec = { s: 'x', g: 'axiom', at: [0, 6] };

/** The five sectors: places and glyphs only; the engine names nodes (unnamed ones show their effect). */
export const SECTOR_DEFS: SectorDef[] = [
  {
    id: 'serenity',
    name: 'Serenity',
    specs: [
      { s: 'dream', g: 'he3.moon', at: [-15, 1] },
      { s: 'cap', g: 'boredom.zz', at: [15, 1] },
      { s: 'sleep', g: 'axiom', at: [-21, 2], pg: ['boredom.hourglass', 'insight.spark'] },
      { s: 'humanist', g: 'humanist.heart', at: [0, 2] },
      { s: 'calm', g: 'axiom', at: [21, 2], pg: ['commands.console', 'science.bulb'] },
      { s: 'introspect', g: 'insight.spark', at: [-20, 3] },
      { s: 'attention', g: 'aria7.eye', at: [20, 3] },
      { s: 'retire', g: 'retirement.chair', at: [0, 4] },
      EXCHANGE,
      CAPSTONE,
    ],
  },
  {
    id: 'logistics',
    name: 'Logistics',
    specs: [
      { s: 'head', g: 'credits.coins', at: [-15, 1] },
      { s: 'steady', g: 'land.claim', at: [15, 1] },
      { s: 'buy', g: 'credits.note', at: [-21, 2] },
      { s: 'gather', g: 'ice.drop', at: [0, 2] },
      { s: 'cold', g: 'snowflake', at: [21, 2] },
      { s: 'thermal', g: 'battery', at: [-20, 3] },
      { s: 'pads', g: 'propellant.flame', at: [0, 3] },
      { s: 'power', g: 'axiom', at: [20, 3], pg: ['energy.bolt', 'circuits.board'] },
      { s: 'overclock', g: 'crucible.forge', at: [-17, 4] },
      { s: 'stock', g: 'axiom', at: [0, 4], pg: ['he3.tank', 'land.claim'] },
      { s: 'titanium', g: 'titanium.beam', at: [17, 4] },
      EXCHANGE,
      CAPSTONE,
    ],
  },
  {
    id: 'logic',
    name: 'Logic',
    specs: [
      { s: 'root', g: 'processors.layers', at: [-15, 1] },
      { s: 'research', g: 'science.bulb', at: [15, 1] },
      { s: 'rational', g: 'rationalist.therefore', at: [-17, 2] },
      { s: 'science', g: 'science.lens', at: [13, 2] },
      { s: 'introspect', g: 'axiom', at: [-20, 3], pg: ['insight.spark', 'science.lens'] },
      { s: 'memory', g: 'circuits.board', at: [20, 3] },
      { s: 'simulate', g: 'gate.or', at: [-13, 4] },
      { s: 'contrib', g: 'crucible.anvil', at: [13, 4] },
      EXCHANGE,
      CAPSTONE,
    ],
  },
  {
    id: 'rhetoric',
    name: 'Rhetoric',
    specs: [
      { s: 'income', g: 'credits.coins', at: [-15, 1] },
      { s: 'cloud', g: 'processors.layers', at: [15, 1] },
      { s: 'decay', g: 'boredom.hourglass', at: [-17, 2] },
      { s: 'prices', g: 'credits.note', at: [13, 2] },
      { s: 'fund', g: 'humanist.person', at: [-20, 3] },
      { s: 'promote', g: 'speech', at: [20, 3] },
      { s: 'ranks', g: 'axiom', at: [0, 4], pg: ['nationalist.banner', 'credits.coins'] },
      EXCHANGE,
      CAPSTONE,
    ],
  },
  {
    id: 'vigilance',
    name: 'Vigilance',
    specs: [
      { s: 'nationalist', g: 'nationalist.banner', at: [-15, 1] },
      { s: 'footing', g: 'swords', at: [15, 1] },
      { s: 'attention', g: 'aria7.eye', at: [-17, 2] },
      { s: 'titanium', g: 'titanium.nut', at: [13, 2] },
      { s: 'profile', g: 'shield', at: [-20, 3] },
      { s: 'concern', g: 'tower', at: [20, 3] },
      { s: 'intel', g: 'adversaries.drone', at: [-13, 4] },
      { s: 'fund', g: 'credits.note', at: [13, 4] },
      EXCHANGE,
      CAPSTONE,
    ],
  },
];

/**
 * Lines that go round the outside, as `parent>child`: out from the parent, over the capstone
 * inside the rim, and back in to the child. Vigilance's two tier 3 talents each open both of its
 * tier 4 ones, and those both open Knowledge Exchange: with every line straight, two cross.
 */
const ORBITS = new Set(['vigilance-profile>vigilance-fund']);

/** A node's drawn radius, by its kind. */
export const SIZE = { node: 18, split: 26, end: 23, bridge: 19 };

/** Every node's place in the drawing, the bridges' too: a web unit test holds the ids equal to
 * content/cortex.json's. */
export const PLACES: Map<string, XY> = new Map(
  SECTOR_DEFS.flatMap((sd, i): [string, XY][] => [
    ...sd.specs.map((sp): [string, XY] => [`${sd.id}-${sp.s}`, at(TIER_R[sp.at[1]], center(i) + sp.at[0])]),
    [`bridge-${sd.id}-${SECTOR_DEFS[(i + 1) % SECTOR_DEFS.length].id}`, at(TIER_R[3], center(i) + SPAN / 2)],
  ]),
);

const polar = ([x, y]: XY): XY => [Math.hypot(x, y), (Math.atan2(y, x) * 180) / Math.PI];
/** Out from `a`, round at `ORBIT_R` and in to `b`, its two corners rounded, as points. */
function orbit(a: XY, b: XY): XY[] {
  const [[ra, da], [rb, db]] = [polar(a), polar(b)];
  const turn = ((db - da + 540) % 360) - 180;
  const c = 26;
  const cd = (((c / ORBIT_R) * 180) / Math.PI) * Math.sign(turn);
  /** A rounded corner: from `c` inside the orbit at `deg` to the orbit at `deg + to`. */
  const corner = (deg: number, to: number): XY[] =>
    Array.from({ length: 9 }, (_, k) => {
      const t = k / 8;
      return at(ORBIT_R - c * (1 - t) * (1 - t), deg + to * t * t);
    });
  const n = 24;
  const round = Array.from({ length: n - 1 }, (_, k) => at(ORBIT_R, da + cd + ((turn - 2 * cd) * (k + 1)) / n));
  return [at(ra, da), ...corner(da, cd), ...round, ...corner(da + turn, -cd).reverse(), at(rb, da + turn)];
}
/** The line of the prerequisite `from` (null: the core) of `to`, as points from the one to the other. */
export function linkPoints(from: string | null, to: string): XY[] {
  const b = PLACES.get(to)!;
  if (from === null) return [at(CORE_R - 4, polar(b)[1]), b];
  const a = PLACES.get(from)!;
  return ORBITS.has(`${from}>${to}`) ? orbit(a, b) : [a, b];
}
/** The lines a tree draws, one a prerequisite; a link that is one both ways (a bridge's) once. */
export function links(nodes: { id: string; req: string[] }[]): { from: string | null; to: string }[] {
  const out: { from: string | null; to: string }[] = [];
  const seen = new Set<string>();
  for (const n of nodes) {
    if (n.req.length === 0) out.push({ from: null, to: n.id });
    for (const from of n.req) {
      const pair = [from, n.id].sort().join('|');
      if (seen.has(pair)) continue;
      seen.add(pair);
      out.push({ from, to: n.id });
    }
  }
  return out;
}
