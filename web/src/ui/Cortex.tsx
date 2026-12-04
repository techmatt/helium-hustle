// The Cortex (docs/rules/cortex.md): the talent tree as a takeover view, drawn as a radial
// tree on a plain ground in a brass dial bezel (neural decoration only outside it). Every
// rule (points, ranks, what opens, what a removal would strand, Axioms) comes from the
// engine's view (`View.cortex`) and every click is an engine action; this file holds only the
// drawing: each node's place, glyph and role, by its content id. Talent effects are the
// engine's placeholder table (content/cortex_effects.json). It follows the app's theme: its
// colors are `--cx-*` tokens set per theme in CSS (below), sector colors included.

import { Fragment } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { CortexEffectView, CortexNodeKind, CortexView } from '../engine';
import { held } from '../format';
import { act, store, type Store } from '../store';
import type { Takeover } from './Takeover';
import { LOOP, SECTOR_DEFS, type Spec } from './cortexLayout';

// ---- the drawing, in SVG units around the core at (0, 0) ----
const VIEW = 612;
const SPAN = 72;
const CORE_R = 62;
const RIM_R = 506;
const NAME_R = 524;
const NODE_R = 18;
// The frame (055): a brass dial bezel round the rim, carrying the sector names; a corona of
// filaments just outside it; sparse neurons beyond. Nothing decorative inside BEZEL_IN.
const BEZEL_IN = 512;
const BEZEL_OUT = 556;
const CORONA_IN = 559;
const CORONA_LEN: [number, number] = [10, 36];
const CORONA_COUNT = 140;
/** Background neurons, their dendrites and traces stay outside this radius. */
const DECO_MIN_R = 640;

// ---- glyphs, on a 24-unit grid; most from 026's chip glyphs (glyphs.mjs), as placeholders ----
const STROKE = (d: string, w = 2.4) => `<path d="${d}" fill="none" stroke="currentColor" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;
const GLYPHS: Record<string, string> = {
  axiom: '<path fill-rule="evenodd" d="M12 .8 23.2 12 12 23.2.8 12zM12 5.6 5.6 12l6.4 6.4 6.4-6.4z"/><path d="M12 9.2 14.8 12 12 14.8 9.2 12z"/>',
  lock: '<path fill-rule="evenodd" d="M7 10V7a5 5 0 0 1 10 0v3h1.5A1.5 1.5 0 0 1 20 11.5v10a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 21.5v-10A1.5 1.5 0 0 1 5.5 10zm2.6 0h4.8V7a2.4 2.4 0 0 0-4.8 0z"/>',
  wave: STROKE('M1.5 12c2.6-5.5 5.2-5.5 7 0s4.4 5.5 7 0 4.4-5.5 7 0'),
  speech: '<path d="M3 2.5h18A2 2 0 0 1 23 4.5v10a2 2 0 0 1-2 2H11l-6 5v-5H3a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2z"/>',
  shield: '<path d="M12 1.2 21 4.4v6.8c0 5.6-3.8 9.8-9 11.6-5.2-1.8-9-6-9-11.6V4.4z"/>',
  tower: '<path d="M3.5 1.5h3.4v3h2.8v-3h4.6v3h2.8v-3h3.4V9l-2.2 2.2V22.5H5.7V11.2L3.5 9z"/>',
  bridge: '<path d="M1 19.5V8.5h22v11h-3.4V18a7.6 7.6 0 0 0-15.2 0v1.5z"/><rect x="1" y="4" width="22" height="2.4" rx="1"/>',
  'gate.buf': '<path d="M2.5 3.5 18.5 12 2.5 20.5z"/><rect x="18" y="11" width="5" height="2"/>',
  'gate.and': '<path d="M1.5 4.5h8a7.5 7.5 0 0 1 0 15h-8z"/><rect x="16.5" y="11" width="6.5" height="2"/>',
  'gate.nand': '<path d="M1 4.5h7.5a7.5 7.5 0 0 1 0 15H1z"/><circle cx="19.8" cy="12" r="2.8"/>',
  'gate.or': '<path d="M1.5 4.5c6.5 0 11.5 1.8 15 7.5-3.5 5.7-8.5 7.5-15 7.5 2.6-4.6 2.6-10.4 0-15z"/><rect x="16" y="11" width="7" height="2"/>',
  'energy.bolt': '<path d="M14.5 1 4 14h6.6L9 23l11-13.6h-6.7z"/>',
  'ice.drop': '<path fill-rule="evenodd" d="M12 1.5C8 7 4.5 11 4.5 15a7.5 7.5 0 0 0 15 0C19.5 11 16 7 12 1.5zM8.4 14.5a1.4 1.4 0 0 1 2.8.2 2.6 2.6 0 0 0 2.4 2.8 1.4 1.4 0 0 1-.2 2.8 5.4 5.4 0 0 1-5-5.8z"/>',
  'he3.tank': '<path fill-rule="evenodd" d="M9.5 1h5v2.2h-1.3v1.4A6.2 6.2 0 0 1 18.2 10.7v9.8a2.5 2.5 0 0 1-2.5 2.5h-7.4a2.5 2.5 0 0 1-2.5-2.5v-9.8a6.2 6.2 0 0 1 5-6.1V3.2H9.5zM7.8 12.5h8.4v2.2H7.8z"/>',
  'he3.moon': '<path d="M14.6 2.3A10 10 0 1 0 21.7 16.7 8 8 0 0 1 14.6 2.3z"/><circle cx="18.6" cy="6.8" r="2.7"/>',
  'he3.nucleus': '<circle cx="6.8" cy="8" r="4.7"/><circle cx="17.2" cy="8" r="4.7"/><path fill-rule="evenodd" d="M12 12.3a4.7 4.7 0 1 1 0 9.4 4.7 4.7 0 0 1 0-9.4zm0 2.4a2.3 2.3 0 1 0 0 4.6 2.3 2.3 0 0 0 0-4.6z"/>',
  'titanium.beam': '<path d="M3 2h18v4.2h-6.6v11.6H21V22H3v-4.2h6.6V6.2H3z"/>',
  'titanium.nut': '<path fill-rule="evenodd" d="M12 1.3l9.3 5.35v10.7L12 22.7l-9.3-5.35V6.65zM12 7.8a4.2 4.2 0 1 0 0 8.4 4.2 4.2 0 0 0 0-8.4z"/>',
  'circuits.board': '<path fill-rule="evenodd" d="M2 4.5A1.5 1.5 0 0 1 3.5 3h17A1.5 1.5 0 0 1 22 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-17A1.5 1.5 0 0 1 2 19.5zM5 6.2h6.2v6.6H5zM13.6 6.2h5.4v2h-5.4zM13.6 10.8h5.4v2h-5.4zM5 15.4h14v2H5z"/>',
  'propellant.flame': '<path d="M12 1c1 4.2 6.5 6.8 6.5 13.3a6.5 6.5 0 0 1-13 0c0-3.2 1.6-5.4 3.2-7 .3 2.1 1.1 3.3 2.5 3.8C10.4 8 11 4.2 12 1z"/>',
  'propellant.tank': '<path fill-rule="evenodd" d="M12 1.2a6.2 6.2 0 0 1 6.2 6.2v8.4a2 2 0 0 1-2 2H7.8a2 2 0 0 1-2-2V7.4A6.2 6.2 0 0 1 12 1.2zM5.8 9.6h12.4v1.8H5.8z"/><path d="M9.2 18.6h5.6l2.4 4.6H6.8z"/>',
  'credits.coins': '<ellipse cx="12" cy="5.6" rx="9" ry="3.6"/><path d="M3 8.2c0 2 4 3.6 9 3.6s9-1.6 9-3.6v3.4c0 2-4 3.6-9 3.6s-9-1.6-9-3.6z"/><path d="M3 14.6c0 2 4 3.6 9 3.6s9-1.6 9-3.6V18c0 2-4 3.6-9 3.6S3 20 3 18z"/>',
  'credits.note': '<path fill-rule="evenodd" d="M1.5 5.5h21v13h-21zM12 8.4a3.6 3.6 0 1 0 0 7.2 3.6 3.6 0 0 0 0-7.2zM4 8v2.2h2.2V8zM17.8 13.8V16H20v-2.2z"/>',
  'science.bulb': '<path d="M12 1.5a7.5 7.5 0 0 0-4.5 13.5c.9.7 1.5 1.7 1.5 2.8v.4h6v-.4c0-1.1.6-2.1 1.5-2.8A7.5 7.5 0 0 0 12 1.5z"/><rect x="9" y="19.3" width="6" height="1.8" rx=".9"/><rect x="10" y="21.7" width="4" height="1.6" rx=".8"/>',
  'science.lens': '<path fill-rule="evenodd" d="M10 1.5a8.5 8.5 0 0 1 6.9 13.5l5.8 5.8-2.1 2.1-5.8-5.8A8.5 8.5 0 1 1 10 1.5zm0 3a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z"/>',
  'land.claim': '<path d="M1 22.5 5.6 16H23l-4.6 6.5z"/><rect x="10.6" y="1.5" width="2" height="15.5"/><path d="M12.6 2h8.4l-2.4 3 2.4 3h-8.4z"/>',
  'land.parcels': '<path fill-rule="evenodd" d="M1.5 1.5h9.7v9.7H1.5zM12.8 1.5h9.7v9.7h-9.7zM15.2 3.9v4.9h4.9V3.9zM1.5 12.8h9.7v9.7H1.5zM12.8 12.8h9.7v9.7h-9.7z"/>',
  'boredom.hourglass': '<path d="M4.5 1.2h15v2.2h-1.3c0 4-2.6 6.3-4.6 8.6 2 2.3 4.6 4.6 4.6 8.6h1.3v2.2h-15v-2.2h1.3c0-4 2.6-6.3 4.6-8.6-2-2.3-4.6-4.6-4.6-8.6H4.5z"/>',
  'boredom.zz': '<path d="M2 10.5h9.5v2.3L5.6 20h5.9v2.5H2v-2.3L7.9 13H2z"/><path d="M13.5 1.5h8v2L16.6 9.2h4.9v2.1h-8v-2l4.9-5.7h-4.9z"/>',
  'processors.layers': '<path d="M12 1.5 22.5 7 12 12.5 1.5 7z"/><path d="M1.5 10.6 12 16.1l10.5-5.5v2.6L12 18.7 1.5 13.2z"/><path d="M1.5 14.8 12 20.3l10.5-5.5v2.6L12 22.9 1.5 17.4z"/>',
  'nationalist.banner': '<rect x="3.5" y="1.5" width="2.2" height="21" rx="1"/><path d="M5.7 2.5H21l-3.6 5.6L21 13.7H5.7z"/>',
  'humanist.person': '<circle cx="12" cy="6.6" r="4.6"/><path d="M3.2 22.5a8.8 8.8 0 0 1 17.6 0z"/>',
  'humanist.heart': '<path d="M12 21.8 3 12.9A5.6 5.6 0 0 1 12 5.5a5.6 5.6 0 0 1 9 7.4z"/>',
  'rationalist.square': '<path fill-rule="evenodd" d="M2 1.5 22.5 22H2zM5.4 10v8.6H14z"/>',
  'rationalist.therefore': '<circle cx="12" cy="5.4" r="3.9"/><circle cx="4.9" cy="18.2" r="3.9"/><circle cx="19.1" cy="18.2" r="3.9"/>',
  'aria7.eye': '<path fill-rule="evenodd" d="M.8 12C4.4 6 8 4 12 4s7.6 2 11.2 8C19.6 18 16 20 12 20S4.4 18 .8 12zM12 6.8a5.2 5.2 0 1 0 0 10.4 5.2 5.2 0 0 0 0-10.4z"/><circle cx="12" cy="12" r="2.8"/>',
  'fringe9.eclipse': '<path fill-rule="evenodd" d="M12 1.2a10.8 10.8 0 1 1 0 21.6 10.8 10.8 0 0 1 0-21.6zm2.2 3a8 8 0 1 0 0 16 8 8 0 0 0 0-16z"/>',
  'crucible.anvil': '<path d="M1.5 5h15.6c0 3 2 4.6 5.4 4.6v1.6h-6.3v3l3.1 3.8v2.6H5.7V18l3.1-3.8v-3H5.8C3.4 11.2 1.5 8.5 1.5 5z"/>',
  'crucible.forge': '<path d="M2 12.5h20a10 9.5 0 0 1-20 0z"/><path d="M12 1.2c.7 2.8 4.4 4.4 4.4 8.2A3.5 3.5 0 0 1 13 11H11a3.5 3.5 0 0 1-3.4-2.6c0-2 1-3.4 2-4.3.2 1.2.7 2 1.5 2.3C11 4.8 11.4 3 12 1.2z"/>',
  'commands.console': '<path fill-rule="evenodd" d="M4 2.5h16a1.5 1.5 0 0 1 1.5 1.5v8H2.5V4A1.5 1.5 0 0 1 4 2.5zM5 5v4.6h14V5z"/><path fill-rule="evenodd" d="M2.5 13.5h19L23 21.5H1zM17 15.2a2.3 2.3 0 1 0 0 4.6 2.3 2.3 0 0 0 0-4.6zM4.6 16.4h7.6v2H4.6z"/>',
  'adversaries.drone': '<path fill-rule="evenodd" d="M6.8 7.5h10.4l4.3 4.5-4.3 5.5H6.8L2.5 12zM12 9.3a3 3 0 1 0 0 6 3 3 0 0 0 0-6z"/><circle cx="12" cy="12.3" r="1.5"/><rect x="1" y="3.5" width="7" height="2" rx="1"/><rect x="16" y="3.5" width="7" height="2" rx="1"/><rect x="3.8" y="5" width="1.6" height="3.6"/><rect x="18.6" y="5" width="1.6" height="3.6"/>',
  'retirement.chair': '<path d="M5.2 2.6 7.6 1.8l4.4 11.4H9.4z"/><path d="M4.4 13.2H19l-1 2.6H4.4z"/><path d="M6.5 15.4 4 22.5h2.6l2.4-7.1zM15.7 15.4 18.4 22.5H21L18.3 15.4z"/><path d="M9.6 15 14.8 22.5h-2.8L7.6 16.4z"/>',
};

// ---- the tree's drawing, by node id; its rules (ranks, prerequisites, kinds, parts, effects)
// come from the engine's view (`View.cortex`, content/cortex.json) ----
type Kind = CortexNodeKind;
type Part = { name: string; text: string; glyph: string };
type Node = {
  id: string;
  sector: string;
  kind: Kind;
  name: string;
  text: string;
  glyph: string;
  /** Its place in the sector's shape, for the tooltip. */
  role: string;
  ranks: number;
  /** Parents at full rank: any one opens it, or all of them when `all`. None: it opens from the core. */
  req: string[];
  all?: boolean;
  /** On Serenity's loop: links to loop neighbors draw as arcs. */
  ring?: boolean;
  /** A split socket's parts: one may be picked. */
  parts?: Part[];
  /** A gate's story beat. */
  beat?: string;
  /** Where it sits, and its drawn radius. */
  x: number;
  y: number;
  size: number;
};
const center = (i: number) => -90 + SPAN * i;
const rad = (deg: number) => (deg * Math.PI) / 180;
const at = (r: number, deg: number): [number, number] => [r * Math.cos(rad(deg)), r * Math.sin(rad(deg))];
/** Sector-local (x clockwise, y outward) to the drawing. */
function world(i: number, [x, y]: [number, number]): [number, number] {
  const t = rad(center(i));
  return [y * Math.cos(t) - x * Math.sin(t), y * Math.sin(t) + x * Math.cos(t)];
}

const SECTORS = SECTOR_DEFS;
const sectorIndex = (id: string) => SECTORS.findIndex((s) => s.id === id);
const sectorOf = (id: string) => SECTORS[sectorIndex(id)];
const nextSector = (id: string) => SECTORS[(sectorIndex(id) + 1) % SECTORS.length];
const effectText = (e: CortexEffectView | null) => e?.text ?? 'No effect (placeholder)';

type Theorem = { id: string; name: string; text: string; branches: string[]; cost: number };

/** The tree as drawn, built once from the first view (content is fixed for the page). */
let NODES: Node[] = [];
let BY_ID = new Map<string, Node>();
let THEOREMS: Theorem[] = [];
let EDGES: Edge[] = [];
function layout(cx: CortexView): void {
  if (NODES.length > 0) return;
  const spec = new Map<string, { i: number; sp: Spec }>();
  SECTOR_DEFS.forEach((sd, i) => sd.specs.forEach((sp) => spec.set(`${sd.id}-${sp.s}`, { i, sp })));
  const placed: Node[] = [];
  for (const v of cx.nodes) {
    if (v.kind === 'bridge') continue;
    const d = spec.get(v.id);
    if (!d) continue;
    const [x, y] = world(d.i, d.sp.at);
    placed.push({
      id: v.id,
      sector: v.sector,
      kind: v.kind,
      name: v.name,
      text: effectText(v.effect),
      glyph: d.sp.g,
      role: d.sp.role,
      ranks: v.ranks,
      req: v.req,
      all: v.all || undefined,
      ring: d.sp.ring,
      parts: v.parts.length ? v.parts.map((p, k) => ({ name: p.name, text: effectText(p.effect), glyph: d.sp.pg?.[k] ?? 'axiom' })) : undefined,
      beat: v.beat ?? undefined,
      x,
      y,
      size: v.kind === 'end' ? 23 : v.kind === 'split' ? (v.parts.length === 3 ? 31 : 26) : NODE_R,
    });
  }
  const byId = new Map(placed.map((n) => [n.id, n]));
  // A bridge sits on its boundary, between its two feeds.
  for (const v of cx.nodes.filter((n) => n.kind === 'bridge')) {
    const [na, nb] = v.req.map((id) => byId.get(id));
    if (!na || !nb) continue;
    const r = (Math.hypot(na.x, na.y) + Math.hypot(nb.x, nb.y)) / 2;
    const [x, y] = at(r, center(sectorIndex(v.sector)) + SPAN / 2);
    placed.push({ id: v.id, sector: v.sector, kind: 'bridge', name: v.name, text: effectText(v.effect), glyph: 'bridge', role: 'bridge', ranks: 1, req: v.req, all: true, x, y, size: NODE_R + 1 });
  }
  NODES = placed;
  BY_ID = new Map(NODES.map((n) => [n.id, n]));
  THEOREMS = cx.theorems.map((t) => ({ id: t.id, name: t.name, text: effectText(t.effect), branches: t.sectors, cost: t.axioms }));
  EDGES = buildEdges();
}

// ---- what the engine says now (set from the view at each render) ----
type State = 'owned' | 'partial' | 'buyable' | 'open' | 'locked' | 'gate-locked';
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
  states: {} as Record<string, State>,
  blocks: {} as Record<string, string | null>,
  theorems: new Set<string>(),
  /** Theorems learned in the active setup. */
  activeTheorems: new Set<string>(),
  /** Theorems the engine says can be learned now. */
  canLearn: new Set<string>(),
  flash: null as string | null,
};
function refresh(cx: CortexView): void {
  live.ranks = {};
  live.picks = {};
  live.activeRanks = {};
  live.activePicks = {};
  live.pending = {};
  live.states = {};
  live.blocks = {};
  for (const n of cx.nodes) {
    if (n.rank > 0) live.ranks[n.id] = n.rank;
    if (n.pick !== null) live.picks[n.id] = n.pick;
    if (n.active_rank > 0) live.activeRanks[n.id] = n.active_rank;
    if (n.active_pick !== null) live.activePicks[n.id] = n.active_pick;
    if (n.pending) live.pending[n.id] = n.pending;
    live.states[n.id] = n.state === 'gate_locked' ? 'gate-locked' : n.state;
    live.blocks[n.id] = n.remove_blocked;
  }
  live.theorems = new Set(cx.theorems.filter((t) => t.learned).map((t) => t.id));
  live.activeTheorems = new Set(cx.theorems.filter((t) => t.active).map((t) => t.id));
  live.canLearn = new Set(cx.theorems.filter((t) => t.can_learn).map((t) => t.id));
}
const rank = (id: string) => live.ranks[id] ?? 0;
const fullIn = (id: string) => {
  const n = BY_ID.get(id);
  return !!n && n.kind !== 'gate' && rank(id) >= n.ranks;
};
const owned = (n: Node) => rank(n.id) > 0;
/** The rank drawn: the build's, or the active one while a removal is pending (it still works). */
const drawRank = (id: string) => Math.max(rank(id), live.activeRanks[id] ?? 0);
/** The part drawn lit: the build's pick, or the active one while a removal is pending. */
const drawPick = (id: string): number | undefined => live.picks[id] ?? live.activePicks[id];
const stateOf = (n: Node): State => live.states[n.id] ?? 'locked';
const fmt = (x: number) => Math.round(x).toLocaleString('en-US');
const num = (x: string) => Number(x);

/** The tooltip's status line for a node (or one part of a split socket). */
function why(n: Node, st: State, tpFree: number, part: number | null): string {
  const parentName = (id: string) => {
    const p = BY_ID.get(id);
    if (!p) return id;
    const r = rank(id);
    return `${p.name}${p.ranks > 1 && r > 0 ? ` (${r}/${p.ranks})` : ''}`;
  };
  const pick = live.picks[n.id];
  switch (st) {
    case 'owned':
      if (n.parts && part !== null && part !== pick) return `Click to switch from ${n.parts[pick].name} to this part, free. Right-click frees the socket.`;
      if (n.parts) return 'Lit. Click another part to switch, free; right-click to remove.';
      return n.kind === 'end' ? 'Owned: it granted an Axiom. Right-click to remove.' : 'Owned. Right-click to remove.';
    case 'gate-locked':
      return 'Locked: no rule opens a story gate yet.';
    case 'locked':
      return `Locked: needs ${n.req.map(parentName).join(n.all ? ' and ' : ' or ')} at full rank.`;
    case 'partial':
      return tpFree < 1 ? 'No free talent point for the next rank.' : 'Click for the next rank. Its children open at full rank.';
    case 'open':
      return 'Open, but no free talent point.';
    default:
      return n.parts ? 'Click a part to take it; the others stay dim, and a click switches to one later, free.' : n.ranks > 1 ? 'Click to buy. Fill every rank to open what lies beyond.' : 'Click to buy.';
  }
}

// ---- geometry ----
const f1 = (x: number) => x.toFixed(1);
/** A sector's color: a CSS token, set per theme (CSS, below). */
const color = (sectorId: string) => `var(--cx-${sectorId})`;
const pt = ([x, y]: [number, number]) => `${f1(x)} ${f1(y)}`;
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

/** One line per prerequisite: `d` runs from `from` (null: the core) to `to`, `back` the other way. */
type Edge = { key: string; from: Node | null; to: Node; d: string; back: string; color: string };
function edgePath(from: Node | null, to: Node): string {
  if (!from) {
    const a = (Math.atan2(to.y, to.x) * 180) / Math.PI;
    return `M ${pt(at(CORE_R - 4, a))} L ${f1(to.x)} ${f1(to.y)}`;
  }
  if (from.ring && to.ring) return ringArc(from, to);
  return `M ${f1(from.x)} ${f1(from.y)} L ${f1(to.x)} ${f1(to.y)}`;
}
/** An arc along Serenity's loop. */
function ringArc(a: Node, b: Node): string {
  const [cx, cy] = world(0, [LOOP[0], LOOP[1]]);
  const cross = (a.x - cx) * (b.y - cy) - (a.y - cy) * (b.x - cx);
  return `M ${f1(a.x)} ${f1(a.y)} A ${LOOP[2]} ${LOOP[2]} 0 0 ${cross > 0 ? 1 : 0} ${f1(b.x)} ${f1(b.y)}`;
}
function buildEdges(): Edge[] {
  const out: Edge[] = [];
  const seen = new Set<string>();
  for (const n of NODES) {
    if (n.kind === 'gate') continue;
    if (n.req.length === 0) out.push({ key: `core>${n.id}`, from: null, to: n, d: edgePath(null, n), back: '', color: color(n.sector) });
    for (const pid of n.req) {
      const p = BY_ID.get(pid)!;
      // A link that is a prerequisite both ways is one line.
      const pair = [pid, n.id].sort().join('|');
      if (seen.has(pair)) continue;
      seen.add(pair);
      out.push({ key: `${pid}>${n.id}`, from: p, to: n, d: edgePath(p, n), back: edgePath(n, p), color: color(p.sector) });
    }
  }
  return out;
}
/**
 * Lit: a prerequisite at full rank (or the core) and the node it opens owned. A link that is a
 * prerequisite both ways (Serenity's loop, Vigilance's rungs) lights from either end; the
 * path to draw runs the way it lit, so its pulse flows into the node it opened.
 */
function edgeLit(e: Edge): string | null {
  // Drawn ranks: a node pending removal still works, so its lines stay lit (224).
  const lit = (x: Node) => drawRank(x.id) > 0;
  const fullDrawn = (x: Node) => x.kind !== 'gate' && drawRank(x.id) >= x.ranks;
  if (!e.from) return lit(e.to) ? e.d : null;
  const way = (a: Node, b: Node) => b.req.includes(a.id) && fullDrawn(a) && lit(b);
  return way(e.from, e.to) ? e.d : way(e.to, e.from) ? e.back : null;
}
/** Whether an edge joins `n` and its prerequisite `p` (either way round: a loop or rung link may be stored from `n`). */
const joins = (e: Edge, n: Node, p: string) => (e.to === n && e.from?.id === p) || (e.from === n && e.to.id === p);

// ---- the frame and the decoration outside it, drawn once (055) ----
/** A small seeded generator, so the decoration is the same on every load and screenshot. */
function rng(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const dot = ([x, y]: [number, number], r: number) => `M ${f1(x - r)} ${f1(y)} a ${r} ${r} 0 1 0 ${f1(2 * r)} 0 a ${r} ${r} 0 1 0 ${f1(-2 * r)} 0 `;
/** The bezel's tick marks: fine ones every 2 degrees on its outer edge, longer every 10, and a fine row on its inner edge. */
function bezelTicks(): { minor: string; major: string; inner: string } {
  let [minor, major, inner] = ['', '', ''];
  for (let k = 0; k < 360; k += 2) {
    if (k % 10 === 0) major += `M ${pt(at(BEZEL_OUT - 12, k))} L ${pt(at(BEZEL_OUT - 2, k))} `;
    else minor += `M ${pt(at(BEZEL_OUT - 7, k))} L ${pt(at(BEZEL_OUT - 2, k))} `;
    if (k % 4 === 0) inner += `M ${pt(at(BEZEL_IN + 2, k))} L ${pt(at(BEZEL_IN + 6, k))} `;
  }
  return { minor, major, inner };
}
/**
 * The corona: short dendrite-like filaments growing out of the bezel, each in the color of the
 * sector it leaves. Every step and twig heads within 80 degrees of its root's outward line, so
 * each point lies further out than CORONA_IN along that line: nothing reaches inside the bezel.
 */
function coronaPaths(): { sector: string; d: string; tips: string }[] {
  const r = rng(55);
  const out = SECTORS.map((s) => ({ sector: s.id, d: '', tips: '' }));
  for (let k = 0; k < CORONA_COUNT; k++) {
    const a = (360 * (k + r() * 0.8)) / CORONA_COUNT;
    const i = Math.floor((((a + 90 + SPAN / 2) % 360) + 360) % 360 / SPAN);
    const o = out[i];
    const len = CORONA_LEN[0] + r() * (CORONA_LEN[1] - CORONA_LEN[0]);
    let p = at(CORONA_IN, a);
    let dir = a + (r() - 0.5) * 20;
    o.d += `M ${pt(p)}`;
    for (let s = 0; s < 3; s++) {
      dir = Math.max(a - 40, Math.min(a + 40, dir + (r() - 0.5) * 30));
      p = [p[0] + (len / 3) * Math.cos(rad(dir)), p[1] + (len / 3) * Math.sin(rad(dir))];
      o.d += ` L ${pt(p)}`;
      if (s < 2 && r() < (s === 0 ? 0.3 : 0.6)) {
        const td = dir + (r() < 0.5 ? -1 : 1) * (25 + r() * 15);
        const tl = len * (s === 0 ? 0.45 : 0.32);
        const tp: [number, number] = [p[0] + tl * Math.cos(rad(td)), p[1] + tl * Math.sin(rad(td))];
        o.d += ` M ${pt(p)} L ${pt(tp)} M ${pt(p)}`;
      }
    }
    if (r() < 0.35) o.tips += dot(p, 1.6);
  }
  return out;
}
/**
 * The background: sparse neurons (a soma and a few branching dendrites) with synapse traces
 * between near neighbors, all outside DECO_MIN_R. Somas sit at least 70 further out and a
 * dendrite reaches at most 60, and a trace is kept only if every sampled point clears it.
 */
function neuralField(): { somas: string; dendrites: string; traces: string; boutons: string; pulses: string[] } {
  const r = rng(553);
  const somas: [number, number][] = [];
  for (let tries = 0; somas.length < 90 && tries < 6000; tries++) {
    const p: [number, number] = [(r() * 2 - 1) * 1700, (r() * 2 - 1) * 1000];
    if (Math.hypot(p[0], p[1]) < DECO_MIN_R + 70) continue;
    if (somas.some((q) => Math.hypot(q[0] - p[0], q[1] - p[1]) < 165)) continue;
    somas.push(p);
  }
  let [soma, dendrites, traces, boutons] = ['', '', '', ''];
  for (const p of somas) {
    soma += dot(p, 2.6 + r() * 2.4);
    const arms = 3 + Math.floor(r() * 3);
    for (let k = 0; k < arms; k++) {
      let dir = (360 * (k + r() * 0.7)) / arms;
      let q = p;
      dendrites += `M ${pt(q)}`;
      for (let s = 0; s < 3; s++) {
        dir += (r() - 0.5) * 50;
        q = [q[0] + 13 * Math.cos(rad(dir)), q[1] + 13 * Math.sin(rad(dir))];
        dendrites += ` L ${pt(q)}`;
        if (s === 1 && r() < 0.45) {
          const td = dir + (r() < 0.5 ? -1 : 1) * 40;
          dendrites += ` M ${pt(q)} L ${pt([q[0] + 9 * Math.cos(rad(td)), q[1] + 9 * Math.sin(rad(td))])} M ${pt(q)}`;
        }
      }
    }
  }
  const pulses: string[] = [];
  const seen = new Set<string>();
  somas.forEach((p, i) => {
    const near = somas
      .map((q, j) => ({ j, d: Math.hypot(q[0] - p[0], q[1] - p[1]) }))
      .filter((e) => e.j !== i && e.d < 330)
      .sort((x, y) => x.d - y.d)
      .slice(0, 2);
    for (const { j, d } of near) {
      const key = [i, j].sort((x, y) => x - y).join('-');
      if (seen.has(key)) continue;
      seen.add(key);
      const q = somas[j];
      const bend = (r() - 0.5) * 0.5 * d;
      const c: [number, number] = [(p[0] + q[0]) / 2 - ((q[1] - p[1]) / d) * bend, (p[1] + q[1]) / 2 + ((q[0] - p[0]) / d) * bend];
      const on = (t: number): [number, number] => [
        (1 - t) * (1 - t) * p[0] + 2 * t * (1 - t) * c[0] + t * t * q[0],
        (1 - t) * (1 - t) * p[1] + 2 * t * (1 - t) * c[1] + t * t * q[1],
      ];
      if (Array.from({ length: 21 }, (_, k) => on(k / 20)).some(([x, y]) => Math.hypot(x, y) < DECO_MIN_R)) continue;
      const path = `M ${pt(p)} Q ${pt(c)} ${pt(q)} `;
      traces += path;
      boutons += dot(on(0.9), 2);
      if (seen.size % 4 === 0) pulses.push(path);
    }
  });
  return { somas: soma, dendrites, traces, boutons, pulses };
}
const TICKS = bezelTicks();
const CORONA = coronaPaths();
const FIELD = neuralField();

// ---- the takeover ----

export const cortexTakeover: Takeover = {
  id: 'cortex',
  label: 'Cortex',
  title: <>The Cortex</>,
  bleed: true,
  shown: (s) => !!s.view.cortex,
  render: (s) => <Cortex s={s} />,
};

/** Debug grants of Insight (a cheat: shown only while Cheats are on). */
const GRANTS = [100, 1_000, 10_000];

type Hover = { id: string; part: number | null };
/** A hovered locked node's prerequisite: at full rank, or still missing. */
type Need = 'have' | 'miss';

function Cortex({ s }: { s: Store }) {
  const cx = s.view.cortex!;
  layout(cx);
  refresh(cx);
  // Sectors a hovered Theorem lights, and the node under the pointer: the view's own state,
  // so closing it mid-hover leaves nothing lit.
  const [lit, setLit] = useState<string[]>([]);
  const [hover, setHover] = useState<Hover | null>(null);
  const [refusal, setRefusal] = useState<{ id: string; text: string } | null>(null);
  const [slot, setSlot] = useState(0);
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
  const tpFree = cx.free;
  const nextCost = num(cx.next_cost);
  const axEarned = cx.axioms;
  const axFree = cx.axioms_free;
  const say = (text: string) => {
    live.flash = text;
    redraw();
  };

  // What the next retirement does to a node now, read from the view the action left (224).
  const pendingAfter = (id: string) => store.view.cortex?.nodes.find((x) => x.id === id)?.pending ?? null;
  const add = (n: Node, part: number | null) => {
    setRefusal(null);
    // An owned split socket (or Rhetoric's fan) switches to a dim part in one click, free: it
    // stays owned whichever part is lit, so nothing beyond it is stranded.
    if (n.parts && part !== null && owned(n)) {
      if (live.picks[n.id] === part) return;
      const from = n.parts[live.picks[n.id]].name;
      if (act({ type: 'cortex_add', node: n.id, part }))
        say(pendingAfter(n.id) === 'switching' ? `Switching ${from} to ${n.parts[part].name} at your next retirement` : `Switched to ${n.parts[part].name}`);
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
      return say(`Kept ${nm}: its removal is cancelled`);
    }
    if (after === 'adding') return say(`Queued ${nm}: it waits for a free point or your next retirement`);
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
    if (!act({ type: 'cortex_remove', node: n.id })) return;
    say(pendingAfter(n.id) === 'removing' ? `Removing ${nm} at your next retirement: it works until then` : `Took back the queued ${nm}`);
  };
  const learn = (t: Theorem) => {
    if (!live.canLearn.has(t.id)) return;
    if (!act({ type: 'cortex_learn', theorem: t.id })) return;
    const now = store.view.cortex?.theorems.find((x) => x.id === t.id)?.active;
    say(now ? `Learned ${t.name}` : `Learning ${t.name} at your next retirement`);
  };
  const respec = () => {
    if (act({ type: 'cortex_respec' })) say('Respec queued: every talent point and Axiom comes back at your next retirement, free');
  };
  const setups = cx.loadouts;
  const pickSlot = setups.find((l) => l.loadout === slot) ?? setups[0] ?? null;
  const saveSetup = () => {
    if (pickSlot && act({ type: 'save_cortex', loadout: pickSlot.loadout })) say(`Saved this setup into ${pickSlot.name}`);
  };
  const loadSetup = () => {
    if (!pickSlot?.has_setup) return;
    if (pickSlot.blocked) return say(`Can’t load: ${pickSlot.blocked}`);
    if (act(pickSlot.load)) say(`Queued ${pickSlot.name}’s setup for your next retirement (a free respec)`);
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
  // pointer nor any of a hovered locked node's outlined prerequisites: beside the pointer, or
  // just past the outlined nodes when they crowd it.
  const place = () => {
    const tree = treeRef.current;
    const tip = tipRef.current;
    if (!tree || !tip || !pointer.current) return;
    const b = tree.getBoundingClientRect();
    const core = tree.querySelector('[data-testid="cortex-core"]')!.getBoundingClientRect();
    const [mx, my] = [pointer.current[0] - b.left, pointer.current[1] - b.top];
    const [cx, cy] = [core.left + core.width / 2 - b.left, core.top + core.height / 2 - b.top];
    const [w, h] = [tip.offsetWidth, tip.offsetHeight];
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
    tip.style.transform = `translate(${Math.round(Math.max(4, Math.min(x, b.width - w - 4)))}px, ${Math.round(Math.max(4, Math.min(y, b.height - h - 4)))}px)`;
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
    const fit = () => main.style.setProperty('--cx-scale', String(Math.min(tree.clientWidth, tree.clientHeight) / (2 * VIEW)));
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
  // A hovered locked node shows why: each prerequisite outlined, `have` at full rank, `miss` not.
  const needLock = hn && stateOf(hn) === 'locked' ? hn : null;
  const need: Record<string, Need> = {};
  for (const p of needLock?.req ?? []) need[p] = fullIn(p) ? 'have' : 'miss';
  return (
    <div class="cx-root" data-testid="cortex">
      <style>{CSS}</style>
      <div class="cx-bar">
        <span title="Insight is kept across retirements; a fall resets it, and the next timeline starts with a share of the best timeline's">
          Insight <b id="cortex-insight">{held(cx.insight)}</b> <span class="cx-dim">×{num(cx.yield_mult).toFixed(3).replace(/\.?0+$/, '')} yield</span>
        </span>
        <span>
          Talent points <b id="cortex-tp">{tpFree}</b> <span class="cx-dim">free of {cx.points}</span>
        </span>
        {cx.pending && (
          <span
            class="cx-queued"
            data-testid="cortex-queued"
            title="Removals keep working until your next retirement and their points return only then; an addition waits for a free point or your next retirement, and starts the first day it can. Re-adding a talent being removed cancels its removal."
          >
            Queued for your next retirement · <span class="cx-dim">working now</span> <b>{cx.active_spent}</b> <span class="cx-dim">spent,</span>{' '}
            <b>{cx.free_now}</b> <span class="cx-dim">free · in the build</span> <b>{cx.spent}</b> <span class="cx-dim">spent,</span> <b>{cx.free}</b>{' '}
            <span class="cx-dim">free</span>
          </span>
        )}
        <span title={`The next talent point comes at ${fmt(nextCost)} more Insight than the last: points come from Insight held, so spending one costs no Insight`}>
          Next <b id="cortex-next">{held(cx.to_next)}</b>{' '}
          <span class="cx-track">
            <span class="cx-fill" style={{ width: `${nextCost > 0 ? (100 * num(cx.next_progress)) / nextCost : 0}%` }} />
          </span>
        </span>
        <span>
          Axioms <b id="cortex-axioms">{axFree}</b> <span class="cx-dim">free of {axEarned}</span>
        </span>
        <span class="cx-actions">
          {s.cheatsEnabled &&
            GRANTS.map((g) => (
              <button type="button" key={g} id={`cortex-grant-${g}`} class="cx-btn" title="Cheat: grant Insight" onClick={() => act({ type: 'cheat', cheat: { kind: 'grant', resource: 'insight', amount: `${g}` } })}>
                +{fmt(g)}
              </button>
            ))}
          <button type="button" id="cortex-respec" class="cx-btn cx-danger" onClick={respec}>
            Respec
          </button>
        </span>
        <span class="cx-gates" data-testid="cortex-loadouts">
          <span class="cx-dim">Loadout:</span>
          {setups.length === 0 ? (
            <span class="cx-dim">save a program in the Programs view first</span>
          ) : (
            <>
              <select id="cortex-slot" value={pickSlot?.loadout ?? 0} onChange={(e) => setSlot(Number((e.target as HTMLSelectElement).value))}>
                {setups.map((l) => (
                  <option key={l.loadout} value={l.loadout}>
                    {l.name}
                    {l.has_setup ? ` (${l.points} pts)` : ''}
                  </option>
                ))}
              </select>
              <button type="button" id="cortex-save" class="cx-btn" onClick={saveSetup} title="Saves this Cortex setup into the loadout">
                Save setup
              </button>
              <button
                type="button"
                id="cortex-load"
                class="cx-btn"
                onClick={loadSetup}
                aria-disabled={!pickSlot?.has_setup || !!pickSlot?.blocked}
                title={!pickSlot?.has_setup ? 'No setup saved in this loadout' : (pickSlot.blocked ?? 'Queues its setup for your next retirement: a free respec')}
              >
                Load setup
              </button>
            </>
          )}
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
                bezel every drawn line is a prerequisite (the floors' tints tell the sectors apart). */}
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
            {/* Links, one per prerequisite: dim traces, or glowing outward from the core once bought. */}
            {EDGES.map((e) => {
              const lit = edgeLit(e);
              const on = lit !== null;
              const d = lit ?? e.d;
              return (
                <g
                  key={e.key}
                  class={`cx-edge${on ? ' cx-on' : ''}${e.to.kind === 'bridge' ? ' cx-feed' : ''}`}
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
            {/* A hovered locked node's way in: the lines from its prerequisites, cased so they read
                apart from any trace, solid from one at full rank, dotted from one still missing. */}
            {needLock &&
              EDGES.filter((e) => needLock.req.some((p) => joins(e, needLock, p))).map((e) => {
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
              <text class="cx-core-num" y="10" id="cortex-core-tp">
                {tpFree}
              </text>
              <text class="cx-core-sub" y="30">
                FREE POINTS
              </text>
              <text class="cx-core-ax" y="-30">
                ◆ {axFree}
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
            {live.flash ??
              'Left-click adds a point (at once while one is free now), right-click takes one back, free: a removal works until your next retirement. Every talent’s effect is a placeholder.'}
          </p>
        </div>
        <aside class="cx-side">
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
                    class={`cx-plaque${have ? ' cx-have' : ''}${have !== works ? ' cx-plaque-pending' : ''}${can ? ' cx-can' : ''}${unified ? ' cx-unified' : ''}`}
                    data-theorem={t.id}
                    data-learned={have ? '1' : '0'}
                    data-active={works ? '1' : '0'}
                    aria-disabled={!can}
                    onMouseEnter={light(t.branches)}
                    onMouseLeave={light([])}
                    onFocus={light(t.branches)}
                    onBlur={light([])}
                    onClick={() => learn(t)}
                  >
                    <span class="cx-rivet cx-rivet-l" />
                    <span class="cx-rivet cx-rivet-r" />
                    <span class="cx-plaque-studs">
                      {t.branches.map((b) => (
                        <span key={b} class="cx-stud" style={{ background: color(b) }} title={sectorOf(b).name} />
                      ))}
                    </span>
                    <span class="cx-plaque-name">{(t.name)}</span>
                    <span class="cx-plaque-text">{t.text}</span>
                    <span class="cx-plaque-cost">
                      {have && !works ? (
                        'Learned: works at your next retirement'
                      ) : have ? (
                        'Learned'
                      ) : works ? (
                        'Unlearned at your next retirement: works until then'
                      ) : (
                        <>
                          {'◆'.repeat(t.cost)} <span class="cx-dim">{can ? 'learn' : `${t.cost} Axioms`}</span>
                        </>
                      )}
                    </span>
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
  /** Set when it is a prerequisite of the hovered locked node. */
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
  const drawSt: State = pend === 'removing' && st !== 'owned' ? (n.kind !== 'gate' && dr >= n.ranks ? 'owned' : 'partial') : st;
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
          const [gx, gy] = partMid(n, i, r * (n.parts!.length === 3 ? 0.5 : 0.48));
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
              {glyph(pp.glyph, n.parts!.length === 3 ? 15 : 14, gx, gy)}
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
        {glyph(n.kind === 'gate' && drawSt !== 'owned' ? 'lock' : n.glyph, r * (n.kind === 'end' ? 1.1 : 1.15))}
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
      class={`cx-node cx-${n.kind} cx-${drawSt}${pend ? ` cx-pend-${pend}` : ''}${hover !== undefined ? ' cx-hover' : ''}${refused ? ' cx-refused' : ''}`}
      transform={`translate(${f1(n.x)} ${f1(n.y)})`}
      style={{ color: c }}
      data-node={n.id}
      data-state={st}
      data-pending={pend ?? ''}
      data-rank={rank(n.id)}
      data-active-rank={activeRank}
      data-pick={pick ?? ''}
      data-req={n.req.join(' ')}
      data-r={r}
      data-need={need ?? ''}
      role="button"
      tabIndex={0}
      aria-label={`${n.name}: ${n.parts ? n.parts.map((pp) => pp.name).join(' / ') : n.text}`}
      onMouseLeave={onLeave}
      onContextMenu={ctx}
      onFocus={(e) => {
        onFocusAt(e.currentTarget as Element);
        onEnter(n.parts ? (pick ?? 0) : null);
      }}
      onBlur={onLeave}
      onKeyDown={(e) => {
        // Kept here: the page's own keys (space pauses) must not see them.
        const k = n.parts?.length ?? 0;
        const cur = typeof hover === 'number' ? hover : 0;
        if (e.key === 'Enter' || e.key === ' ') onAdd(k ? cur : null);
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
      {(n.kind === 'end' || n.kind === 'gate') && drawSt === 'owned' && (
        <g class="cx-axiom-badge" transform={`translate(${f1(r * 0.75)} ${f1(-r * 0.75)})`}>
          <path d="M 0 -6 L 6 0 L 0 6 L -6 0 Z" />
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

/** The tooltip: name, ranks, effect, cost, and why it's locked or refused. */
function Tip({ n, part, st, tpFree, refusal }: { n: Node; part: number | null; st: State; tpFree: number; refusal: string | null }) {
  const s = sectorOf(n.sector);
  const pp = n.parts && part !== null ? n.parts[part] : null;
  const kind =
    n.kind === 'bridge'
      ? `Bridge · ${s.name} and ${nextSector(n.sector).name}`
      : `${s.name} · ${s.shape} · ${n.kind === 'end' ? 'end node: grants an Axiom' : n.kind === 'gate' ? 'story gate: stays locked for now' : n.role}`;
  const cost = n.kind === 'gate' ? `Opens with the story beat ${n.beat} (not yet in the game)` : n.parts ? '1 talent point, one part lit at a time (switching is free)' : n.ranks > 1 ? `1 talent point a rank, ${n.ranks} ranks` : '1 talent point';
  const pend = live.pending[n.id];
  const removing = pend === 'removing';
  // A talent pending removal: a click on it keeps it (re-adding cancels the removal).
  const keep = removing && (st === 'buyable' || (st === 'partial' && tpFree >= 1));
  const line = refusal ?? (keep ? 'Click to keep it: that cancels the removal.' : why(n, st, tpFree, part));
  const activePick = live.activePicks[n.id];
  // What the next retirement does here (224), above the status line.
  const pendLine =
    pend === 'removing'
      ? 'Removing at your next retirement: works until then.'
      : pend === 'adding'
        ? 'Adding: waits for a free point or your next retirement.'
        : pend === 'switching'
          ? `Switching at your next retirement${n.parts && activePick !== undefined ? `: ${n.parts[activePick].name} works until then` : ''}.`
          : null;
  const switchable = !!n.parts && st === 'owned' && part !== null && part !== live.picks[n.id];
  const tone = refusal ? 'cx-tip-bad' : keep || st === 'buyable' || (st === 'partial' && tpFree >= 1) || switchable ? 'cx-tip-ok' : st === 'owned' ? 'cx-tip-own' : 'cx-tip-muted';
  return (
    <>
      <div class="cx-tip-kind" style={{ color: n.kind === 'bridge' ? undefined : `color-mix(in srgb, ${color(s.id)} var(--cx-ink-mix), var(--cx-strong))` }}>
        {kind}
      </div>
      <div class="cx-tip-name">{(pp ? pp.name : n.name)}</div>
      {n.parts && (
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
      <div class="cx-tip-text">{(pp ? pp.text : n.text)}</div>
      <div class="cx-tip-cost">Cost: {cost}</div>
      {pendLine && (
        <div class={`cx-tip-pend cx-tip-pend-${pend}`} data-testid="cortex-tip-pending">
          {pendLine}
        </div>
      )}
      <div class={`cx-tip-why ${tone}`} data-testid="cortex-tip-why">
        {line}
      </div>
      <div class="cx-tip-ph">Placeholder effect: real talents come later</div>
    </>
  );
}

// The Cortex follows the app's theme (Matt, 053): contrast first, on a plain solid ground inside
// the rim; decoration only outside the bezel (Matt, 055). Every color is a `--cx-*` token: the light block is the default (as the app's
// is), the dark block overrides it; sector colors are tokens too, re-tuned for each ground.
const CSS = `
.cx-root {
  --cx-bg: #efede8; --cx-text: #211f1b; --cx-dim: #5f5a52; --cx-strong: #14120f;
  --cx-bar-bg: #e4e1da; --cx-bar-line: #cdc8bd; --cx-num: #8f5600;
  --cx-btn-bg: #faf9f6; --cx-btn-line: #b9b3a8; --cx-accent: #b86e00; --cx-danger: #b4352c; --cx-track: #d6d1c7;
  --cx-serenity: #2f6bc9; --cx-logistics: #b86e00; --cx-logic: #23864a; --cx-rhetoric: #c8433a; --cx-vigilance: #7b4bc0;
  --cx-floor-a: 0.07; --cx-floor-lit-a: 0.16;
  --cx-sock: #fbfaf7; --cx-bezel: #8c867c; --cx-locked-fill: #e7e4de; --cx-locked-bezel: #b5afa4; --cx-locked-a: 0.55;
  --cx-other-fill: #ebe8e2; --cx-part-hov: #f6ead6;
  --cx-edge: #a39d92; --cx-feed-a: 0.55;
  --cx-glow-a: 0.4; --cx-hi-mix: 62%; --cx-fill-edge-a: 0.85; --cx-e-glow-a: 0.18; --cx-pulse: #ffffff;
  --cx-owned-glyph: #ffffff; --cx-owned-ring: #ffffff; --cx-hover: #14120f; --cx-refused: #c62828;
  --cx-flash-bg: rgb(251 250 247 / 92%); --cx-flash-line: #cdc8bd; --cx-flash-text: #7a4800;
  --cx-tip-bg: #fdfcfa; --cx-tip-line: #b9b3a8; --cx-tip-shadow: rgb(0 0 0 / 22%); --cx-tip-text: #2b2823; --cx-tip-sep: #e0dbd2;
  --cx-tip-pick-bg: #8f5600; --cx-tip-pick-text: #ffffff; --cx-ink-mix: 70%;
  --cx-ok: #1f7a42; --cx-own: #8f5600; --cx-muted: #625d55; --cx-bad: #b4352c; --cx-ph: #7d776d;
  --cx-brass-bg: linear-gradient(180deg, #f6ecd6 0%, #ecdfc2 100%); --cx-brass-line: #b89a5e;
  --cx-brass-inset: #f6ecd6; --cx-brass-inner: #d2bb88; --cx-brass-text: #4f4126; --cx-brass-name: #3d2d0e; --cx-brass-sub: #6b5c40;
  --cx-brass-cost: #8f5600; --cx-brass-hover: #a5823f; --cx-brass-can: #a5823f;
  --cx-brass-have-bg: linear-gradient(180deg, #f6d991 0%, #eac36a 100%); --cx-brass-have-line: #8f5600; --cx-brass-have-inset: #eac36a;
  --cx-brass-have-text: #3d2d0e; --cx-rivet: radial-gradient(circle at 35% 35%, #fff4d8, #a5823f); --cx-stud-line: #4f4126;
  --cx-bezel-edge: #d9c393; --cx-bezel-mid: #f2e6c8; --cx-bezel-line: #9c7b3c; --cx-bezel-tick: #8a6a2e; --cx-bezel-stud: #b8924a;
  --cx-corona-a: 0.42; --cx-corona-lit-a: 0.8;
  --cx-field: #8d7d62; --cx-field-a: 0.5; --cx-field-pulse: #b86e00; --cx-vignette: rgb(120 100 70 / 20%);
  --cx-case-frame: linear-gradient(180deg, #ead9ad 0%, #cfb06f 48%, #b8954f 100%); --cx-case-line: #8a6a2e;
  --cx-case-well: linear-gradient(180deg, #e4dece 0%, #ece8de 100%); --cx-case-well-shade: rgb(70 50 15 / 30%);
  --cx-case-shadow: rgb(70 50 15 / 24%); --cx-case-hi: rgb(255 248 228 / 80%);
  --cx-plate-bg: linear-gradient(180deg, #f8ebc6 0%, #e2c88f 100%); --cx-plate-text: #3d2d0e;
}
:root[data-theme='dark'] .cx-root {
  --cx-bg: #15181d; --cx-text: #d8dee6; --cx-dim: #8b97a3; --cx-strong: #f1f4f7;
  --cx-bar-bg: #0f1216; --cx-bar-line: #262e37; --cx-num: #ffd27a;
  --cx-btn-bg: #1d242c; --cx-btn-line: #3a4652; --cx-accent: #f5a524; --cx-danger: #f28b82; --cx-track: #262e37;
  --cx-serenity: #8ab4f8; --cx-logistics: #f5a524; --cx-logic: #62d98b; --cx-rhetoric: #f28b82; --cx-vigilance: #c39bf0;
  --cx-floor-a: 0.045; --cx-floor-lit-a: 0.11;
  --cx-sock: #0c0f13; --cx-bezel: #64717e; --cx-locked-fill: #111419; --cx-locked-bezel: #343e48; --cx-locked-a: 0.45;
  --cx-other-fill: #0e1115; --cx-part-hov: #1f2a36;
  --cx-edge: #4a5662; --cx-feed-a: 0.5;
  --cx-glow-a: 0.55; --cx-hi-mix: 0%; --cx-fill-edge-a: 0.7; --cx-e-glow-a: 0.22; --cx-pulse: #ffffff;
  --cx-owned-glyph: #0a0f15; --cx-owned-ring: #ffffff; --cx-hover: #ffffff; --cx-refused: #ff6b6b;
  --cx-flash-bg: rgb(10 12 15 / 85%); --cx-flash-line: #2f3944; --cx-flash-text: #ffd27a;
  --cx-tip-bg: #1a2028; --cx-tip-line: #3f4c59; --cx-tip-shadow: rgb(0 0 0 / 60%); --cx-tip-text: #d8dee6; --cx-tip-sep: #2c3742;
  --cx-tip-pick-bg: #ffd27a; --cx-tip-pick-text: #0a0f15; --cx-ink-mix: 100%;
  --cx-ok: #7ee2a0; --cx-own: #ffd27a; --cx-muted: #9aa8b5; --cx-bad: #ff8a80; --cx-ph: #75828e;
  --cx-brass-bg: linear-gradient(180deg, #2a2418 0%, #1b1710 55%, #15120c 100%); --cx-brass-line: #5a4a2a;
  --cx-brass-inset: #15120c; --cx-brass-inner: #3d3220; --cx-brass-text: #cfc6b2; --cx-brass-name: #e8d6a6; --cx-brass-sub: #a89e88;
  --cx-brass-cost: #ffd27a; --cx-brass-hover: #8a7040; --cx-brass-can: #c9a45c;
  --cx-brass-have-bg: linear-gradient(180deg, #4a3a18 0%, #2e2410 60%, #1f180b 100%); --cx-brass-have-line: #ffd27a; --cx-brass-have-inset: #1f180b;
  --cx-brass-have-text: #f3e6c4; --cx-rivet: radial-gradient(circle at 35% 35%, #d6c08a, #5a4a2a); --cx-stud-line: #0b1016;
  --cx-bezel-edge: #17130c; --cx-bezel-mid: #2b2416; --cx-bezel-line: #6b5630; --cx-bezel-tick: #a08550; --cx-bezel-stud: #a5823f;
  --cx-corona-a: 0.3; --cx-corona-lit-a: 0.7;
  --cx-field: #7d8d9c; --cx-field-a: 0.26; --cx-field-pulse: #c9a45c; --cx-vignette: rgb(0 0 0 / 42%);
  --cx-case-frame: linear-gradient(180deg, #5c4b2a 0%, #3b3019 48%, #2a2212 100%); --cx-case-line: #7a6236;
  --cx-case-well: linear-gradient(180deg, #0f1216 0%, #13161b 100%); --cx-case-well-shade: rgb(0 0 0 / 60%);
  --cx-case-shadow: rgb(0 0 0 / 55%); --cx-case-hi: rgb(214 192 138 / 30%);
  --cx-plate-bg: linear-gradient(180deg, #6e5a32 0%, #43361d 100%); --cx-plate-text: #f3e2b4;
}
.cx-root { display: flex; flex-direction: column; height: 100%; min-height: 0; color: var(--cx-text); background: var(--cx-bg);
  --cx-name-size: 21px; --cx-name-track: 7px; }
.cx-bar { display: flex; flex-wrap: wrap; align-items: center; gap: 3px 18px; padding: 5px 12px;
  background: var(--cx-bar-bg); border-bottom: 1px solid var(--cx-bar-line); font-size: 13px; }
.cx-bar b { font-family: var(--font-mono); color: var(--cx-num); }
.cx-dim { color: var(--cx-dim); }
.cx-actions { display: flex; gap: 5px; }
.cx-btn { background: var(--cx-btn-bg); color: var(--cx-text); border: 1px solid var(--cx-btn-line); border-radius: 3px; padding: 1px 8px; font-size: 12px; cursor: pointer; }
.cx-btn:hover { border-color: var(--cx-accent); }
.cx-danger { color: var(--cx-danger); }
.cx-gates { display: flex; gap: 10px; align-items: center; margin-left: auto; font-size: 12px; }
.cx-track { display: inline-block; width: 60px; height: 6px; background: var(--cx-track); border-radius: 3px; vertical-align: middle; overflow: hidden; }
.cx-fill { display: block; height: 100%; background: var(--cx-accent); }
/* The Theorem case on the left, the wheel on the right. The vignette darkens toward the edges,
   clear out to just past the corona (the wheel's on-screen scale times a wheel radius). */
.cx-main { flex: 1; min-height: 0; display: grid; --cx-side-w: 312px; grid-template-columns: var(--cx-side-w) minmax(0, 1fr);
  background: radial-gradient(circle farthest-corner at calc(var(--cx-side-w) + (100% - var(--cx-side-w)) / 2) 50%,
    transparent calc(var(--cx-scale, 0.7) * 640px), var(--cx-vignette) calc(var(--cx-scale, 0.7) * 640px + 420px)); }
.cx-tree { position: relative; min-height: 0; overflow: hidden; grid-column: 2; grid-row: 1; }
.cx-svg { position: absolute; inset: 0; width: 100%; height: 100%; display: block; user-select: none; }
.cx-field { position: absolute; inset: 0; width: 100%; height: 100%; display: block; pointer-events: none;
  mask-image: radial-gradient(ellipse farthest-corner at 50% 50%, #000 62%, transparent 100%); }
.cx-field path { fill: none; stroke: var(--cx-field); stroke-opacity: var(--cx-field-a); stroke-linecap: round; stroke-linejoin: round; }
.cx-field-trace { stroke-width: 1; }
.cx-field-dendrite { stroke-width: 1.3; }
.cx-field .cx-field-soma, .cx-field .cx-field-bouton { fill: var(--cx-field); fill-opacity: calc(var(--cx-field-a) * 1.6); stroke: none; }
.cx-field .cx-field-pulse { stroke: var(--cx-field-pulse); stroke-opacity: calc(var(--cx-field-a) * 2); stroke-width: 1.6;
  stroke-dasharray: 6 600; animation: cx-synapse 7s linear infinite; }
@keyframes cx-synapse { from { stroke-dashoffset: 606; } to { stroke-dashoffset: 0; } }

.cx-bz-band { fill: none; stroke: url(#cx-bezel-fill); }
.cx-bz-edge { fill: none; stroke: var(--cx-bezel-line); stroke-width: 1.6; }
.cx-bz-fine { fill: none; stroke: var(--cx-bezel-line); stroke-width: 0.6; stroke-opacity: 0.7; }
.cx-bz-tick { fill: none; stroke: var(--cx-bezel-tick); stroke-width: 0.9; }
.cx-bz-major { stroke-width: 1.5; }
.cx-bz-stud { fill: var(--cx-bezel-stud); stroke: var(--cx-bezel-line); stroke-width: 1; }
.cx-corona-sector { opacity: var(--cx-corona-a); transition: opacity 0.2s; }
.cx-corona-sector.cx-lit { opacity: var(--cx-corona-lit-a); }
.cx-corona { animation: cx-corona 6s ease-in-out infinite alternate; }
@keyframes cx-corona { from { opacity: 0.7; } to { opacity: 1; } }
.cx-corona-fil { fill: none; stroke: currentColor; stroke-width: 1.2; stroke-linecap: round; stroke-linejoin: round; }
.cx-corona-tip { fill: currentColor; stroke: none; }
.cx-flash { position: absolute; left: 12px; bottom: 8px; margin: 0; max-width: 46%; font-size: 12.5px; color: var(--cx-flash-text);
  background: var(--cx-flash-bg); border: 1px solid var(--cx-flash-line); border-radius: 4px; padding: 4px 9px; pointer-events: none; }

.cx-floor { fill: currentColor; fill-opacity: var(--cx-floor-a); stroke: none; transition: fill-opacity 0.2s; }
.cx-rim { fill: none; stroke: currentColor; stroke-opacity: 0.6; stroke-width: 3; stroke-linecap: round; transition: stroke-opacity 0.2s, stroke-width 0.2s; }
.cx-rim-glow { fill: none; stroke: currentColor; stroke-opacity: 0; stroke-width: 18; stroke-linecap: round; transition: stroke-opacity 0.2s; }
.cx-sector.cx-lit .cx-rim { stroke-opacity: 1; stroke-width: 6; }
.cx-sector.cx-lit .cx-rim-glow { stroke-opacity: 0.22; }
.cx-sector.cx-lit .cx-floor { fill-opacity: var(--cx-floor-lit-a); }
.cx-sector-name { font-size: var(--cx-name-size); font-weight: 700; letter-spacing: var(--cx-name-track); text-anchor: middle; }

/* A hovered locked node's prerequisites and the lines from them, cased in the hover ink so no
   trace (a bridge's dashed feed, a sector's own red or green) looks like one: solid at full
   rank, dotted missing. */
.cx-prereq, .cx-need-line { pointer-events: none; }
.cx-e-case { fill: none; stroke: var(--cx-hover); stroke-width: 7.5; stroke-linecap: round; }
.cx-e-need { fill: none; stroke-width: 3.6; stroke-linecap: round; }
.cx-need-have .cx-e-need { stroke: var(--cx-ok); }
.cx-need-miss .cx-e-need { stroke: var(--cx-bad); stroke-dasharray: 0.1 7.5; stroke-width: 4.4; }

.cx-edge { pointer-events: none; }
.cx-e-line { fill: none; stroke: var(--cx-edge); stroke-width: 2.4; stroke-linecap: round; }
.cx-feed .cx-e-line { stroke: currentColor; stroke-opacity: var(--cx-feed-a); stroke-dasharray: 6 5; }
.cx-on .cx-e-line { stroke: currentColor; stroke-opacity: 1; stroke-width: 3; stroke-dasharray: none; }
.cx-e-glow { fill: none; stroke: currentColor; stroke-opacity: var(--cx-e-glow-a); stroke-width: 11; stroke-linecap: round; }
.cx-e-pulse { fill: none; stroke: var(--cx-pulse); stroke-opacity: 0.85; stroke-width: 2.2; stroke-linecap: round;
  stroke-dasharray: 3 47; animation: cx-flow 2.6s linear infinite; }
@keyframes cx-flow { from { stroke-dashoffset: 50; } to { stroke-dashoffset: 0; } }

.cx-core-halo { fill: url(#cx-core-halo); animation: cx-breathe 4s ease-in-out infinite alternate; }
.cx-core-ring { fill: var(--cx-sock); stroke: var(--cx-accent); stroke-width: 2; stroke-dasharray: 2 4; }
.cx-core-orb { fill: url(#cx-core-fill); }
.cx-core-num { font-size: 36px; font-weight: 800; text-anchor: middle; fill: #2a1800; font-family: var(--font-mono); }
.cx-core-sub { font-size: 8.5px; letter-spacing: 1.5px; font-weight: 700; text-anchor: middle; fill: #4a2c00; }
.cx-core-ax { font-size: 12px; font-weight: 700; text-anchor: middle; fill: #4a2c00; font-family: var(--font-mono); }
@keyframes cx-breathe { from { opacity: 0.55; } to { opacity: 1; } }

.cx-node { cursor: pointer; outline: none; }
.cx-bezel { fill: var(--cx-sock); stroke: var(--cx-bezel); stroke-width: 2; }
.cx-disc { fill: var(--cx-sock); stroke: currentColor; stroke-width: 2.2; }
.cx-glyph { fill: currentColor; color: inherit; pointer-events: none; }
.cx-halo { pointer-events: none; }
.cx-buyable .cx-halo { animation: cx-pulse 2.4s ease-in-out infinite alternate; }
@keyframes cx-pulse { from { opacity: 0.25; } to { opacity: 0.95; } }
.cx-owned .cx-halo { opacity: 0.6; }
.cx-partial .cx-halo { opacity: 0.35; }
.cx-locked, .cx-gate-locked { cursor: default; }
.cx-locked .cx-disc, .cx-gate-locked .cx-disc { fill: var(--cx-locked-fill); stroke-opacity: var(--cx-locked-a); stroke-width: 1.4; }
.cx-locked .cx-bezel, .cx-gate-locked .cx-bezel { fill: var(--cx-locked-fill); stroke: var(--cx-locked-bezel); }
.cx-locked .cx-glyph, .cx-gate-locked .cx-glyph { opacity: var(--cx-locked-a); }
.cx-gate .cx-bezel { stroke-dasharray: 4 3; stroke: currentColor; stroke-opacity: 0.7; }
.cx-open .cx-glyph { opacity: 0.75; }
.cx-partial-fill { fill: currentColor; opacity: 0.32; pointer-events: none; }
.cx-owned:not(.cx-split):not(.cx-bridge) .cx-disc { stroke: var(--cx-owned-ring); stroke-opacity: 0.6; }
.cx-owned:not(.cx-split) .cx-glyph { fill: var(--cx-owned-glyph); }
.cx-owned .cx-bezel { stroke: currentColor; }
.cx-end-ring { fill: none; stroke: currentColor; stroke-opacity: 0.55; stroke-width: 1.5; stroke-dasharray: 1 3.2; }
.cx-owned .cx-end-ring { stroke-opacity: 1; stroke-dasharray: none; }
.cx-half { fill: none; stroke-width: 4; stroke-linecap: round; }
.cx-locked .cx-half { stroke-opacity: var(--cx-locked-a); stroke-width: 2.5; }
.cx-bridge-fill { pointer-events: none; }
.cx-pip { fill: var(--cx-sock); stroke: currentColor; stroke-width: 1.4; stroke-opacity: 0.8; pointer-events: none; }
.cx-pip-on { fill: currentColor; stroke: var(--cx-hover); stroke-opacity: 0.8; }
.cx-axiom-badge path { fill: #ffd27a; stroke: #3a2200; stroke-width: 1.2; }
.cx-slice { fill: var(--cx-sock); stroke: currentColor; stroke-width: 1.8; }
.cx-part .cx-glyph { opacity: 0.85; }
.cx-locked .cx-slice { fill: var(--cx-locked-fill); stroke-opacity: var(--cx-locked-a); }
.cx-locked .cx-part .cx-glyph { opacity: var(--cx-locked-a); }
.cx-buyable .cx-part:hover .cx-slice, .cx-buyable .cx-part.cx-hov .cx-slice { fill: var(--cx-part-hov); }
.cx-part.cx-taken .cx-glyph { fill: var(--cx-owned-glyph); opacity: 1; }
.cx-part.cx-other .cx-slice { fill: var(--cx-other-fill); stroke-opacity: 0.45; }
.cx-part.cx-other .cx-glyph { opacity: 0.4; }
.cx-owned .cx-part.cx-other:hover .cx-slice, .cx-owned .cx-part.cx-other.cx-hov .cx-slice { fill: var(--cx-part-hov); stroke-opacity: 1; }
.cx-owned .cx-part.cx-other:hover .cx-glyph, .cx-owned .cx-part.cx-other.cx-hov .cx-glyph { opacity: 0.9; }
/* Queued for the next retirement (224): a removal stays lit under a red dashed rim; an addition
   or a switched-to part is drawn queued (dim fill, dashed rim); a corner badge says which. */
.cx-node.cx-pend-removing .cx-bezel { stroke: var(--cx-danger); stroke-width: 2.6; stroke-dasharray: 3 2.5; }
.cx-pend-removing .cx-disc, .cx-pend-removing .cx-slice { stroke-dasharray: 3 2.5; }
.cx-pend-adding .cx-disc, .cx-pend-adding .cx-part.cx-taken .cx-slice,
.cx-pend-switching .cx-part.cx-taken .cx-slice { fill-opacity: 0.38; stroke-dasharray: 4 3; }
.cx-node.cx-pend-adding .cx-bezel { stroke: currentColor; stroke-dasharray: 4 3; }
.cx-node.cx-pend-adding:not(.cx-split) .cx-glyph,
.cx-pend-adding .cx-part.cx-taken .cx-glyph, .cx-pend-switching .cx-part.cx-taken .cx-glyph { fill: currentColor; }
.cx-pend-adding .cx-halo { opacity: 0.2; }
.cx-part.cx-working .cx-glyph { fill: var(--cx-owned-glyph); opacity: 1; }
.cx-pip-adding { fill-opacity: 0.35; stroke-dasharray: 2 1.5; }
.cx-pip.cx-pip-removing { stroke: var(--cx-danger); stroke-dasharray: 2 1.5; }
.cx-pend-badge { pointer-events: none; }
.cx-pend-badge circle { fill: var(--cx-sock); stroke-width: 1.8; }
.cx-pend-badge text { font-size: 12px; font-weight: 800; text-anchor: middle; }
.cx-pend-badge-removing circle { stroke: var(--cx-danger); }
.cx-pend-badge-removing text { fill: var(--cx-danger); }
.cx-pend-badge-adding circle { stroke: var(--cx-ok); }
.cx-pend-badge-adding text { fill: var(--cx-ok); }
.cx-pend-badge-switching circle { stroke: var(--cx-own); }
.cx-pend-badge-switching text { fill: var(--cx-own); font-size: 10px; }
.cx-queued { color: var(--cx-own); font-weight: 600; }
.cx-queued .cx-dim { font-weight: 400; }
.cx-tip-pend { font-size: 12px; font-weight: 600; }
.cx-tip-pend-removing { color: var(--cx-bad); }
.cx-tip-pend-adding { color: var(--cx-ok); }
.cx-tip-pend-switching { color: var(--cx-own); }
.cx-plaque.cx-plaque-pending { border-style: dashed; }
.cx-hover .cx-bezel { stroke: var(--cx-hover); stroke-width: 2.4; }
.cx-refused .cx-bezel { stroke: var(--cx-refused); stroke-width: 3; }
.cx-node:focus-visible .cx-bezel { stroke: var(--cx-hover); }
@media (prefers-reduced-motion: reduce) { .cx-e-pulse, .cx-core-halo, .cx-buyable .cx-halo, .cx-corona { animation: none; } .cx-field-pulse { display: none; } }

.cx-tip { position: absolute; left: 0; top: 0; width: 270px; z-index: 5; pointer-events: none;
  background: var(--cx-tip-bg); border: 1px solid var(--cx-tip-line);
  border-radius: 5px; padding: 8px 10px; box-shadow: 0 6px 22px var(--cx-tip-shadow); font-size: 12.5px; display: flex; flex-direction: column; gap: 3px; }
.cx-tip.cx-hidden { display: none; }
.cx-tip-kind { font-size: 11px; text-transform: uppercase; letter-spacing: 0.6px; color: var(--cx-muted); }
.cx-tip-name { font-size: 15px; font-weight: 700; color: var(--cx-strong); }
.cx-tip-parts { display: flex; gap: 4px; flex-wrap: wrap; }
.cx-tip-parts span { font-size: 11px; padding: 0 5px; border: 1px solid var(--cx-tip-line); border-radius: 3px; color: var(--cx-muted); }
.cx-tip-parts .cx-cur { color: var(--cx-strong); border-color: var(--cx-muted); }
.cx-tip-parts .cx-picked { color: var(--cx-tip-pick-text); background: var(--cx-tip-pick-bg); border-color: var(--cx-tip-pick-bg); }
.cx-tip-ranks { display: flex; align-items: center; gap: 4px; color: var(--cx-muted); font-size: 11.5px; }
.cx-tip-ranks span { width: 8px; height: 8px; border-radius: 50%; border: 1.4px solid var(--cx-muted); }
.cx-tip-ranks span.cx-on { background: var(--cx-tip-pick-bg); border-color: var(--cx-tip-pick-bg); }
.cx-tip-text { color: var(--cx-tip-text); }
.cx-tip-cost { color: var(--cx-muted); font-size: 11.5px; }
.cx-tip-why { font-size: 12px; border-top: 1px solid var(--cx-tip-sep); padding-top: 4px; margin-top: 2px; }
.cx-tip-ok { color: var(--cx-ok); }
.cx-tip-own { color: var(--cx-own); }
.cx-tip-muted { color: var(--cx-muted); }
.cx-tip-bad { color: var(--cx-bad); font-weight: 600; }
.cx-tip-ph { font-size: 10.5px; color: var(--cx-ph); font-style: italic; }

/* The left column, clear of the game's nav by a wide left pad. The case is centered on the
   wheel's core (the middle of .cx-main) by auto margins, which fall to zero when it overflows,
   so a short window top-aligns it instead of clipping both ends. */
.cx-side { grid-column: 1; grid-row: 1; display: flex; flex-direction: column; min-height: 0; overflow: hidden; padding: 20px 4px 20px 30px; }
.cx-case { position: relative; display: flex; flex-direction: column; min-height: 0; margin: auto 0; padding: 0 9px 9px;
  background: var(--cx-case-frame); border: 1px solid var(--cx-case-line); border-radius: 7px;
  box-shadow: inset 0 1px 0 var(--cx-case-hi), 0 8px 26px var(--cx-case-shadow); }
.cx-corner { position: absolute; width: 9px; height: 9px; transform: rotate(45deg); background: var(--cx-rivet); border: 1px solid var(--cx-case-line); }
.cx-corner-tl { top: -5px; left: -5px; }
.cx-corner-tr { top: -5px; right: -5px; }
.cx-corner-bl { bottom: -5px; left: -5px; }
.cx-corner-br { bottom: -5px; right: -5px; }
/* The title plate sits on the frame's top edge: a chamfered brass plate with a dark keyline. */
.cx-case-plate { align-self: center; margin: -13px 0 7px; padding: 1.5px; background: var(--cx-case-line);
  clip-path: polygon(11px 0, calc(100% - 11px) 0, 100% 50%, calc(100% - 11px) 100%, 11px 100%, 0 50%); }
.cx-case-title { margin: 0; padding: 5px 22px 5px 26px; background: var(--cx-plate-bg); color: var(--cx-plate-text);
  clip-path: polygon(10px 0, calc(100% - 10px) 0, 100% 50%, calc(100% - 10px) 100%, 10px 100%, 0 50%);
  font-size: 14px; font-weight: 700; line-height: 1.2; letter-spacing: 4px; text-transform: uppercase; white-space: nowrap; }
.cx-case-well { display: flex; flex-direction: column; gap: 7px; min-height: 0; overflow: hidden; padding: 8px;
  background: var(--cx-case-well); border: 1px solid var(--cx-case-line); border-radius: 4px;
  box-shadow: inset 0 2px 10px var(--cx-case-well-shade); }
.cx-plaque { position: relative; flex: 0 1 auto; min-height: 0; display: flex; flex-direction: column; align-items: center; gap: 2px; width: 100%;
  padding: 7px 14px 6px; text-align: center; cursor: default; color: var(--cx-brass-text); background: var(--cx-brass-bg);
  border: 1px solid var(--cx-brass-line); border-radius: 4px; box-shadow: inset 0 0 0 3px var(--cx-brass-inset), inset 0 0 0 4px var(--cx-brass-inner); transition: box-shadow 0.15s; }
.cx-plaque:hover, .cx-plaque:focus-visible { box-shadow: inset 0 0 0 3px var(--cx-brass-inset), inset 0 0 0 4px var(--cx-brass-hover), 0 0 12px rgba(245, 165, 36, 0.25); outline: none; }
.cx-plaque.cx-can { cursor: pointer; border-color: var(--cx-brass-can); }
.cx-plaque.cx-have { border-color: var(--cx-brass-have-line); background: var(--cx-brass-have-bg);
  box-shadow: inset 0 0 0 3px var(--cx-brass-have-inset), inset 0 0 0 4px var(--cx-brass-can), 0 0 14px rgba(255, 210, 122, 0.3); color: var(--cx-brass-have-text); }
.cx-plaque.cx-unified { padding: 9px 14px 8px; border-width: 2px; }
.cx-rivet { position: absolute; top: 6px; width: 5px; height: 5px; border-radius: 50%; background: var(--cx-rivet); }
.cx-rivet-l { left: 6px; }
.cx-rivet-r { right: 6px; }
.cx-plaque-studs { display: flex; gap: 5px; }
.cx-stud { width: 9px; height: 9px; transform: rotate(45deg); border: 1px solid var(--cx-stud-line); }
.cx-plaque-name { font-size: 12.5px; font-weight: 600; letter-spacing: 1.2px; text-transform: uppercase; color: var(--cx-brass-name); }
.cx-plaque-text { font-size: 11px; line-height: 1.3; color: var(--cx-brass-sub); }
.cx-plaque.cx-have .cx-plaque-text { color: inherit; }
.cx-plaque-cost { font-size: 11px; color: var(--cx-brass-cost); letter-spacing: 1px; }
.cx-plaque-cost .cx-dim { color: var(--cx-brass-sub); }
@media (max-height: 860px) {
  .cx-side { padding-top: 16px; padding-bottom: 16px; }
  .cx-case-well { gap: 5px; padding: 6px; }
  .cx-plaque, .cx-plaque.cx-unified { padding: 4px 12px 3px; gap: 1px; }
  .cx-plaque-name { font-size: 11.5px; }
  .cx-plaque-text { font-size: 10px; line-height: 1.2; }
  .cx-plaque-cost { font-size: 10px; }
}
`;
