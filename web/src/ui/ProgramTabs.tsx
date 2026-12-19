// The Programs view's tab bar, one tab a program (a dot while processors run it), and the
// shown program's Restart button (377), shared by the Blocks and Text editors. A tab with a
// source Library program names it (402): "Program B (BasicStart)", "(BasicStart*)" with
// unsaved edits (the engine's `unsaved`), a long name cut with "…" (CSS).

import type { ProgramView } from '../engine';
import { act, store } from '../store';
import { slotLetter } from '../format';
import { tip } from './helpText';

/** `at`: the program open; `testid`: each tab's test id prefix (its index appended; the
 * Restart button's is the prefix and `restart`); `title`: the other tabs' hover, if any;
 * `pick`: a click on another tab. */
export function ProgramTabs({ programs, at, testid, title, pick }: { programs: ProgramView[]; at: number; testid: string; title?: string; pick: (i: number) => void }) {
  const lines = programs[at]?.entries.length ?? 0;
  const library = store.view?.library ?? [];
  return (
    <>
      <div class="te-tabs" role="tablist">
        {programs.map((q, i) => {
          const source = q.source != null ? library[q.source]?.name : undefined;
          return (
          <button
            type="button"
            role="tab"
            key={i}
            data-testid={`${testid}${i}`}
            aria-selected={i === at}
            class={i === at ? 'active' : ''}
            data-source={source}
            data-unsaved={source !== undefined && q.unsaved ? '' : undefined}
            {...tip(i === at ? (source !== undefined ? `From the Library's ${source}${q.unsaved ? ', with unsaved edits' : ''}` : undefined) : title)}
            onClick={() => i !== at && pick(i)}
          >
            {q.processors > 0 ? '● ' : ''}Program {slotLetter(i)}
            {source !== undefined && (
              <>
                {' ('}
                <span class="te-tab-source">{source}</span>
                {q.unsaved ? '*)' : ')'}
              </>
            )}
          </button>
          );
        })}
      </div>
      {/* 377: back to line 1, every repeat and `until done` pass cleared; paused, line 1
          runs on the next tick. The engine's `restart_program`. */}
      <button
        type="button"
        class="te-restart"
        data-testid={`${testid}restart`}
        disabled={lines === 0}
        {...tip(lines === 0 ? 'Nothing to restart' : `Run Program ${slotLetter(at)} again from line 1, every line fresh`)}
        onClick={() => act({ type: 'restart_program', program: at })}
      >
        Restart
      </button>
    </>
  );
}
