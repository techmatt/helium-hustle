// A good's demand over its last days (644), one small line in its Markets row: today at the right end, a faint
// mark where a market rests, every good's from nothing to the demand ceiling. Early in a run the line is short.

import type { DemandChart } from '../engine';
import { tip } from './helpText';
import { chartText } from './speculatorText';

const W = 100;
const H = 30;
/** Room for the line's width at the top and bottom, and for today's dot. */
const PAD = 3;

export function DemandSpark({ good, c }: { good: string; c: DemandChart }) {
  const step = (W - 2 * PAD) / (c.days - 1);
  const X = (i: number) => W - PAD - (c.values.length - 1 - i) * step;
  const Y = (demand: string) => H - PAD - (Number(demand) / Number(c.max)) * (H - 2 * PAD);
  const points = c.values.map((d, i) => `${X(i).toFixed(1)},${Y(d).toFixed(1)}`);
  const text = chartText(c);
  return (
    <span class="demand-chart" tabIndex={0} role="img" aria-label={text} data-demand-chart={good} {...tip(text)}>
      <svg width={W} height={H} aria-hidden="true">
        <line class="spark-rest" x1={PAD} x2={W - PAD} y1={Y(c.rest)} y2={Y(c.rest)} />
        <polyline class="spark-line" points={points.join(' ')} />
        <circle class="spark-today" cx={W - PAD} cy={Y(c.values[c.values.length - 1])} r={2.5} />
      </svg>
    </span>
  );
}
