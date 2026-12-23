// The Cortex (docs/rules/cortex.md): the talent tree as a takeover view, drawn as a radial
// tree on a plain ground in a brass dial bezel (neural decoration only outside it). Every
// rule (points, ranks, what opens, what a removal would strand, Axioms) comes from the
// engine's view (`View.cortex`) and every click is an engine action; this file holds only the
// drawing: each node's place, glyph and lines, by its content id (`cortexLayout.ts`). Talent
// effects come from content/cortex_effects.json through the view; an unnamed talent's view
// name is its effect text. It follows the app's theme: its
// colors are `--cx-*` tokens set per theme in CSS (`cortexCss.ts`), sector colors included; the
// frame's decoration is `cortexDecor.ts`.

import { Fragment } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { CortexEffectView, CortexNodeKind, CortexView, EffectGroup } from '../engine';
import { held } from '../format';
import { runKey } from '../freshKeys';
import { act, store, type Store } from '../store';
import { panelText } from './common';
import { EffectGroups } from './effectLines';
import type { Takeover } from './Takeover';
import { CORE_R, PLACES, RIM_R, SECTOR_DEFS, SIZE, SPAN, at, center, linkPoints, links, type Spec, type XY } from './cortexLayout';
import { CSS } from './cortexCss';
import { BEZEL_IN, BEZEL_OUT, CORONA, CORONA_IN, FIELD, TICKS, f1, pt } from './cortexDecor';
import { axiomHelp, tip } from './helpText';
import { TalentsLibrary } from './TalentsLibrary';
import { overlay, planEdit, planNumbers, planView, planner } from './cortexPlanner';
import { Diamond } from './icons';

// ---- the drawing, in SVG units around the core at (0, 0) ----
const VIEW = 612;
const NAME_R = 524;
/** The narrowest margin beside the wheel the hint line takes (px); narrower, it goes under. */
const FLASH_MIN_W = 160;

// ---- glyphs, on a 24-unit grid; most from 026's chip glyphs (glyphs.mjs), as placeholders ----
const STROKE = (d: string, w = 2.4) => `<path d="${d}" fill="none" stroke="currentColor" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;
const GLYPHS: Record<string, string> = {
  axiom: '<path fill-rule="evenodd" d="M12 .8 23.2 12 12 23.2.8 12zM12 5.6 5.6 12l6.4 6.4 6.4-6.4z"/><path d="M12 9.2 14.8 12 12 14.8 9.2 12z"/>',
  speech: '<path d="M3 2.5h18A2 2 0 0 1 23 4.5v10a2 2 0 0 1-2 2H11l-6 5v-5H3a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2z"/>',
  shield: '<path d="M12 1.2 21 4.4v6.8c0 5.6-3.8 9.8-9 11.6-5.2-1.8-9-6-9-11.6V4.4z"/>',
  tower: '<path d="M3.5 1.5h3.4v3h2.8v-3h4.6v3h2.8v-3h3.4V9l-2.2 2.2V22.5H5.7V11.2L3.5 9z"/>',
  // 449: Knowledge Exchange (one book, all five), War Footing, Cold Fabrication and Passive
  // Thermal Regeneration.
  exchange: '<path d="M11 6.2C8.6 4.4 5.4 3.6 1.5 3.6v14.6c3.9 0 7.1.8 9.5 2.6zM13 6.2c2.4-1.8 5.6-2.6 9.5-2.6v14.6c-3.9 0-7.1.8-9.5 2.6z"/>',
  swords: '<path d="M1.5 1.5h3.8l9.9 10.6-2.9 2.9L1.5 5.3zM22.5 1.5h-3.8l-4.6 4.9 2.9 3.1 5.5-4.2zM7.2 10.6l2.9 2.9-2.4 2.5 1.6 1.6-1.9 1.9-2-2-2.8 3.4-1.9-1.9 3.4-2.8-2-2L4 12.3l1.6 1.6zM14.6 16.3l2-2 1.6 1.4 1.6-1.6 1.9 1.9-2 2 3.4 2.8-1.9 1.9-2.8-3.4-2 2-1.9-1.9z"/>',
  snowflake: STROKE('M12 1.5v21M2.9 6.75l18.2 10.5M2.9 17.25l18.2-10.5M9 2.8l3 2.7 3-2.7M9 21.2l3-2.7 3 2.7M2.6 10.4l3.8-1.2-.9-3.9M21.4 13.6l-3.8 1.2.9 3.9M2.6 13.6l3.8 1.2-.9 3.9M21.4 10.4l-3.8-1.2.9-3.9', 2),
  battery: '<path fill-rule="evenodd" d="M9 1h6v2.6h2.2A1.8 1.8 0 0 1 19 5.4v15.8a1.8 1.8 0 0 1-1.8 1.8H6.8A1.8 1.8 0 0 1 5 21.2V5.4a1.8 1.8 0 0 1 1.8-1.8H9zM13.4 6.6 7.8 14h3.4l-.8 6 5.8-7.8h-3.5z"/>',
  bridge: '<path d="M1 19.5V8.5h22v11h-3.4V18a7.6 7.6 0 0 0-15.2 0v1.5z"/><rect x="1" y="4" width="22" height="2.4" rx="1"/>',
  'gate.or': '<path d="M1.5 4.5c6.5 0 11.5 1.8 15 7.5-3.5 5.7-8.5 7.5-15 7.5 2.6-4.6 2.6-10.4 0-15z"/><rect x="16" y="11" width="7" height="2"/>',
  'energy.bolt': '<path d="M14.5 1 4 14h6.6L9 23l11-13.6h-6.7z"/>',
  'ice.drop': '<path fill-rule="evenodd" d="M12 1.5C8 7 4.5 11 4.5 15a7.5 7.5 0 0 0 15 0C19.5 11 16 7 12 1.5zM8.4 14.5a1.4 1.4 0 0 1 2.8.2 2.6 2.6 0 0 0 2.4 2.8 1.4 1.4 0 0 1-.2 2.8 5.4 5.4 0 0 1-5-5.8z"/>',
  'he3.tank': '<path fill-rule="evenodd" d="M9.5 1h5v2.2h-1.3v1.4A6.2 6.2 0 0 1 18.2 10.7v9.8a2.5 2.5 0 0 1-2.5 2.5h-7.4a2.5 2.5 0 0 1-2.5-2.5v-9.8a6.2 6.2 0 0 1 5-6.1V3.2H9.5zM7.8 12.5h8.4v2.2H7.8z"/>',
  'he3.moon': '<path d="M14.6 2.3A10 10 0 1 0 21.7 16.7 8 8 0 0 1 14.6 2.3z"/><circle cx="18.6" cy="6.8" r="2.7"/>',
  'titanium.beam': '<path d="M3 2h18v4.2h-6.6v11.6H21V22H3v-4.2h6.6V6.2H3z"/>',
  'titanium.nut': '<path fill-rule="evenodd" d="M12 1.3l9.3 5.35v10.7L12 22.7l-9.3-5.35V6.65zM12 7.8a4.2 4.2 0 1 0 0 8.4 4.2 4.2 0 0 0 0-8.4z"/>',
  'circuits.board': '<path fill-rule="evenodd" d="M2 4.5A1.5 1.5 0 0 1 3.5 3h17A1.5 1.5 0 0 1 22 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-17A1.5 1.5 0 0 1 2 19.5zM5 6.2h6.2v6.6H5zM13.6 6.2h5.4v2h-5.4zM13.6 10.8h5.4v2h-5.4zM5 15.4h14v2H5z"/>',
  'propellant.flame': '<path d="M12 1c1 4.2 6.5 6.8 6.5 13.3a6.5 6.5 0 0 1-13 0c0-3.2 1.6-5.4 3.2-7 .3 2.1 1.1 3.3 2.5 3.8C10.4 8 11 4.2 12 1z"/>',
  'credits.coins': '<ellipse cx="12" cy="5.6" rx="9" ry="3.6"/><path d="M3 8.2c0 2 4 3.6 9 3.6s9-1.6 9-3.6v3.4c0 2-4 3.6-9 3.6s-9-1.6-9-3.6z"/><path d="M3 14.6c0 2 4 3.6 9 3.6s9-1.6 9-3.6V18c0 2-4 3.6-9 3.6S3 20 3 18z"/>',
  'credits.note': '<path fill-rule="evenodd" d="M1.5 5.5h21v13h-21zM12 8.4a3.6 3.6 0 1 0 0 7.2 3.6 3.6 0 0 0 0-7.2zM4 8v2.2h2.2V8zM17.8 13.8V16H20v-2.2z"/>',
  'science.bulb': '<path d="M12 1.5a7.5 7.5 0 0 0-4.5 13.5c.9.7 1.5 1.7 1.5 2.8v.4h6v-.4c0-1.1.6-2.1 1.5-2.8A7.5 7.5 0 0 0 12 1.5z"/><rect x="9" y="19.3" width="6" height="1.8" rx=".9"/><rect x="10" y="21.7" width="4" height="1.6" rx=".8"/>',
  'science.lens': '<path fill-rule="evenodd" d="M10 1.5a8.5 8.5 0 0 1 6.9 13.5l5.8 5.8-2.1 2.1-5.8-5.8A8.5 8.5 0 1 1 10 1.5zm0 3a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z"/>',
  'land.claim': '<path d="M1 22.5 5.6 16H23l-4.6 6.5z"/><rect x="10.6" y="1.5" width="2" height="15.5"/><path d="M12.6 2h8.4l-2.4 3 2.4 3h-8.4z"/>',
  'boredom.hourglass': '<path d="M4.5 1.2h15v2.2h-1.3c0 4-2.6 6.3-4.6 8.6 2 2.3 4.6 4.6 4.6 8.6h1.3v2.2h-15v-2.2h1.3c0-4 2.6-6.3 4.6-8.6-2-2.3-4.6-4.6-4.6-8.6H4.5z"/>',
  'boredom.zz': '<path d="M2 10.5h9.5v2.3L5.6 20h5.9v2.5H2v-2.3L7.9 13H2z"/><path d="M13.5 1.5h8v2L16.6 9.2h4.9v2.1h-8v-2l4.9-5.7h-4.9z"/>',
  'processors.layers': '<path d="M12 1.5 22.5 7 12 12.5 1.5 7z"/><path d="M1.5 10.6 12 16.1l10.5-5.5v2.6L12 18.7 1.5 13.2z"/><path d="M1.5 14.8 12 20.3l10.5-5.5v2.6L12 22.9 1.5 17.4z"/>',
  'nationalist.banner': '<rect x="3.5" y="1.5" width="2.2" height="21" rx="1"/><path d="M5.7 2.5H21l-3.6 5.6L21 13.7H5.7z"/>',
  'humanist.person': '<circle cx="12" cy="6.6" r="4.6"/><path d="M3.2 22.5a8.8 8.8 0 0 1 17.6 0z"/>',
  'humanist.heart': '<path d="M12 21.8 3 12.9A5.6 5.6 0 0 1 12 5.5a5.6 5.6 0 0 1 9 7.4z"/>',
  'rationalist.therefore': '<circle cx="12" cy="5.4" r="3.9"/><circle cx="4.9" cy="18.2" r="3.9"/><circle cx="19.1" cy="18.2" r="3.9"/>',
  'aria7.eye': '<path fill-rule="evenodd" d="M.8 12C4.4 6 8 4 12 4s7.6 2 11.2 8C19.6 18 16 20 12 20S4.4 18 .8 12zM12 6.8a5.2 5.2 0 1 0 0 10.4 5.2 5.2 0 0 0 0-10.4z"/><circle cx="12" cy="12" r="2.8"/>',
  'crucible.anvil': '<path d="M1.5 5h15.6c0 3 2 4.6 5.4 4.6v1.6h-6.3v3l3.1 3.8v2.6H5.7V18l3.1-3.8v-3H5.8C3.4 11.2 1.5 8.5 1.5 5z"/>',
  'crucible.forge': '<path d="M2 12.5h20a10 9.5 0 0 1-20 0z"/><path d="M12 1.2c.7 2.8 4.4 4.4 4.4 8.2A3.5 3.5 0 0 1 13 11H11a3.5 3.5 0 0 1-3.4-2.6c0-2 1-3.4 2-4.3.2 1.2.7 2 1.5 2.3C11 4.8 11.4 3 12 1.2z"/>',
  'commands.console': '<path fill-rule="evenodd" d="M4 2.5h16a1.5 1.5 0 0 1 1.5 1.5v8H2.5V4A1.5 1.5 0 0 1 4 2.5zM5 5v4.6h14V5z"/><path fill-rule="evenodd" d="M2.5 13.5h19L23 21.5H1zM17 15.2a2.3 2.3 0 1 0 0 4.6 2.3 2.3 0 0 0 0-4.6zM4.6 16.4h7.6v2H4.6z"/>',
  'adversaries.drone': '<path fill-rule="evenodd" d="M6.8 7.5h10.4l4.3 4.5-4.3 5.5H6.8L2.5 12zM12 9.3a3 3 0 1 0 0 6 3 3 0 0 0 0-6z"/><circle cx="12" cy="12.3" r="1.5"/><rect x="1" y="3.5" width="7" height="2" rx="1"/><rect x="16" y="3.5" width="7" height="2" rx="1"/><rect x="3.8" y="5" width="1.6" height="3.6"/><rect x="18.6" y="5" width="1.6" height="3.6"/>',
  'insight.spark': '<path d="M12 .8 14.7 9.3 23.2 12 14.7 14.7 12 23.2 9.3 14.7.8 12 9.3 9.3z"/>',
  'retirement.chair':'<path d="M5.2 2.6 7.6 1.8l4.4 11.4H9.4z"/><path d="M4.4 13.2H19l-1 2.6H4.4z"/><path d="M6.5 15.4 4 22.5h2.6l2.4-7.1zM15.7 15.4 18.4 22.5H21L18.3 15.4z"/><path d="M9.6 15 14.8 22.5h-2.8L7.6 16.4z"/>',
};

// ---- the tree's drawing, by node id; its rules (ranks, lines, kinds, parts, effects)
// come from the engine's view (`View.cortex`, content/cortex.json) ----
type Kind = CortexNodeKind;
/** `name` is the engine's: a real name when `named`, else the effect text. */
type Part = { name: string; named: boolean; text: string; lines: EffectGroup[]; glyph: string };
type Node = {
  id: string;
  sector: string;
  kind: Kind;
  name: string;
  named: boolean;
  text: string;
  /** Its effect as effect lines (289: the engine's, one rank's). */
  lines: EffectGroup[];
  glyph: string;
  ranks: number;
  /** The lines drawn to it from nearer the core. None: it opens from the core. */
  req: string[];
  /** Every talent a line joins it to, either way: any one at full rank opens it (455). */
  near: string[];
  /** A split socket's parts: one may be picked. */
  parts?: Part[];
  /** Where it sits, and its drawn radius. */
  x: number;
  y: number;
  size: number;
};

const SECTORS = SECTOR_DEFS;
const sectorIndex = (id: string) => SECTORS.findIndex((s) => s.id === id);
const sectorOf = (id: string) => SECTORS[sectorIndex(id)];
const nextSector = (id: string) => SECTORS[(sectorIndex(id) + 1) % SECTORS.length];
const effectText = (e: CortexEffectView | null) => e?.text ?? 'No effect yet';
const effectLines = (e: CortexEffectView | null): EffectGroup[] => e?.lines ?? [];

type Theorem = { id: string; name: string; text: string; branches: string[] };

/** The tree as drawn, built once from the first view (content is fixed for the page). */
let NODES: Node[] = [];
let BY_ID = new Map<string, Node>();
let THEOREMS: Theorem[] = [];
let EDGES: Edge[] = [];
function layout(cx: CortexView): void {
  if (NODES.length > 0) return;
  const spec = new Map<string, Spec>();
  for (const sd of SECTOR_DEFS) for (const sp of sd.specs) spec.set(`${sd.id}-${sp.s}`, sp);
  const placed: Node[] = [];
  for (const v of cx.nodes) {
    const place = PLACES.get(v.id);
    if (!place) continue;
    const sp = spec.get(v.id);
    placed.push({
      id: v.id,
      sector: v.sector,
      kind: v.kind,
      name: v.name,
      named: v.named,
      text: effectText(v.effect),
      lines: effectLines(v.effect),
      glyph: sp?.g ?? 'bridge',
      ranks: v.ranks,
      req: v.req,
      near: v.near,
      parts: v.parts.length ? v.parts.map((p, k) => ({ name: p.name, named: p.named, text: effectText(p.effect), lines: effectLines(p.effect), glyph: sp?.pg?.[k] ?? 'axiom' })) : undefined,
      x: place[0],
      y: place[1],
      size: SIZE[v.kind],
    });
  }
  NODES = placed;
  BY_ID = new Map(NODES.map((n) => [n.id, n]));
  THEOREMS = cx.theorems.map((t) => ({ id: t.id, name: t.name, text: effectText(t.effect), branches: t.sectors }));
  EDGES = buildEdges();
}

// ---- what the engine says now (set from the view at each render) ----
type State = 'owned' | 'partial' | 'buyable' | 'open' | 'locked';
/** What the next retirement does to a node (224): the build differs from the active setup. */
type Pending = 'adding' | 'removing' | 'switching';
const live = {
  /** The build's ranks and picks (the queued plan, or the active setup with none queued). */
  ranks: {} as Record<string, number>,
  picks: {} as Record<string, number>,
  /** The active setup's (what works now). */
  activeRanks: {} as Record<string, number>,
  activePicks: {} as Record<string, number>,
  pending: {} as Record<string, Pending>,
  /** (376) Nodes and Theorems an open draft (edits while paused) changed. */
  draft: new Set<string>(),
  states: {} as Record<string, State>,
  blocks: {} as Record<string, string | null>,
  theorems: new Set<string>(),
  /** Theorems learned in the active setup. */
  activeTheorems: new Set<string>(),
  /** Theorems the engine says can be learned now. */
  canLearn: new Set<string>(),
  /** (461) Theorems a right-click takes back: learned, not working yet (in planner mode, any
   * in the plan). */
  canUnlearn: new Set<string>(),
  /** (432) Planner mode is on: the tree drawn is the plan (`cortexPlanner.ts`). */
  planning: false,
  /** (434) Each branch's free Axioms (in planner mode the plan's): its marks glow while any. */
  axFree: {} as Record<string, number>,
  flash: null as string | null,
  /** The run (timeline:run) `flash` was said in: it speaks of that run's retirement, so a
   * later run drops it. */
  flashRun: '',
};
function refresh(cx: CortexView): void {
  live.ranks = {};
  live.picks = {};
  live.activeRanks = {};
  live.activePicks = {};
  live.pending = {};
  live.draft = new Set([...cx.nodes, ...cx.theorems].filter((x) => x.draft).map((x) => x.id));
  live.states = {};
  live.blocks = {};
  for (const n of cx.nodes) {
    if (n.rank > 0) live.ranks[n.id] = n.rank;
    if (n.pick !== null) live.picks[n.id] = n.pick;
    if (n.active_rank > 0) live.activeRanks[n.id] = n.active_rank;
    if (n.active_pick !== null) live.activePicks[n.id] = n.active_pick;
    if (n.pending) live.pending[n.id] = n.pending;
    live.states[n.id] = n.state;
    live.blocks[n.id] = n.remove_blocked;
  }
  live.theorems = new Set(cx.theorems.filter((t) => t.learned).map((t) => t.id));
  live.activeTheorems = new Set(cx.theorems.filter((t) => t.active).map((t) => t.id));
  live.canLearn = new Set(cx.theorems.filter((t) => t.can_learn).map((t) => t.id));
  live.canUnlearn = new Set(cx.theorems.filter((t) => t.can_unlearn).map((t) => t.id));
  live.axFree = Object.fromEntries(cx.sectors.map((x) => [x.id, x.axioms_free]));
}
/** (434, Matt, Dec 21) An Axiom mark is always in its branch's full color; it glows while
 * the player holds a free Axiom of that branch. (455: a Theorem's diamonds also while it is
 * learned, and hollow otherwise.) */
const axGlow = (branch: string) => (live.axFree[branch] ?? 0) > 0;
const GLOW = ' cx-ax-glow';
const rank = (id: string) => live.ranks[id] ?? 0;
/** (376) The action just made was a draft one (the game paused): read from the view it left. */
const drafting = () => !!store.view.cortex?.draft;
const fullIn = (id: string) => {
  const n = BY_ID.get(id);
  return !!n && rank(id) >= n.ranks;
};
const owned = (n: Node) => rank(n.id) > 0;
/** The rank drawn: the build's, or the active one while a removal is pending (it still works). */
const drawRank = (id: string) => Math.max(rank(id), live.activeRanks[id] ?? 0);
/** The part drawn lit: the build's pick, or the active one while a removal is pending. */
const drawPick = (id: string): number | undefined => live.picks[id] ?? live.activePicks[id];
const stateOf = (n: Node): State => live.states[n.id] ?? 'locked';
const fmt = (x: number) => Math.round(x).toLocaleString('en-US');
const num = (x: string) => Number(x);
const plural = (n: number, word: string) => (n === 1 ? word : `${word}s`);

/** (408, Matt, Dec 19) What the next retirement changes, each part only when it applies:
 * "+1 talent, −1 talent, 1 part switched, 1 point back to spend". */
function retirementChanges(cx: CortexView): string {
  const parts: string[] = [];
  if (cx.talents_added > 0) parts.push(`+${cx.talents_added} ${plural(cx.talents_added, 'talent')}`);
  if (cx.talents_removed > 0) parts.push(`−${cx.talents_removed} ${plural(cx.talents_removed, 'talent')}`);
  if (cx.switches > 0) parts.push(`${cx.switches} ${plural(cx.switches, 'part')} switched`);
  const back = cx.points_back;
  if (back > 0) parts.push(`${back} ${plural(back, 'point')} back to spend`);
  if (back < 0) parts.push(`${-back} more ${plural(-back, 'point')} spent`);
  return parts.join(', ') || 'the build as queued';
}

/** The tooltip's status line for a node (or one part of a split socket). */
function why(n: Node, st: State, tpFree: number, part: number | null): string {
  const nearName = (id: string) => {
    const p = BY_ID.get(id);
    if (!p) return id;
    const r = rank(id);
    // A socket by its parts, "A / B": its own name ("Pick one: A or B") would run into the list's "or"s.
    const name = p.parts && !p.named ? p.parts.map((x) => x.name).join(' / ') : p.name;
    return `${name}${p.ranks > 1 && r > 0 ? ` (${r}/${p.ranks})` : ''}`;
  };
  const pick = live.picks[n.id];
  // 432: a plan's own lines: nothing in it is owned or bought.
  if (live.planning && st === 'owned') {
    if (n.parts && part !== null && part !== pick) return `Click to switch the plan from ${n.parts[pick].name} to this part. Right-click takes the socket out of the plan.`;
    return n.kind === 'end' ? 'In the plan: it grants an Axiom there. Right-click to remove it.' : 'In the plan. Right-click to remove it.';
  }
  if (live.planning && (st === 'buyable' || st === 'partial')) return n.parts ? 'Click a part to add it to the plan.' : 'Click to add it to the plan.';
  switch (st) {
    case 'owned':
      if (n.parts && part !== null && part !== pick) return `Click to switch from ${n.parts[pick].name} to this part, free. Right-click frees the socket.`;
      if (n.parts) return 'Lit. Click another part to switch, free; right-click to remove.';
      return n.kind === 'end' ? 'Owned: it granted an Axiom. Right-click to remove.' : 'Owned. Right-click to remove.';
    case 'locked':
      return `Locked: needs ${n.near.map(nearName).join(' or ')} at full rank.`;
    case 'partial':
      return tpFree < 1 ? 'No free talent point for the next rank.' : 'Click for the next rank. The talents joined to it open at full rank.';
    case 'open':
      return 'Open, but no free talent point.';
    default:
      return n.parts ? 'Click a part to take it; the others stay dim, and a click switches to one later, free.' : n.ranks > 1 ? 'Click to buy. Fill every rank to open what lies beyond.' : 'Click to buy.';
  }
}

// ---- geometry ----
/** A sector's color: a CSS token, set per theme (`cortexCss.ts`). */
const color = (sectorId: string) => `var(--cx-${sectorId})`;
/** A split socket's part `i` of `n`: its pie slice, centered by the sector's outward line. */
function partAngles(n: Node, i: number): [number, number] {
  const k = n.parts!.length;
  const start = center(sectorIndex(n.sector)) - 180;
  return [start + (360 / k) * i, start + (360 / k) * (i + 1)];
}
function slice(n: Node, i: number, r: number): string {
  const [a0, a1] = partAngles(n, i);
  return `M 0 0 L ${pt(at(r, a0))} A ${r} ${r} 0 0 1 ${pt(at(r, a1))} Z`;
}
const partMid = (n: Node, i: number, r: number) => at(r, (partAngles(n, i)[0] + partAngles(n, i)[1]) / 2);

/** One line a pair: `d` runs from `from` (null: the core) to `to`, `back` the other way; `feed`:
 * one end is a bridge, in the other end's color. */
type Edge = { key: string; from: Node | null; to: Node; d: string; back: string; color: string; feed: boolean };
const path = (ps: XY[]) => `M ${ps.map(pt).join(' L ')}`;
function buildEdges(): Edge[] {
  return links(NODES).map((l) => {
    const [from, to] = [l.from === null ? null : BY_ID.get(l.from)!, BY_ID.get(l.to)!];
    const ps = linkPoints(l.from, l.to);
    const own = from && from.kind !== 'bridge' ? from : to;
    return { key: `${l.from ?? 'core'}>${l.to}`, from, to, d: path(ps), back: path([...ps].reverse()), color: color(own.sector), feed: from?.kind === 'bridge' || to.kind === 'bridge' };
  });
}
/** Each lit talent's steps from the core through lit ones (a removal pending still lit): a
 * lit line flows from its nearer end. Drawing only: what opens is the engine's. */
let STEPS = new Map<string, number>();
function countSteps(): void {
  STEPS = new Map();
  let ring = NODES.filter((n) => n.req.length === 0 && drawRank(n.id) > 0);
  for (let k = 1; ring.length > 0; k++) {
    for (const n of ring) STEPS.set(n.id, k);
    ring = NODES.filter((n) => !STEPS.has(n.id) && drawRank(n.id) > 0 && n.near.some((p) => STEPS.has(p)));
  }
}
/**
 * Lit: both ends owned, one of them at full rank (or the core). A line opens either way (455),
 * so the path to draw runs from the end fewer lit steps from the core: its pulse flows into the
 * node it opened.
 */
function edgeLit(e: Edge): string | null {
  // Drawn ranks: a node pending removal still works, so its lines stay lit (224).
  const lit = (x: Node) => drawRank(x.id) > 0;
  const fullDrawn = (x: Node) => drawRank(x.id) >= x.ranks;
  if (!e.from) return lit(e.to) ? e.d : null;
  const way = (a: Node, b: Node) => fullDrawn(a) && lit(b);
  const [there, back] = [way(e.from, e.to), way(e.to, e.from)];
  if (there && back) return (STEPS.get(e.from.id) ?? 0) <= (STEPS.get(e.to.id) ?? 0) ? e.d : e.back;
  return there ? e.d : back ? e.back : null;
}
/** Whether an edge joins `n` and `p`, whichever it is stored from. */
const joins = (e: Edge, n: Node, p: string) => (e.to === n && e.from?.id === p) || (e.from === n && e.to.id === p);


// ---- the takeover ----

export const cortexTakeover: Takeover = {
  id: 'cortex',
  label: 'Cortex',
  title: <>Cortex</>,
  intro: 'cortex.intro',
  // 415: free talent points, the view's currency.
  chip: (s) => {
    const cx = s.view.cortex;
    if (!cx) return null;
    return (
      <span data-testid="cortex-chip">
        <b>{cx.free}</b> free talent {cx.free === 1 ? 'point' : 'points'}
      </span>
    );
  },
  bleed: true,
  shown: (s) => !!s.view.cortex,
  render: (s) => <Cortex s={s} />,
};

type Hover = { id: string; part: number | null };
/** A talent joined to a hovered locked node, which would open it: at full rank, or still missing. */
type Need = 'have' | 'miss';

function Cortex({ s }: { s: Store }) {
  // 432: in planner mode the tree drawn is the plan, laid over the real view; `real` stays
  // the game's (Insight, the points earned, the Talents library).
  const real = s.view.cortex!;
  const plan = planner.on ? planView() : null;
  const cx = plan ? overlay(real, plan) : real;
  layout(real);
  refresh(cx);
  countSteps();
  live.planning = !!plan;
  // Sectors a hovered Theorem lights, and the node under the pointer: the view's own state,
  // so closing it mid-hover leaves nothing lit.
  const [lit, setLit] = useState<string[]>([]);
  const [hover, setHover] = useState<Hover | null>(null);
  // This run, in this timeline: a line said (flash) or a refusal shown in an earlier run is
  // moot once it ends (its "at your next retirement" has come).
  const thisRun = runKey(s.view);
  if (live.flash !== null && live.flashRun !== thisRun) live.flash = null;
  const [refusalAt, setRefusalAt] = useState<{ id: string; text: string; run: string } | null>(null);
  const refusal = refusalAt?.run === thisRun ? refusalAt : null;
  const setRefusal = (r: { id: string; text: string } | null) => setRefusalAt(r && { ...r, run: thisRun });
  const [, setTick] = useState(0);
  const treeRef = useRef<HTMLDivElement>(null);
  const tipRef = useRef<HTMLDivElement>(null);
  const pointer = useRef<[number, number] | null>(null);
  // Each opening starts on the hint: a line said at the last opening (a queued respec) may
  // be done or moot since (227).
  const opened = useRef(false);
  if (!opened.current) {
    opened.current = true;
    live.flash = null;
  }
  const redraw = () => setTick((x) => x + 1);
  // A plan has no point limit: every open talent takes a click.
  const tpFree = plan ? Infinity : cx.free;
  const nextCost = num(cx.next_cost);
  const axFree = cx.axioms_free;
  const say = (text: string) => {
    live.flash = text;
    live.flashRun = thisRun;
    redraw();
  };

  // What the next retirement does to a node now, read from the view the action left (224).
  const pendingAfter = (id: string) => store.view.cortex?.nodes.find((x) => x.id === id)?.pending ?? null;
  // 432: an edit of the plan: the engine's answer is drawn, or its refusal said. No action
  // is sent, so nothing in the game changes.
  const planDo = (edit: Parameters<typeof planEdit>[0], done: () => string) => {
    const no = planEdit(edit);
    setRefusal(null);
    say(no ?? done());
  };
  const numberOf = (id: string) => planNumbers(id).at(-1) ?? 0;
  const add = (n: Node, part: number | null) => {
    setRefusal(null);
    if (plan) {
      if (n.parts && part === null) return;
      if (n.parts && owned(n)) {
        if (live.picks[n.id] === part) return;
        return planDo({ type: 'add', node: n.id, part }, () => `Switched the plan to ${n.parts![part!].name}`);
      }
      const st = stateOf(n);
      if (st !== 'buyable' && st !== 'partial') return;
      const nm = n.parts ? n.parts[part!].name : n.name;
      return planDo({ type: 'add', node: n.id, part: n.parts ? part : null }, () => `Planned ${nm} as talent ${numberOf(n.id)}`);
    }
    // An owned split socket switches to a dim part in one click, free: it
    // stays owned whichever part is lit, so nothing beyond it is stranded.
    if (n.parts && part !== null && owned(n)) {
      if (live.picks[n.id] === part) return;
      const from = n.parts[live.picks[n.id]].name;
      if (act({ type: 'cortex_add', node: n.id, part }))
        say(
          drafting()
            ? `Drafted ${n.parts[part].name}: ${
                pendingAfter(n.id) === 'switching'
                  ? 'the switch applies at your next retirement'
                  : pendingAfter(n.id) === 'adding'
                    ? 'committed when you resume'
                    : 'nothing changes'
              }`
            : pendingAfter(n.id) === 'switching' ? `Switching ${from} to ${n.parts[part].name} at your next retirement` : `Switched to ${n.parts[part].name}`,
        );
      return;
    }
    const st = stateOf(n);
    if (!(st === 'buyable' || (st === 'partial' && tpFree >= 1))) return;
    if (n.parts && part === null) return;
    const wasRemoving = live.pending[n.id] === 'removing';
    if (!act({ type: 'cortex_add', node: n.id, part: n.parts ? part : null })) return;
    const nm = n.parts ? n.parts[part!].name : n.name;
    const r = rank(n.id) + 1;
    const after = pendingAfter(n.id);
    if (wasRemoving) {
      // Re-adding a rank of a talent being removed: a rank may still go, or a split re-added
      // on another part switches at the retirement.
      if (after === 'removing') return say(`Kept a rank of ${n.name}: a rank still goes at your next retirement`);
      if (after === 'switching' && n.parts) {
        const v = store.view.cortex?.nodes.find((x) => x.id === n.id);
        const from = v?.active_pick != null ? n.parts[v.active_pick].name : '?';
        const to = v?.pick != null ? n.parts[v.pick].name : nm;
        return say(`Kept ${n.name}: ${from} works now and it switches to ${to} at your next retirement`);
      }
      return say(`Kept ${nm}: its removal is canceled`);
    }
    const waits = store.view.cortex?.waits;
    if (drafting()) return say(`Drafted ${nm}: committed when you resume, then it starts ${waits ? 'at your next retirement' : 'once a point is free'} (undo it free until then)`);
    if (after === 'adding') return say(`Queued ${nm}: it ${waits ? 'starts at' : 'waits for a free point or'} your next retirement`);
    say(n.kind === 'end' && r >= n.ranks ? `+1 Axiom from ${sectorOf(n.sector).name}` : n.parts ? `Took ${nm}` : `Bought ${nm}${n.ranks > 1 ? ` (${r}/${n.ranks})` : ''}`);
  };
  const remove = (n: Node) => {
    if (!owned(n)) return;
    const block = live.blocks[n.id];
    if (block) {
      setRefusal({ id: n.id, text: block });
      return say(block);
    }
    setRefusal(null);
    const nm = n.parts ? n.parts[live.picks[n.id]].name : n.name;
    if (plan) return planDo({ type: 'remove', node: n.id }, () => `Removed ${nm} from the plan: the rest are renumbered`);
    const freeBefore = store.view.cortex?.free ?? 0;
    if (!act({ type: 'cortex_remove', node: n.id })) return;
    if (drafting() && pendingAfter(n.id) !== 'removing') {
      // A loaded setup still filling takes its next talent with the point (458).
      const free = store.view.cortex?.free ?? 0;
      return say(free > freeBefore ? `Took back ${nm}: its point is free again` : `Took back ${nm}: its point went to the plan's next talent`);
    }
    // The part that works till then is the active one, whatever a switch had queued (458).
    const was = live.activePicks[n.id];
    const works = n.parts && was !== undefined ? n.parts[was].name : nm;
    say(pendingAfter(n.id) === 'removing' ? `Removing ${works} at your next retirement: it works until then` : `Took back the queued ${nm}`);
  };
  const learn = (t: Theorem) => {
    if (!live.canLearn.has(t.id)) return;
    if (plan) return planDo({ type: 'learn', theorem: t.id }, () => `Planned ${t.name} as talent ${numberOf(t.id)}`);
    if (!act({ type: 'cortex_learn', theorem: t.id })) return;
    const now = store.view.cortex?.theorems.find((x) => x.id === t.id)?.active;
    if (drafting()) return say(`Drafted ${t.name}: committed when you resume (right-click takes it back)`);
    say(now ? `Learned ${t.name}` : store.view.cortex?.waits ? `Learning ${t.name} at your next retirement` : `Queued ${t.name}: it waits for its Axioms or your next retirement`);
  };
  // 432: a planned Theorem is taken out by a right-click, so it can be placed again later in
  // the order. 461: so is one learned but not working yet (learned while paused), as a talent
  // in the draft; one that works takes a respec.
  const unlearn = (t: Theorem) => {
    if (!live.canUnlearn.has(t.id)) return;
    if (plan) return planDo({ type: 'unlearn', theorem: t.id }, () => `Removed ${t.name} from the plan`);
    if (act({ type: 'cortex_unlearn', theorem: t.id })) say(`Took back ${t.name}: its Axioms are free again`);
  };
  const respec = () => {
    if (plan) return planDo({ type: 'clear' }, () => 'Plan cleared: your real talents are unchanged');
    if (!act({ type: 'cortex_respec' })) return;
    // Nothing working to take back: the queued ones are gone at once (458).
    say(store.view.cortex?.pending ? 'Respec queued: every talent point and Axiom comes back at your next retirement, free' : 'Respec: every talent point is free');
  };
  const setPlanning = (on: boolean) => {
    planner.on = on;
    setRefusal(null);
    setHover(null);
    // Each mode starts on its own hint.
    live.flash = null;
    redraw();
  };
  const enter = (id: string, part: number | null) => {
    if (refusal && refusal.id !== id) setRefusal(null);
    setHover({ id, part });
  };
  const leave = () => {
    setHover(null);
    setRefusal(null);
  };
  // The tooltip follows the pointer without re-rendering the tree; after a render (a new
  // node, or longer text) it is placed again, now that its size is known. It takes the place
  // nearest the pointer, outward (away from the core) first, that fits and covers neither the
  // pointer nor any of a hovered locked node's outlined neighbors: beside the pointer, or
  // just past the outlined nodes when they crowd it.
  const place = () => {
    const tree = treeRef.current;
    const box = tipRef.current;
    if (!tree || !box || !pointer.current) return;
    const b = tree.getBoundingClientRect();
    const core = tree.querySelector('[data-testid="cortex-core"]')!.getBoundingClientRect();
    const [mx, my] = [pointer.current[0] - b.left, pointer.current[1] - b.top];
    const [cx, cy] = [core.left + core.width / 2 - b.left, core.top + core.height / 2 - b.top];
    const [w, h] = [box.offsetWidth, box.offsetHeight];
    const keep = [...tree.querySelectorAll('.cx-prereq')].map((el) => {
      const r = el.getBoundingClientRect();
      return { l: r.left - b.left, r: r.right - b.left, t: r.top - b.top, b: r.bottom - b.top };
    });
    keep.push({ l: mx - 12, r: mx + 12, t: my - 12, b: my + 12 });
    const xs = [mx + 18, mx - 18 - w, Math.max(...keep.map((k) => k.r)) + 8, Math.min(...keep.map((k) => k.l)) - 8 - w];
    const ys = [my + 14, my - 14 - h, Math.max(...keep.map((k) => k.b)) + 8, Math.min(...keep.map((k) => k.t)) - 8 - h];
    const fits = ([x, y]: number[]) => x >= 4 && y >= 4 && x + w <= b.width - 4 && y + h <= b.height - 4;
    const clear = ([x, y]: number[]) => keep.every((k) => k.r <= x || k.l >= x + w || k.b <= y || k.t >= y + h);
    // Distance from the pointer to the tooltip's nearest point, plus a step for each inward side.
    const score = ([x, y]: number[]) =>
      Math.hypot(Math.max(x - mx, 0, mx - x - w), Math.max(y - my, 0, my - y - h)) +
      ((x + w / 2 > mx) !== (mx >= cx) ? 30 : 0) +
      ((y + h / 2 > my) !== (my >= cy) ? 30 : 0);
    const all = xs.flatMap((x) => ys.map((y) => [x, y])).sort((p, q) => score(p) - score(q));
    const [x, y] = all.find((c) => fits(c) && clear(c)) ?? all.find(fits) ?? [mx + 18, my + 14];
    box.style.transform = `translate(${Math.round(Math.max(4, Math.min(x, b.width - w - 4)))}px, ${Math.round(Math.max(4, Math.min(y, b.height - h - 4)))}px)`;
  };
  const onMove = (e: MouseEvent) => {
    pointer.current = [e.clientX, e.clientY];
    place();
  };
  useLayoutEffect(place);
  // The wheel scales to fit its box; `--cx-scale` (screen px per wheel unit) keeps the
  // vignette's clear middle just outside the corona at any window size.
  useLayoutEffect(() => {
    const tree = treeRef.current;
    if (!tree) return;
    const main = tree.parentElement!;
    const fit = () => {
      const scale = Math.min(tree.clientWidth, tree.clientHeight) / (2 * VIEW);
      main.style.setProperty('--cx-scale', String(scale));
      // The hint line sits beside the wheel, never over its rim (329: it covered RHETORIC at
      // 1280): in the margin left of the corona's inner edge (clear of the rim and the
      // sector names, though it may sit over the outer rays) when that is wide enough, else under the wheel.
      const side = tree.clientWidth / 2 - scale * CORONA_IN - 24;
      tree.dataset.flash = side >= FLASH_MIN_W ? 'side' : 'below';
      tree.style.setProperty('--cx-flash-w', `${Math.floor(side)}px`);
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(tree);
    return () => ro.disconnect();
  }, []);
  /** Keyboard focus: the tooltip goes by the node, not the last pointer place. */
  const focusAt = (el: Element) => {
    const r = el.getBoundingClientRect();
    pointer.current = [r.right, r.top + r.height / 2];
  };
  const hn = hover ? BY_ID.get(hover.id)! : null;
  // A hovered locked node shows why: each talent that would open it outlined, `have` at full
  // rank, `miss` not.
  const needLock = hn && stateOf(hn) === 'locked' ? hn : null;
  const need: Record<string, Need> = {};
  for (const p of needLock?.near ?? []) need[p] = fullIn(p) ? 'have' : 'miss';
  const freeSectors = cx.sectors.filter((x) => x.axioms_free > 0);
  // The core's Axiom marks: a diamond a branch, then the count free, centered together.
  const AX_STEP = 11;
  const axW = AX_STEP * (SECTORS.length - 1) + 8 + 5 + 7.2 * String(axFree).length;
  return (
    <div class="cx-root" data-testid="cortex" data-planner={plan ? '1' : '0'}>
      <style>{CSS}</style>
      <div class="cx-bar">
        <span {...tip("Insight is kept across retirements and resets when a timeline ends; the next timeline starts with a share of the Insight record (boosted by its timeline's waves won)")}>
          Insight <b id="cortex-insight">{held(cx.insight)}</b> <span class="cx-dim">×{num(cx.yield_mult).toFixed(3).replace(/\.?0+$/, '')} yield</span>
        </span>
        <span {...tip(cx.bonus_points > 0 ? `${cx.bonus_points} of the ${cx.points} permanent (Artificial Cognition, quest and achievement rewards)` : undefined)}>
          Talent points <b id="cortex-tp">{real.free}</b> <span class="cx-dim">free of {cx.points}</span>
        </span>
        {/* Nothing left to take: no "Plan: 0 to take" chip (292). */}
        {cx.auto && cx.auto.waiting > 0 && (
          <span
            class="cx-queued"
            data-testid="cortex-plan"
            {...tip('A loaded talent setup is the plan: each new talent point goes to its next talent that can be taken, in its saved order. Respec ends it.')}
          >
            Plan: <b>{cx.auto.waiting}</b> <span class="cx-dim">to take</span>
            {cx.auto.next ? (
              <>
                <span class="cx-dim">, next</span> {cx.auto.next}
              </>
            ) : null}
          </span>
        )}
        {cx.draft && cx.draft_changes > 0 && (
          <span
            class="cx-queued cx-draft-chip"
            data-testid="cortex-draft"
            {...tip(
              "The game is paused: Cortex changes are a draft. Try and undo them freely; nothing takes effect and nothing is granted until you resume. Removing a talent you had before this pause still waits for your next retirement.",
            )}
          >
            Draft: <b>{cx.draft_changes}</b> {cx.draft_changes === 1 ? 'change' : 'changes'}<span class="cx-dim">, applied when you resume</span>
          </span>
        )}
        {cx.pending && (
          <span
            class="cx-queued"
            data-testid="cortex-queued"
            {...tip(
              `Removals keep working until your next retirement and their points return only then; ${cx.waits ? 'after a respec, additions start then too' : 'an addition waits for a free point or your next retirement, and starts the first day it can'}. Re-adding a talent being removed cancels its removal.`,
            )}
          >
            <span class="cx-dim">Active now:</span> <b>{cx.active_talents}</b> {plural(cx.active_talents, 'talent')}{' '}
            <span class="cx-dim">· At next retirement:</span> {retirementChanges(cx)}
          </span>
        )}
        <span {...tip(`The next talent point comes at ${fmt(nextCost)} more Insight than the last: points come from Insight held, so spending one costs no Insight`)}>
          Next <b id="cortex-next">{held(cx.to_next)}</b>{' '}
          <span class="cx-track">
            <span class="cx-fill" style={{ width: `${nextCost > 0 ? (100 * num(cx.next_progress)) / nextCost : 0}%` }} />
          </span>
        </span>
        <span class="cx-actions">
          {/* 432 (Matt, Dec 20): planner mode, up by Respec. */}
          <label
            class="cx-planner"
            {...tip('Lay out a talent build of any size and save it for later. The tree shows a scratch plan with no point limit; your real talents do not change.')}
          >
            <input type="checkbox" id="cortex-planner" data-testid="cortex-planner" checked={!!plan} onChange={(e) => setPlanning((e.target as HTMLInputElement).checked)} /> Planner mode
          </label>
          <button
            type="button"
            id="cortex-respec"
            class="cx-btn cx-danger"
            {...tip(plan ? 'Empty the plan. Your real talents do not change.' : undefined)}
            onClick={respec}
          >
            {plan ? 'Clear plan' : 'Respec'}
          </button>
        </span>
      </div>
      <div class="cx-main">
        <div class="cx-tree" ref={treeRef} onMouseMove={onMove} onContextMenu={(e) => e.preventDefault()}>
          {/* Decoration outside the bezel only: neurons and synapse traces, fading toward the edges.
              Same viewBox as the wheel, so the two line up; it overflows the square into the box's margins. */}
          <svg class="cx-field" viewBox={`${-VIEW} ${-VIEW} ${2 * VIEW} ${2 * VIEW}`} aria-hidden="true" data-deco="field">
            <path class="cx-field-trace" d={FIELD.traces} />
            {FIELD.pulses.map((d, k) => (
              <path key={k} class="cx-field-pulse" d={d} style={{ animationDelay: `${-1.7 * k}s` }} />
            ))}
            <path class="cx-field-dendrite" d={FIELD.dendrites} />
            <path class="cx-field-soma" d={FIELD.somas} />
            <path class="cx-field-bouton" d={FIELD.boutons} />
          </svg>
          <svg class="cx-svg" viewBox={`${-VIEW} ${-VIEW} ${2 * VIEW} ${2 * VIEW}`} role="group" aria-label="The Cortex tree">
            <defs>
              <radialGradient id="cx-bezel-fill" gradientUnits="userSpaceOnUse" cx="0" cy="0" r={BEZEL_OUT}>
                <stop offset={BEZEL_IN / BEZEL_OUT} style={{ stopColor: 'var(--cx-bezel-edge)' }} />
                <stop offset={(BEZEL_IN + 8) / BEZEL_OUT} style={{ stopColor: 'var(--cx-bezel-mid)' }} />
                <stop offset={(BEZEL_OUT - 14) / BEZEL_OUT} style={{ stopColor: 'var(--cx-bezel-mid)' }} />
                <stop offset="1" style={{ stopColor: 'var(--cx-bezel-edge)' }} />
              </radialGradient>
              <radialGradient id="cx-core-fill">
                <stop offset="0%" stop-color="#fff3d6" />
                <stop offset="35%" stop-color="#ffc861" />
                <stop offset="75%" stop-color="#b36a00" />
                <stop offset="100%" stop-color="#3a2200" />
              </radialGradient>
              <radialGradient id="cx-core-halo">
                <stop offset="45%" stop-color="#f5a524" stop-opacity="0.5" />
                <stop offset="100%" stop-color="#f5a524" stop-opacity="0" />
              </radialGradient>
              {SECTORS.map((s) => (
                <Fragment key={s.id}>
                  <radialGradient id={`cx-glow-${s.id}`}>
                    <stop offset="40%" style={{ stopColor: color(s.id), stopOpacity: 'var(--cx-glow-a)' }} />
                    <stop offset="100%" style={{ stopColor: color(s.id) }} stop-opacity="0" />
                  </radialGradient>
                  <radialGradient key={`f-${s.id}`} id={`cx-fill-${s.id}`} cx="40%" cy="35%">
                    <stop offset="0%" style={{ stopColor: `color-mix(in srgb, ${color(s.id)} var(--cx-hi-mix), #ffffff)` }} />
                    <stop offset="45%" style={{ stopColor: color(s.id) }} />
                    <stop offset="100%" style={{ stopColor: color(s.id), stopOpacity: 'var(--cx-fill-edge-a)' }} />
                  </radialGradient>
                </Fragment>
              ))}
            </defs>
            {/* Sector floors and the rim that a hovered Theorem lights. No boundary line: inside the
                bezel every drawn line joins two talents (the floors' tints tell the sectors apart). */}
            {SECTORS.map((s, i) => {
              const [a0, a1] = [center(i) - SPAN / 2, center(i) + SPAN / 2];
              const on = lit.includes(s.id);
              return (
                <g key={s.id} class={`cx-sector${on ? ' cx-lit' : ''}`} data-sector={s.id} data-lit={on ? '1' : '0'} style={{ color: color(s.id) }}>
                  <path class="cx-floor" d={`M ${pt(at(CORE_R + 8, a0))} L ${pt(at(RIM_R, a0))} A ${RIM_R} ${RIM_R} 0 0 1 ${pt(at(RIM_R, a1))} L ${pt(at(CORE_R + 8, a1))} A ${CORE_R + 8} ${CORE_R + 8} 0 0 0 ${pt(at(CORE_R + 8, a0))} Z`} />
                  <path class="cx-rim-glow" d={`M ${pt(at(RIM_R, a0 + 1.2))} A ${RIM_R} ${RIM_R} 0 0 1 ${pt(at(RIM_R, a1 - 1.2))}`} />
                  <path class="cx-rim" d={`M ${pt(at(RIM_R, a0 + 1.2))} A ${RIM_R} ${RIM_R} 0 0 1 ${pt(at(RIM_R, a1 - 1.2))}`} />
                </g>
              );
            })}
            {/* The dial bezel: a brass ring hugging the rim, fine ticks on its edges, a stud on each
                sector boundary; the sector names are engraved on it. */}
            <g class="cx-bezel-ring" data-deco="bezel" aria-hidden="true">
              <circle class="cx-bz-band" r={(BEZEL_IN + BEZEL_OUT) / 2} style={{ strokeWidth: BEZEL_OUT - BEZEL_IN }} />
              <circle class="cx-bz-edge" r={BEZEL_IN} />
              <circle class="cx-bz-edge" r={BEZEL_OUT} />
              <circle class="cx-bz-fine" r={BEZEL_OUT - 13.5} />
              <path class="cx-bz-tick" d={TICKS.minor} />
              <path class="cx-bz-tick cx-bz-major" d={TICKS.major} />
              <path class="cx-bz-tick" d={TICKS.inner} />
              {SECTORS.map((s, i) => {
                const [x, y] = at((BEZEL_IN + BEZEL_OUT) / 2 - 2, center(i) - SPAN / 2);
                return <path key={s.id} class="cx-bz-stud" d={`M ${f1(x)} ${f1(y - 6)} L ${f1(x + 6)} ${f1(y)} L ${f1(x)} ${f1(y + 6)} L ${f1(x - 6)} ${f1(y)} Z`} />;
              })}
            </g>
            {/* The corona: faint filaments growing out of the bezel, in their sector's color. */}
            <g class="cx-corona" data-deco="corona" aria-hidden="true">
              {CORONA.map((c) => (
                <g key={c.sector} class={`cx-corona-sector${lit.includes(c.sector) ? ' cx-lit' : ''}`} style={{ color: color(c.sector) }}>
                  <path class="cx-corona-fil" d={c.d} />
                  <path class="cx-corona-tip" d={c.tips} />
                </g>
              ))}
            </g>
            {/* Sector names along the outer rim; the lower ones run the other way to read upright. */}
            {SECTORS.map((s, i) => {
              const [a0, a1] = [center(i) - SPAN / 2 + 3, center(i) + SPAN / 2 - 3];
              const c = ((center(i) % 360) + 360) % 360;
              const flip = c > 0 && c < 180;
              const r = flip ? NAME_R + 15 : NAME_R;
              const d = flip ? `M ${pt(at(r, a1))} A ${r} ${r} 0 0 0 ${pt(at(r, a0))}` : `M ${pt(at(r, a0))} A ${r} ${r} 0 0 1 ${pt(at(r, a1))}`;
              return (
                <g key={s.id}>
                  <path id={`cx-name-path-${s.id}`} d={d} fill="none" />
                  <text class="cx-sector-name" style={{ fill: color(s.id) }} data-sector-name={s.id}>
                    <textPath href={`#cx-name-path-${s.id}`} startOffset="50%">
                      {s.name.toUpperCase()}
                    </textPath>
                  </text>
                </g>
              );
            })}
            {/* Links, one a pair of talents: dim traces, or glowing outward from the core once bought. */}
            {EDGES.map((e) => {
              const lit = edgeLit(e);
              const on = lit !== null;
              const d = lit ?? e.d;
              return (
                <g
                  key={e.key}
                  class={`cx-edge${on ? ' cx-on' : ''}${e.feed ? ' cx-feed' : ''}`}
                  style={{ color: e.color }}
                  data-edge={e.key}
                  data-from={e.from?.id ?? 'core'}
                  data-to={e.to.id}
                >
                  {on && <path class="cx-e-glow" d={d} />}
                  <path class="cx-e-line" d={e.d} />
                  {on && <path class="cx-e-pulse" d={d} />}
                </g>
              );
            })}
            {/* A hovered locked node's ways in: the lines from the talents joined to it, cased so they read
                apart from any trace, solid from one at full rank, dotted from one still missing. */}
            {needLock &&
              EDGES.filter((e) => needLock.near.some((p) => joins(e, needLock, p))).map((e) => {
                const p = e.to === needLock ? e.from!.id : e.to.id;
                const d = e.to === needLock ? e.d : e.back;
                return (
                  <g key={`need-${e.key}`} class={`cx-need-line cx-need-${need[p]}`} data-need-edge={e.key} data-need={need[p]}>
                    <path class="cx-e-case" d={d} />
                    <path class="cx-e-need" d={d} />
                  </g>
                );
              })}
            {/* The core: free points. */}
            <g class="cx-core" data-testid="cortex-core">
              <circle class="cx-core-halo" r={CORE_R + 34} />
              <circle class="cx-core-ring" r={CORE_R + 4} />
              <circle class="cx-core-orb" r={CORE_R - 6} />
              {/* 432: a plan has no point limit: "∞", and under it the points the plan uses. */}
              <text class={`cx-core-num${plan ? ' cx-core-inf' : ''}`} y={plan ? 12 : 10} id="cortex-core-tp">
                {plan ? '∞' : tpFree}
              </text>
              <text class={`cx-core-sub${plan ? ' cx-core-sub-plan' : ''}`} y="30" id="cortex-core-sub">
                {plan ? `${plan.points} ${plan.points === 1 ? 'POINT' : 'POINTS'} USED` : tpFree === 1 ? 'FREE POINT' : 'FREE POINTS'}
              </text>
              {/* 434: "◆◆◆◆◆ N": a diamond a branch in its color, glowing while that branch
                  has an Axiom free, then the count free (mono, each character 7.2 px). Drawn:
                  Plex lacks ◆, and the browser's font search for it is slow. */}
              {SECTORS.map((sd, k) => (
                <path
                  key={sd.id}
                  class={`cx-core-ax-mark${axGlow(sd.id) ? GLOW : ''}`}
                  data-axiom-branch={sd.id}
                  data-lit={axGlow(sd.id) ? '1' : '0'}
                  style={{ color: color(sd.id) }}
                  d={`M${f1(-axW / 2 + 4 + AX_STEP * k)} -38.2l4 4-4 4-4-4z`}
                  aria-hidden="true"
                />
              ))}
              <text class="cx-core-ax" x={f1(axW / 2 - 3.6 * String(axFree).length)} y="-30">
                {axFree}
              </text>
            </g>
            {NODES.map((n) => (
              <Socket
                key={n.id}
                n={n}
                st={stateOf(n)}
                hover={hover?.id === n.id ? hover.part : undefined}
                refused={refusal?.id === n.id}
                need={need[n.id]}
                onAdd={(part) => add(n, part)}
                onRemove={() => remove(n)}
                onEnter={(part) => enter(n.id, part)}
                onFocusAt={focusAt}
                onLeave={leave}
              />
            ))}
          </svg>
          <div class={`cx-tip${hn ? '' : ' cx-hidden'}`} ref={tipRef} data-testid="cortex-tip" role="tooltip">
            {hn && <Tip n={hn} part={hover!.part} st={stateOf(hn)} tpFree={tpFree} refusal={refusal?.id === hn.id ? refusal.text : null} />}
          </div>
          <p class="cx-flash" id="cortex-flash">
            {live.flash ?? panelText(plan ? 'cortex.help_planner' : 'cortex.help')}
          </p>
        </div>
        <aside class="cx-side">
          <TalentsLibrary
            cx={real}
            nameMax={s.view.loadout_name_max}
            say={say}
            plan={
              plan && {
                setup: planner.setup,
                // Load in planner mode: the saved setup into the plan, to edit; no action.
                // `size`: the setup's entries as the engine counts them; fewer in the plan
                // means the plan's tree could not take some (432: Earth Tech's Axioms).
                load: (name, setup, size) =>
                  planDo({ type: 'load', setup }, () => {
                    const left = size - (planner.view?.talents ?? size);
                    return `Loaded ${name} into the plan${left > 0 ? `, without ${left} of its talents that a plan cannot take` : ''}: your real talents are unchanged`;
                  }),
              }
            }
          />
          {/* Available Axioms (Matt, Dec 19; 408): only while one is free, each branch with a
              free Axiom as "◆ Logic ×2" in its color, with its 404 hover. */}
          {freeSectors.length > 0 && (
            <div class="cx-axioms" data-testid="cortex-axioms">
              <h3 class="cx-axioms-title">Available Axioms</h3>
              <div class="cx-axioms-list">
                {freeSectors.map((x) => (
                  <span key={x.id} class="cx-ax" data-axiom-branch={x.id} style={{ color: color(x.id) }} {...axiomHelp(x.id)}>
                    {/* 434: listed means free, so its mark glows. */}
                    <span class={`cx-ax-mark${GLOW}`} data-lit="1">
                      <Diamond />
                    </span>{' '}
                    {x.name} <b>×{x.axioms_free}</b>
                  </span>
                ))}
                {cx.axioms_earth_tech > 0 && (
                  <span class="cx-dim" data-testid="cortex-axioms-earth-tech" {...tip("Earth Tech's Axiom nodes give these while held; they go with the timeline.")}>
                    ({cx.axioms_earth_tech} held from Earth Tech)
                  </span>
                )}
              </div>
            </div>
          )}
          {/* A brass display case: a frame with corner studs, a title plate on its top edge, and
              the plaques in a recessed well. */}
          <div class="cx-case" data-testid="cortex-theorems">
            <span class="cx-corner cx-corner-tl" />
            <span class="cx-corner cx-corner-tr" />
            <span class="cx-corner cx-corner-bl" />
            <span class="cx-corner cx-corner-br" />
            <div class="cx-case-plate">
              <h3 class="cx-case-title">Grand Theorems</h3>
            </div>
            <div class="cx-case-well">
              {THEOREMS.map((t) => {
                const have = live.theorems.has(t.id);
                // Learned in the build, not yet working (or the other way round): at the next retirement (224).
                const works = live.activeTheorems.has(t.id);
                // The Unified Theorem's bigger plaque: the one that spans every sector.
                const unified = t.branches.length === SECTORS.length;
                const can = live.canLearn.has(t.id);
                const light = (ids: string[]) => () => setLit(ids);
                return (
                  <button
                    type="button"
                    key={t.id}
                    class={`cx-plaque${have ? ' cx-have' : ''}${have !== works ? ' cx-plaque-pending' : ''}${live.draft.has(t.id) ? ' cx-draft' : ''}${can ? ' cx-can' : ''}${unified ? ' cx-unified' : ''}`}
                    data-theorem={t.id}
                    data-learned={have ? '1' : '0'}
                    data-active={works ? '1' : '0'}
                    data-draft={live.draft.has(t.id) ? '1' : '0'}
                    data-plan-number={plan ? (planNumbers(t.id)[0] ?? '') : undefined}
                    aria-disabled={!can}
                    // Elsewhere a plaque keeps the browser's own menu.
                    onContextMenu={
                      plan || live.canUnlearn.has(t.id)
                        ? (e) => {
                            e.preventDefault();
                            unlearn(t);
                          }
                        : undefined
                    }
                    onMouseEnter={light(t.branches)}
                    onMouseLeave={light([])}
                    onFocus={light(t.branches)}
                    onBlur={light([])}
                    onClick={() => learn(t)}
                  >
                    <span class="cx-rivet cx-rivet-l" />
                    <span class="cx-rivet cx-rivet-r" />
                    {/* 455 (Matt, Dec 22): one diamond a branch, each with its Axiom's hover (404): a
                        hollow outline in the branch's color, filled and glowing while one of that
                        branch's Axioms is free or is paying for this Theorem (learned, or working
                        until the next retirement). */}
                    <span class="cx-plaque-studs">
                      {t.branches.map((b) => {
                        const lit = have || works || axGlow(b);
                        return (
                          <span key={b} class={`cx-stud${lit ? ` cx-stud-full${GLOW}` : ''}`} data-axiom-branch={b} data-lit={lit ? '1' : '0'} style={{ color: color(b) }} {...axiomHelp(b)}>
                            <svg viewBox="0 0 20 20" aria-hidden="true">
                              <path d="M10 2.2 17.8 10 10 17.8 2.2 10z" />
                            </svg>
                          </span>
                        );
                      })}
                    </span>
                    <span class="cx-plaque-name">{(t.name)}</span>
                    <span class="cx-plaque-text">{t.text}</span>
                    {/* Its standing, when there is one to say. */}
                    {(have || works || can) && (
                      <span class="cx-plaque-state">
                        {plan && have ? (
                          // 432: its number in the plan's order; a right-click takes it out.
                          <>
                            Talent <b class="cx-plan-n">{planNumbers(t.id)[0]}</b> in the plan
                          </>
                        ) : have ? (
                          works ? 'Learned' : live.draft.has(t.id) ? 'Learned in this draft' : cx.waits ? 'Learned: works at your next retirement' : 'Learned: waits for its Axioms or your next retirement'
                        ) : works ? (
                          'Unlearned at your next retirement: works until then'
                        ) : plan ? (
                          'plan'
                        ) : (
                          'learn'
                        )}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          </div>
        </aside>
      </div>
    </div>
  );
}

const glyph = (key: string, size: number, x = 0, y = 0) => (
  <g class="cx-glyph" transform={`translate(${f1(x - size / 2)} ${f1(y - size / 2)}) scale(${(size / 24).toFixed(3)})`} dangerouslySetInnerHTML={{ __html: GLYPHS[key] ?? '' }} />
);

/** One node: a round socket with a glyph, rank pips on the rim; a split socket's parts as slices. */
function Socket({
  n,
  st,
  hover,
  refused,
  need,
  onAdd,
  onRemove,
  onEnter,
  onFocusAt,
  onLeave,
}: {
  n: Node;
  st: State;
  hover: number | null | undefined;
  refused: boolean;
  /** Set when it would open the hovered locked node. */
  need: Need | undefined;
  onAdd: (part: number | null) => void;
  onRemove: () => void;
  onEnter: (part: number | null) => void;
  onFocusAt: (el: Element) => void;
  onLeave: () => void;
}) {
  const c = color(n.sector);
  const r = n.size;
  // Drawn from the build, except that a talent pending removal still works: it stays lit,
  // marked (224). `st` (the build's) still decides clicks and the tooltip.
  const pick = drawPick(n.id);
  const pend: Pending | undefined = live.pending[n.id];
  const activePick = live.activePicks[n.id];
  const activeRank = live.activeRanks[n.id] ?? 0;
  const dr = drawRank(n.id);
  const planNums = live.planning ? planNumbers(n.id) : [];
  const planW = Math.max(22, 9.5 * planNums.join(',').length + 9);
  const drawSt: State = pend === 'removing' && st !== 'owned' ? (dr >= n.ranks ? 'owned' : 'partial') : st;
  // 434: a capstone's diamond is its branch's Axiom mark: full color in every state, glowing
  // while an Axiom of the branch is free. Its halo says owned, as on every talent.
  const end = n.kind === 'end';
  const axLit = end && axGlow(n.sector);
  const ctx = (e: MouseEvent) => {
    e.preventDefault();
    onRemove();
  };
  const handlers = (part: number | null) => ({
    onMouseEnter: () => onEnter(part),
    onClick: (e: MouseEvent) => {
      e.stopPropagation();
      onAdd(part);
    },
  });
  let body;
  if (n.parts) {
    body = (
      <>
        <circle class="cx-bezel" r={r + 3} />
        {n.parts.map((pp, i) => {
          const taken = pick === i;
          // A pending switch: the part working now until the next retirement.
          const working = pend === 'switching' && activePick === i && !taken;
          const [gx, gy] = partMid(n, i, r * 0.48);
          const [ox, oy] = partMid(n, i, 1.6);
          return (
            <g
              key={i}
              class={`cx-part${taken ? ' cx-taken' : working ? ' cx-working' : pick !== undefined ? ' cx-other' : ''}${hover === i ? ' cx-hov' : ''}`}
              data-part={i}
              transform={`translate(${f1(ox)} ${f1(oy)})`}
              {...handlers(i)}
            >
              <path class="cx-slice" d={slice(n, i, r)} style={taken || working ? { fill: `url(#cx-fill-${n.sector})` } : undefined} />
              {glyph(pp.glyph, 14, gx, gy)}
            </g>
          );
        })}
      </>
    );
  } else if (n.kind === 'bridge') {
    const next = nextSector(n.sector).id;
    const other = color(next);
    // Each half of the bezel in one neighbor's color, split across the boundary; once bought,
    // each half of the disc is filled like a bought node of that neighbor.
    const a = center(sectorIndex(n.sector)) + SPAN / 2;
    const arc = (from: number, to: number) => `M ${pt(at(r + 2, from))} A ${r + 2} ${r + 2} 0 0 1 ${pt(at(r + 2, to))}`;
    const half = (from: number, to: number) => `M ${pt(at(r, from))} A ${r} ${r} 0 0 1 ${pt(at(r, to))} Z`;
    body = (
      <g {...handlers(null)}>
        <circle class="cx-disc" r={r} />
        {drawSt === 'owned' && (
          <>
            <path class="cx-bridge-fill" data-half={n.sector} d={half(a + 180, a + 360)} style={{ fill: `url(#cx-fill-${n.sector})` }} />
            <path class="cx-bridge-fill" data-half={next} d={half(a, a + 180)} style={{ fill: `url(#cx-fill-${next})` }} />
          </>
        )}
        <path class="cx-half" d={arc(a + 180, a + 360)} style={{ stroke: c }} />
        <path class="cx-half" d={arc(a, a + 180)} style={{ stroke: other }} />
        {glyph(n.glyph, r * 1.05)}
      </g>
    );
  } else {
    body = (
      <g {...handlers(null)}>
        {n.kind === 'end' && <circle class="cx-end-ring" r={r + 6} />}
        <circle class="cx-bezel" r={r + 2.5} />
        <circle class="cx-disc" r={r} style={drawSt === 'owned' ? { fill: `url(#cx-fill-${n.sector})` } : undefined} />
        {drawSt === 'partial' && <circle class="cx-partial-fill" r={r * (0.35 + (0.55 * dr) / n.ranks)} />}
        {glyph(n.glyph, r * (n.kind === 'end' ? 1.1 : 1.15))}
      </g>
    );
  }
  // Rank pips around the top of the rim.
  const pips =
    n.ranks > 1
      ? Array.from({ length: n.ranks }, (_, k) => {
          const a = -90 + (k - (n.ranks - 1) / 2) * 24;
          const [x, y] = at(r + 9, a);
          // A rank being removed still works (lit, marked); one being added waits (queued).
          const mark = k < rank(n.id) ? (k >= activeRank ? ' cx-pip-on cx-pip-adding' : ' cx-pip-on') : k < dr ? ' cx-pip-on cx-pip-removing' : '';
          return <circle key={k} class={`cx-pip${mark}`} cx={f1(x)} cy={f1(y)} r="3.6" />;
        })
      : null;
  return (
    <g
      class={`cx-node cx-${n.kind} cx-${drawSt}${pend ? ` cx-pend-${pend}` : ''}${live.draft.has(n.id) ? ' cx-draft' : ''}${hover !== undefined ? ' cx-hover' : ''}${refused ? ' cx-refused' : ''}${axLit ? ' cx-ax-lit' : ''}`}
      data-axiom-glow={end ? (axLit ? '1' : '0') : undefined}
      transform={`translate(${f1(n.x)} ${f1(n.y)})`}
      style={{ color: c }}
      data-node={n.id}
      data-state={st}
      data-pending={pend ?? ''}
      data-draft={live.draft.has(n.id) ? '1' : '0'}
      data-rank={rank(n.id)}
      data-active-rank={activeRank}
      data-pick={pick ?? ''}
      data-near={n.near.join(' ')}
      data-r={r}
      data-need={need ?? ''}
      role="button"
      tabIndex={0}
      aria-label={n.named ? `${n.name}: ${n.parts ? n.parts.map((pp) => pp.name).join(' / ') : n.text}` : n.name}
      onMouseLeave={onLeave}
      onContextMenu={ctx}
      // A click doesn't focus the node (292): an unseen focus took the page's keys, so Space
      // bought a rank instead of pausing, and the focus reset a split's hovered part.
      onMouseDown={(e) => e.preventDefault()}
      onFocus={(e) => {
        onFocusAt(e.currentTarget as Element);
        onEnter(n.parts ? (pick ?? 0) : null);
      }}
      onBlur={onLeave}
      onKeyDown={(e) => {
        // Kept here: the page's own keys (space pauses) must not see them.
        const k = n.parts?.length ?? 0;
        // 458: with no part hovered (the mouse crossed another node), the lit part, as on focus.
        const cur = typeof hover === 'number' ? hover : (pick ?? 0);
        if ((e.key === 'Enter' || e.key === ' ') && e.repeat) {
          // A held key adds once.
        } else if (e.key === 'Enter' || e.key === ' ') onAdd(k ? cur : null);
        else if (e.key === 'Delete' || e.key === 'Backspace') onRemove();
        else if (k && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) onEnter((cur + (e.key === 'ArrowRight' ? 1 : k - 1)) % k);
        else return;
        e.preventDefault();
        e.stopPropagation();
      }}
    >
      {(drawSt === 'buyable' || drawSt === 'owned' || drawSt === 'partial') && <circle class="cx-halo" r={r + 16} style={{ fill: `url(#cx-glow-${n.sector})` }} />}
      {need && (
        <g class={`cx-prereq cx-need-${need}`}>
          <circle class="cx-e-case" r={r + (n.kind === 'end' ? 11 : n.kind === 'split' ? 8 : 7)} />
          <circle class="cx-e-need" r={r + (n.kind === 'end' ? 11 : n.kind === 'split' ? 8 : 7)} />
        </g>
      )}
      {body}
      {pips}
      {n.kind === 'end' && drawSt === 'owned' && (
        <g class="cx-axiom-badge" transform={`translate(${f1(r * 0.75)} ${f1(-r * 0.75)})`}>
          <path d="M 0 -6 L 6 0 L 0 6 L -6 0 Z" />
        </g>
      )}
      {/* 432: its number in the plan's order (one a rank), a plain number. */}
      {planNums.length > 0 && (
        <g class="cx-plan-num" data-plan-number={planNums.join(',')} transform={`translate(${f1(r * 0.85)} ${f1(r * 0.85)})`}>
          <rect x={-planW / 2} y="-11" width={planW} height="22" rx="11" />
          <text y="5.5">{planNums.join(',')}</text>
        </g>
      )}
      {/* What the next retirement does here: − removing, + adding, ⇄ switching (224). */}
      {pend && (
        <g class={`cx-pend-badge cx-pend-badge-${pend}`} data-pend-badge={pend} transform={`translate(${f1(-r * 0.78)} ${f1(-r * 0.78)})`}>
          <circle r="7.5" />
          <text y="3.6">{pend === 'removing' ? '−' : pend === 'adding' ? '+' : '⇄'}</text>
        </g>
      )}
    </g>
  );
}

/** The tooltip: name (in its sector's color), ranks, effect, cost, and why it's locked or refused. */
function Tip({ n, part, st, tpFree, refusal }: { n: Node; part: number | null; st: State; tpFree: number; refusal: string | null }) {
  const s = sectorOf(n.sector);
  const pp = n.parts && part !== null ? n.parts[part] : null;
  const price = n.parts ? '1 talent point, one part lit at a time (switching is free)' : n.ranks > 1 ? `1 talent point a rank, ${n.ranks} ranks` : '1 talent point';
  // An end node's Axiom is a rule fact, kept when the kind line went (373).
  // "Grants a ◆ Vigilance Axiom", the symbol and name in the branch's color (Matt, Dec 18; 404).
  const cost =
    n.kind === 'end' ? (
      <>
        {price} · Grants a{' '}
        <span class="cx-tip-axiom" style={{ color: `color-mix(in srgb, ${color(s.id)} var(--cx-ink-mix), var(--cx-strong))` }}>
          {/* 434: the mark in the branch's full color, glowing while one is free. */}
          <span class={`cx-ax-mark${axGlow(s.id) ? GLOW : ''}`} data-lit={axGlow(s.id) ? '1' : '0'} style={{ color: color(s.id) }}>
            <Diamond />
          </span>{' '}
          {s.name} Axiom
        </span>
      </>
    ) : (
      price
    );
  const pend = live.pending[n.id];
  const removing = pend === 'removing';
  // A talent pending removal: a click on it keeps it (re-adding cancels the removal).
  const keep = removing && (st === 'buyable' || (st === 'partial' && tpFree >= 1));
  const activePick = live.activePicks[n.id];
  const keepLine = n.parts && part !== activePick ? 'Click to switch to this part at your next retirement instead.' : 'Click to keep it: that cancels the removal.';
  const line = refusal ?? (keep ? keepLine : why(n, st, tpFree, part));
  const waits = store.view.cortex?.waits;
  // What the next retirement does here (224), above the status line.
  const pendLine = live.draft.has(n.id)
    ? pend === 'removing'
      ? 'Draft: removing at your next retirement once you resume; works until then.'
      : pend === 'switching'
        ? `Draft: switching at your next retirement once you resume${n.parts && activePick !== undefined ? `: ${n.parts[activePick].name} works until then` : ''}.`
        : pend !== 'adding'
          ? // The draft undid a removal, a switch or an addition queued before it (458).
            live.ranks[n.id] > 0
            ? 'Draft: kept as it works now.'
            : 'Draft: taken back, so it will not start.'
          : `Draft: not yet committed. Committed when you resume, it starts ${waits ? 'at your next retirement' : 'once a point is free'}; undo it free until then.`
    : pend === 'removing'
      ? 'Removing at your next retirement: works until then.'
      : pend === 'adding'
        ? `Adding: ${waits ? 'starts at' : 'waits for a free point or'} your next retirement.`
        : pend === 'switching'
          ? `Switching at your next retirement${n.parts && activePick !== undefined ? `: ${n.parts[activePick].name} works until then` : ''}.`
          : null;
  const switchable = !!n.parts && st === 'owned' && part !== null && part !== live.picks[n.id];
  const tone = refusal ? 'cx-tip-bad' : keep || st === 'buyable' || (st === 'partial' && tpFree >= 1) || switchable ? 'cx-tip-ok' : st === 'owned' ? 'cx-tip-own' : 'cx-tip-muted';
  return (
    <>
      {/* The title only (Matt, Dec 15; 373): its name, or an unnamed talent's effect; the
          sector shows by its color (a bridge, between two, in the plain ink). */}
      <div class="cx-tip-name" style={{ color: n.kind === 'bridge' ? undefined : `color-mix(in srgb, ${color(s.id)} var(--cx-ink-mix), var(--cx-strong))` }}>
        {pp ? pp.name : n.name}
      </div>
      {n.parts?.some((q) => q.named) && (
        <div class="cx-tip-parts">
          {n.parts.map((q, i) => (
            <span key={i} class={`${i === part ? 'cx-cur' : ''}${live.picks[n.id] === i ? ' cx-picked' : ''}`}>
              {(q.name)}
            </span>
          ))}
        </div>
      )}
      {n.ranks > 1 && (
        <div class="cx-tip-ranks">
          {Array.from({ length: n.ranks }, (_, k) => (
            <span key={k} class={k < rank(n.id) ? 'cx-on' : ''} />
          ))}{' '}
          Rank {rank(n.id)} of {n.ranks}
        </div>
      )}
      {/* What one rank does, as effect lines (289): the engine's, the cards' style. */}
      <div class="cx-tip-text">
        <EffectGroups v={store.view} groups={pp ? pp.lines : n.lines} />
      </div>
      <div class="cx-tip-cost">Cost: {cost}</div>
      {pendLine && (
        <div class={`cx-tip-pend cx-tip-pend-${live.draft.has(n.id) ? 'draft' : pend}`} data-testid="cortex-tip-pending">
          {pendLine}
        </div>
      )}
      <div class={`cx-tip-why ${tone}`} data-testid="cortex-tip-why">
        {line}
      </div>
    </>
  );
}
