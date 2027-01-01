// A good's demand over its last days (644, 650), in its Markets row: the demand as the strongest line, its level as a
// second, paler one, today at the right end, over a faint band for each demand label. Early in a run the lines are
// short. Beside it, the lowest and highest demand it shows. Its size on the page is style.css's.

import type { DemandChart, MarketView } from '../engine';
import { demandClass } from './demandColor';
import { tip } from './helpText';
import { chartRange, chartText } from './speculatorText';

const W = 200;
const H = 45;
/** Room for the line's width at the top and bottom, and for today's dot at the sides. */
const PAD = 3;

/** The top of every chart's scale: 100%, or the demand ceiling while any good's line passes 100%. */
export function chartTop(markets: MarketView[]): number {
  const over = markets.some((m) => m.chart && [...m.chart.values, ...m.chart.levels].some((x) => Number(x) > 1));
  return over ? Math.max(1, ...markets.map((m) => Number(m.chart?.max ?? 0))) : 1;
}

export function DemandSpark({ good, c, top, promotes }: { good: string; c: DemandChart; top: number; promotes: boolean }) {
  const step = (W - 2 * PAD) / (c.days - 1);
  const Y = (demand: number) => H - PAD - (Math.min(demand, top) / top) * (H - 2 * PAD);
  const points = (line: string[]) => line.map((d, i) => `${(W - PAD - (line.length - 1 - i) * step).toFixed(2)},${Y(Number(d)).toFixed(2)}`).join(' ');
  const text = chartText(c, promotes);
  // The lowest band takes the strip under nothing, the highest the one over the top.
  const edge = (i: number) => (i === 0 ? H : i >= c.bands.length || Number(c.bands[i].from) >= top ? 0 : Y(Number(c.bands[i].from)));
  const today = { x: W - PAD, y: Y(Number(c.values[c.values.length - 1])) };
  return (
    <span class="demand-chart" tabIndex={0} role="img" aria-label={text} data-demand-chart={good} data-top={top} {...tip(text)}>
      <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" aria-hidden="true">
        {c.bands.map((b, i) => (
          <rect key={b.tier} class={`spark-band ${demandClass(b.tier) ?? ''}`} data-band={b.tier} x={0} width={W} y={edge(i + 1)} height={edge(i) - edge(i + 1)} />
        ))}
        <polyline class="spark-level" points={points(c.levels)} />
        <polyline class="spark-line" points={points(c.values)} />
        {/* A dot of its own size however the chart is stretched: a line of no length with round ends. */}
        <line class="spark-today" x1={today.x} x2={today.x} y1={today.y} y2={today.y} />
      </svg>
      <span class="demand-range muted small">{chartRange(c)}</span>
    </span>
  );
}
