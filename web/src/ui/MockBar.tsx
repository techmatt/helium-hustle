// The placeholder states' picker (179): a slim strip atop the Timeline and Earth Tech views
// and in Options' cheats, marked MOCK. It changes only the placeholder data (viewsMock.ts).

import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { takeoversChanged } from './Takeover';
import { SCENARIOS, mockChanged, onMockChange, setScenario, viewsMock } from './viewsMock';

/** Re-renders the caller when the placeholder changes. */
export function useMock(): void {
  const [, set] = useState(0);
  useEffect(() => onMockChange(() => set((n) => n + 1)), []);
}

export function MockBar({ timeline = false, children }: { timeline?: boolean; children?: ComponentChildren }) {
  useMock();
  return (
    <div class="xv-mock" data-testid="mock-bar">
      <span class="draft-tag" title="Placeholder data: no engine system behind this view yet">
        MOCK
      </span>
      <span class="xv-mock-label">State</span>
      <div class="xv-seg" role="group" aria-label="Placeholder state">
        {SCENARIOS.map((sc) => (
          <button
            type="button"
            key={sc.id}
            data-scenario={sc.id}
            aria-pressed={viewsMock.scenario === sc.id}
            onClick={() => {
              setScenario(sc.id, performance.now());
              // Act 1 hides the tiles: the open view closes with them.
              takeoversChanged();
            }}
          >
            {sc.label}
          </button>
        ))}
      </div>
      {timeline && (
        <label class="xv-mock-check">
          <input
            type="checkbox"
            data-testid="mock-three"
            checked={viewsMock.threeTimelines}
            onChange={(e) => {
              viewsMock.threeTimelines = (e.target as HTMLInputElement).checked;
              mockChanged();
            }}
          />{' '}
          Three timelines (Act 4)
        </label>
      )}
      {children}
    </div>
  );
}
