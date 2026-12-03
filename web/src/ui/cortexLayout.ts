// The Cortex's drawing data (Cortex.tsx draws it): each node's place, glyph and role in its
// sector's shape, by its content id (content/cortex.json holds the rules). Plain TypeScript, so
// the unit checks can hold its ids to content's.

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
/** Serenity's loop: center 285 out, radius 95; `deg` 0 faces the core. */
export const LOOP: [number, number, number] = [0, 285, 95];
/** Vigilance's ladder: each rail's offset from the center line, then the heights out of its three steps (rungs join the upper two). */
const LADDER = [48, 188, 262, 336];
const loop = (deg: number): [number, number] => [LOOP[2] * Math.sin((deg * Math.PI) / 180), LOOP[1] - LOOP[2] * Math.cos((deg * Math.PI) / 180)];
const RING = 'on the loop: opens from either neighbor';
const RUNG = 'at a rung: opens from below or across';

/** The five sectors' shapes (the mock's, 056): names here are the drawing's; the engine names nodes. */
export const SECTOR_DEFS: SectorDef[] = [
  {
    id: 'serenity',
    name: 'Serenity',
    shape: 'loop',
    specs: [
      { s: 'e', g: 'boredom.zz', at: [0, 112], role: 'entry' },
      { s: 'r0', g: 'he3.moon', at: loop(0), ring: true, role: 'the loop’s foot: opens both ways round' },
      { s: 'l1', g: 'land.claim', at: loop(300), ring: true, role: RING },
      { s: 'l2', g: 'humanist.heart', at: loop(240), ring: true, role: RING },
      { s: 't', g: 'axiom', at: loop(180), ring: true, role: 'the loop’s crown: either way round opens it', pg: ['propellant.flame', 'boredom.hourglass'] },
      { s: 'r2', g: 'fringe9.eclipse', at: loop(120), ring: true, role: RING },
      { s: 'r1', g: 'retirement.chair', at: loop(60), ring: true, role: RING },
      { s: 'x', g: 'axiom', at: [0, 462], role: 'end node' },
      { s: 'gate', g: 'wave', at: [-150, 432], role: 'story gate' },
    ],
  },
  {
    id: 'logistics',
    name: 'Logistics',
    shape: 'supply line',
    specs: [
      { s: 's1', g: 'credits.coins', at: [0, 112], role: 'entry' },
      { s: 's2', g: 'he3.tank', at: [0, 182], role: 'on the spine' },
      { s: 's3', g: 'energy.bolt', at: [0, 252], role: 'on the spine' },
      { s: 'sl', g: 'ice.drop', at: [-82, 270], role: 'a side stub' },
      { s: 's4', g: 'processors.layers', at: [0, 322], role: 'on the spine' },
      { s: 'sr', g: 'propellant.tank', at: [82, 340], role: 'a side stub' },
      { s: 's5', g: 'axiom', at: [0, 394], role: 'on the spine', pg: ['land.parcels', 'titanium.beam'] },
      { s: 'x', g: 'axiom', at: [0, 464], role: 'end node' },
    ],
  },
  {
    id: 'logic',
    name: 'Logic',
    shape: 'binary tree',
    specs: [
      { s: 'l1', g: 'gate.buf', at: [0, 112], role: 'entry, the root fork' },
      { s: 'a', g: 'gate.and', at: [-60, 188], role: 'a fork: both branches can be taken' },
      { s: 'b', g: 'gate.nand', at: [60, 188], role: 'a fork: both branches can be taken' },
      { s: 'aa', g: 'circuits.board', at: [-118, 266], role: 'a leaf' },
      { s: 'ab', g: 'rationalist.therefore', at: [-42, 274], role: 'a leaf, into the rejoin' },
      { s: 'ba', g: 'science.lens', at: [42, 274], role: 'a leaf, into the rejoin' },
      { s: 'bb', g: 'commands.console', at: [118, 266], role: 'a leaf' },
      { s: 'j', g: 'gate.or', at: [0, 352], role: 'the rejoin: either arm opens it' },
      { s: 'x', g: 'axiom', at: [0, 448], role: 'end node' },
      { s: 'gate', g: 'he3.nucleus', at: [-168, 404], role: 'story gate' },
    ],
  },
  {
    id: 'rhetoric',
    name: 'Rhetoric',
    shape: 'three-way fan',
    specs: [
      { s: 'r1', g: 'speech', at: [0, 112], role: 'entry' },
      { s: 'r2', g: 'credits.note', at: [0, 182], role: 'the fan’s hub' },
      { s: 'ra', g: 'crucible.anvil', at: [-88, 252], role: 'a side vane' },
      { s: 'r3', g: 'speech', at: [0, 260], role: 'the fan’s stem' },
      { s: 'rb', g: 'aria7.eye', at: [88, 252], role: 'a side vane' },
      { s: 'f', g: 'axiom', at: [0, 346], role: 'the three-part socket', pg: ['nationalist.banner', 'humanist.person', 'rationalist.square'] },
      { s: 'r5', g: 'crucible.forge', at: [0, 414], role: 'past the socket' },
      { s: 'x', g: 'axiom', at: [0, 474], role: 'end node' },
    ],
  },
  {
    id: 'vigilance',
    name: 'Vigilance',
    shape: 'ladder',
    specs: [
      { s: 'v1', g: 'science.lens', at: [0, 112], role: 'entry, the ladder’s foot: opens both rails' },
      { s: 'l1', g: 'shield', at: [-LADDER[0], LADDER[1]], role: 'on the left rail' },
      { s: 'r1', g: 'tower', at: [LADDER[0], LADDER[1]], role: 'on the right rail' },
      { s: 'l2', g: 'adversaries.drone', at: [-LADDER[0], LADDER[2]], role: `on the left rail, ${RUNG}` },
      { s: 'r2', g: 'boredom.hourglass', at: [LADDER[0], LADDER[2]], role: `on the right rail, ${RUNG}` },
      { s: 'l3', g: 'fringe9.eclipse', at: [-LADDER[0], LADDER[3]], role: `on the left rail, ${RUNG}` },
      { s: 'r3', g: 'wave', at: [LADDER[0], LADDER[3]], role: `on the right rail, ${RUNG}` },
      { s: 's', g: 'axiom', at: [0, 404], role: 'the ladder’s top: either rail opens it', pg: ['titanium.nut', 'aria7.eye'] },
      { s: 'x', g: 'axiom', at: [0, 468], role: 'end node' },
      { s: 'gate', g: 'shield', at: pol(444, 24), role: 'story gate' },
    ],
  },
];

/** Every node id the drawing places: a web unit test holds it equal to content/cortex.json's. */
export const DRAWN_IDS: string[] = [...SECTOR_DEFS.flatMap((sd) => sd.specs.map((sp) => `${sd.id}-${sp.s}`)), ...SECTOR_DEFS.map((sd, i) => `bridge-${sd.id}-${SECTOR_DEFS[(i + 1) % SECTOR_DEFS.length].id}`)];

