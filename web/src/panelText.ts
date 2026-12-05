// Panel intros and help lines (content/panels.json, 242): every one is a row there, read
// through the engine once, never written in a component. Pure helpers here (unit-tested);
// the components use `panelText` and `PanelLine` (ui/common.tsx).

/** A row of content/panels.json (hh-core `content::PanelText`). */
export interface PanelTextRow {
  id: string;
  place: string;
  text: string;
  vars?: string[];
}

/** `text` split at its `{name}` placeholders, each replaced by `vars[name]` (a string or a
 * node). A name missing from `vars` throws: the content check lists each row's vars, so a
 * caller that misses one is a bug to see at once. */
export function fillParts<T>(text: string, vars: Record<string, T | string> = {}): (T | string)[] {
  const out: (T | string)[] = [];
  let rest = text;
  for (;;) {
    const i = rest.indexOf('{');
    if (i < 0) break;
    const j = rest.indexOf('}', i);
    if (j < 0) break;
    const key = rest.slice(i + 1, j);
    if (!(key in vars)) throw new Error(`panel text: no value for {${key}}`);
    if (i > 0) out.push(rest.slice(0, i));
    out.push(vars[key]);
    rest = rest.slice(j + 1);
  }
  if (rest) out.push(rest);
  return out;
}

/** `text` with its placeholders filled by strings. */
export function fillText(text: string, vars: Record<string, string> = {}): string {
  return fillParts<string>(text, vars).join('');
}

/** The row with `id` from `rows`; an unknown id throws (a typo shows at once). */
export function rowById(rows: PanelTextRow[], id: string): PanelTextRow {
  const r = rows.find((x) => x.id === id);
  if (!r) throw new Error(`panel text: no row ${id} in content/panels.json`);
  return r;
}
