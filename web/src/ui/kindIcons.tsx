// Kind icons for the Timeline view's milestone pins (179, 243; placeholder glyphs): an Earth
// Tech upgrade, a quest, a scout flight, a research, a project. 16-unit line drawings in the
// current color, so each takes its color from where it sits.

import type { PinKind } from './timelineData';

const PATHS: Record<PinKind, string> = {
  // A globe: Earth's tech.
  earth: 'M8 2a6 6 0 1 1 0 12a6 6 0 1 1 0-12 M2 8h12 M8 2c-2.4 2.8-2.4 9.2 0 12 M8 2c2.4 2.8 2.4 9.2 0 12',
  // A flag on its pole: a quest done.
  quest: 'M4 14V2.5 M4 3h8l-2 3 2 3H4',
  // A chevron with a trail: a scout flight coming in.
  scout: 'M3 4l5 4-5 4 M8 4l5 4-5 4',
  // A flask.
  research: 'M6 2h4 M6.5 2v4.5L3 13.5h10L9.5 6.5V2 M4.6 10.5h6.8',
  // A target: a project's goal.
  project: 'M8 2.2a5.8 5.8 0 1 1 0 11.6a5.8 5.8 0 1 1 0-11.6 M8 5.2a2.8 2.8 0 1 1 0 5.6a2.8 2.8 0 1 1 0-5.6 M8 7.4v1.2',
};

export const KIND_NAMES: Record<PinKind, string> = {
  earth: 'Earth Tech',
  quest: 'Quest',
  scout: 'Scouts',
  research: 'Research',
  project: 'Project',
};

/** A kind's icon as an inline SVG element (in HTML). */
export function KindIcon({ kind, size = 14, title }: { kind: PinKind; size?: number; title?: string }) {
  return (
    <svg class="kind-icon" width={size} height={size} viewBox="0 0 16 16" aria-hidden={title ? undefined : true} role={title ? 'img' : undefined}>
      {title && <title>{title}</title>}
      <path d={PATHS[kind]} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
    </svg>
  );
}

/** The same icon inside an SVG, centered on (x, y). */
export function KindGlyph({ kind, x, y, size = 12 }: { kind: PinKind; x: number; y: number; size?: number }) {
  const s = size / 16;
  return (
    <path
      d={PATHS[kind]}
      transform={`translate(${x - size / 2} ${y - size / 2}) scale(${s})`}
      fill="none"
      stroke="currentColor"
      stroke-width={1.5 / s > 2.2 ? 2.2 : 1.5}
      stroke-linecap="round"
      stroke-linejoin="round"
      pointer-events="none"
    />
  );
}
