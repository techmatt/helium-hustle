// The Cortex's planner mode (432, Matt, Dec 20; docs/ui/cortex.md): a scratch plan of any
// size, laid out on the tree and saved as a talent setup for later. The plan is the page's
// own display state: it is in no game state, and no edit of it is an engine action, so the
// real talents never change. Every rule is the engine's (`engine.cortexPlan`: the tree's
// lines, pick-one sockets, bridges and Axioms, with the point limit lifted); this
// file holds the plan between clicks and lays its view over the real tree's for drawing.
// The plan lasts until the page reloads or Clear plan. The mode turns itself off once the
// player has left the Cortex with time running (434, `plannerAway`); off, by that or by the
// checkbox, the plan is kept, so ticking the box again shows it as it was.

import { engine, type CortexPlanEdit, type CortexPlanView, type CortexSetup, type CortexView } from '../engine';

export const planner = {
  /** The "Planner mode" checkbox. */
  on: false,
  /** The plan, as the engine last returned it (empty to start). */
  setup: {} as CortexSetup,
  view: null as CortexPlanView | null,
};

/** (434, Matt, Dec 21) Planner mode turns off once the player has left the Cortex view and
 * time is running: both, so a pause on another panel keeps it on, and so does time running
 * with the Cortex open. The plan itself stays. Called by the app with what the page shows. */
export function plannerAway(cortexOpen: boolean, running: boolean): void {
  if (planner.on && !cortexOpen && running) planner.on = false;
}

/** The plan's view (asked of the engine once, then after each edit). */
export function planView(): CortexPlanView {
  if (!planner.view) {
    const p = engine.cortexPlan(planner.setup, null);
    planner.setup = p.setup;
    planner.view = p.view;
  }
  return planner.view;
}

/** Applies an edit to the plan; a refusal's reason, or null when it was taken. */
export function planEdit(edit: CortexPlanEdit): string | null {
  try {
    const p = engine.cortexPlan(planner.setup, edit);
    planner.setup = p.setup;
    planner.view = p.view;
    return null;
  } catch (e) {
    return String(e);
  }
}

/** A node's (or Theorem's) numbers in the plan's order, from 1. */
export function planNumbers(id: string): number[] {
  const v = planner.view;
  if (!v) return [];
  const t = v.theorems.find((x) => x.id === id);
  if (t) return t.number === null ? [] : [t.number];
  return v.nodes.find((x) => x.id === id)?.numbers ?? [];
}

/** The real Cortex view with the plan drawn in place of the build: every node's and
 * Theorem's rank, part and state the plan's, nothing pending (a plan has no active setup to
 * differ from) and no draft or loaded list; the Axioms the plan's own. Insight and the
 * points earned stay the real ones. */
export function overlay(cx: CortexView, p: CortexPlanView): CortexView {
  const nodes = new Map(p.nodes.map((n) => [n.id, n]));
  const theorems = new Map(p.theorems.map((t) => [t.id, t]));
  const sectors = new Map(p.sectors.map((s) => [s.id, s]));
  return {
    ...cx,
    auto: null,
    draft: false,
    draft_changes: 0,
    pending: false,
    axioms_free: p.axioms_free,
    axioms_earth_tech: 0,
    sectors: cx.sectors.map((s) => ({ ...s, axioms: sectors.get(s.id)?.axioms ?? 0, axioms_free: sectors.get(s.id)?.axioms_free ?? 0, axioms_earth_tech: 0 })),
    nodes: cx.nodes.map((n) => {
      const q = nodes.get(n.id);
      const [rank, pick] = [q?.rank ?? 0, q?.pick ?? null];
      return { ...n, rank, pick, active_rank: rank, active_pick: pick, pending: null, draft: false, on_resume: false, state: q?.state ?? 'locked', remove_blocked: q?.remove_blocked ?? null };
    }),
    theorems: cx.theorems.map((t) => {
      const q = theorems.get(t.id);
      return { ...t, learned: !!q?.learned, active: !!q?.learned, draft: false, can_learn: !!q?.can_learn, can_unlearn: !!q?.learned };
    }),
  };
}
