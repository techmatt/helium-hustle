// The Timeline view's nav tile and takeover (179): shown only with cheats on, and not in the
// placeholder's Act 1 state. A client-side tile, not a `content/nav.json` row: no engine
// system is behind it yet (the engine's own `timeline` tile opens the draft panel in
// Saga.tsx). Earth Tech's mock tile went in 224: the engine's `earth_lab` tile opens the real
// view (EarthTechView.tsx).

import type { Store } from '../store';
import type { Takeover } from './Takeover';
import { TimelineView } from './TimelineView';
import { timelineSource, viewsMock } from './viewsMock';

/** The tile: its id, name and nav icon. */
/** Named apart from the real Timeline panel's tile (216), which has the same icon (227: two
 * tiles both read "Timeline" with cheats on). */
export const MOCK_TILES: { id: string; name: string; icon: string }[] = [{ id: 'timeline_view', name: 'Timeline mock', icon: 'timeline' }];

export function mockTilesShown(s: Store): boolean {
  return s.cheatsEnabled && viewsMock.scenario !== 'act1';
}

const title = (t: string) => (
  <>
    {t} <span class="draft-tag">MOCK</span>
  </>
);

/** The view as a takeover, opened from its nav tile (no left-column button). */
export function mockViewTakeovers(): Takeover[] {
  return [
    {
      id: 'timeline_view',
      label: 'Timeline',
      title: title('Timeline'),
      noButton: true,
      noStrip: true,
      shown: mockTilesShown,
      render: () => <TimelineView source={timelineSource} />,
    },
  ];
}
