// The retire preview (243): every Retire button in the game says while it is hovered (or
// focused), and the Timeline view draws a ghost gap and the header as they would be after
// retiring now; the bottom bar's calendar says when it would come back online.

import { useEffect, useState } from 'preact/hooks';

let hovered = false;
const listeners = new Set<() => void>();

export function setRetireHover(on: boolean): void {
  if (hovered === on) return;
  hovered = on;
  for (const f of listeners) f();
}

/** Whether a Retire button is hovered now; re-renders the caller when it changes. */
export function useRetireHover(): boolean {
  const [, set] = useState(0);
  useEffect(() => {
    const f = () => set((k) => k + 1);
    listeners.add(f);
    return () => {
      listeners.delete(f);
    };
  }, []);
  return hovered;
}

/** A Retire button's hover handlers. */
export const retireHoverProps = {
  onMouseEnter: () => setRetireHover(true),
  onMouseLeave: () => setRetireHover(false),
  onFocus: () => setRetireHover(true),
  onBlur: () => setRetireHover(false),
};
