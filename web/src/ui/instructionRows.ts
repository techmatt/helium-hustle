// The instruction panel's rows for its filter (334). Pure, for the unit checks.

import type { Instruction, InstructionGroup } from '../engine';

/** One line of the list: what it shows, the line a click inserts and its card. */
export interface Row {
  key: string;
  shown: string;
  text: string;
  card: string | null;
  /** (376) Names a thing unlocked earlier this career but locked this run: grayed. */
  unavailable?: boolean;
  /** (509) A longer form, set in under its instruction's row above it. */
  form?: boolean;
  /** (509) A longer form, under its instruction or found alone: the columns allow for its length. */
  long?: boolean;
}

/** The list's rows for filter `q`: every shape when empty, (509) the longer forms only with
 * `allForms`; else, the longer forms too whatever `allForms` says, the shapes whose words match
 * and the things whose names match, each filled in. Every word of `q` must match, case
 * aside. */
export function rowsFor(groups: InstructionGroup[], q: string, allForms = false): { name: string; rows: Row[] }[] {
  const words = q.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const hit = (s: string) => words.every((w) => s.toLowerCase().includes(w));
  return groups
    .map((g) => {
      const rows: Row[] = [];
      const seen = new Set<string>();
      const push = (r: Row) => {
        if (seen.has(r.text)) return;
        rows.push(r);
        seen.add(r.text);
      };
      const add = (it: Instruction, under: boolean, long = false) => {
        const shown = words.length === 0 || hit(it.label);
        if (shown) push({ key: `s:${it.label}`, shown: it.label, text: it.text, card: it.card, unavailable: it.unavailable, form: under, long });
        if (words.length === 0) return shown;
        // A thing by its name: every word in its name or line, one at least in its name
        // ("build" alone lists the shapes, not every building; "daily rate" the rates).
        for (const c of it.choices ?? []) if (hit(`${c.name} ${c.text}`) && words.some((w) => c.name.toLowerCase().includes(w))) push({ key: `c:${c.text}`, shown: c.text.trim(), text: c.text, card: c.card, unavailable: c.unavailable });
        return shown;
      };
      for (const it of g.items) {
        const listed = add(it, false);
        if (allForms || words.length > 0) for (const f of it.forms ?? []) add(f, listed, true);
      }
      return { name: g.name, rows };
    })
    .filter((g) => g.rows.length > 0);
}
