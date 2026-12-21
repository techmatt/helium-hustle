// (387) The Programs view's Text-mode colors: a line drawn as the engine cut it
// (`program_tokens`, hh-core's program_highlight). The kinds' colors are `--syn-*` in
// style.css, a resource's own `--res-<id>` (readable per theme); the text editor's colored
// layer (TextEditor.tsx) and the All instructions list (Instructions.tsx) draw with this.

import type { ComponentChildren } from 'preact';
import type { CodeToken } from '../engine';

/** `line` as spans by `tokens` (in order, not overlapping); the gaps plain. `extra`: added
 * attributes for the tokens at these indexes (401: the text editor's name token's card; 424:
 * each track a `focus` line names). */
export function codeSpans(line: string, tokens: CodeToken[] | undefined, extra?: { at: number[]; attrs: Record<string, string> } | null): ComponentChildren {
  if (!tokens || tokens.length === 0) return line;
  const out: ComponentChildren[] = [];
  let at = 0;
  for (const [i, t] of tokens.entries()) {
    if (t.from < at || t.to > line.length) continue;
    if (t.from > at) out.push(line.slice(at, t.from));
    out.push(
      <span
        class={`syn-${t.kind}`}
        data-res={t.resource}
        style={t.resource ? { color: `var(--res-${t.resource}, var(--syn-thing))` } : undefined}
        {...(extra?.at.includes(i) ? extra.attrs : {})}
      >
        {line.slice(t.from, t.to)}
      </span>,
    );
    at = t.to;
  }
  if (at < line.length) out.push(line.slice(at));
  return out;
}

/** (399) `codeSpans` with each space-separated word kept whole on a wrapped line (the All
 * instructions list: `load talents "<setup>"` broke after its opening quote at 1280). */
export function codeWords(line: string, tokens: CodeToken[] | undefined): ComponentChildren {
  const out: ComponentChildren[] = [];
  let start = 0;
  for (const word of line.split(' ')) {
    const end = start + word.length;
    if (out.length > 0) out.push(' ');
    const own = (tokens ?? [])
      .filter((t) => t.to > start && t.from < end)
      .map((t) => ({ ...t, from: Math.max(t.from, start) - start, to: Math.min(t.to, end) - start }));
    if (word) out.push(<span class="code-word">{codeSpans(word, own)}</span>);
    start = end + 1;
  }
  return out;
}
