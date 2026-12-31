// A resource's breakdown table (Resources, Stats): the engine's flow rows by source, and who went short.

import type { FlowRow, ShortView, View } from '../engine';
import { percentChange, signedAt } from '../format';
import { panelText } from '../panelText';
import { PanelLine, ShortNote, ranPercent, risingIsBad, shortText } from './common';
import { tip } from './helpText';

/** A resource's breakdown: each source (+) and sink (−) per day, net per source, the last
 * day's and (with `avg`) the rolling average's; then who went short of it. With `net`
 * (Stats, Matt Dec 14) the table opens with a Net row, the sum of each column's sources. (496,
 * Matt) What a full store threw away is no source: a gray row of its own, unsigned, above them.
 * (604, Matt) Energy's programs and buildings come last, in the order they are paid, under a line that
 * says so, each one that ran short with its shortfall in its row. */
export function Breakdown({ v, id, avg = false, net = false }: { v: View; id: string; avg?: boolean; net?: boolean }) {
  const b = v.breakdown.find((x) => x.resource === id);
  // Boredom at its rate's two places (format.ts, boredomRate): +0.01/day is growth, not nothing.
  const signed = (x: number) => signedAt(x, id === 'boredom' ? 2 : 1);
  const shows = (r: FlowRow) =>
    !!signed(Number(r.produced) - Number(r.consumed)) || (avg && !!signed(Number(r.avg_produced) - Number(r.avg_consumed)));
  const lost = b?.rows.find((r) => r.source === 'cap' && shows(r));
  const rows = b ? sourceRows(b.rows) : [];
  const shortOf = (r: FlowRow) => (r.in_pay_order && b ? b.shorts.filter((s) => ownsShort(r, s)) : []);
  const firstPaid = rows.find((r) => r.in_pay_order && (shows(r) || shortOf(r).length > 0));
  const unsigned = (x: number) => signed(x).replace(/^\+/, '');
  if (!b || (!b.rows.some(shows) && b.shorts.length === 0)) return <p class="muted breakdown-empty">{panelText('resources.breakdown_empty')}</p>;
  return (
    <div class="breakdown" data-breakdown={id}>
      {/* Only a shortfall to show (nothing moved): no empty table under its header. */}
      {(b.rows.some(shows) || firstPaid) && (
      <table class="breakdown-table">
        <thead>
          <tr>
            <th />
            <th class="num"><PanelLine id="resources.last_day" /></th>
            {avg && <th class="num">Avg {v.flow_average_days}d</th>}
          </tr>
        </thead>
        <tbody>
          {net && <NetRow b={b} id={id} avg={avg} signed={signed} />}
          {lost && (
            <tr data-source="cap" class="lost">
              <td>{lost.label}</td>
              <td class="num">{unsigned(Number(lost.consumed) - Number(lost.produced))}</td>
              {avg && <td class="num">{unsigned(Number(lost.avg_consumed) - Number(lost.avg_produced))}</td>}
            </tr>
          )}
          {rows.map((r) => {
            const day = Number(r.produced) - Number(r.consumed);
            const mean = Number(r.avg_produced) - Number(r.avg_consumed);
            const shorts = shortOf(r);
            // A row whose every shown cell rounds to nothing says nothing, unless it ran short: left out.
            if (!shows(r) && shorts.length === 0) return null;
            // Each cell its own color: a source's average can run the other way. Boredom
            // rising is bad news, as its Resources rate reads.
            const tone = (x: number) => ((risingIsBad(id) ? -x : x) > 0 ? 'pos' : 'neg');
            return [
              r === firstPaid && (
                <tr key="pay-order" class="pay-order" data-testid="pay-order">
                  <td class="muted" colSpan={avg ? 3 : 2}><PanelLine id="resources.breakdown_pay_order" /></td>
                </tr>
              ),
              <tr key={r.source} data-source={r.source}>
                <td>
                  {r.label}
                  {shorts.map((s) => (
                    <div key={s.source} class="row-short" {...tip(shortText(v, s))} data-short={s.source}>
                      <ShortLine v={v} s={s} named={s.source !== r.source} />
                    </div>
                  ))}
                </td>
                <td class={`num ${tone(day)}`}>{signed(day) || (shorts.length > 0 ? '0' : '')}</td>
                {avg && <td class={`num ${tone(mean)}`}>{signed(mean)}</td>}
              </tr>,
            ];
          })}
        </tbody>
      </table>
      )}
      <BreakdownNotes v={v} b={b} />
    </div>
  );
}

/** Whether shortfall `s` is told in row `r`: a building's own, or one of a program's lines. */
function ownsShort(r: FlowRow, s: ShortView): boolean {
  return s.source === r.source || s.source.startsWith(`${r.source}:`);
}

/** Who ran short, at what share, and what it needed and had; `named` false in its own row. */
function ShortLine({ v, s, named = true }: { v: View; s: ShortView; named?: boolean }) {
  const at = Number(s.ran) > 0 ? ` at ${ranPercent(s.ran)}` : '';
  return (
    <>
      <span class="neg">Short:</span>
      {named ? ` ${s.label}${at} · ` : at ? `${at} · ` : ' '}
      <ShortNote v={v} s={s} />
    </>
  );
}

/** What a breakdown says under its table: the rank and the overclocks that change it, then who went short
 * of it and has no row of its own for it. */
export function BreakdownNotes({ v, b }: { v: View; b: View['breakdown'][number] }) {
  const placed = b.rows.filter((r) => r.in_pay_order);
  const shorts = b.shorts.filter((s) => !placed.some((r) => ownsShort(r, s)));
  return (
    <>
      {b.rank && (
        <p class="muted breakdown-rank" data-testid="breakdown-rank">
          <PanelLine id="resources.breakdown_rank" vars={{ rank: b.rank.label, change: percentChange(b.rank.value) }} />
        </p>
      )}
      {b.overclocks.map((o) => (
        <p key={`${o.label}:${o.used}`} class="muted breakdown-overclock" data-testid="breakdown-overclock">
          <PanelLine
            id={o.used ? 'resources.breakdown_overclock_used' : 'resources.breakdown_overclock_made'}
            vars={{ command: o.label, change: percentChange(o.value) }}
          />
        </p>
      ))}
      {shorts.length > 0 && (
        <ul class="plain breakdown-shorts">
          {shorts.map((s) => (
            <li key={s.source} {...tip(shortText(v, s))} data-short={s.source}>
              <ShortLine v={v} s={s} />
            </li>
          ))}
        </ul>
      )}
    </>
  );
}

/** (496) A breakdown's sources: its rows but what the cap threw away. */
function sourceRows(rows: FlowRow[]): FlowRow[] {
  return rows.filter((r) => r.source !== 'cap');
}

/** A breakdown's Net row: the sum of every source's last day and average (display only, the
 * engine's rows summed; 496: before the cap cuts it, as Resources' rate), set apart from the
 * rows under it. */
function NetRow({ b, id, avg, signed }: { b: View['breakdown'][number]; id: string; avg: boolean; signed: (x: number) => string }) {
  const rows = sourceRows(b.rows);
  const day = rows.reduce((a, r) => a + Number(r.produced) - Number(r.consumed), 0);
  const mean = rows.reduce((a, r) => a + Number(r.avg_produced) - Number(r.avg_consumed), 0);
  const tone = (x: number) => ((risingIsBad(id) ? -x : x) > 0 ? 'pos' : x === 0 ? '' : 'neg');
  return (
    <tr class="breakdown-net" data-source="net">
      <td>Net</td>
      <td class={`num ${tone(day)}`}>{signed(day) || '0'}</td>
      {avg && <td class={`num ${tone(mean)}`}>{signed(mean) || '0'}</td>}
    </tr>
  );
}
