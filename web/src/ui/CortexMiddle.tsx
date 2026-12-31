// The middle of the talent tree, for The Cortex's card (603; CardPicture.tsx): the core and its first
// talents sharp, the next tiers blurred, each talent in its real place with its real glyph and lines.
// Every talent is drawn the same, as one open to take: no points, ranks or picks, which are live.

import type { CortexView } from '../engine';
import { CORE_R, PLACES, RIM_R, SECTOR_DEFS, SPAN, at, center, linkPoints, links, type SectorDef, type Spec } from './cortexLayout';
import { CSS } from './cortexCss';
import { f1, pt } from './cortexDecor';
import { CoreGradients, glyph } from './CortexSocket';
import { color } from './cortexTree';

/** The drawing's half width and height, in the tree's units: the first two tiers and part of the third. */
const [HALF_W, HALF_H] = [300, 176];
const R = 18;

/** The talents of the first tiers up to `last`, each with its sector. */
const TALENTS: { id: string; tier: number; sd: SectorDef; sp: Spec }[] = SECTOR_DEFS.flatMap((sd) => sd.specs.filter((sp) => sp.at[1] <= 3).map((sp) => ({ id: `${sd.id}-${sp.s}`, tier: sp.at[1], sd, sp })));

export function CortexMiddle({ nodes }: { nodes: CortexView['nodes'] }) {
  const tier = new Map(TALENTS.map((t) => [t.id, t.tier]));
  const lines = links(nodes).filter((l) => tier.has(l.to) && (l.from === null || tier.has(l.from)));
  const layer = (first: boolean) => (
    <>
      {lines
        .filter((l) => (l.from === null) === first)
        .map((l) => (
          <path key={`${l.from}>${l.to}`} class="cx-e-line" d={`M ${linkPoints(l.from, l.to).map(pt).join(' L ')}`} />
        ))}
      {TALENTS.filter((t) => (t.tier === 1) === first).map((t) => {
        const [x, y] = PLACES.get(t.id)!;
        return (
          <g key={t.id} transform={`translate(${f1(x)} ${f1(y)})`} style={{ color: color(t.sd.id) }}>
            <circle class="cx-bezel" r={R + 2.5} />
            <circle class="cx-disc" r={R} />
            {glyph(t.sp.g, R * 1.15)}
          </g>
        );
      })}
    </>
  );
  return (
    <div class="cx-root">
      <style>{CSS}</style>
      <svg viewBox={`${-HALF_W} ${-HALF_H} ${2 * HALF_W} ${2 * HALF_H}`} preserveAspectRatio="xMidYMid slice">
        <defs>
          <CoreGradients prefix="cardpic" />
        </defs>
        {SECTOR_DEFS.map((s, i) => {
          const [a0, a1] = [center(i) - SPAN / 2, center(i) + SPAN / 2];
          return <path key={s.id} class="cx-floor" style={{ color: color(s.id) }} d={`M 0 0 L ${pt(at(RIM_R, a0))} A ${RIM_R} ${RIM_R} 0 0 1 ${pt(at(RIM_R, a1))} Z`} />;
        })}
        <g class="cardpic-soft">{layer(false)}</g>
        {layer(true)}
        <circle class="cx-core-halo" r={CORE_R + 34} style={{ fill: 'url(#cardpic-core-halo)', animation: 'none' }} />
        <circle class="cx-core-ring" r={CORE_R + 4} />
        <circle class="cx-core-orb" r={CORE_R - 6} style={{ fill: 'url(#cardpic-core-fill)' }} />
      </svg>
    </div>
  );
}
