// The Timeline and Earth Tech views' nav tiles and takeovers (179): shown only with cheats
// on, and not in the placeholder's Act 1 state. Client-side tiles, not `content/nav.json`
// rows: no engine system is behind them yet. (The engine's own `timeline` and `earth_lab`
// tiles open the older draft panels in Saga.tsx.)

import type { Store } from '../store';
import { EarthTechView } from './EarthTechView';
import type { Takeover } from './Takeover';
import { TimelineView } from './TimelineView';
import { earthTechSource, timelineSource, viewsMock } from './viewsMock';

/** The two tiles: their ids, names and nav icons. */
export const MOCK_TILES: { id: string; name: string; icon: string }[] = [
  { id: 'timeline_view', name: 'Timeline', icon: 'timeline' },
  { id: 'earth_tech', name: 'Earth Tech', icon: 'earth_lab' },
];

export function mockTilesShown(s: Store): boolean {
  return s.cheatsEnabled && viewsMock.scenario !== 'act1';
}

const title = (t: string) => (
  <>
    {t} <span class="draft-tag">MOCK</span>
  </>
);

/** The views as takeovers, opened from their nav tiles (no left-column button).
 * `openPanel` leaves the view for a panel (a reached Earth Tech node's link). */
export function mockViewTakeovers(openPanel: (id: string) => void): Takeover[] {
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
    {
      id: 'earth_tech',
      label: 'Earth Tech',
      title: title('Earth Tech'),
      noButton: true,
      noStrip: true,
      shown: mockTilesShown,
      render: (s) => <EarthTechView source={earthTechSource} daysPerYear={s.view.days_per_year} openPanel={openPanel} />,
    },
  ];
}
