// The Cortex's drawing data (Cortex.tsx draws it): each node's place, glyph and role in its
// sector's shape, by its content id (content/cortex.json holds the rules). Plain TypeScript, so
// the unit checks can hold its ids to content's.
//
// One grammar (Matt, 266): every drawn line is a prerequisite and every prerequisite is drawn;
// a Y split rejoins in a V; picks are split sockets. Ring order Serenity, Logistics, Logic,
// Rhetoric, Vigilance; each sector's signature shape: Serenity a loop, Logistics a supply line,
// Logic a binary tree, Rhetoric a fan, Vigilance a ladder. A bridge sits on the boundary between
// its two feeds (Cortex.tsx places it at their mean radius), so each feed here is placed on the
// side of its sector that faces the bridge's neighbor.

/** A node's drawing: its sector-local id, glyph, place and role (and a split's part glyphs). */
export type Spec = {
  s: string;
  g: string;
  /** Sector-local place: x along the ring (clockwise positive), y outward from the core. */
  at: [number, number];
  role: string;
  ring?: boolean;
  pg?: string[];
};
export type SectorDef = { id: string; name: string; shape: string; specs: Spec[] };

/** A sector-local place at radius `r`, `deg` off the center line. */
const pol = (r: number, deg: number): [number, number] => [r * Math.sin((deg * Math.PI) / 180), r * Math.cos((deg * Math.PI) / 180)];
/** Serenity's loop: center 262 out, radius 88; `deg` 0 faces the core. */
export const LOOP: [number, number, number] = [0, 262, 88];
const loop = (deg: number): [number, number] => [LOOP[2] * Math.sin((deg * Math.PI) / 180), LOOP[1] - LOOP[2] * Math.cos((deg * Math.PI) / 180)];
/** Rhetoric's fan: the hub's place; vane `k` (-2 to 2) sits 170 from it, 26° a step off the center line. */
const HUB: [number, number] = [0, 190];
const vane = (k: number): [number, number] => [HUB[0] + 170 * Math.sin((k * 26 * Math.PI) / 180), HUB[1] + 170 * Math.cos((k * 26 * Math.PI) / 180)];
/** Vigilance's ladder: each rail's offset from the center line, then the heights of its three steps (rungs join the upper two). */
const LADDER = [56, 196, 290, 384];
const RING = 'on the loop: opens from either neighbor';
const RUNG = 'at a rung: opens from below or across';

/** The five sectors' shapes: positions and glyphs only; the engine names nodes (unnamed ones show their effect). */
export const SECTOR_DEFS: SectorDef[] = [
  {
    id: 'serenity',
    name: 'Serenity',
    shape: 'loop',
    specs: [
      { s: 'cap', g: 'boredom.zz', at: [0, 112], role: 'entry: opens the loop’s foot' },
      { s: 'humanist', g: 'humanist.heart', at: loop(0), ring: true, role: 'the loop’s foot: opens both ways round' },
      { s: 'sleep', g: 'axiom', at: loop(60), ring: true, role: RING, pg: ['boredom.hourglass', 'insight.spark'] },
      { s: 'attention', g: 'aria7.eye', at: loop(120), ring: true, role: `${RING}; feeds the bridge to Logistics` },
      { s: 'retire', g: 'retirement.chair', at: loop(180), ring: true, role: 'the loop’s crown: either way round opens it' },
      { s: 'calm', g: 'axiom', at: loop(240), ring: true, role: RING, pg: ['commands.console', 'science.bulb'] },
      { s: 'dream', g: 'he3.moon', at: loop(300), ring: true, role: `${RING}; feeds the bridge to Vigilance` },
      { s: 'introspect', g: 'insight.spark', at: [0, 402], role: 'past the crown' },
      { s: 'x', g: 'axiom', at: [0, 464], role: 'end node' },
      { s: 'gate', g: 'wave', at: [-150, 432], role: 'story gate' },
    ],
  },
  {
    id: 'logistics',
    name: 'Logistics',
    shape: 'supply line',
    specs: [
      { s: 'head', g: 'credits.coins', at: [-36, 106], role: 'entry, one arm of the Y: rejoins in a V at the spine' },
      { s: 'steady', g: 'land.claim', at: [36, 106], role: 'entry, one arm of the Y: rejoins in a V at the spine' },
      { s: 'gather', g: 'ice.drop', at: [0, 166], role: 'the spine’s start: either arm opens it' },
      { s: 'pads', g: 'propellant.flame', at: [-82, 198], role: 'a side stub; feeds the bridge to Serenity' },
      { s: 'power', g: 'axiom', at: [0, 226], role: 'on the spine', pg: ['energy.bolt', 'circuits.board'] },
      { s: 'titanium', g: 'titanium.beam', at: [84, 256], role: 'a side stub; feeds the bridge to Logic' },
      { s: 'stock', g: 'axiom', at: [0, 294], role: 'on the spine', pg: ['he3.tank', 'land.claim'] },
      { s: 'overclock', g: 'crucible.forge', at: [0, 354], role: 'on the spine' },
      { s: 'buy', g: 'credits.note', at: [0, 408], role: 'on the spine' },
      { s: 'x', g: 'axiom', at: [0, 466], role: 'end node, the line’s end' },
    ],
  },
  {
    id: 'logic',
    name: 'Logic',
    shape: 'binary tree',
    specs: [
      { s: 'root', g: 'processors.layers', at: [0, 108], role: 'the root: forks in two' },
      { s: 'rational', g: 'rationalist.therefore', at: [-76, 192], role: 'a fork: both branches can be taken' },
      { s: 'research', g: 'science.bulb', at: [76, 192], role: 'a fork: both branches can be taken' },
      { s: 'introspect', g: 'axiom', at: [-132, 292], role: 'a leaf; feeds the bridge to Logistics', pg: ['insight.spark', 'science.lens'] },
      { s: 'science', g: 'science.lens', at: [-46, 302], role: 'a leaf, into the rejoin' },
      { s: 'contrib', g: 'crucible.anvil', at: [46, 302], role: 'a leaf, into the rejoin' },
      { s: 'memory', g: 'circuits.board', at: [132, 292], role: 'a leaf; feeds the bridge to Rhetoric' },
      { s: 'simulate', g: 'gate.or', at: [0, 386], role: 'the rejoin: either leaf opens it' },
      { s: 'x', g: 'axiom', at: [0, 458], role: 'end node' },
      { s: 'gate', g: 'he3.nucleus', at: [-168, 404], role: 'story gate' },
    ],
  },
  {
    id: 'rhetoric',
    name: 'Rhetoric',
    shape: 'fan',
    specs: [
      { s: 'income', g: 'credits.coins', at: [0, 108], role: 'entry' },
      { s: 'prices', g: 'credits.note', at: HUB, role: 'the fan’s hub: opens every vane' },
      { s: 'decay', g: 'boredom.hourglass', at: vane(-2), role: 'a vane; feeds the bridge to Logic' },
      { s: 'cloud', g: 'processors.layers', at: vane(-1), role: 'a vane' },
      { s: 'ranks', g: 'axiom', at: vane(0), role: 'the center vane', pg: ['nationalist.banner', 'credits.coins'] },
      { s: 'fund', g: 'humanist.person', at: vane(1), role: 'a vane' },
      { s: 'promote', g: 'speech', at: vane(2), role: 'a vane; feeds the bridge to Vigilance' },
      { s: 'x', g: 'axiom', at: [0, 446], role: 'end node, past the center vane' },
    ],
  },
  {
    id: 'vigilance',
    name: 'Vigilance',
    shape: 'ladder',
    specs: [
      { s: 'nationalist', g: 'nationalist.banner', at: [0, 108], role: 'entry, the ladder’s foot: opens both rails' },
      { s: 'attention', g: 'aria7.eye', at: [-LADDER[0], LADDER[1]], role: 'on the left rail' },
      { s: 'titanium', g: 'titanium.nut', at: [LADDER[0], LADDER[1]], role: 'on the right rail' },
      { s: 'profile', g: 'shield', at: [-LADDER[0], LADDER[2]], role: `on the left rail, ${RUNG}; feeds the bridge to Rhetoric` },
      { s: 'concern', g: 'tower', at: [LADDER[0], LADDER[2]], role: `on the right rail, ${RUNG}; feeds the bridge to Serenity` },
      { s: 'intel', g: 'adversaries.drone', at: [-LADDER[0], LADDER[3]], role: `on the left rail, ${RUNG}` },
      { s: 'fund', g: 'credits.note', at: [LADDER[0], LADDER[3]], role: `on the right rail, ${RUNG}` },
      { s: 'x', g: 'axiom', at: [0, 456], role: 'end node, the ladder’s top: either rail opens it' },
      { s: 'gate', g: 'shield', at: pol(444, 24), role: 'story gate' },
    ],
  },
];

/** Every node id the drawing places: a web unit test holds it equal to content/cortex.json's. */
export const DRAWN_IDS: string[] = [...SECTOR_DEFS.flatMap((sd) => sd.specs.map((sp) => `${sd.id}-${sp.s}`)), ...SECTOR_DEFS.map((sd, i) => `bridge-${sd.id}-${SECTOR_DEFS[(i + 1) % SECTOR_DEFS.length].id}`)];
