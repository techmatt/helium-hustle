// The splash screen's background (632, Matt): one still painting over the whole window, darkened
// where the text sits. To change it, swap `IMAGE` (1920 x 1080 or larger, 16:9). Light motion comes
// later as small overlays: each `at` point is a place in the painting, in percent of it, which stays
// on that place at every window size since the stage keeps the painting's shape (style.css
// `.splash-stage` covers the window with it, anchored to the painting's right).

import type { ComponentChildren } from 'preact';
import IMAGE from '../assets/scenes/a1_end4.webp';

/** Something small drawn over the painting. */
export interface SplashOverlay {
  id: string;
  /** Its center, in percent of the painting's width and height. */
  at: [x: number, y: number];
  draw: ComponentChildren;
}

export function SplashBackground({ overlays = [] }: { overlays?: SplashOverlay[] }) {
  return (
    <div class="splash-bg" aria-hidden="true">
      <div class="splash-stage">
        <img src={IMAGE} alt="" draggable={false} />
        {overlays.map((o) => (
          <div key={o.id} class="splash-overlay" style={{ left: `${o.at[0]}%`, top: `${o.at[1]}%` }}>
            {o.draw}
          </div>
        ))}
      </div>
    </div>
  );
}
