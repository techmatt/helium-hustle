// (387) The Programs view's Text-mode colors: a line drawn as the engine cut it
// (`program_tokens`, hh-core's program_highlight). The kinds' colors are `--syn-*` in
// style.css, a resource's own `--res-<id>` (readable per theme); the text editor's colored
// layer (TextEditor.tsx) and the All instructions list (Instructions.tsx) draw with this.

import type { ComponentChildren } from 'preact';
import type { CodeToken } from '../engine';

/** `line` as spans by `tokens` (in order, not overlapping); the gaps plain. */
export function codeSpans(line: string, tokens: CodeToken[] | undefined): ComponentChildren {
  if (!tokens || tokens.length === 0) return line;
  const out: ComponentChildren[] = [];
  let at = 0;
  for (const t of tokens) {
    if (t.from < at || t.to > line.length) continue;
    if (t.from > at) out.push(line.slice(at, t.from));
    out.push(
      <span class={`syn-${t.kind}`} data-res={t.resource} style={t.resource ? { color: `var(--res-${t.resource}, var(--syn-thing))` } : undefined}>
        {line.slice(t.from, t.to)}
      </span>,
    );
    at = t.to;
  }
  if (at < line.length) out.push(line.slice(at));
  return out;
}
