// The placeholder state behind the Timeline and Earth Tech views (179): UI only, behind
// cheats, as the Cortex mock is. Neither the calendar nor Earth Tech exists in the engine
// yet; each view reads its data through one typed source (timelineData.ts,
// earthTechData.ts), and wiring a real system in swaps only that source. Nothing here is
// saved: a reload resets it.

import { placeholderEarthTech, type EarthTechSource } from './earthTechData';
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
  /** The Earth Tech categories active output goes to (none: spread across all). */
  checked: new Set<string>(['materials', 'computing']),
  /** Earth Tech nodes the debug button has fired, on top of the scenario's. */
  fired: new Set<string>(),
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

/** Picks a state. Mid-retirement starts its gap now, from the later timeline when
 * `fromLater` (Retire clicked there), else from the first. */
export function setScenario(sc: MockScenario, nowMs: number, fromLater = false): void {
  if (sc !== viewsMock.scenario) viewsMock.fired.clear();
  viewsMock.scenario = sc;
  if (sc === 'retiring') {
    viewsMock.retireStartedMs = nowMs;
    viewsMock.retireFromLater = fromLater;
  }
  mockChanged();
}

/** The placeholder's later-timeline data shows (names known, the arrival observed). */
export function mockIsLater(): boolean {
  const sc = viewsMock.scenario;
  return sc === 'later' || viewsMock.threeTimelines || (sc === 'retiring' && viewsMock.retireFromLater);
}

/** Real time per calendar year while the placeholder's gap grows. */
const MS_PER_YEAR = 1200;
/** The live gap holds at full length this long (in years' time) before it replays. */
const HOLD_YEARS = 2;

/** Years the mid-retirement gap has run (it replays, so the growth stays visible). */
function retiringFor(nowMs: number): number {
  const years = (nowMs - viewsMock.retireStartedMs) / MS_PER_YEAR;
  return years % (RETIRE_YEARS + HOLD_YEARS);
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
    }),
};
