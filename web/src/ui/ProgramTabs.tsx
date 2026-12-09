// The Programs view's tab bar, one tab a program (a dot while processors run it), shared by
// the Blocks and Text editors.

import type { ProgramView } from '../engine';
import { slotLetter } from '../format';
import { tip } from './helpText';

/** `at`: the program open; `testid`: each tab's test id prefix (its index appended);
 * `title`: the other tabs' hover, if any; `pick`: a click on another tab. */
export function ProgramTabs({ programs, at, testid, title, pick }: { programs: ProgramView[]; at: number; testid: string; title?: string; pick: (i: number) => void }) {
  return (
    <div class="te-tabs" role="tablist">
      {programs.map((q, i) => (
        <button
          type="button"
          role="tab"
          key={i}
          data-testid={`${testid}${i}`}
          aria-selected={i === at}
          class={i === at ? 'active' : ''}
          {...tip(i === at ? undefined : title)}
          onClick={() => i !== at && pick(i)}
        >
          {q.processors > 0 ? '● ' : ''}Program {slotLetter(i)}
        </button>
      ))}
    </div>
  );
}
