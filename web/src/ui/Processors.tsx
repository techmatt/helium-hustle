// A program's processors, shown the same way wherever a program tab is (418): the ⚙N badge
// on the right column's tabs and the Programs view's, and the open tab's "N assigned
// (M free) − +" control under the right column's tabs and on the Programs view's tab row.

import type { View } from '../engine';
import { act, store } from '../store';
import { PanelLine } from './common';
import { tip } from './helpText';
import { panelText } from '../panelText';

/** A tab's processor count, " ⚙2"; nothing on a tab with none. */
export function ProcBadge({ n }: { n: number }) {
  if (n <= 0) return null;
  return <span class="prog-count"> ⚙{n}</span>;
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
      <PanelLine id="programs.free" vars={{ count: v.processors_free }} />)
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
  );
}
