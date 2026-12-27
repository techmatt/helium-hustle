// (512) The Text mode's hovers. The text area takes the pointer, so the words' cards open from
// clear marks laid over them in the colored layer under it. Only the line under the pointer is
// read (`draft_line_hovers`) and marked, so a long program's typing and redraws cost nothing; it
// is read again as the game plays, and not at all while its text is ahead of its parse or it
// doesn't read. Typing, scrolling or a held button closes the card.

import type { RefObject } from 'preact';
import { useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { LineHover, ParsedText } from '../engine';
import { draftLineHovers, type Store } from '../store';
import { helpPointAt } from './HelpCard';
import { cardLockedLine } from './helpText';
import { hoverHelp } from './programHovers';

/** The place in `line`'s drawn text at string index `at`. */
function placeOf(line: HTMLElement, at: number): [Node, number] | null {
  const walk = document.createTreeWalker(line, NodeFilter.SHOW_TEXT);
  for (let n = walk.nextNode(); n; n = walk.nextNode()) {
    const len = (n as Text).length;
    if (at <= len) return [n, at];
    at -= len;
  }
  return null;
}

/** `result`: the parse of `draft` itself, null while there is none. */
export function useTextHovers({ s, colors, draft, result, program }: { s: Store; colors: RefObject<HTMLPreElement | null>; draft: string; result: ParsedText | null; program: number }) {
  const [hot, setHot] = useState<number | null>(null);
  const marks = useRef<HTMLDivElement>(null);
  /** Where the pointer rests, until something other than a move changes what is under it. */
  const pointer = useRef<{ x: number; y: number } | null>(null);
  const row = hot === null ? undefined : result?.lines[hot];
  const reads = row?.status === 'ok' || row?.status === 'amber';
  const hovers = useMemo((): LineHover[] => {
    if (hot === null || !reads) return [];
    try {
      return draftLineHovers(draft, hot, program);
    } catch {
      return [];
    }
  }, [hot, reads, draft, program, s.version]);
  const entry = row?.entry != null ? result?.entries[row.entry] : undefined;
  const locked = entry ? cardLockedLine(entry, row?.status === 'amber' ? row.reason || null : null, row?.requires || null) : null;

  const point = () => {
    const at = pointer.current;
    let found: HTMLElement | null = null;
    for (const el of at ? (marks.current?.querySelectorAll<HTMLElement>('[data-text-hover]') ?? []) : []) {
      const b = el.getBoundingClientRect();
      if (at && at.x >= b.left && at.x < b.right && at.y >= b.top && at.y < b.bottom) found = el;
    }
    helpPointAt(found);
  };

  // Each mark over its words, measured as they are drawn (a wide character, a tab).
  useLayoutEffect(() => {
    const layer = colors.current;
    const line = hot === null ? null : layer?.querySelectorAll<HTMLElement>('.te-cline')[hot];
    if (!layer || !line || !marks.current) return;
    const box = layer.getBoundingClientRect();
    [...marks.current.children].forEach((el, i) => {
      const [from, to] = [placeOf(line, hovers[i].from), placeOf(line, hovers[i].to)];
      if (!from || !to || !(el instanceof HTMLElement)) return;
      const range = document.createRange();
      range.setStart(...from);
      range.setEnd(...to);
      const r = range.getBoundingClientRect();
      const l = line.getBoundingClientRect();
      el.style.left = `${r.left - box.left + layer.scrollLeft}px`;
      el.style.top = `${l.top - box.top + layer.scrollTop}px`;
      el.style.width = `${r.width}px`;
      el.style.height = `${l.height}px`;
    });
  }, [hovers]);
  // A line just come under the pointer opens its card without another move.
  useLayoutEffect(() => {
    if (pointer.current) point();
  }, [hot]);

  // Its line is let go too: a line still held would be read again on every key.
  const close = () => {
    pointer.current = null;
    helpPointAt(null);
    setHot(null);
  };
  return {
    move: (ev: MouseEvent) => {
      const layer = colors.current;
      // A press or a drag selects text.
      if (!layer || ev.buttons !== 0) return close();
      pointer.current = { x: ev.clientX, y: ev.clientY };
      const first = layer.querySelector<HTMLElement>('.te-cline')?.getBoundingClientRect();
      const line = first ? Math.floor((ev.clientY - first.top) / first.height) : -1;
      const next = line >= 0 && line < draft.split('\n').length ? line : null;
      if (next !== hot) setHot(next);
      else point();
    },
    close,
    marks: (
      <div ref={marks} class="te-marks">
        {hovers.map((h) => (
          <span key={`${hot}:${h.from}`} class="te-mark" data-text-hover={h.role} {...hoverHelp(h, locked, !!s.view.earth_tech)} />
        ))}
      </div>
    ),
  };
}
