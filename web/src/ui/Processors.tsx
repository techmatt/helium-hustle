// A program's processors, shown the same way wherever a program tab is (418): the ⚙N badge
// on the right column's tabs and the Programs view's, and the open tab's "N assigned
// (M free) − +" control under the right column's tabs and on the Programs view's tab row.

import type { ComponentChildren } from 'preact';
import type { View } from '../engine';
import { act, store } from '../store';
import { PORTRAITS } from './adversaryLook';
import { PanelLine } from './common';
import { slotLetter } from '../format';
import { tip } from './helpText';
import { panelText } from '../panelText';

/** What a hacked count says on hover (666): how many processors CIPHER holds, and those that
 * return to `program`. */
export function hackedTip(v: View, program?: number): string {
  const here = program === undefined ? 0 : (v.programs[program]?.hacked ?? 0);
  const all = panelText('programs.hacked_help', { count: v.processors_hacked });
  return program !== undefined && here > 0 ? `${all} ${panelText('programs.hacked_here', { program: slotLetter(program), count: here })}` : all;
}

/** Processors CIPHER holds (666), greyed with his mark: `n`, or `children` in its place, worded on
 * hover (`program`: its own among them; `help`: other words). */
export function HackedMark({ v, n, program, help, testid, children }: { v: View; n: number; program?: number; help?: string; testid: string; children?: ComponentChildren }) {
  return (
    <span class="hacked" data-testid={testid} data-hacked={n} {...tip(help ?? hackedTip(v, program))}>
      <img src={PORTRAITS.cipher} alt="" width={13} height={13} draggable={false} />
      {children ?? n}
    </span>
  );
}

/** A tab's processor count, " ⚙2", and after it those CIPHER took from it (666); nothing on a tab
 * with neither. */
export function ProcBadge({ v, program }: { v: View; program: number }) {
  const { processors: n, hacked } = v.programs[program];
  if (n <= 0 && hacked <= 0) return null;
  return (
    <span class="prog-count">
      {' '}
      ⚙{n}
      {hacked > 0 && (
        <>
          {' '}
          <HackedMark v={v} n={hacked} program={program} testid={`hacked-${program}`} />
        </>
      )}
    </span>
  );
}

/** The open program's count with the −/+ that change it (348: they sit with the count).
 * `testid`: the prefix of its test ids (`-count`, `-minus`, `-plus`). */
export function ProcControl({ v, program, testid }: { v: View; program: number; testid: string }) {
  const p = v.programs[program];
  if (!p) return null;
  const procs = (by: number) => {
    const now = store.view.programs[program]?.processors ?? 0;
    act({ type: 'set_processors', program, processors: Math.max(0, now + by) });
  };
  return (
    <span class="prog-count-ctl" data-testid={`${testid}-count`}>
      ⚙ <PanelLine id="programs.assigned" vars={{ count: p.processors }} />
      {p.running < p.processors && <span class="neg" {...tip(panelText('programs.centers_short'))}><PanelLine id="programs.running" vars={{ count: p.running }} /></span>} (
      <PanelLine id="programs.free" vars={{ count: v.processors_free }} />
      {v.processors_hacked > 0 && (
        <>
          {', '}
          <HackedMark v={v} n={v.processors_hacked} program={program} testid={`${testid}-hacked`}>
            <PanelLine id="programs.hacked" vars={{ count: v.processors_hacked }} />
          </HackedMark>
        </>
      )}
){' '}
      {/* One piece, so a long count wraps before the − and never between it and the + (668). */}
      <span class="prog-count-step">
        <button
          type="button"
          class="tiny"
          data-testid={`${testid}-minus`}
          {...tip(panelText('programs.processor_less'))}
          disabled={p.processors === 0}
          onClick={() => procs(-1)}
        >
          −
        </button>
        <button
          type="button"
          class="tiny"
          data-testid={`${testid}-plus`}
          {...tip(panelText('programs.processor_more'))}
          disabled={v.processors_free === 0}
          onClick={() => procs(1)}
        >
          +
        </button>
      </span>
    </span>
  );
}
