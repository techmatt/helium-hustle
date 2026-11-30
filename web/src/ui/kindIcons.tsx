// Kind icons for the Timeline and Earth Tech views (179, placeholder glyphs): milestone
// pins (quest, unlock, act boundary, Telescope) and Earth Tech unlocks (blueprint,
// research, building, project, passive). 16-unit line drawings in the current color, so
// each takes its color from where it sits.

import type { PinKind } from './timelineData';
import type { NodeKind } from './earthTechData';

export type IconKind = PinKind | NodeKind;

const PATHS: Record<IconKind, string> = {
  // A flag on a pole.
  quest: 'M4 14V2 M4 2.5h8l-2 3 2 3H4',
  // An open padlock.
  unlock: 'M3.5 7.5h9v6.5h-9z M5.5 7.5V5a2.5 2.5 0 0 1 5-0.5 M8 10v1.5',
  // Two chevrons: a boundary crossed.
  act: 'M3 3l4 5-4 5 M8.5 3l4 5-4 5',
  // A telescope on a tripod.
  telescope: 'M2.5 7.5l9-4 1.2 2.8-9 4z M7 9l-2 5 M7 9l2 5 M11.5 3.5l1.2 2.8',
  // A rolled plan with a grid.
  blueprint: 'M2.5 3.5h11v9h-11z M2.5 7h11 M2.5 10h11 M6 3.5v9 M10 3.5v9',
  // A flask.
  research: 'M6 2h4 M6.5 2v4.5L3 13.5h10L9.5 6.5V2 M4.6 10.5h6.8',
  // A block with a door.
  building: 'M2.5 14V6l5.5-3.5L13.5 6v8z M6.5 14v-4h3v4',
  // A target: a project's goal.
  project: 'M8 2.2a5.8 5.8 0 1 1 0 11.6a5.8 5.8 0 1 1 0-11.6 M8 5.2a2.8 2.8 0 1 1 0 5.6a2.8 2.8 0 1 1 0-5.6 M8 7.4v1.2',
  // A wave: always on.
  passive: 'M1.5 8c1.6-3 3.2-3 4.8 0s3.2 3 4.8 0 2.4-2.4 3.4-1.2',
};

export const KIND_NAMES: Record<IconKind, string> = {
  quest: 'Quest',
  unlock: 'Unlock',
  act: 'Act boundary',
  telescope: 'Telescope',
  blueprint: 'Blueprint',
  research: 'Research',
  building: 'Building',
  project: 'Project',
  passive: 'Passive',
};

/** A kind's icon as an inline SVG element (in HTML). */
export function KindIcon({ kind, size = 14, title }: { kind: IconKind; size?: number; title?: string }) {
  return (
    <svg class="kind-icon" width={size} height={size} viewBox="0 0 16 16" aria-hidden={title ? undefined : true} role={title ? 'img' : undefined}>
      {title && <title>{title}</title>}
      <path d={PATHS[kind]} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
    </svg>
  );
}

/** The same icon inside an SVG, centered on (x, y). */
export function KindGlyph({ kind, x, y, size = 12 }: { kind: IconKind; x: number; y: number; size?: number }) {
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
