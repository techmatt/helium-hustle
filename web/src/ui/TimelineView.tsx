// The Timeline view (243; spec: docs/ui/timeline.md): calendar time at a glance, how much
// is left and what retiring now costs. A takeover the engine's `timeline` nav tile opens;
// it draws the engine's chronicles (timelineData.ts shapes them) and holds no rules.

import type { ComponentChildren } from 'preact';
import { Fragment } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { capitalize, num, uptimeDays, uptimeText } from '../format';
import { runKey } from '../freshKeys';
import { act, type Store } from '../store';
import { navShown, PanelLine } from './common';
import { groupText } from './effectLines';
import { KIND_NAMES, KindGlyph, KindIcon } from './kindIcons';
import { retireHoverProps, setRetireHover, useRetireHover, useRetireHoverCleared } from './retireHover';
import type { Takeover } from './Takeover';
import {
  CHART_MODES,
  DETAIL_PINS,
  MAIN_PINS,
  clusterPins,
  headerParts,
  pointAt,
  timelineFromView,
  valuesOf,
  yearX,
  type ChartMode,
  type ChartPoint,
  type GapSeg,
  type Pin,
  type PinMark,
  type RunSeg,
  type TimelineData,
  type TimelineRow,
} from './timelineData';
import { tip } from './helpText';
import { panelText } from '../panelText';

export const timelineTakeover: Takeover = {
  id: 'timeline',
  label: 'Timeline',
  title: <>Timeline</>,
  // 258: the rule the Countdown modal used to state, in the view it concerns; the header's
  // help line since 415.
  intro: 'timeline.intro',
  introVars: (s) => {
    const g = s.view.saga;
    return { years: `${num(g.retire_years)} years`, year: g.arrival_year === null ? '?' : `${g.arrival_year}` };
  },
  shown: (s) => navShown(s.view, 'timeline'),
  render: (s) => <TimelineView s={s} />,
};

/** What a hover card shows. */
type Card =
  | { kind: 'run'; seg: RunSeg; row: TimelineRow }
  | { kind: 'gap'; seg: GapSeg; row: TimelineRow }
  | { kind: 'pin'; pin: Pin }
  | { kind: 'point'; p: ChartPoint; best: ChartPoint | null };
type Hover = { card: Card; x: number; y: number };

// Geometry, in px.
const GUTTER = 110; // row labels
const PAD_R = 18;
const TOP = 34; // marker labels, then the year labels, then the axis
const BAR_Y = TOP + 18; // gap year labels sit above the bar
const BAR_H = 26;
const CMP_H = 12; // Compare's bar, under the current one
const CHART_H = 150;
const PIN_H = 30;
const PIN_R = 8;
const PIN_MIN_GAP = 2 * PIN_R + 2;
const CLUSTER_W = 28;
const PAST_H = 16;

const AXIS_VAR = (a: string) => `var(--axis-${a})`;
const modeName = (m: ChartMode) => CHART_MODES.find((c) => c.id === m)?.name ?? m;

export function TimelineView({ s }: { s: Store }) {
  const d = timelineFromView(s.view);
  const previewing = useRetireHover();
  const [mode, setMode] = useState<ChartMode>('tech');
  const [details, setDetails] = useState(false);
  const [compare, setCompare] = useState(false);
  const [lit, setLit] = useState<number | null>(null);
  const [hover, setHover] = useState<Hover | null>(null);
  // A lit run belongs to its timeline: a new timeline starts with none.
  const tl = d?.current.number ?? 0;
  useEffect(() => setLit(null), [tl]);
  if (!d) return null;
  const preview = previewing && d.backOnline !== null;
  const showCompare = compare && d.best !== null;
  return (
    <div class="xv tl-view" data-view="timeline">
      <Header d={d} preview={preview} canRetire={s.view.can_retire} run={runKey(s.view)} />
      <div class="card tl-chart" data-testid="tl-chart">
        <div class="tl-controls">
          <div class="xv-seg" role="group" aria-label="Chart">
            {CHART_MODES.map((m) => (
              <button type="button" key={m.id} data-mode={m.id} aria-pressed={mode === m.id} onClick={() => setMode(m.id)}>
                {m.name}
              </button>
            ))}
          </div>
          <label class="tl-check">
            <input type="checkbox" data-testid="tl-details" checked={details} onChange={(e) => setDetails((e.target as HTMLInputElement).checked)} /> Details
          </label>
          {d.best && (
            <label class="tl-check" {...tip(panelText('timeline.best', { number: d.best.number }))}>
              <input type="checkbox" data-testid="tl-compare" checked={compare} onChange={(e) => setCompare((e.target as HTMLInputElement).checked)} /> Compare
            </label>
          )}
        </div>
        <Chart d={d} mode={mode} details={details} compare={showCompare} preview={preview} lit={lit} hover={hover} setHover={setHover} />
        {hover && <HoverCard h={hover} d={d} mode={mode} perYear={s.view.saga.days_per_year} />}
      </div>
      <RunTable row={d.current} perYear={s.view.saga.days_per_year} lit={lit} setLit={setLit} />
      {d.passesDown.length > 0 && (
        <div class="card tl-passes" data-testid="tl-passes">
          <h3><PanelLine id="timeline.passes_title" /></h3>
          <ul>
            {d.passesDown.map((t) => (
              <li key={t.text}>{t.hint ? <span {...tip(t.hint)}>{t.text}</span> : t.text}</li>
            ))}
          </ul>
          {/* 357: moved here from the timeline-end popup. */}
          <p class="muted small" data-testid="tl-passes-back">
            <PanelLine id="timeline.fall_passes_back" />
          </p>
        </div>
      )}
      {d.past.length > 0 && <PastTimelines d={d} />}
    </div>
  );
}

function Header({ d, preview, canRetire, run }: { d: TimelineData; preview: boolean; canRetire: boolean; run: string }) {
  // The run the confirm was opened in (as Retirement.tsx): a run that ended meanwhile drops
  // it, so a stale "Yes, retire" can't end the next run with one click.
  const [confirmRun, setConfirmRun] = useState<string | null>(null);
  const confirming = confirmRun === run;
  useRetireHoverCleared();
  // The button under the pointer is replaced, and no mouseleave fires: clear the preview.
  const confirm = (on: boolean) => {
    setConfirmRun(on ? run : null);
    setRetireHover(false);
  };
  const parts = headerParts(d, preview);
  const able = canRetire && d.backOnline !== null;
  return (
    <div class={`card xv-head tl-head${preview ? ' previewing' : ''}`}>
      <p class="tl-header" data-testid="tl-header">
        {parts.map((p, i) => (
          <Fragment key={i}>
            {i > 0 && <span class="tl-sep"> · </span>}
            <span class={i === 0 ? 'tl-year' : i === 3 ? 'tl-cost' : undefined}>{p}</span>
          </Fragment>
        ))}
      </p>
      {!confirming ? (
        <button type="button" class="tl-retire" data-testid="tl-retire" disabled={!able} {...retireHoverProps} onClick={() => confirm(true)}>
          Retire
        </button>
      ) : (
        <span class="tl-confirm">
          <button
            type="button"
            class="tl-retire danger"
            data-testid="tl-retire-confirm"
            disabled={!able}
            {...retireHoverProps}
            onClick={() => {
              confirm(false);
              act({ type: 'retire' });
            }}
          ><PanelLine id="retirement.yes" /></button>
          <button type="button" onClick={() => confirm(false)}>
            <PanelLine id="splash.cancel" />
          </button>
        </span>
      )}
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

/** The pointer's place in the chart card, for a hover card. */
function at(e: MouseEvent): { x: number; y: number } {
  const card = (e.currentTarget as Element).closest('.tl-chart');
  const r = card?.getBoundingClientRect();
  return { x: e.clientX - (r?.left ?? 0), y: e.clientY - (r?.top ?? 0) };
}

function Chart({
  d,
  mode,
  details,
  compare,
  preview,
  lit,
  hover,
  setHover,
}: {
  d: TimelineData;
  mode: ChartMode;
  details: boolean;
  compare: boolean;
  preview: boolean;
  lit: number | null;
  hover: Hover | null;
  setHover: (h: Hover | null) => void;
}) {
  const [ref, width] = useWidth<HTMLDivElement>();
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
  const W = Math.max(width, 400);
  const x0 = GUTTER;
  const x1 = W - PAD_R;
  const cur = d.current;
  const best = compare ? d.best : null;
  const from = Math.min(cur.from, best?.from ?? cur.from);
  const X = (y: number) => yearX(y, from, d.end, x0, x1);
  const cmpY = BAR_Y + BAR_H + 4;
  const chartY = cmpY + (best ? CMP_H + 10 : 4) + 8;
  const pinY = chartY + CHART_H + 14 + PIN_H / 2;
  const bottom = pinY + PIN_H / 2;
  const H = bottom + 4;
  const nowX = X(d.now);
  // The Now label beside the arrival's (end-anchored at the arrival) where centered it would
  // run into it (252: in a timeline's last years). Widths estimated
  // at the labels' 11.5 px semibold.
  const CHAR_W = 6.7;
  const nowText = `Now ${Math.floor(d.now)}`;
  const arrivalLeft = X(d.arrival) - `Arrival ${d.arrival}`.length * CHAR_W;
  const nowBeside = nowX + (nowText.length * CHAR_W) / 2 + 6 > arrivalLeft;
  const step = W < 700 ? 20 : 10;
  const ticks: number[] = [];
  for (let t = from; t <= d.arrival; t += step) ticks.push(t);
  // The chart: the mode's lines over the current timeline (and the best past one, dashed).
  const series = (r: TimelineRow) => {
    const k = mode === 'ideology' ? d.axes.length : 1;
    return Array.from({ length: k }, (_, i) => r.points.map((p) => ({ year: p.year, v: valuesOf(p, mode, d.axes)[i] })).filter((q): q is { year: number; v: number } => q.v !== null));
  };
  const lines = series(cur);
  const cmpLines = best ? series(best) : [];
  const all = [...lines, ...cmpLines].flat().map((q) => q.v);
  const hi = Math.max(1, ...all);
  const lo = Math.min(0, ...all);
  const Y = (v: number) => chartY + CHART_H - ((v - lo) / (hi - lo)) * (CHART_H - 8);
  const path = (pts: { year: number; v: number }[]) => (pts.length ? `M${pts.map((q) => `${X(q.year).toFixed(1)},${Y(q.v).toFixed(1)}`).join('L')}` : '');
  const color = (i: number) => (mode === 'ideology' ? AXIS_VAR(d.axes[i]) : 'var(--tl-line)');
  // Pins: the main kinds, and research and projects with Details.
  const kinds = details ? [...MAIN_PINS, ...DETAIL_PINS] : MAIN_PINS;
  const marks = clusterPins(
    cur.pins.filter((p) => kinds.includes(p.kind)),
    X,
    PIN_MIN_GAP,
    CLUSTER_W + 4,
  );
  const open = marks.find((m) => m.pins.length > 1 && m.pins[0].id === clusterId) ?? null;
  const hoverPoint = hover?.card.kind === 'point' ? hover.card.p : null;
  const litSeg = lit !== null ? (cur.segments.find((g): g is RunSeg => g.kind === 'run' && g.number === lit) ?? null) : null;
  const pointHover = (e: MouseEvent) => {
    const svg = (e.currentTarget as SVGElement).ownerSVGElement;
    if (!svg) return;
    const px = e.clientX - svg.getBoundingClientRect().left;
    const year = from + ((px - x0) / (x1 - x0)) * (d.end - from);
    const p = pointAt(cur.points, year);
    if (!p || Math.abs(X(p.year) - px) > 30) return setHover(null);
    setHover({ card: { kind: 'point', p, best: best ? pointAt(best.points, p.year) : null }, ...at(e) });
  };
  return (
    <div ref={ref} class="tl-chart-body">
      {width > 0 && (
        <svg width={W} height={H} class="tl-svg" role="img" aria-label={panelText('timeline.chart_name')}>
          <defs>
            <pattern id="tl-hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
              <rect width="6" height="6" class="tl-hatch-bg" />
              <line x1="0" y1="0" x2="0" y2="6" class="tl-hatch-line" />
            </pattern>
            <pattern id="tl-hatch-ghost" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
              <line x1="0" y1="0" x2="0" y2="6" class="tl-hatch-ghost" />
            </pattern>
          </defs>
          {/* Timeline 1's Act 1, before the calendar: a shaded band down the bar and chart. */}
          {cur.act1 && (
            <g class="tl-band" data-testid="tl-act1">
              <rect x={X(cur.act1.from)} y={TOP} width={X(cur.act1.to) - X(cur.act1.from)} height={bottom - TOP} />
              <text x={(X(cur.act1.from) + X(cur.act1.to)) / 2} y={chartY + CHART_H / 2 - 4} class="tl-band-title">
                Act 1
              </text>
              <text x={(X(cur.act1.from) + X(cur.act1.to)) / 2} y={chartY + CHART_H / 2 + 10} class="tl-band-sub"><PanelLine id="timeline.before_calendar" /></text>
            </g>
          )}
          {litSeg && <rect x={X(litSeg.start)} y={TOP} width={Math.max(2, X(litSeg.end) - X(litSeg.start))} height={bottom - TOP} class="tl-run-hl" data-testid="tl-run-hl" />}
          <line x1={x0} x2={x1} y1={TOP} y2={TOP} class="tl-axis" />
          {ticks.map((t) => (
            <g key={t}>
              <line x1={X(t)} x2={X(t)} y1={TOP} y2={bottom} class="tl-grid" />
              {t !== d.arrival && (
                <text x={X(t)} y={TOP - 5} class="tl-tick">
                  {t}
                </text>
              )}
            </g>
          ))}
          <text x={8} y={BAR_Y + BAR_H / 2 + 4} class="tl-row-label current">
            Timeline {cur.number}
          </text>
          <Bar row={cur} X={X} y={BAR_Y} h={BAR_H} setHover={setHover} labels />
          {best && (
            <g class="tl-compare" data-testid="tl-compare-bar">
              <text x={8} y={cmpY + CMP_H - 2} class="tl-row-label">
                Timeline {best.number}
              </text>
              <Bar row={best} X={X} y={cmpY} h={CMP_H} setHover={setHover} dashed />
            </g>
          )}
          {/* Retire preview: a ghost gap from now, and where the run comes back. */}
          {preview && d.backOnline !== null && (
            <g class="tl-ghost" data-testid="tl-ghost">
              <rect x={nowX} y={BAR_Y} width={Math.max(2, X(d.backOnline) - nowX)} height={BAR_H} fill="url(#tl-hatch-ghost)" />
              <rect x={nowX} y={BAR_Y} width={Math.max(2, X(d.backOnline) - nowX)} height={BAR_H} class="tl-ghost-edge" />
              <text x={(nowX + X(d.backOnline)) / 2} y={BAR_Y - 4} class="tl-gap-label tl-ghost-label">
                {d.backOnline - Math.floor(d.now)} yrs
              </text>
              <line x1={X(d.backOnline)} x2={X(d.backOnline)} y1={TOP} y2={bottom} class="tl-ghost-line" />
              <text x={X(d.backOnline) + 5} y={chartY + 14} class="tl-marker-label tl-ghost-text" text-anchor="start"><PanelLine id="timeline.back_online" vars={{ year: d.backOnline }} />
              </text>
            </g>
          )}
          {/* The chart. */}
          <g class="tl-plot" data-testid="tl-plot" data-mode={mode}>
            <rect x={x0} y={chartY} width={x1 - x0} height={CHART_H} class="tl-lane-bg" />
            <text x={8} y={chartY + 14} class="tl-lane-label">
              {modeName(mode)}
            </text>
            <text x={x0 + 4} y={chartY + 12} class="tl-res-top">
              {num(hi)}
            </text>
            {lo < 0 && <line x1={x0} x2={x1} y1={Y(0)} y2={Y(0)} class="tl-zero" />}
            {cmpLines.map((pts, i) => (
              <path key={`c${i}`} d={path(pts)} class="tl-line tl-line-cmp" style={{ stroke: color(i) }} />
            ))}
            {lines.map((pts, i) => (
              <path key={i} d={path(pts)} class="tl-line" style={{ stroke: color(i) }} data-line={mode === 'ideology' ? d.axes[i] : mode} />
            ))}
            {hoverPoint && (
              <g class="tl-tech-guide">
                <line x1={X(hoverPoint.year)} x2={X(hoverPoint.year)} y1={chartY} y2={chartY + CHART_H} />
                {valuesOf(hoverPoint, mode, d.axes).map((v, i) => v !== null && <circle key={i} cx={X(hoverPoint.year)} cy={Y(v)} r={3.5} style={{ stroke: color(i) }} />)}
              </g>
            )}
            <rect x={x0} y={chartY} width={x1 - x0} height={CHART_H} class="tl-hit tl-plot-hit" onMouseMove={(e) => pointHover(e as unknown as MouseEvent)} onMouseLeave={() => setHover(null)} />
          </g>
          {/* The milestone row. */}
          <g class="tl-pin-lane" data-testid="tl-pins">
            <text x={8} y={pinY + 4} class="tl-lane-label">
              Milestones
            </text>
            <line x1={x0} x2={x1} y1={pinY} y2={pinY} class="tl-pin-rail" />
            {marks.map((m) => (
              <PinMarkG
                key={m.pins[0].id}
                m={m}
                y={pinY}
                setHover={setHover}
                open={open === m}
                openCluster={() => {
                  keepCluster();
                  setCluster(m.pins[0].id);
                }}
                dropCluster={dropCluster}
              />
            ))}
          </g>
          {/* Now and the arrival, over everything. */}
          <line x1={nowX} x2={nowX} y1={TOP - 12} y2={bottom} class="tl-now" />
          <text
            x={nowBeside ? arrivalLeft - 8 : nowX}
            y={11}
            class="tl-marker-label tl-now-label"
            text-anchor={nowBeside ? 'end' : 'middle'}
            data-testid="tl-now"
          >
            {nowText}
          </text>
          <line x1={X(d.arrival)} x2={X(d.arrival)} y1={TOP - 12} y2={bottom} class="tl-arrival" />
          <text x={X(d.arrival)} y={11} class="tl-marker-label tl-arrival-label" text-anchor="end" data-testid="tl-arrival">
            Arrival {d.arrival}
          </text>
        </svg>
      )}
      {open && <ClusterList m={open} left={open.x} top={pinY - PIN_R - 6} width={W} setHover={setHover} keep={keepCluster} drop={dropCluster} />}
    </div>
  );
}

/** One timeline's runs and gaps as a bar. `labels`: gap years over the gaps; `dashed`:
 * Compare's overlay. */
function Bar({
  row,
  X,
  y,
  h,
  setHover,
  labels = false,
  dashed = false,
}: {
  row: TimelineRow;
  X: (y: number) => number;
  y: number;
  h: number;
  setHover: (h: Hover | null) => void;
  labels?: boolean;
  dashed?: boolean;
}) {
  return (
    <g class={`tl-row${row.current ? ' current' : ' past'}${dashed ? ' dashed' : ''}`} data-row={row.number}>
      {!row.current && row.act1 && <rect x={X(row.act1.from)} y={y - 2} width={X(row.act1.to) - X(row.act1.from)} height={h + 4} class="tl-band-row" />}
      {row.segments.map((g) => {
        const sx = X(g.start);
        const w = Math.max(1.5, X(g.end) - sx);
        const card: Card = g.kind === 'run' ? { kind: 'run', seg: g, row } : { kind: 'gap', seg: g, row };
        return (
          <g
            key={g.id}
            class={`tl-seg tl-${g.kind}${g.kind === 'run' && g.current ? ' current' : ''}${g.act1 ? ' act1' : ''}`}
            data-seg={g.id}
            onMouseMove={(e) => setHover({ card, ...at(e as unknown as MouseEvent) })}
            onMouseLeave={() => setHover(null)}
          >
            {g.kind === 'gap' ? <rect x={sx} y={y} width={w} height={h} fill="url(#tl-hatch)" class="tl-gap-rect" /> : <rect x={sx} y={y} width={w} height={h} rx={2} class="tl-run-rect" />}
            <rect x={sx - 2} y={y - 2} width={w + 4} height={h + 4} class="tl-hit" />
            {labels && g.kind === 'gap' && g.years !== null && (
              <text x={sx + w / 2} y={y - 4} class="tl-gap-label">
                {g.years} yrs
              </text>
            )}
          </g>
        );
      })}
    </g>
  );
}

function PinMarkG({
  m,
  y,
  setHover,
  open,
  openCluster,
  dropCluster,
}: {
  m: PinMark;
  y: number;
  setHover: (h: Hover | null) => void;
  open: boolean;
  openCluster: () => void;
  dropCluster: () => void;
}) {
  if (m.pins.length === 1) {
    const p = m.pins[0];
    return (
      <g class={`tl-pin tl-kind-${p.kind}`} data-pin={p.kind} onMouseMove={(e) => setHover({ card: { kind: 'pin', pin: p }, ...at(e as unknown as MouseEvent) })} onMouseLeave={() => setHover(null)}>
        <circle cx={m.x} cy={y} r={PIN_R} />
        <KindGlyph kind={p.kind} x={m.x} y={y} size={11} />
      </g>
    );
  }
  return (
    <g
      class={`tl-cluster${open ? ' open' : ''}`}
      data-cluster={m.pins.length}
      tabIndex={0}
      role="button"
      aria-label={panelText('timeline.milestones', { count: m.pins.length })}
      onMouseEnter={openCluster}
      onMouseLeave={dropCluster}
      onFocus={openCluster}
      onBlur={dropCluster}
      onClick={openCluster}
    >
      <rect x={m.x - CLUSTER_W / 2} y={y - PIN_R - 1} width={CLUSTER_W} height={2 * PIN_R + 2} rx={PIN_R + 1} />
      <text x={m.x} y={y + 4}>
        +{m.pins.length}
      </text>
    </g>
  );
}

/** A cluster expanded on hover: its pins as a list over the row. */
function ClusterList({
  m,
  left,
  top,
  width,
  setHover,
  keep,
  drop,
}: {
  m: PinMark;
  left: number;
  top: number;
  width: number;
  setHover: (h: Hover | null) => void;
  keep: () => void;
  drop: () => void;
}) {
  const W = 250;
  const x = Math.min(Math.max(8, left - W / 2), width - W - 8);
  return (
    <div class="tl-cluster-list" style={{ left: `${x}px`, bottom: `calc(100% - ${top}px)`, width: `${W}px` }} onMouseEnter={keep} onMouseLeave={drop} data-testid="tl-cluster-list">
      {m.pins.map((p) => (
        <div
          key={p.id}
          class={`tl-cluster-item tl-kind-${p.kind}`}
          onMouseMove={(e) => setHover({ card: { kind: 'pin', pin: p }, ...at(e as unknown as MouseEvent) })}
          onMouseLeave={() => setHover(null)}
        >
          <KindIcon kind={p.kind} />
          <span class="tl-ci-name">{p.name}</span>
          <span class="tl-ci-year">{p.act1 ? 'Act 1' : Math.floor(p.year)}</span>
        </div>
      ))}
    </div>
  );
}

// ---- hover cards ----

/** A run's years: Act 1's runs before the calendar are "Act 1"; the one the calendar
 * started in, "Act 1–2124". */
const runYears = (g: RunSeg) => {
  const end = g.current ? 'now' : g.endAct1 ? null : `${Math.floor(g.end)}`;
  if (g.act1) return end === null ? 'Act 1' : `Act 1–${end}`;
  return `${Math.floor(g.start)}–${end}`;
};
const best = (g: RunSeg) => (g.shipments === 0 ? panelText('timeline.no_launches') : panelText('timeline.best_launch', { credits: num(g.bestLaunch), launches: g.shipments, es: g.shipments === 1 ? '' : 'es' }));
/** A figure for a card: whole below 100 to one decimal, never "-0". */
const fig = (x: number) => num(Math.abs(x) < 0.05 ? 0 : x);

function HoverCard({ h, d, mode, perYear }: { h: Hover; d: TimelineData; mode: ChartMode; perYear: number }) {
  const c = h.card;
  let body: ComponentChildren = null;
  if (c.kind === 'run') {
    const g = c.seg;
    body = (
      <>
        <CardHead kicker={`Timeline ${c.row.number}`} title={g.current ? panelText('timeline.this_run', { number: g.number }) : `Run ${g.number}`} />
        <dl class="xv-dl">
          <dt>Years</dt>
          <dd>{runYears(g)}</dd>
          <dt>Length</dt>
          <dd>{uptimeText(g.days, perYear)}</dd>
          <dt>Credits</dt>
          <dd>{num(g.credits)}</dd>
          <dt><PanelLine id="timeline.he3_shipped" /></dt>
          <dd>{num(g.he3)}</dd>
          <dt>Bests</dt>
          <dd>{best(g)}</dd>
          <dt>Ended</dt>
          <dd>{g.ended ?? panelText('timeline.still_running')}</dd>
        </dl>
      </>
    );
  } else if (c.kind === 'gap') {
    const g = c.seg;
    body = (
      <>
        <CardHead kicker={`Timeline ${c.row.number}`} title={g.years !== null ? panelText('timeline.retired_years', { from: Math.floor(g.start), to: Math.floor(g.end) }) : panelText('timeline.retired_before')} />
        {g.held.length > 0 && (
          <dl class="xv-dl">
            {g.held.map((k) => (
              <Fragment key={k.label}>
                <dt>{k.label}</dt>
                <dd>{fig(k.from) === fig(k.to) ? fig(k.to) : `${fig(k.from)} → ${fig(k.to)}`}</dd>
              </Fragment>
            ))}
          </dl>
        )}
      </>
    );
  } else if (c.kind === 'pin') {
    const p = c.pin;
    body = (
      <>
        <CardHead kicker={KIND_NAMES[p.kind]} title={p.name} icon={<KindIcon kind={p.kind} size={16} />} />
        <dl class="xv-dl">
          <dt>Year</dt>
          <dd>{p.act1 ? 'Act 1' : Math.floor(p.year)}</dd>
          {/* What it does: its effect lines, then its prose (292). */}
          {(p.effects.length > 0 || p.opened) && (
            <>
              <dt>Opened</dt>
              <dd>{[p.effects.map(groupText).join('; '), p.opened].filter(Boolean).join('. ')}</dd>
            </>
          )}
        </dl>
      </>
    );
  } else {
    const vals = valuesOf(c.p, mode, d.axes);
    const was = c.best ? valuesOf(c.best, mode, d.axes) : null;
    const names = mode === 'ideology' ? d.axes.map(capitalize) : [modeName(mode)];
    body = (
      <>
        <CardHead kicker={modeName(mode)} title={`${Math.floor(c.p.year)}`} />
        <dl class="xv-dl">
          {names.map((n, i) => (
            <Fragment key={n}>
              <dt>
                {mode === 'ideology' && <span class="xv-swatch" style={{ background: AXIS_VAR(d.axes[i]) }} />}
                {n}
              </dt>
              <dd>
                {vals[i] === null ? 'retired' : fig(vals[i] ?? 0)}
                {was && was[i] !== null && <span class="muted">{' '}<PanelLine id="timeline.compared" vars={{ number: d.best?.number, value: fig(was[i] ?? 0) }} /></span>}
              </dd>
            </Fragment>
          ))}
        </dl>
      </>
    );
  }
  // Beside the pointer, flipped to its left past the middle.
  const left = h.x > 520 ? undefined : h.x + 14;
  const right = h.x > 520 ? `calc(100% - ${h.x - 14}px)` : undefined;
  return (
    <div class="tl-card" data-testid="tl-card" style={{ left: left !== undefined ? `${left}px` : undefined, right, top: `${h.y + 14}px` }}>
      {body}
    </div>
  );
}

function CardHead({ kicker, title, icon }: { kicker: string; title: string; icon?: ComponentChildren }) {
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

// ---- the run table ----

/** One row per run in this timeline; a click lights the run on the bar. */
function RunTable({ row, perYear, lit, setLit }: { row: TimelineRow; perYear: number; lit: number | null; setLit: (n: number | null) => void }) {
  const runs = row.segments.filter((g): g is RunSeg => g.kind === 'run');
  return (
    <div class="card tl-runs" data-testid="tl-runs">
      <table class="tl-runs-table">
        <thead>
          <tr>
            <th>Run</th>
            <th>Years</th>
            <th>Length</th>
            <th class="num">Credits</th>
            <th class="num"><PanelLine id="timeline.he3_shipped" /></th>
            <th>Bests</th>
            <th>Ended</th>
          </tr>
        </thead>
        <tbody>
          {runs.map((g) => (
            <tr
              key={g.id}
              data-run={g.number}
              class={`${lit === g.number ? 'sel' : ''}${g.current ? ' current' : ''}`}
              tabIndex={0}
              aria-selected={lit === g.number}
              onClick={() => setLit(lit === g.number ? null : g.number)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  // Space here picks the row; it must not reach the pause key too.
                  e.stopPropagation();
                  setLit(lit === g.number ? null : g.number);
                }
              }}
            >
              <td>{g.number}</td>
              <td>{runYears(g)}</td>
              <td {...tip(uptimeDays(g.days))}>{uptimeText(g.days, perYear)}</td>
              <td class="num">{num(g.credits)}</td>
              <td class="num">{num(g.he3)}</td>
              <td class="tl-runs-best">{best(g)}</td>
              <td>{g.ended ?? <span class="pos"><PanelLine id="timeline.still_running" /></span>}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

// ---- past timelines ----

function PastTimelines({ d }: { d: TimelineData }) {
  const [ref, width] = useWidth<HTMLDivElement>();
  // A faded bar each, no hover cards: its outcome beside it says how it went.
  const setHover = () => {};
  const W = Math.max(width, 400);
  const X = (y: number) => yearX(y, d.start, d.end, GUTTER, W - PAD_R);
  return (
    <div class="card tl-past" data-testid="tl-past" ref={ref}>
      <h3><PanelLine id="timeline.past" /></h3>
      {width > 0 &&
        d.past.map((r) => (
          <div key={r.number} class="tl-past-row" data-past={r.number}>
            {/* Its gaps use the chart's hatch pattern (one id in the page). */}
            <svg width={W} height={PAST_H + 4} class="tl-svg">
              <text x={8} y={PAST_H - 2} class="tl-row-label">
                Timeline {r.number}
              </text>
              <Bar row={r} X={X} y={2} h={PAST_H - 2} setHover={setHover} />
            </svg>
            <span class="tl-outcome">{r.outcome}</span>
          </div>
        ))}
    </div>
  );
}
