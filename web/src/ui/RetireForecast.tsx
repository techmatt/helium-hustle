// The Retirement page's boredom forecast (643, Matt): when boredom retires this run at today's pace, the
// boredom line so far and ahead, what moves it a day by source, and growth's next step. Every figure is the
// engine's (`View.boredom.forecast`); the page rounds the distance and holds it from flickering
// (forecastText.ts).

import { useState } from 'preact/hooks';
import type { BoredomForecast, View } from '../engine';
import { num, percentChange } from '../format';
import { runKey } from '../freshKeys';
import { panelText } from '../panelText';
import { FlowCell, SourceName, sourceHelp } from './Breakdown';
import { PanelLine, Section, useWidth } from './common';
import { tip } from './helpText';
import { axisTicks, heldEnd, roughTime, type HeldEnd } from './forecastText';

/** Boredom's rates show two places, as everywhere (format.ts, `boredomRate`). */
const DIGITS = 2;
const rate = (x: number) => num(Math.abs(x), DIGITS);

/** The end day shown last: kept beside the component, so leaving the page and coming back doesn't move it. */
let held: HeldEnd | null = null;

export function RetireForecast({ v }: { v: View }) {
  return v.boredom.forecast && <Forecast v={v} f={v.boredom.forecast} />;
}

/** Apart, so its fold goes with the section's own when the forecast does (Sandbox). */
function Forecast({ v, f }: { v: View; f: BoredomForecast }) {
  const [open, setOpen] = useState(true);
  // The distance and year in words, null when the swarm arrives first.
  let end: { time: string; year: number } | null = null;
  if (f.days !== null && f.year !== null) {
    held = heldEnd(held, runKey(v), v.day + f.days, v.day, v.days_per_year);
    // The calendar's year on the day shown, a few days off the engine's own.
    const calendar = (v.saga.timeline?.day ?? 0) + held.day - v.day;
    end = { time: roughTime(held.day - v.day, v.days_per_year), year: v.saga.start_year + Math.floor(calendar / v.days_per_year) };
  }
  const title = open ? panelText('retirement.forecast_title') : end ? panelText('retirement.forecast_folded', end) : panelText('retirement.forecast_never');
  return (
    <Section title={title} testid="boredom-forecast" onToggle={setOpen}>
      <p class="rf-headline">
        <span class="help-term" tabIndex={0} data-testid="forecast-headline" {...tip(sumText(f))}>
          {end ? <PanelLine id="retirement.forecast" vars={{ time: end.time, year: `${end.year}` }} /> : <PanelLine id="retirement.forecast_never" />}
        </span>
      </p>
      <div class="rf-body">
        <ForecastChart v={v} f={f} year={end?.year ?? null} />
        <div class="rf-side">
          <ForecastTable v={v} f={f} />
          <NextStep f={f} />
        </div>
      </div>
    </Section>
  );
}

/** The sum behind the headline: what is left to the cap, the net a day now, and what it becomes. */
function sumText(f: BoredomForecast): string {
  const [now, then] = [Number(f.net), Number(f.net_at_end)];
  const lines = [panelText('retirement.forecast_left', { left: num(f.left) })];
  if (rate(now) === '0') lines.push(panelText('retirement.forecast_still'));
  else lines.push(panelText(now > 0 ? 'retirement.forecast_rises' : 'retirement.forecast_falls', { rate: rate(now) }));
  if (then > 0 && rate(then) !== rate(now)) lines.push(panelText('retirement.forecast_becomes', { rate: rate(then) }));
  return lines.join('\n');
}

function ForecastTable({ v, f }: { v: View; f: BoredomForecast }) {
  return (
    <table class="breakdown-table" data-testid="forecast-table">
      <thead>
        <tr>
          <th />
          <th class="num">
            <PanelLine id="retirement.forecast_column" vars={{ days: `${v.flow_average_days}` }} />
          </th>
        </tr>
      </thead>
      <tbody>
        <tr class="breakdown-net" data-source="net">
          <td>{panelText('retirement.forecast_net')}</td>
          <FlowCell x={Number(f.net)} digits={DIGITS} bad />
        </tr>
        {f.rows.map((row) => {
          const note = row.source === 'growth' ? panelText('retirement.forecast_growth') : row.taken !== null ? panelText('retirement.forecast_unused', { taken: rate(Number(row.taken)) }) : null;
          const card = sourceHelp(v, row.source);
          // The card of what the row names, the note over its text; a row with no card, the note alone.
          const help = 'data-help' in card ? { ...card, ...(note ? { 'data-help-note': note } : {}) } : tip(note);
          return (
            <tr key={row.source} data-source={row.source} {...help}>
              <td>
                <SourceName v={v} source={row.source} label={row.label} />
              </td>
              <FlowCell x={Number(row.per_day)} digits={DIGITS} bad />
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}

/** What is coming: growth's next step, and the yearly rise once that is what follows. */
function NextStep({ f }: { f: BoredomForecast }) {
  if (!f.next) return null;
  const vars = { rate: rate(Number(f.next.rate)), day: num(f.next.day) };
  return (
    <p class="rf-next" data-testid="forecast-next">
      {f.next.per_year === null ? (
        <PanelLine id="retirement.forecast_next" vars={vars} />
      ) : (
        <PanelLine id="retirement.forecast_next_yearly" vars={{ ...vars, percent: percentChange(f.next.per_year).replace('+', '') }} />
      )}
    </p>
  );
}

const H = 230;
const LEFT = 58;
const RIGHT = 14;
const TOP = 36;
const BOTTOM = 40;
/** A label's half width, about: nearer an edge than this it is anchored there. */
const NEAR = 40;

/** Boredom over the run: solid to today, dashed ahead, the cap flat, and the day they cross with its year. */
function ForecastChart({ v, f, year }: { v: View; f: BoredomForecast; year: number | null }) {
  const [ref, width] = useWidth<HTMLDivElement>();
  const W = Math.max(width, 260);
  const from = f.past[0][0];
  const last = f.ahead[f.ahead.length - 1];
  const to = Math.max(last[0], from + 1);
  const cap = Number(f.cap);
  const top = Math.max(cap, ...f.past.map((p) => Number(p[1])));
  const X = (day: number) => LEFT + ((day - from) / (to - from)) * (W - LEFT - RIGHT);
  const Y = (b: number) => H - BOTTOM - (b / top) * (H - TOP - BOTTOM);
  const path = (points: [number, string][]) => `M${points.map(([d, b]) => `${X(d).toFixed(1)},${Y(Number(b)).toFixed(1)}`).join('L')}`;
  const anchor = (x: number) => (x < LEFT + NEAR ? 'start' : x > W - RIGHT - NEAR ? 'end' : 'middle');
  const today = X(v.day);
  return (
    <div class="rf-chart" ref={ref}>
      {width > 0 && (
        <svg width={W} height={H} role="img" aria-label={panelText('retirement.forecast_chart')} data-testid="forecast-chart">
          {axisTicks(0, top, 4).map((b) => (
            <g key={b}>
              <line x1={LEFT} x2={W - RIGHT} y1={Y(b)} y2={Y(b)} class={b === 0 ? 'rf-axis' : 'rf-grid'} />
              <text x={LEFT - 6} y={Y(b) + 4} text-anchor="end">{num(b)}</text>
            </g>
          ))}
          {axisTicks(from, to, W < 420 ? 4 : 7).map((d) => (
            <g key={d}>
              <line x1={X(d)} x2={X(d)} y1={H - BOTTOM} y2={H - BOTTOM + 4} class="rf-axis" />
              <text x={X(d)} y={H - BOTTOM + 18} text-anchor={X(d) > W - RIGHT - 12 ? 'end' : 'middle'}>{num(d)}</text>
            </g>
          ))}
          <text x={(LEFT + W - RIGHT) / 2} y={H - 6} text-anchor="middle" class="rf-name">{panelText('retirement.forecast_axis_days')}</text>
          <text transform={`translate(12 ${(TOP + H - BOTTOM) / 2}) rotate(-90)`} text-anchor="middle" class="rf-name">{panelText('retirement.forecast_axis_boredom')}</text>
          <line x1={today} x2={today} y1={TOP - 20} y2={H - BOTTOM} class="rf-today" />
          <text x={today} y={TOP - 24} text-anchor={anchor(today)}>{panelText('retirement.forecast_today')}</text>
          <line x1={LEFT} x2={W - RIGHT} y1={Y(cap)} y2={Y(cap)} class="rf-cap" />
          <text x={LEFT + 4} y={Y(cap) - 6} class="rf-strong">{panelText('retirement.forecast_cap', { cap: num(cap) })}</text>
          <path d={path(f.past)} class="rf-line" data-line="past" />
          <path d={path(f.ahead)} class="rf-line rf-ahead" data-line="ahead" />
          {year !== null && (
            <g data-testid="forecast-cross">
              <circle cx={X(last[0])} cy={Y(cap)} r={4.5} class="rf-cross" />
              <text x={X(last[0])} y={Y(cap) - 8} text-anchor="end" class="rf-strong">{year}</text>
            </g>
          )}
        </svg>
      )}
    </div>
  );
}
