// One node of the Cortex's tree as drawn: a round socket with its glyph, rank pips, parts and
// badges. The takeover (`Cortex.tsx`) places it and hands it every click and hover.

import { SPAN, at, center } from './cortexLayout';
import { axGlow, color, drawPick, drawRank, live, nextSector, partMid, rank, sectorIndex, slice, type Node, type Pending, type State } from './cortexTree';
import { GLYPHS } from './cortexGlyphs';
import { f1, pt } from './cortexDecor';
import { planNumbers } from './cortexPlanner';
import { panelText } from '../panelText';

/** A talent joined to a hovered locked node, which would open it: at full rank, or still missing. */
export type Need = 'have' | 'miss';

export const glyph = (key: string, size: number, x = 0, y = 0) => (
  <g class="cx-glyph" transform={`translate(${f1(x - size / 2)} ${f1(y - size / 2)}) scale(${(size / 24).toFixed(3)})`} dangerouslySetInnerHTML={{ __html: GLYPHS[key] ?? '' }} />
);

/** The core's glow and fill, `<prefix>-core-fill` and `<prefix>-core-halo`. */
export const CoreGradients = ({ prefix }: { prefix: string }) => (
  <>
    <radialGradient id={`${prefix}-core-fill`}>
      <stop offset="0%" stop-color="#fff3d6" />
      <stop offset="35%" stop-color="#ffc861" />
      <stop offset="75%" stop-color="#b36a00" />
      <stop offset="100%" stop-color="#3a2200" />
    </radialGradient>
    <radialGradient id={`${prefix}-core-halo`}>
      <stop offset="45%" stop-color="#f5a524" stop-opacity="0.5" />
      <stop offset="100%" stop-color="#f5a524" stop-opacity="0" />
    </radialGradient>
  </>
);

/** One node: a round socket with a glyph, rank pips on the rim; a split socket's parts as slices. */
export function Socket({
  n,
  st,
  hover,
  refused,
  need,
  onAdd,
  onRemove,
  onEnter,
  onFocusAt,
  onLeave,
}: {
  n: Node;
  st: State;
  hover: number | null | undefined;
  refused: boolean;
  /** Set when it would open the hovered locked node. */
  need: Need | undefined;
  onAdd: (part: number | null) => void;
  onRemove: () => void;
  onEnter: (part: number | null) => void;
  onFocusAt: (el: Element) => void;
  onLeave: () => void;
}) {
  const c = color(n.sector);
  const r = n.size;
  // Drawn from the build, except that a talent pending removal still works: it stays lit,
  // marked (224). `st` (the build's) still decides clicks and the tooltip.
  const pick = drawPick(n.id);
  const pend: Pending | undefined = live.pending[n.id];
  const activePick = live.activePicks[n.id];
  const activeRank = live.activeRanks[n.id] ?? 0;
  const dr = drawRank(n.id);
  const planNums = live.planning ? planNumbers(n.id) : [];
  const planW = Math.max(22, 9.5 * planNums.join(',').length + 9);
  const drawSt: State = pend === 'removing' && st !== 'owned' ? (dr >= n.ranks ? 'owned' : 'partial') : st;
  // 434: a capstone's diamond is its branch's Axiom mark: full color in every state, glowing
  // while an Axiom of the branch is free. Its halo says owned, as on every talent.
  const end = n.kind === 'end';
  const axLit = end && axGlow(n.sector);
  const ctx = (e: MouseEvent) => {
    e.preventDefault();
    onRemove();
  };
  const handlers = (part: number | null) => ({
    onMouseEnter: () => onEnter(part),
    onClick: (e: MouseEvent) => {
      e.stopPropagation();
      onAdd(part);
    },
  });
  let body;
  if (n.parts) {
    body = (
      <>
        <circle class="cx-bezel" r={r + 3} />
        {n.parts.map((pp, i) => {
          const taken = pick === i;
          // A pending switch: the part working now until the next retirement.
          const working = pend === 'switching' && activePick === i && !taken;
          const [gx, gy] = partMid(n, i, r * 0.48);
          const [ox, oy] = partMid(n, i, 1.6);
          return (
            <g
              key={i}
              class={`cx-part${taken ? ' cx-taken' : working ? ' cx-working' : pick !== undefined ? ' cx-other' : ''}${hover === i ? ' cx-hov' : ''}`}
              data-part={i}
              transform={`translate(${f1(ox)} ${f1(oy)})`}
              {...handlers(i)}
            >
              <path class="cx-slice" d={slice(n, i, r)} style={taken || working ? { fill: `url(#cx-fill-${n.sector})` } : undefined} />
              {glyph(pp.glyph, 14, gx, gy)}
            </g>
          );
        })}
      </>
    );
  } else if (n.kind === 'bridge') {
    const next = nextSector(n.sector).id;
    const other = color(next);
    // Each half of the bezel in one neighbor's color, split across the boundary; once bought,
    // each half of the disc is filled like a bought node of that neighbor.
    const a = center(sectorIndex(n.sector)) + SPAN / 2;
    const arc = (from: number, to: number) => `M ${pt(at(r + 2, from))} A ${r + 2} ${r + 2} 0 0 1 ${pt(at(r + 2, to))}`;
    const half = (from: number, to: number) => `M ${pt(at(r, from))} A ${r} ${r} 0 0 1 ${pt(at(r, to))} Z`;
    body = (
      <g {...handlers(null)}>
        <circle class="cx-disc" r={r} />
        {drawSt === 'owned' && (
          <>
            <path class="cx-bridge-fill" data-half={n.sector} d={half(a + 180, a + 360)} style={{ fill: `url(#cx-fill-${n.sector})` }} />
            <path class="cx-bridge-fill" data-half={next} d={half(a, a + 180)} style={{ fill: `url(#cx-fill-${next})` }} />
          </>
        )}
        <path class="cx-half" d={arc(a + 180, a + 360)} style={{ stroke: c }} />
        <path class="cx-half" d={arc(a, a + 180)} style={{ stroke: other }} />
        {glyph(n.glyph, r * 1.05)}
      </g>
    );
  } else {
    body = (
      <g {...handlers(null)}>
        {n.kind === 'end' && <circle class="cx-end-ring" r={r + 6} />}
        <circle class="cx-bezel" r={r + 2.5} />
        <circle class="cx-disc" r={r} style={drawSt === 'owned' ? { fill: `url(#cx-fill-${n.sector})` } : undefined} />
        {drawSt === 'partial' && <circle class="cx-partial-fill" r={r * (0.35 + (0.55 * dr) / n.ranks)} />}
        {glyph(n.glyph, r * (n.kind === 'end' ? 1.1 : 1.15))}
      </g>
    );
  }
  // Rank pips around the top of the rim.
  const pips =
    n.ranks > 1
      ? Array.from({ length: n.ranks }, (_, k) => {
          const a = -90 + (k - (n.ranks - 1) / 2) * 24;
          const [x, y] = at(r + 9, a);
          // A rank being removed still works (lit, marked); one being added waits (queued).
          const mark = k < rank(n.id) ? (k >= activeRank ? ' cx-pip-on cx-pip-adding' : ' cx-pip-on') : k < dr ? ' cx-pip-on cx-pip-removing' : '';
          return <circle key={k} class={`cx-pip${mark}`} cx={f1(x)} cy={f1(y)} r="3.6" />;
        })
      : null;
  return (
    <g
      class={`cx-node cx-${n.kind} cx-${drawSt}${pend ? ` cx-pend-${pend}` : ''}${live.draft.has(n.id) ? ' cx-draft' : ''}${hover !== undefined ? ' cx-hover' : ''}${refused ? ' cx-refused' : ''}${axLit ? ' cx-ax-lit' : ''}`}
      data-axiom-glow={end ? (axLit ? '1' : '0') : undefined}
      transform={`translate(${f1(n.x)} ${f1(n.y)})`}
      style={{ color: c }}
      data-node={n.id}
      data-state={st}
      data-pending={pend ?? ''}
      data-draft={live.draft.has(n.id) ? '1' : '0'}
      data-rank={rank(n.id)}
      data-active-rank={activeRank}
      data-pick={pick ?? ''}
      data-near={n.near.join(' ')}
      data-r={r}
      data-need={need ?? ''}
      role="button"
      tabIndex={0}
      aria-label={n.parts ? `${panelText('earth_tech.pick_one_of')} ${n.parts.map((pp) => `${pp.name} (${pp.text})`).join(' or ')}` : `${n.name}: ${n.text}`}
      onMouseLeave={onLeave}
      onContextMenu={ctx}
      // A click doesn't focus the node (292): an unseen focus took the page's keys, so Space
      // bought a rank instead of pausing, and the focus reset a split's hovered part.
      onMouseDown={(e) => e.preventDefault()}
      onFocus={(e) => {
        onFocusAt(e.currentTarget as Element);
        onEnter(n.parts ? (pick ?? 0) : null);
      }}
      onBlur={onLeave}
      onKeyDown={(e) => {
        // Kept here: the page's own keys (space pauses) must not see them.
        const k = n.parts?.length ?? 0;
        // 458: with no part hovered (the mouse crossed another node), the lit part, as on focus.
        const cur = typeof hover === 'number' ? hover : (pick ?? 0);
        if ((e.key === 'Enter' || e.key === ' ') && e.repeat) {
          // A held key adds once.
        } else if (e.key === 'Enter' || e.key === ' ') onAdd(k ? cur : null);
        else if (e.key === 'Delete' || e.key === 'Backspace') onRemove();
        else if (k && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) onEnter((cur + (e.key === 'ArrowRight' ? 1 : k - 1)) % k);
        else return;
        e.preventDefault();
        e.stopPropagation();
      }}
    >
      {(drawSt === 'buyable' || drawSt === 'owned' || drawSt === 'partial') && <circle class="cx-halo" r={r + 16} style={{ fill: `url(#cx-glow-${n.sector})` }} />}
      {need && (
        <g class={`cx-prereq cx-need-${need}`}>
          <circle class="cx-e-case" r={r + (n.kind === 'end' ? 11 : n.kind === 'split' ? 8 : 7)} />
          <circle class="cx-e-need" r={r + (n.kind === 'end' ? 11 : n.kind === 'split' ? 8 : 7)} />
        </g>
      )}
      {body}
      {pips}
      {n.kind === 'end' && drawSt === 'owned' && (
        <g class="cx-axiom-badge" transform={`translate(${f1(r * 0.75)} ${f1(-r * 0.75)})`}>
          <path d="M 0 -6 L 6 0 L 0 6 L -6 0 Z" />
        </g>
      )}
      {/* 432: its number in the plan's order (one a rank), a plain number. */}
      {planNums.length > 0 && (
        <g class="cx-plan-num" data-plan-number={planNums.join(',')} transform={`translate(${f1(r * 0.85)} ${f1(r * 0.85)})`}>
          <rect x={-planW / 2} y="-11" width={planW} height="22" rx="11" />
          <text y="5.5">{planNums.join(',')}</text>
        </g>
      )}
      {/* What the next retirement does here: − removing, + adding, ⇄ switching (224). */}
      {pend && (
        <g class={`cx-pend-badge cx-pend-badge-${pend}`} data-pend-badge={pend} transform={`translate(${f1(-r * 0.78)} ${f1(-r * 0.78)})`}>
          <circle r="7.5" />
          <text y="3.6">{pend === 'removing' ? '−' : pend === 'adding' ? '+' : '⇄'}</text>
        </g>
      )}
    </g>
  );
}
