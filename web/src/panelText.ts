// The page's sentences (content/panels.json, 242; hovers, notices and status lines since
// 502): every one is a row there, read through the engine once, never written in a component.
// Pure helpers here (unit-tested); code uses `panelText`, JSX with nodes in the text
// `PanelLine` (ui/common.tsx). `scripts/ui-text.mjs list` shows what is still written here.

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

/** What fills a row's placeholders. */
export type TextVars = Record<string, string | number>;

/** `text` with its placeholders filled by strings. */
export function fillText(text: string, vars: TextVars = {}): string {
  return fillParts<string | number>(text, vars).join('');
}

/** The row with `id` from `rows`; an unknown id throws (a typo shows at once). */
export function rowById(rows: PanelTextRow[], id: string): PanelTextRow {
  const r = rows.find((x) => x.id === id);
  if (!r) throw new Error(`panel text: no row ${id} in content/panels.json`);
  return r;
}

let source: () => PanelTextRow[] = () => {
  throw new Error('panel text: read before the engine loaded');
};
let rows: Map<string, PanelTextRow> | null = null;

/** Where the rows come from: the engine, set as it loads (engine.ts); the file in the unit checks. */
export function setPanelSource(read: () => PanelTextRow[]): void {
  source = read;
  rows = null;
}

/** The row with `id`; an unknown id throws. */
export function panelRow(id: string): PanelTextRow {
  rows ??= new Map(source().map((r) => [r.id, r]));
  return rows.get(id) ?? rowById([], id);
}

/** A row's text (content/panels.json), placeholders filled. Never at module level: the
 * engine loads after the modules. */
export function panelText(id: string, vars?: TextVars): string {
  return fillText(panelRow(id).text, vars);
}
