// The "new" markers' keys (`store.ts` `track`): what counts as revealed, and which run a
// baseline belongs to. Pure, so `scripts/unit.mjs` checks it.

import type { View } from './engine';

/** The run a view is in: its number and its timeline's (none in Act 1). */
type InRun = { run: number; saga: { timeline: { number: number } | null } };

type Marked = Pick<View, 'nav' | 'buildings' | 'commands' | 'research' | 'projects' | 'resources'>;

/** Every revealed thing a marker can sit on, as `kind:id`.
 *
 * A research already bought or a project already completed is no news (431): a card a
 * program line, auto-research or the autoplayer bought before it was looked at sits behind
 * "Hide completed", where no hover could clear its marker, so its tab's dot stayed on. */
export function revealedKeys(v: Marked): string[] {
  return [
    ...v.nav.filter((t) => t.visible).map((t) => `nav:${t.id}`),
    ...v.buildings.filter((b) => b.visible).map((b) => `building:${b.id}`),
    ...v.commands.filter((c) => c.visible).map((c) => `command:${c.id}`),
    ...v.research.filter((r) => r.visible && !r.done).map((r) => `research:${r.id}`),
    ...v.projects.filter((p) => p.unlocked && !p.completed).map((p) => `project:${p.id}`),
    ...v.resources.filter((r) => r.visible).map((r) => `resource:${r.id}`),
  ];
}

/** The run a baseline was taken in: the run's number counts from 1 in every timeline, so the
 * timeline is part of it (a timeline that ended in its first run starts another run 1). */
export function runKey(v: InRun): string {
  return `${v.saga.timeline?.number ?? 0}:${v.run}`;
}

/** One step of the markers: `baseline` and `fresh` updated in place for the view `v`. A
 * `reset` (a game loaded or begun) or another run takes a new baseline with nothing fresh;
 * otherwise what is revealed past the baseline turns fresh, and a fresh key no longer
 * revealed (hidden again, bought, completed) loses its marker. Returns the run's key. */
export function trackKeys(v: Marked & InRun, reset: boolean, run: string, baseline: Set<string>, fresh: Set<string>): string {
  const key = runKey(v);
  if (reset || key !== run) {
    baseline.clear();
    fresh.clear();
    for (const k of revealedKeys(v)) baseline.add(k);
    return key;
  }
  const now = new Set(revealedKeys(v));
  for (const k of now) {
    if (!baseline.has(k)) {
      baseline.add(k);
      fresh.add(k);
    }
  }
  // No longer revealed before it was looked at (a research card whose condition lapsed, or
  // one bought meanwhile): its marker goes, and a later reveal counts as new again.
  for (const k of fresh) {
    if (!now.has(k)) {
      fresh.delete(k);
      baseline.delete(k);
    }
  }
  return key;
}
