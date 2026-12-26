// The panels' section headings and their order, shared with the Blocks dropdowns that list
// the same things (402, Matt, Dec 18): Build under the Buildings panel's categories, Research
// under the Research panel's, Fund under the Projects panel's groups. Display only: which
// items a dropdown lists is the engine's (or the editor's) call, unchanged.

import type { ProjectView, View } from '../engine';
import { capitalize } from '../format';
import { panelText } from '../panelText.ts';

/** Capacity (storage and boredom caps) is the second section, after Core (Matt, 140).
 * Display only: the building rows keep their content order, which the engine resolves in. */
function sectionOrder(cats: string[]): string[] {
  const rest = cats.filter((c) => c !== 'core' && c !== 'capacity');
  return [...cats.filter((c) => c === 'core'), ...cats.filter((c) => c === 'capacity'), ...rest];
}

/** The Buildings panel's categories in its order. */
export function buildingSections(v: View): string[] {
  return sectionOrder([...new Set(v.buildings.map((b) => b.category))]);
}

/** The Research panel's categories in its order (the content's). */
export function researchSections(v: View): string[] {
  return [...new Set(v.research.map((r) => r.category))];
}

/** The Projects panel's groups in the engine's order (299, `projects::shown_order`, which
 * excess funding follows): Global, Ships (the player-built warships), Forever. Timelines go
 * unnamed until the swarm's reveal (1.11 starts the calendar). */
export function projectGroups(v: View): [string, (p: ProjectView) => boolean, string][] {
  const revealed = v.saga.timeline !== null;
  return [
    ['timeline', (p) => p.scope === 'timeline' && !p.group, revealed ? panelText('projects.group_global') : 'Global'],
    ['ships', (p) => p.group === 'ships', 'Ships'],
    ['forever', (p) => p.scope === 'forever' && !p.group, 'Forever'],
  ];
}

/** A dropdown's items under headings: first the items in no group (in their order), then
 * each group with items, its items in their own order. */
export interface Grouped<T> {
  loose: T[];
  groups: { label: string; items: T[] }[];
}

function grouped<T>(items: T[], groupOf: (item: T) => string | null, order: [string, string][]): Grouped<T> {
  const keys = new Map(items.map((it) => [it, groupOf(it)] as const));
  return {
    loose: items.filter((it) => keys.get(it) === null || !order.some(([k]) => k === keys.get(it))),
    groups: order.map(([k, label]) => ({ label, items: items.filter((it) => keys.get(it) === k) })).filter((g) => g.items.length > 0),
  };
}

/** Build's buildings under the Buildings panel's headings. */
export function groupBuildings<T extends { category: string }>(v: View, items: T[]): Grouped<T> {
  return grouped(items, (b) => b.category, buildingSections(v).map((c) => [c, capitalize(c)]));
}

/** An `act` verb's target choices under their panel's headings: Research's categories,
 * Fund's project groups; any other verb's, or a choice the panel doesn't list, ungrouped. */
export function groupTargets<T extends { value: string }>(v: View, verb: string, items: T[]): Grouped<T> {
  if (verb === 'research') {
    const cat = new Map(v.research.map((r) => [r.id, r.category]));
    return grouped(items, (t) => cat.get(t.value) ?? null, researchSections(v).map((c) => [c, c]));
  }
  if (verb === 'fund') {
    const groups = projectGroups(v);
    const of = new Map(v.projects.map((p) => [p.id, groups.find(([, member]) => member(p))?.[0] ?? null]));
    return grouped(items, (t) => of.get(t.value) ?? null, groups.map(([k, , title]) => [k, title]));
  }
  return { loose: items, groups: [] };
}
