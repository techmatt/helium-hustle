// The Timeline view (179; spec: docs/ui/timeline.md): calendar time at a glance, how much
// is left and what retiring now costs. UI only, on placeholder data behind cheats: it reads
// a `TimelineSource` (timelineData.ts), so wiring in the real calendar swaps the source.

import { Fragment } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { num } from '../format';
import { KIND_NAMES, KindGlyph, KindIcon } from './kindIcons';
import {
  clusterPins,
  headerParts,
  sampleAt,
  yearX,
  type GapSeg,
  type Pin,
  type PinMark,
  type RunSeg,
  type TimelineData,
  type TimelineRow,
  type TimelineSource,
} from './timelineData';
import { MockBar, useMock } from './MockBar';
import { setScenario, mockIsLater, viewsMock } from './viewsMock';

/** What the detail pane shows: hovered (a preview) or clicked (pinned). */
type Sel =
  | { kind: 'run'; row: number; id: string }
  | { kind: 'gap'; row: number; id: string }
  | { kind: 'pin'; id: string }
  | { kind: 'deposit'; row: number; index: number }
  | { kind: 'tech'; year: number };

const same = (a: Sel | null, b: Sel | null) => JSON.stringify(a) === JSON.stringify(b);

// Geometry, in px.
const GUTTER = 96; // row and lane labels
const PAD_R = 16;
const TOP = 40; // marker labels, then the year labels, then the axis
const ROW_CUR = 40;
const ROW_PAST = 30;
const ROW_GAP = 8;
const TECH_H = 110;
const PINS_H = 44;
const LANE_GAP = 16;
const PIN_R = 9;
/** Pins closer than this merge into a cluster. */
const PIN_MIN_GAP = 2 * PIN_R + 2;
/** A "+N" cluster's width. */
const CLUSTER_W = 30;

export function TimelineView({ source }: { source: TimelineSource }) {
  useMock();
  const d = source.read();
  // The live gap grows: redraw while retiring.
  const [, setFrame] = useState(0);
  const retiring = d?.backOnline != null;
  useEffect(() => {
    if (!retiring) return;
    const id = window.setInterval(() => setFrame((n) => n + 1), 100);
    return () => window.clearInterval(id);
  }, [retiring]);
  const [preview, setPreview] = useState(false);
  const [hover, setHover] = useState<Sel | null>(null);
  const [pinned, setPinned] = useState<Sel | null>(null);
  // Another placeholder state is other data: a pin or hover into the old one goes.
  const stateKey = `${viewsMock.scenario}|${viewsMock.threeTimelines}|${viewsMock.retireFromLater}`;
  useEffect(() => {
    setPinned(null);
    setHover(null);
  }, [stateKey]);
  if (!d) return <Hidden view="Timeline" />;
  const sel = hover ?? pinned;
  const toggle = (s: Sel) => setPinned((cur) => (same(cur, s) ? null : s));
  const parts = headerParts(d, preview && !retiring);
  return (
    <div class="xv tl-view" data-view="timeline">
      <MockBar timeline />
      <div class={`card xv-head tl-head${preview ? ' previewing' : ''}`}>
        <p class="tl-header" data-testid="tl-header">
          {parts.map((p, i) => (
            <Fragment key={i}>
              {i > 0 && <span class="tl-sep"> · </span>}
              <span class={i === 0 ? 'tl-year' : i === 3 && !retiring ? 'tl-cost' : undefined}>{p}</span>
            </Fragment>
          ))}
        </p>
        <button
          type="button"
          class="tl-retire"
          data-testid="tl-retire"
          disabled={retiring}
          title={retiring ? 'Retiring: the gap runs its full length' : `Costs ${d.retireYears} years: back online ${Math.floor(d.now) + d.retireYears}`}
          onMouseEnter={() => setPreview(true)}
          onMouseLeave={() => setPreview(false)}
          onFocus={() => setPreview(true)}
          onBlur={() => setPreview(false)}
          onClick={() => {
            setPreview(false);
            setScenario('retiring', performance.now(), mockIsLater());
          }}
        >
          {retiring ? 'Retiring…' : 'Retire'}
        </button>
      </div>
      <div class="tl-main">
        <Chart d={d} preview={preview && !retiring} sel={sel} pinned={pinned} setHover={setHover} toggle={toggle} />
        <Detail d={d} sel={sel} pinned={pinned !== null && hover === null} preview={preview && !retiring} unpin={() => setPinned(null)} />
      </div>
    </div>
  );
}

/** Act 1: the view does not open; with cheats, the mock bar still offers the other states. */
export function Hidden({ view }: { view: string }) {
  return (
    <div class="xv" data-view-hidden={view}>
      <MockBar timeline={view === 'Timeline'} />
      <div class="card xv-empty">
        <h3>{view} opens in Act 2</h3>
        <p class="muted">Hidden in Act 1: the tile shows only once the calendar starts. Pick another state above.</p>
      </div>
    </div>
  );
}

/** Measures an element's width. */
function useWidth<T extends HTMLElement>(): [preact.RefObject<T | null>, number] {
  const ref = useRef<T>(null);
  const [w, setW] = useState(0);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setW(el.clientWidth));
    ro.observe(el);
    setW(el.clientWidth);
    return () => ro.disconnect();
  }, []);
  return [ref, w];
}

function Chart({
  d,
  preview,
  sel,
  pinned,
  setHover,
  toggle,
}: {
  d: TimelineData;
  preview: boolean;
  sel: Sel | null;
  pinned: Sel | null;
  setHover: (s: Sel | null) => void;
  toggle: (s: Sel) => void;
}) {
  const [ref, width] = useWidth<HTMLDivElement>();
  // The open cluster, by its first pin's id (marks are rebuilt on every draw).
  const [clusterId, setCluster] = useState<string | null>(null);
  const closeTimer = useRef<number | null>(null);
  const keepCluster = () => {
    if (closeTimer.current !== null) window.clearTimeout(closeTimer.current);
    closeTimer.current = null;
  };
  const dropCluster = () => {
    keepCluster();
    closeTimer.current = window.setTimeout(() => setCluster(null), 220);
  };
  // The card's 4 px side padding is inside clientWidth.
  const W = Math.max(width - 8, 360);
  const x0 = GUTTER;
  const x1 = W - PAD_R;
  const X = (y: number) => yearX(y, d.start, d.arrival, x0, x1);
  const cur = d.rows.find((r) => r.current) ?? d.rows[d.rows.length - 1];
  const curIndex = d.rows.indexOf(cur);
  // Rows, then the Earth Tech lane, then the pins lane.
  let y = TOP + 8;
  const rowY = d.rows.map((r) => {
    const at = y;
    y += (r === cur ? ROW_CUR : ROW_PAST) + ROW_GAP;
    return at;
  });
  const techY = y + LANE_GAP - ROW_GAP;
  const pinsY = techY + TECH_H + LANE_GAP;
  const H = pinsY + PINS_H + 6;
  const now = d.now;
  const nowX = X(now);
  const step = W < 640 ? 20 : 10;
  const ticks: number[] = [];
  for (let t = d.start; t <= d.arrival; t += step) ticks.push(t);
  const marks = clusterPins(cur.pins, X, PIN_MIN_GAP, CLUSTER_W + 4);
  const open = marks.find((m) => m.pins.length > 1 && m.pins[0].id === clusterId) ?? null;
  const isSel = (s: Sel) => same(sel, s);
  const isPinned = (s: Sel) => same(pinned, s);
  const act = (s: Sel) => ({
    tabIndex: 0,
    role: 'button',
    onMouseEnter: () => setHover(s),
    onMouseLeave: () => setHover(null),
    onFocus: () => setHover(s),
    onBlur: () => setHover(null),
    onClick: () => toggle(s),
    onKeyDown: (e: KeyboardEvent) => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        toggle(s);
      }
    },
  });
  const band = cur.act1;
  const lanesBottom = pinsY + PINS_H;
  const ghostEnd = now + d.retireYears;
  return (
    <div class="card tl-chart" ref={ref} data-testid="tl-chart">
      {width > 0 && (
        <svg width={W} height={H} class="tl-svg" role="img" aria-label="The timeline: runs, retirement gaps, Earth Tech and milestones from 2100 to the arrival">
          <defs>
            <pattern id="tl-hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
              <rect width="6" height="6" class="tl-hatch-bg" />
              <line x1="0" y1="0" x2="0" y2="6" class="tl-hatch-line" />
            </pattern>
            <pattern id="tl-hatch-ghost" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
              <line x1="0" y1="0" x2="0" y2="6" class="tl-hatch-ghost" />
            </pattern>
          </defs>
          {/* Act 1, before the calendar: a shaded band down every lane of the current row. */}
          {band && (
            <g class="tl-band" data-testid="tl-act1">
              <rect x={X(band.from)} y={TOP - 6} width={X(band.to) - X(band.from)} height={lanesBottom - TOP + 6} />
              <text x={(X(band.from) + X(band.to)) / 2} y={techY + TECH_H / 2 - 4} class="tl-band-title">
                Act 1
              </text>
              <text x={(X(band.from) + X(band.to)) / 2} y={techY + TECH_H / 2 + 10} class="tl-band-sub">
                before the calendar
              </text>
            </g>
          )}
          {/* The axis: years only. */}
          <line x1={x0} x2={x1} y1={TOP} y2={TOP} class="tl-axis" />
          {ticks.map((t) => (
            <g key={t}>
              <line x1={X(t)} x2={X(t)} y1={TOP} y2={lanesBottom} class="tl-grid" />
              {/* The arrival's own label names its year. */}
              {t !== d.arrival && (
                <text x={X(t)} y={TOP - 6} class="tl-tick">
                  {t}
                </text>
              )}
            </g>
          ))}
          {/* Rows: one per timeline; the current one taller and highlighted. */}
          {d.rows.map((r, i) => (
            <Row
              key={r.number}
              r={r}
              ri={i}
              y={rowY[i]}
              h={r === cur ? ROW_CUR : ROW_PAST}
              X={X}
              W={W}
              many={d.rows.length > 1}
              act={act}
              isSel={isSel}
              isPinned={isPinned}
            />
          ))}
          {/* Retire preview: a ghost gap from now, its years, and where the run restarts. */}
          {preview && (
            <g class="tl-ghost" data-testid="tl-ghost">
              <rect x={nowX} y={rowY[curIndex] + 12} width={X(ghostEnd) - nowX} height={ROW_CUR - 14} fill="url(#tl-hatch-ghost)" />
              <rect x={nowX} y={rowY[curIndex] + 12} width={X(ghostEnd) - nowX} height={ROW_CUR - 14} class="tl-ghost-edge" />
              <text x={(nowX + X(ghostEnd)) / 2} y={rowY[curIndex] + 9} class="tl-gap-label tl-ghost-label">
                {d.retireYears} yrs
              </text>
              <line x1={X(ghostEnd)} x2={X(ghostEnd)} y1={TOP} y2={lanesBottom} class="tl-ghost-line" />
              <text x={X(ghostEnd) + 5} y={techY + 14} class="tl-marker-label tl-ghost-text" text-anchor="start">
                back online {Math.floor(ghostEnd)}
              </text>
            </g>
          )}
          {/* Lane labels. */}
          <text x={8} y={techY + 14} class="tl-lane-label">
            Earth Tech
          </text>
          <text x={8} y={pinsY + PINS_H / 2 + 4} class="tl-lane-label">
            Milestones
          </text>
          <TechLane row={cur} d={d} X={X} y={techY} x0={x0} x1={x1} now={now} sel={sel} setHover={setHover} toggle={toggle} />
          <line x1={x0} x2={x1} y1={pinsY + PINS_H / 2} y2={pinsY + PINS_H / 2} class="tl-pin-rail" />
          {marks.map((m) => (
            <PinMarkG
              key={m.pins[0].id}
              m={m}
              y={pinsY + PINS_H / 2}
              act={act}
              isSel={isSel}
              open={open === m}
              openCluster={() => {
                keepCluster();
                setCluster(m.pins[0].id);
              }}
              dropCluster={dropCluster}
            />
          ))}
          {/* Now and the arrival, over everything. */}
          <line x1={nowX} x2={nowX} y1={TOP - 14} y2={lanesBottom} class="tl-now" />
          <text x={nowX} y={12} class="tl-marker-label tl-now-label" text-anchor="middle" data-testid="tl-now">
            Now {Math.floor(now)}
          </text>
          <line x1={X(d.arrival)} x2={X(d.arrival)} y1={TOP - 14} y2={lanesBottom} class="tl-arrival" />
          <text x={X(d.arrival)} y={12} class="tl-marker-label tl-arrival-label" text-anchor="end" data-testid="tl-arrival">
            Arrival {d.arrival} · {d.arrivalBasis}
          </text>
        </svg>
      )}
      {open && (
        <ClusterList
          m={open}
          left={open.x}
          top={pinsY + PINS_H / 2 - PIN_R - 6}
          width={W}
          act={act}
          isSel={isSel}
          keep={keepCluster}
          drop={dropCluster}
        />
      )}
    </div>
  );
}

type Act = (s: Sel) => Record<string, unknown>;

function Row({
  r,
  ri,
  y,
  h,
  X,
  W,
  many,
  act,
  isSel,
  isPinned,
}: {
  r: TimelineRow;
  ri: number;
  y: number;
  h: number;
  X: (y: number) => number;
  W: number;
  many: boolean;
  act: Act;
  isSel: (s: Sel) => boolean;
  isPinned: (s: Sel) => boolean;
}) {
  // Every row keeps room above its bar for its gaps' year labels.
  const barY = y + 12;
  const barH = h - 14;
  return (
    <g class={`tl-row${r.current ? ' current' : ' past'}`} data-row={r.number}>
      {many && r.current && <rect x={2} y={y - 2} width={W - 4} height={h + 2} rx={4} class="tl-row-hl" />}
      {/* A past row's own Act 1 band. */}
      {!r.current && r.act1 && <rect x={X(r.act1.from)} y={barY - 2} width={X(r.act1.to) - X(r.act1.from)} height={barH + 4} class="tl-band-row" />}
      <text x={8} y={barY + barH / 2 + 4} class={`tl-row-label${r.current ? ' current' : ''}`}>
        Timeline {r.number}
      </text>
      {r.segments.map((s) => {
        const sx = X(s.start);
        const w = Math.max(1.5, X(s.end) - sx);
        const key: Sel = { kind: s.kind, row: ri, id: s.id };
        const cls = `tl-seg tl-${s.kind}${s.kind === 'run' && s.current ? ' current' : ''}${s.kind === 'gap' && s.live ? ' live' : ''}${s.act1 ? ' act1' : ''}${isSel(key) ? ' sel' : ''}${isPinned(key) ? ' pinned' : ''}`;
        return (
          <g key={s.id} {...act(key)} class={cls} data-seg={s.id}>
            {s.kind === 'gap' ? (
              <rect x={sx} y={barY} width={w} height={barH} fill="url(#tl-hatch)" class="tl-gap-rect" />
            ) : (
              <rect x={sx} y={barY} width={w} height={barH} rx={2} class="tl-run-rect" />
            )}
            {/* A wider invisible target for thin segments. */}
            <rect x={sx - 2} y={barY - 2} width={w + 4} height={barH + 4} class="tl-hit" />
            {s.kind === 'gap' && s.years !== null && (
              <text x={sx + w / 2} y={barY - 3} class="tl-gap-label">
                {s.live ? `${(s.end - s.start).toFixed(1)} yrs` : `${s.years} yrs`}
              </text>
            )}
          </g>
        );
      })}
      {r.deposits.map((dep, i) => {
        const dx = X(dep.year);
        const cy = barY + barH / 2;
        const key: Sel = { kind: 'deposit', row: ri, index: i };
        return (
          <g key={i} {...act(key)} class={`tl-deposit${isSel(key) ? ' sel' : ''}`}>
            <path d={`M${dx} ${cy - 6}L${dx + 6} ${cy}L${dx} ${cy + 6}L${dx - 6} ${cy}Z`} />
          </g>
        );
      })}
      {!r.current && r.outcome && (
        <title>
          Timeline {r.number}: {r.outcome}
        </title>
      )}
    </g>
  );
}

function TechLane({
  row,
  d,
  X,
  y,
  x0,
  x1,
  now,
  sel,
  setHover,
  toggle,
}: {
  row: TimelineRow;
  d: TimelineData;
  X: (y: number) => number;
  y: number;
  x0: number;
  x1: number;
  now: number;
  sel: Sel | null;
  setHover: (s: Sel | null) => void;
  toggle: (s: Sel) => void;
}) {
  const tech = row.tech;
  const top = Math.max(1, ...tech.map((t) => t.values.reduce((a, b) => a + b, 0)));
  const Y = (v: number) => y + TECH_H - (v / top) * (TECH_H - 6);
  const yearAt = (px: number) => d.start + ((px - x0) / (x1 - x0)) * (d.arrival - d.start);
  const areas = d.categories.map((c, k) => {
    const lo = (t: { values: number[] }) => t.values.slice(0, k).reduce((a, b) => a + b, 0);
    const hi = (t: { values: number[] }) => lo(t) + t.values[k];
    const fwd = tech.map((t) => `${X(t.year).toFixed(1)},${Y(hi(t)).toFixed(1)}`);
    const back = [...tech].reverse().map((t) => `${X(t.year).toFixed(1)},${Y(lo(t)).toFixed(1)}`);
    return { c, d: tech.length ? `M${fwd.join('L')}L${back.join('L')}Z` : '' };
  });
  const s = sel?.kind === 'tech' ? sampleAt(tech, sel.year) : null;
  const from = tech[0]?.year ?? now;
  const pick = (e: MouseEvent): Sel | null => {
    const svg = (e.currentTarget as SVGElement).ownerSVGElement;
    if (!svg) return null;
    const px = e.clientX - svg.getBoundingClientRect().left;
    const yr = Math.round(yearAt(px));
    if (yr < from || yr > now) return null;
    return { kind: 'tech', year: yr };
  };
  return (
    <g class="tl-tech" data-testid="tl-tech">
      <rect x={x0} y={y} width={x1 - x0} height={TECH_H} class="tl-lane-bg" />
      {areas.map((a) => (
        <path key={a.c.id} d={a.d} class="tl-area" style={{ fill: `var(--et-${a.c.id})` }} />
      ))}
      {s && (
        <g class="tl-tech-guide">
          <line x1={X(s.year)} x2={X(s.year)} y1={y} y2={y + TECH_H} />
          <circle cx={X(s.year)} cy={Y(s.values.reduce((a, b) => a + b, 0))} r={3.5} />
        </g>
      )}
      <rect
        x={X(from)}
        y={y}
        width={Math.max(0, X(now) - X(from))}
        height={TECH_H}
        class="tl-hit tl-tech-hit"
        onMouseMove={(e) => setHover(pick(e as unknown as MouseEvent))}
        onMouseLeave={() => setHover(null)}
        onClick={(e) => {
          const p = pick(e as unknown as MouseEvent);
          if (p) toggle(p);
        }}
      />
    </g>
  );
}

function PinMarkG({
  m,
  y,
  act,
  isSel,
  open,
  openCluster,
  dropCluster,
}: {
  m: PinMark;
  y: number;
  act: Act;
  isSel: (s: Sel) => boolean;
  open: boolean;
  openCluster: () => void;
  dropCluster: () => void;
}) {
  if (m.pins.length === 1) {
    const p = m.pins[0];
    const key: Sel = { kind: 'pin', id: p.id };
    return (
      <g {...act(key)} class={`tl-pin kind-${p.kind}${isSel(key) ? ' sel' : ''}`} data-pin={p.id}>
        <circle cx={m.x} cy={y} r={PIN_R} />
        <KindGlyph kind={p.kind} x={m.x} y={y} size={12} />
      </g>
    );
  }
  const w = CLUSTER_W;
  return (
    <g
      class={`tl-cluster${open ? ' open' : ''}`}
      data-cluster={m.pins.length}
      tabIndex={0}
      role="button"
      aria-label={`${m.pins.length} milestones`}
      onMouseEnter={openCluster}
      onMouseLeave={dropCluster}
      onFocus={openCluster}
      onBlur={dropCluster}
      onClick={openCluster}
    >
      <rect x={m.x - w / 2} y={y - PIN_R - 1} width={w} height={2 * PIN_R + 2} rx={PIN_R + 1} />
      <text x={m.x} y={y + 4}>
        +{m.pins.length}
      </text>
    </g>
  );
}

/** A cluster expanded: its pins as a list over the lane. */
function ClusterList({
  m,
  left,
  top,
  width,
  act,
  isSel,
  keep,
  drop,
}: {
  m: PinMark;
  left: number;
  top: number;
  width: number;
  act: Act;
  isSel: (s: Sel) => boolean;
  keep: () => void;
  drop: () => void;
}) {
  // Kept inside the chart: anchored by its left edge, clamped at the right.
  const W = 230;
  const x = Math.min(Math.max(8, left - W / 2), width - W - 8);
  return (
    <div class="tl-cluster-list" style={{ left: `${x}px`, bottom: `calc(100% - ${top}px)`, width: `${W}px` }} onMouseEnter={keep} onMouseLeave={drop} onFocusIn={keep} onFocusOut={drop} data-testid="tl-cluster-list">
      {m.pins.map((p) => {
        const key: Sel = { kind: 'pin', id: p.id };
        return (
          <div key={p.id} {...act(key)} class={`tl-cluster-item kind-${p.kind}${isSel(key) ? ' sel' : ''}`}>
            <KindIcon kind={p.kind} />
            <span class="tl-ci-name">{p.name}</span>
            <span class="tl-ci-year">{Math.floor(p.year)}</span>
          </div>
        );
      })}
    </div>
  );
}

// ---- the detail pane ----

function findSeg(d: TimelineData, row: number, id: string): RunSeg | GapSeg | null {
  return d.rows[row]?.segments.find((s) => s.id === id) ?? null;
}

function findPin(d: TimelineData, id: string): Pin | null {
  for (const r of d.rows) for (const p of r.pins) if (p.id === id) return p;
  return null;
}

/** A pin inside its own timeline's Act 1 band (placed by its day, not a calendar date). */
function pinInAct1(d: TimelineData, p: Pin): boolean {
  const band = d.rows.find((r) => r.pins.includes(p))?.act1;
  return !!band && p.year < band.to;
}

const yrs = (a: number, b: number) => `${(b - a).toFixed(1)} yrs`;

function Detail({ d, sel, pinned, preview, unpin }: { d: TimelineData; sel: Sel | null; pinned: boolean; preview: boolean; unpin: () => void }) {
  let body;
  if (preview) {
    const now = Math.floor(d.now);
    const back = now + d.retireYears;
    body = (
      <>
        <DetailHead kicker="Retire now" title={`Back online ${back}`} />
        <dl class="xv-dl">
          <dt>Gap</dt>
          <dd>
            {d.retireYears} years, {now}–{back}
          </dd>
          <dt>Then</dt>
          <dd>
            {d.arrival - back} years to arrival ({d.arrivalBasis})
          </dd>
          <dt>Retirements</dt>
          <dd>{d.retirements + 1} this timeline</dd>
        </dl>
        <p class="muted small">Every retirement costs calendar years: the swarm keeps coming while the mind sleeps.</p>
      </>
    );
  } else if (sel?.kind === 'run' || sel?.kind === 'gap') {
    const s = findSeg(d, sel.row, sel.id);
    const row = d.rows[sel.row];
    if (s?.kind === 'run') {
      body = (
        <>
          <DetailHead kicker={`Timeline ${row.number} · run ${s.number}`} title={s.current ? 'This run' : `Run ${s.number}`} />
          <dl class="xv-dl">
            <dt>Years</dt>
            <dd>
              {s.act1 ? 'Act 1, before the calendar' : `${Math.floor(s.start)}–${s.current ? 'now' : Math.floor(s.end)}`}
            </dd>
            <dt>Length</dt>
            <dd>{s.act1 ? `${num(s.days)} days` : yrs(s.start, s.end)}</dd>
            <dt>Credits</dt>
            <dd>{num(s.credits)}</dd>
            {s.best.map((b) => (
              <Fragment key={b.label}>
                <dt>{b.label}</dt>
                <dd>{b.value}</dd>
              </Fragment>
            ))}
            <dt>Ended</dt>
            <dd>{s.ended ?? <span class="pos">still running</span>}</dd>
          </dl>
        </>
      );
    } else if (s?.kind === 'gap') {
      body = (
        <>
          <DetailHead kicker={`Timeline ${row.number} · retirement`} title={s.live ? 'Retiring' : s.years !== null ? `${s.years}-year gap` : 'Retirement gap'} />
          <dl class="xv-dl">
            <dt>Years</dt>
            <dd>{s.act1 ? 'Act 1, before the calendar' : `${Math.floor(s.start)}–${Math.floor(s.start + (s.years ?? 0))}`}</dd>
            {s.live && (
              <>
                <dt>So far</dt>
                <dd>{yrs(s.start, s.end)}</dd>
              </>
            )}
          </dl>
          <p class="xv-sub">What held through it</p>
          <ul class="xv-list">
            {s.held.map((h) => (
              <li key={h}>{h}</li>
            ))}
          </ul>
        </>
      );
    }
  } else if (sel?.kind === 'pin') {
    const p = findPin(d, sel.id);
    if (p)
      body = (
        <>
          <DetailHead kicker={KIND_NAMES[p.kind]} title={p.name} icon={<KindIcon kind={p.kind} size={18} />} />
          <dl class="xv-dl">
            <dt>Year</dt>
            <dd>{pinInAct1(d, p) ? `${Math.floor(p.year)} (Act 1, by its day)` : Math.floor(p.year)}</dd>
            <dt>Opened</dt>
            <dd>{p.opened}</dd>
          </dl>
        </>
      );
  } else if (sel?.kind === 'deposit') {
    const dep = d.rows[sel.row]?.deposits[sel.index];
    if (dep)
      body = (
        <>
          <DetailHead kicker={`Timeline ${d.rows[sel.row].number} · vault`} title="Vault deposit" />
          <dl class="xv-dl">
            <dt>Year</dt>
            <dd>{Math.floor(dep.year)}</dd>
            <dt>Kept</dt>
            <dd>{dep.what}</dd>
          </dl>
        </>
      );
  } else if (sel?.kind === 'tech') {
    const cur = d.rows.find((r) => r.current) ?? d.rows[d.rows.length - 1];
    const s = sampleAt(cur.tech, sel.year);
    if (s)
      body = (
        <>
          <DetailHead kicker="Earth Tech" title={`${s.year}`} />
          <dl class="xv-dl">
            {d.categories.map((c, i) => (
              <Fragment key={c.id}>
                <dt>
                  <span class="xv-swatch" style={{ background: `var(--et-${c.id})` }} />
                  {c.name}
                </dt>
                <dd class="num">{num(s.values[i])}</dd>
              </Fragment>
            ))}
            <dt>Total</dt>
            <dd class="num">{num(s.values.reduce((a, b) => a + b, 0))}</dd>
          </dl>
        </>
      );
  }
  return (
    <aside class={`card tl-detail${pinned ? ' pinned' : ''}`} data-testid="tl-detail">
      {body ?? <Legend d={d} />}
      {pinned && body && (
        <button type="button" class="tiny tl-unpin" onClick={unpin}>
          Unpin
        </button>
      )}
    </aside>
  );
}

function DetailHead({ kicker, title, icon }: { kicker: string; title: string; icon?: preact.ComponentChildren }) {
  return (
    <div class="xv-dhead">
      <span class="xv-kicker">{kicker}</span>
      <h3>
        {icon}
        {title}
      </h3>
    </div>
  );
}

function Legend({ d }: { d: TimelineData }) {
  return (
    <>
      <DetailHead kicker="Details" title="Hover for a closer look" />
      <p class="muted small">Hover a run, a gap, a pin or the Earth Tech lane; click to keep it here.</p>
      <ul class="xv-legend">
        <li>
          <span class="lg-run" /> Run
        </li>
        <li>
          <span class="lg-gap" /> Retirement gap
        </li>
        <li>
          <span class="lg-now" /> Now
        </li>
        <li>
          <span class="lg-arrival" /> Arrival
        </li>
      </ul>
      <ul class="xv-legend">
        {d.categories.map((c) => (
          <li key={c.id}>
            <span class="xv-swatch" style={{ background: `var(--et-${c.id})` }} /> {c.name}
          </li>
        ))}
      </ul>
      <ul class="xv-legend">
        {(['quest', 'unlock', 'act', 'telescope'] as const).map((k) => (
          <li key={k} class={`kind-${k}`}>
            <KindIcon kind={k} /> {KIND_NAMES[k]}
          </li>
        ))}
      </ul>
      {viewsMock.threeTimelines && <p class="muted small">Diamonds on a timeline's row: vault deposits.</p>}
    </>
  );
}
