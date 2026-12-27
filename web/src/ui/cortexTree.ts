// The Cortex's tree as drawn and what the engine says of it now (Cortex.tsx, CortexTip.tsx and
// CortexTheorems.tsx read both): the nodes and lines, built once from the first view, and `live`,
// set from the view at each render. No rule is worked out here.

import type { CortexEffectView, CortexNodeKind, CortexView, EffectGroup } from '../engine';
import { store } from '../store';
import { PLACES, SECTOR_DEFS, SIZE, at, center, linkPoints, links, type Spec, type XY } from './cortexLayout';
import { pt } from './cortexDecor';
import { panelText } from '../panelText.ts';

// ---- the tree's drawing, by node id; its rules (ranks, lines, kinds, parts, effects)
// come from the engine's view (`View.cortex`, content/cortex.json) ----
type Kind = CortexNodeKind;
/** `name` is the engine's: a real name when `named`, else the effect text. */
export type Part = { name: string; named: boolean; text: string; lines: EffectGroup[]; glyph: string };
export type Node = {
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

export const SECTORS = SECTOR_DEFS;
export const sectorIndex = (id: string) => SECTORS.findIndex((s) => s.id === id);
export const sectorOf = (id: string) => SECTORS[sectorIndex(id)];
export const nextSector = (id: string) => SECTORS[(sectorIndex(id) + 1) % SECTORS.length];
const effectText = (e: CortexEffectView | null) => e?.text ?? panelText('cortex_tip.no_effect');
const effectLines = (e: CortexEffectView | null): EffectGroup[] => e?.lines ?? [];

export type Theorem = { id: string; name: string; text: string; branches: string[] };

/** The tree as drawn, built once from the first view (content is fixed for the page). */
export let NODES: Node[] = [];
export let BY_ID = new Map<string, Node>();
export let THEOREMS: Theorem[] = [];
export let EDGES: Edge[] = [];
export function layout(cx: CortexView): void {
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
export type State = 'owned' | 'partial' | 'buyable' | 'open' | 'locked';
/** What the next retirement does to a node (224): the build differs from the active setup. */
export type Pending = 'adding' | 'removing' | 'switching';
export const live = {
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
  flashDraft: false,
};
export function refresh(cx: CortexView): void {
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
export const axGlow = (branch: string) => (live.axFree[branch] ?? 0) > 0;
export const GLOW = ' cx-ax-glow';
export const rank = (id: string) => live.ranks[id] ?? 0;
/** (376) The action just made was a draft one (the game paused): read from the view it left. */
export const drafting = () => !!store.view.cortex?.draft;
export const fullIn = (id: string) => {
  const n = BY_ID.get(id);
  return !!n && rank(id) >= n.ranks;
};
export const owned = (n: Node) => rank(n.id) > 0;
/** The rank drawn: the build's, or the active one while a removal is pending (it still works). */
export const drawRank = (id: string) => Math.max(rank(id), live.activeRanks[id] ?? 0);
/** The part drawn lit: the build's pick, or the active one while a removal is pending. */
export const drawPick = (id: string): number | undefined => live.picks[id] ?? live.activePicks[id];
export const stateOf = (n: Node): State => live.states[n.id] ?? 'locked';
export const fmt = (x: number) => Math.round(x).toLocaleString('en-US');
export const num = (x: string) => Number(x);
export const plural = (n: number, word: string) => (n === 1 ? word : `${word}s`);

// ---- geometry ----
/** A sector's color: a CSS token, set per theme (`cortexCss.ts`). */
export const color = (sectorId: string) => `var(--cx-${sectorId})`;
/** A split socket's part `i` of `n`: its pie slice, centered by the sector's outward line. */
function partAngles(n: Node, i: number): [number, number] {
  const k = n.parts!.length;
  const start = center(sectorIndex(n.sector)) - 180;
  return [start + (360 / k) * i, start + (360 / k) * (i + 1)];
}
export function slice(n: Node, i: number, r: number): string {
  const [a0, a1] = partAngles(n, i);
  return `M 0 0 L ${pt(at(r, a0))} A ${r} ${r} 0 0 1 ${pt(at(r, a1))} Z`;
}
export const partMid = (n: Node, i: number, r: number) => at(r, (partAngles(n, i)[0] + partAngles(n, i)[1]) / 2);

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
export function countSteps(): void {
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
export function edgeLit(e: Edge): string | null {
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
export const joins = (e: Edge, n: Node, p: string) => (e.to === n && e.from?.id === p) || (e.from === n && e.to.id === p);
