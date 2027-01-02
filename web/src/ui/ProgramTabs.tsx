// The Programs view's tab bar, one tab a program (a dot while processors run it, and the
// right column's ⚙N badge, 418), the shown program's Restart (377) and Clear (443) buttons and its
// processors control (418, the right column's), shared by the Blocks and Text editors. A tab with a
// source Library program names it (402): "Program B (BasicStart)", "(BasicStart*)" with
// unsaved edits (the engine's `unsaved`), a long name cut with "…" (CSS). A tab loaded by an
// inline `load {...}` line reads "Program B (inline)" (410: the engine's `inline`).

import type { ProgramView } from '../engine';
import { act, store } from '../store';
import { slotLetter } from '../format';
import { tip } from './helpText';
import { ProcBadge, ProcControl } from './Processors';
import { panelText } from '../panelText';

/** (667) Program A's tab, flashing red as a run starts without its startup program (here and in the
 * right column). */
export const startupFlashClass = (): string => (store.startupFlash ? ` startup-flash startup-flash-${store.startupFlash}` : '');

/** `at`: the program open; `testid`: each tab's test id prefix (its index appended; the
 * Restart and Clear buttons' are the prefix and `restart`, `clear`); `title`: the other tabs'
 * hover, if any; `pick`: a click on another tab; `drafted`: the open tab holds text not
 * applied yet; `clear`: empties the open tab (each mode its own way). */
export function ProgramTabs({ programs, at, testid, title, pick, drafted, clear }: { programs: ProgramView[]; at: number; testid: string; title?: string; pick: (i: number) => void; drafted: boolean; clear: () => void }) {
  const lines = programs[at]?.entries.length ?? 0;
  const library = store.view?.library ?? [];
  return (
    <>
      <div class="te-tabs" role="tablist">
        {programs.map((q, i) => {
          const named = q.source != null ? library[q.source]?.name : undefined;
          const source = named ?? (q.inline ? 'inline' : undefined);
          return (
          <button
            type="button"
            role="tab"
            key={i}
            data-testid={`${testid}${i}`}
            aria-selected={i === at}
            class={`${i === at ? 'active' : ''}${i === 0 ? startupFlashClass() : ''}`}
            data-source={named}
            data-inline={named === undefined && q.inline ? '' : undefined}
            data-unsaved={source !== undefined && q.unsaved ? '' : undefined}
            {...tip(
              i === at
                ? named !== undefined
                  ? panelText('tabs.from_library', { program: named, unsaved: q.unsaved ? panelText('tabs.unsaved') : '' })
                  : source !== undefined
                    ? panelText('tabs.from_inline', { unsaved: q.unsaved ? panelText('tabs.unsaved') : '' })
                    : undefined
                : // 425: another tab's source name is cut at 12em: its hover carries it whole.
                  named !== undefined
                  ? `${title ? `${title}. ` : ''}${panelText('tabs.from_library', { program: named, unsaved: '' })}`
                  : title,
            )}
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
            {/* 418: the right column's badge, "● Program A (PhaseB) ⚙1"; none without processors. */}
            {store.view && <ProcBadge v={store.view} program={i} />}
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
        {...tip(lines === 0 ? panelText('tabs.nothing_to_restart') : panelText('tabs.restart', { program: slotLetter(at) }))}
        onClick={() => act({ type: 'restart_program', program: at })}
      >
        Restart
      </button>
      {/* 443: empties the tab at once, a Text draft with it; the editor's undo reverses it. */}
      <button
        type="button"
        class="te-restart"
        data-testid={`${testid}clear`}
        disabled={lines === 0 && !drafted}
        {...tip(
          lines > 0 || drafted
            ? panelText('tabs.empty', { program: slotLetter(at) })
            : programs[at]?.undo_clear != null
              ? panelText('tabs.nothing_to_clear_undo')
              : panelText('tabs.nothing_to_clear'),
        )}
        onClick={clear}
      >
        Clear
      </button>
      {/* 418: the right column's control, changing the open tab's processors from here. */}
      {store.view && <ProcControl v={store.view} program={at} testid="programs-proc" />}
    </>
  );
}
