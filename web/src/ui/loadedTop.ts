// A program loaded into the tab being shown shows from its top (667, Matt): the Library's Load, a
// `load` line, a run's start. Text, Blocks and the right column's Compact list each pass how they go
// there. Editing, undo and another tab's pick keep their scroll.

import { useLayoutEffect, useRef } from 'preact/hooks';
import { gameEpoch } from '../store';

/** Calls `toTop` as `program`'s count of loads (the engine's `loads`) moves while it stays the
 * program shown, in the same game. */
export function useLoadedTop(program: number, loads: number, toTop: () => void): void {
  const seen = useRef({ program, loads, epoch: gameEpoch });
  useLayoutEffect(() => {
    const was = seen.current;
    seen.current = { program, loads, epoch: gameEpoch };
    if (was.program === program && was.epoch === gameEpoch && was.loads !== loads) toTop();
  }, [program, loads, gameEpoch]);
}
