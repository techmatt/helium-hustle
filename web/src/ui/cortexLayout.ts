// The Cortex's drawing data (Cortex.tsx draws it): each node's place and glyph by its content id
// (content/cortex.json holds the rules), and the lines between them. Plain TypeScript
// with no import, so the unit checks can hold its ids to content's and its lines to the grammar.
//
// One grammar (Matt, 266; 449; 455): every drawn line opens the talent at either end from the
// other, and every such pair is drawn, by one straight line; no two lines cross, and none runs
// under a talent it doesn't join. The tree is radial,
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
      { s: 'calm', g: 'axiom', at: [21, 2], pg: ['propellant.flame', 'science.bulb'] },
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
      { s: 'power', g: 'axiom', at: [20, 3], pg: ['energy.bolt', 'propellant.flame'] },
      { s: 'overclock', g: 'crucible.forge', at: [-17, 4] },
      { s: 'stock', g: 'axiom', at: [0, 4], pg: ['he3.tank', 'ice.drop'] },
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
      { s: 'research', g: 'science.lens', at: [15, 1] },
      { s: 'rational', g: 'rationalist.therefore', at: [-17, 2] },
      { s: 'science', g: 'axiom', at: [13, 2], pg: ['flask', 'credits.note'] },
      { s: 'introspect', g: 'axiom', at: [-20, 3], pg: ['insight.spark', 'science.lens'] },
      { s: 'memory', g: 'science.bulb', at: [20, 3] },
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
      { s: 'ranks', g: 'axiom', at: [0, 4], pg: ['insight.spark', 'credits.coins'] },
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
      { s: 'profile', g: 'flask', at: [-20, 3] },
      { s: 'concern', g: 'tower', at: [20, 3] },
      { s: 'intel', g: 'adversaries.drone', at: [-13, 4] },
      { s: 'fund', g: 'credits.note', at: [13, 4] },
      EXCHANGE,
      CAPSTONE,
    ],
  },
];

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

/** The line between `from` (null: the core) and `to`, as points from the one to the other. */
export function linkPoints(from: string | null, to: string): XY[] {
  const b = PLACES.get(to)!;
  if (from === null) return [at(CORE_R - 4, (Math.atan2(b[1], b[0]) * 180) / Math.PI), b];
  return [PLACES.get(from)!, b];
}
/** The lines a tree draws, from its nodes' `req` (content's); a pair that name each other (a bridge's) once. */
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
