// The placeholder state behind the Timeline view (179): UI only, behind cheats, as the Cortex
// mock was. The engine has the calendar only as a draft (the `timeline` tile's panel in
// Saga.tsx), not what this view shows; the view reads its data through one typed source
// (timelineData.ts), and wiring a real system in swaps only that source. Nothing here is
// saved: a reload resets it. (Earth Tech's mock moved onto the engine in 224: EarthTechView.tsx.)

import { RETIRE_YEARS, placeholderTimeline, type TimelineSource } from './timelineData';

/** Which of the view's states the placeholder data shows. */
export type MockScenario = 'act1' | 'first' | 'later' | 'retiring';

export const SCENARIOS: { id: MockScenario; label: string }[] = [
  { id: 'act1', label: 'Act 1 (hidden)' },
  { id: 'first', label: 'First timeline' },
  { id: 'later', label: 'Later timeline' },
  { id: 'retiring', label: 'Mid-retirement' },
];

export const viewsMock = {
  scenario: 'first' as MockScenario,
  /** Act 4 and later: one row per timeline (three) instead of the current one alone. */
  threeTimelines: false,
  /** When the mid-retirement state's gap began, in page milliseconds. */
  retireStartedMs: 0,
  /** The timeline the mid-retirement state retires from (Retire clicked in a later one). */
  retireFromLater: false,
};

const listeners = new Set<() => void>();

/** Subscribes to placeholder changes; returns the unsubscribe. */
export function onMockChange(f: () => void): () => void {
  listeners.add(f);
  return () => {
    listeners.delete(f);
  };
}

export function mockChanged(): void {
  for (const f of listeners) f();
}

/** Opens a mock view's takeover, or with null closes it (App registers it). */
let openView: (id: string | null) => void = () => {};

export function setViewOpener(f: (id: string | null) => void): void {
  openView = f;
}

/** Opens the space battle mock's takeover (208: its button is in the cheats menu). */
export function openBattle(): void {
  openView('space_battle');
}

/** Picks a state. Mid-retirement starts its gap now, from the later timeline when
 * `fromLater` (Retire clicked there), else from the first, and opens the Timeline: a
 * retirement plays out there, wherever Retire was clicked. */
export function setScenario(sc: MockScenario, nowMs: number, fromLater = mockIsLater()): void {
  const prev = viewsMock.scenario;
  viewsMock.scenario = sc;
  if (sc === 'retiring') {
    // A retirement restarted mid-way keeps the state it first retired from.
    if (prev !== 'retiring') retireFrom = prev === 'later' ? 'later' : 'first';
    viewsMock.retireStartedMs = nowMs;
    viewsMock.retireFromLater = fromLater;
    openView('timeline_view');
  }
  mockChanged();
}

/** The state a mock retirement began in (Continue brings it back). */
let retireFrom: MockScenario = 'first';

/** The finished retirement's Continue: the next run begins (in the mock, the state it
 * retired from comes back) and the view closes for play. */
export function continueAfterRetirement(nowMs: number): void {
  setScenario(retireFrom, nowMs);
  openView(null);
}

/** The placeholder's later-timeline data shows (names known, the arrival observed). */
export function mockIsLater(): boolean {
  const sc = viewsMock.scenario;
  return sc === 'later' || viewsMock.threeTimelines || (sc === 'retiring' && viewsMock.retireFromLater);
}

/** Real time the retirement's gap takes to grow its full length (Matt, 181: about 1.5 s). */
export const RETIRE_ANIM_MS = 1500;

/** Years the mid-retirement gap has run; at the cost or past it, the retirement is done
 * (its summary and Continue wait). */
function retiringFor(nowMs: number): number {
  return ((nowMs - viewsMock.retireStartedMs) / RETIRE_ANIM_MS) * RETIRE_YEARS;
}

/** The Timeline view's source today: the placeholder. */
export const timelineSource: TimelineSource = {
  read: () =>
    placeholderTimeline({
      hidden: viewsMock.scenario === 'act1',
      later: mockIsLater(),
      retiringFor: viewsMock.scenario === 'retiring' ? retiringFor(performance.now()) : null,
      threeTimelines: viewsMock.threeTimelines,
    }),
};
