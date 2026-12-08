// The Earth Tech view's data shaping (179, reworked 220, wired to the engine in 224; spec:
// docs/ui/earth-tech.md, rules: docs/rules/earth_tech.md). Every number comes from the engine's
// view (`View.earth_tech`); this file only reads it for display: which upgrade is next, the
// time to it at the track's rate, what it waits on, how a node is labeled. Each track's share
// of the day's Earth Tech is the engine's (`from_*`), never split here. Pure: no Preact, so the
// unit checks import it.

import type { EarthTechTrackView, EarthTechUpgradeView, EarthTechView } from '../engine';
import { span } from '../format.ts';

/** A track a scene opens, not open yet (the engine's `hidden`: Fringe before Dr. Quinn's scene
 * in timeline 1, from day 0 later; 248): the view hides it whole until it opens, nothing hinting
 * at it (Matt, 289: no row, tick box, lever line or text elsewhere). */
export function hiddenTrack(t: EarthTechTrackView): boolean {
  return t.hidden;
}

/** The tracks the view draws: all but hidden ones, those too with cheats' reveal (Matt, 289). */
export function shownTracks(v: EarthTechView, reveal: boolean): EarthTechTrackView[] {
  return reveal ? v.tracks : v.tracks.filter((t) => !hiddenTrack(t));
}

/** The track's next upgrade: the first not reached, or null when all are. */
export function nextUpgrade(t: EarthTechTrackView): EarthTechUpgradeView | null {
  return t.upgrades.find((u) => !u.reached) ?? null;
}

/** The track's slots in the shared grid (268): one per row, `rows` of them, each the upgrade in
 * that row or null for an empty slot. */
export function slotsOf(t: EarthTechTrackView, rows: number): (EarthTechUpgradeView | null)[] {
  const slots: (EarthTechUpgradeView | null)[] = Array.from({ length: rows }, () => null);
  for (const u of t.upgrades) if (u.row >= 1 && u.row <= rows) slots[u.row - 1] = u;
  return slots;
}

/** The "Pick one" upgrade waiting for a pick on the track (it holds the later ones), or null. */
export function waitingOn(t: EarthTechTrackView): EarthTechUpgradeView | null {
  return t.upgrades.find((u) => u.waiting) ?? null;
}

/** Every waiting branch on an open track. */
export function waitingUpgrades(v: EarthTechView): { t: EarthTechTrackView; u: EarthTechUpgradeView }[] {
  return v.tracks.filter((t) => !t.locked).flatMap((t) => t.upgrades.filter((u) => u.waiting).map((u) => ({ t, u })));
}

/** Days until `u` at `rate` a day (null: never at this rate; 0 when its points are in). */
export function etaDays(t: EarthTechTrackView, u: EarthTechUpgradeView, rate: number): number | null {
  const left = Number(u.threshold) - Number(t.points);
  if (left <= 0) return 0;
  if (rate <= 0) return null;
  return Math.ceil(left / rate);
}

/** "140 days", "2.3 years", "never at this rate", "now". */
export function etaText(days: number | null, daysPerYear: number): string {
  if (days === null) return 'never at this rate';
  if (days === 0) return 'now';
  return span(days, daysPerYear);
}

/** What an unreached upgrade waits on besides its points, or null: an earlier pick on its
 * track (the engine's `held_back`), or its quest (`requires_met`). */
export function waitsOn(t: EarthTechTrackView, u: EarthTechUpgradeView): string | null {
  if (u.reached) return null;
  if (u.held_back) {
    const w = waitingOn(t);
    return w ? `waits for the pick at ${Math.round(Number(w.threshold)).toLocaleString('en-US')}` : 'waits for a pick';
  }
  if (!u.requires_met) return `waits for ${u.requires ?? 'its quest'}`;
  return null;
}

/** The time-to-go under a track's next upgrade, from its rate: its ETA, or what it waits on. */
export function toGoText(t: EarthTechTrackView, daysPerYear: number): string | null {
  const n = nextUpgrade(t);
  if (!n || t.locked) return null;
  const days = etaDays(t, n, Number(t.rate));
  // Not "never at this rate to go" (252): a track gaining nothing (Fringe unticked) says so.
  return waitsOn(t, n) ?? (days === null ? 'not growing now' : `${etaText(days, daysPerYear)} to go`);
}

/** How an upgrade shows: by name once reached, muted with "seen in timeline N" when seen
 * before, by name when the engine says it is known (270: its track's next row, or shown from
 * the start), else "??". */
export function upgradeLabel(u: EarthTechUpgradeView): { text: string; seen: boolean; unknown: boolean } {
  if (u.reached) return { text: u.name, seen: false, unknown: false };
  if (u.seen_in !== null) return { text: u.name, seen: true, unknown: false };
  if (u.known) return { text: u.name, seen: false, unknown: false };
  return { text: '??', seen: false, unknown: true };
}

/** A calendar day as "2127, day 140" (the calendar's first year plus whole years). */
export function calendarText(day: number, startYear: number, daysPerYear: number): string {
  const d = Math.max(0, Math.floor(day));
  return `${startYear + Math.floor(d / daysPerYear)}, day ${(d % daysPerYear) + 1}`;
}

/** The funnel's percent one step down or up, kept within 0 to 100. */
export function funnelStep(v: Pick<EarthTechView, 'funnel' | 'funnel_step'>, dir: -1 | 1): number {
  return Math.max(0, Math.min(100, v.funnel + dir * v.funnel_step));
}

/** The tracks' names the funnel's and Proving Grounds' Earth Tech goes to (the engine's
 * `targets`, in its order). */
export function targetNames(v: EarthTechView): string[] {
  return v.targets.map((id) => v.tracks.find((t) => t.id === id)?.name ?? id);
}

/** Upgrades (and picked parts) reached in `now` that were not in `before`, for the popup:
 * the first render's ids (before null) are a baseline, never news. */
export function newlyReached(before: ReadonlySet<string> | null, now: EarthTechView): { t: EarthTechTrackView; u: EarthTechUpgradeView }[] {
  if (before === null) return [];
  return now.tracks.flatMap((t) => t.upgrades.filter((u) => u.reached && !before.has(u.id)).map((u) => ({ t, u })));
}

/** The ids of every upgrade reached now (`newlyReached`'s baseline). */
export function reachedIds(v: EarthTechView): Set<string> {
  return new Set(v.tracks.flatMap((t) => t.upgrades.filter((u) => u.reached).map((u) => u.id)));
}
