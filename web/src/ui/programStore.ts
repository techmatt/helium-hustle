// A program edit sent to the engine. Kept apart from programEdit.ts, whose pure list edits
// Node imports for the unit checks (scripts/unit.mjs) without the store.

import type { Entry } from '../engine';
import { act, store } from '../store';
import { originsOf, tagged } from './programEdit';

/** Rewrites a program's lines from what the engine holds now (not the last render:
 * two quick clicks must both land). An edit keeps the pointer on its instruction
 * (`edit_program`, Matt 140): each line goes with where it came from. Clearing the
 * program (Reset) restarts it (`set_program`). */
export function editProgram(program: number, edit: (entries: Entry[]) => Entry[]): void {
  const now = store.view.programs[program]?.entries ?? [];
  const { entries, from } = originsOf(now, edit(tagged(now)));
  // An edit that changes nothing (a count retyped as "06") sends nothing.
  if (JSON.stringify(entries) === JSON.stringify(now)) return;
  if (entries.length === 0) act({ type: 'set_program', program, entries });
  else act({ type: 'edit_program', program, entries, from });
}
