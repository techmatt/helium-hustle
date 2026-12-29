// The right column's Events and Recent Activity: what each lists, and which of it is unread. What was
// read is kept for the page's visit only; `store.ts` sets it as a game loads and redraws on `markRead`.

import type { ProjectDoneView, StoryView, View } from './engine';
import { projectKey, runTag } from './story';

/** The right column's sections that count unread items. */
export type EventSection = 'events' | 'activity';

/** One Events line: a one-off event or a project completion, with its stable key. */
export type EventLine = { key: string; day: number } & ({ event: StoryView } | { project: ProjectDoneView });

/** The Events list's lines, oldest first by day: this run's listed events and its project
 * completions (a day's events before its projects). */
export function eventLines(v: View): EventLine[] {
  const lines: EventLine[] = [
    ...v.event_texts.map((e) => ({ key: `${runTag(v)}:${e.id}`, day: e.day ?? 0, event: e })),
    ...v.project_done.map((p) => ({ key: projectKey(v, p), day: p.day, project: p })),
  ];
  // Stable: each kind keeps its own order within a day.
  return lines.sort((a, b) => a.day - b.day);
}

/** Each section's items now, as keys stable while the item stays listed: this run's
 * listed events, this run's activity feed (a repeated line numbered by its occurrence). */
export function eventItems(v: View): Record<EventSection, string[]> {
  const n = new Map<string, number>();
  return {
    events: eventLines(v).map((l) => l.key),
    activity: v.activity.map((a) => {
      const base = `${runTag(v)}:${a.day}:${a.kind}:${a.id}`;
      const i = n.get(base) ?? 0;
      n.set(base, i + 1);
      return `${base}:${i}`;
    }),
  };
}

/** Events items already read (UI only, like the "new" markers): what is listed when the
 * page loads counts as read; anything later is unread until its section has been open
 * and on screen for a moment (`markRead`). */
const readItems = new Set<string>();

/** Everything listed in `v` counts as read; `keep`: beside what was read before (an ended run's list). */
export function baselineRead(v: View, keep = false): void {
  if (!keep) readItems.clear();
  for (const keys of Object.values(eventItems(v))) for (const k of keys) readItems.add(k);
}

export function unreadIn(v: View, section: EventSection): string[] {
  return eventItems(v)[section].filter((k) => !readItems.has(k));
}

/** Marks `keys` (a section's unread items when it was seen) read; whether any was not. */
export function readNow(v: View, keys: string[]): boolean {
  let changed = false;
  for (const k of keys) {
    if (!readItems.has(k)) {
      readItems.add(k);
      changed = true;
    }
  }
  // A long career's feed keys pile up: keep only what is still listed.
  if (readItems.size > 2000) {
    const now = new Set(Object.values(eventItems(v)).flat());
    for (const k of readItems) if (!now.has(k)) readItems.delete(k);
  }
  return changed;
}
