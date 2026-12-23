// A library row flashing where a save went (392, Matt, Dec 17: saves are quiet, no notice;
// the Programs Library and the Cortex's Talents library alike). `flash(i)` marks row `i`
// for `FLASH_MS`, scrolled into view in its list. Each flash alternates between two
// identical animations (`saved-flash-0`/`-1`, style.css), so a row saved again mid-flash
// restarts it.

import type { RefObject } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';

const FLASH_MS = 1200;

/** The library entry a save wrote, in the list after it: the slot written over, else the
 * new last row when the list grew, else (389: a save under a held name replaces the first
 * entry of that name) the first row of that name. */
export function savedIndex(after: { name: string }[], grew: boolean, slot: number | null, name: string): number {
  if (slot !== null) return slot;
  return grew ? after.length - 1 : after.findIndex((e) => e.name === name);
}

/** The next free "`word` N": counted on from the list's length past every name the list holds
 * (458: a count alone came back to a held name after a delete, and Save replaced its setup). */
export function nextNumbered(held: { name: string }[], word: string): string {
  let n = held.length + 1;
  while (held.some((e) => e.name === `${word} ${n}`)) n += 1;
  return `${word} ${n}`;
}

/** `[class for row i, flash]`; `attr` is the rows' index attribute (`data-loadout`). */
export function useSavedFlash(list: RefObject<HTMLElement | null>, attr: string): [(i: number) => string | undefined, (i: number) => void] {
  const [on, setOn] = useState<{ row: number; n: number } | null>(null);
  const n = useRef(0);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  useEffect(() => {
    if (on) list.current?.querySelector(`[${attr}="${on.row}"]`)?.scrollIntoView({ block: 'nearest' });
  }, [on]);
  const flash = (row: number) => {
    if (row < 0) return;
    window.clearTimeout(timer.current);
    n.current += 1;
    setOn({ row, n: n.current });
    timer.current = window.setTimeout(() => setOn(null), FLASH_MS);
  };
  const cls = (i: number) => (on?.row === i ? `saved-flash saved-flash-${on.n % 2}` : undefined);
  return [cls, flash];
}
