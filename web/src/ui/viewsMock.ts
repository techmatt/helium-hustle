// The placeholder state behind the Timeline and Earth Tech views (179): UI only, behind
// cheats, as the Cortex mock is. The engine has the calendar and Earth Tech only as drafts
// (the `timeline` and `earth_lab` tiles' panels in Saga.tsx), not what these views show;
// each view reads its data through one typed source (timelineData.ts,
// earthTechData.ts), and wiring a real system in swaps only that source. Nothing here is
// saved: a reload resets it.

import { LATER_PICKS, placeholderEarthTech, waitingBranches, type EarthTechSource } from './earthTechData';
import { RETIRE_YEARS, placeholderTimeline, type TimelineSource } from './timelineData';

/** Which of the views' states the placeholder data shows. */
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
  /** The Earth Tech categories Focus and Active go to (none: Focus redirects nothing, Active
   * spreads across all open ones). */
  checked: new Set<string>(['industry', 'space']),
  /** Earth Tech nodes the debug button has fired, on top of the scenario's. */
  fired: new Set<string>(),
  /** Earth Tech branches picked, with their part, one map per placeholder timeline (the
   * data shown, `mockIsLater`): a pick holds for the timeline. */
  picks: { first: new Map<string, 0 | 1>(), later: new Map<string, 0 | 1>(Object.entries(LATER_PICKS)) },
  /** Earth Tech's debug toggle: every ideology rank at 20 (Focus at its 60%). */
  maxIdeology: false,
};

/** Resets the Earth Tech placeholder's per-timeline state: nothing fired, no picks but the
 * later timeline's earlier one. */
function resetEarthTech(): void {
  viewsMock.fired.clear();
  viewsMock.picks = { first: new Map(), later: new Map(Object.entries(LATER_PICKS)) };
}

/** The picks of the timeline the placeholder shows. */
const shownPicks = () => (mockIsLater() ? viewsMock.picks.later : viewsMock.picks.first);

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
  // A retirement still shows the timeline it ends; Continue (a new state) resets it.
  if (sc !== prev && sc !== 'retiring') resetEarthTech();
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

/** The Earth Tech view's source today: the placeholder. */
export const earthTechSource: EarthTechSource = {
  read: () =>
    placeholderEarthTech({
      hidden: viewsMock.scenario === 'act1',
      later: mockIsLater(),
      checked: viewsMock.checked,
      fired: viewsMock.fired,
      picks: shownPicks(),
      maxIdeology: viewsMock.maxIdeology,
    }),
};

/** Picks a branch's part; a pick holds for the timeline, so a picked branch ignores another. */
export function pickBranch(id: string, part: 0 | 1): void {
  const picks = shownPicks();
  if (picks.has(id)) return;
  picks.set(id, part);
  mockChanged();
}

/** A branch waits for the player's pick: Earth Tech's nav tile shows the green dot. */
export function earthTechWaiting(): boolean {
  const d = earthTechSource.read();
  return d !== null && waitingBranches(d).length > 0;
}
