// Where a help card goes (302): beside what it describes, never over it, inside the window.
// Pure, for the unit checks.

export interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface Placed {
  left: number;
  top: number;
  side: 'below' | 'above' | 'right' | 'left';
}

/** The gap between a card and its target, and the least room kept to the window's edge. */
export const GAP = 6;
export const MARGIN = 4;

const clamp = (x: number, lo: number, hi: number) => Math.max(lo, Math.min(x, hi));

/** A `w` by `h` card for target `t` in a `vw` by `vh` window: below it where it fits, else
 * above, else to its right, else to its left, so it never covers the target; along that
 * side, shifted to stay inside the window. With room on no side (a card too big for the
 * window around its target), staying inside the window wins: below the target, moved up as
 * far as it must (over the target, then), and pinned to the top if taller than the window. */
export function placeCard(t: Box, w: number, h: number, vw: number, vh: number): Placed {
  const across = clamp(t.left, MARGIN, vw - w - MARGIN);
  const down = clamp(t.top, MARGIN, vh - h - MARGIN);
  if (t.bottom + GAP + h <= vh - MARGIN) return { left: across, top: t.bottom + GAP, side: 'below' };
  if (t.top - GAP - h >= MARGIN) return { left: across, top: t.top - GAP - h, side: 'above' };
  if (t.right + GAP + w <= vw - MARGIN) return { left: t.right + GAP, top: down, side: 'right' };
  if (t.left - GAP - w >= MARGIN) return { left: t.left - GAP - w, top: down, side: 'left' };
  return { left: across, top: Math.max(MARGIN, Math.min(t.bottom + GAP, vh - h - MARGIN)), side: 'below' };
}

/** (334) Where the instruction panel's hover note and card go: beside the list `list` (to
 * its left, else its right), never over it, so never over the hovered line `row`; level with
 * the row, shifted up or down to stay inside the window (pinned to the top if taller). With
 * no room on either side, at the window's left edge. */
export function besideList(list: Box, row: { top: number; bottom: number }, w: number, h: number, vw: number, vh: number): Placed {
  const top = Math.max(MARGIN, Math.min(row.top, vh - h - MARGIN));
  if (list.left - GAP - w >= MARGIN) return { left: list.left - GAP - w, top, side: 'left' };
  if (list.right + GAP + w <= vw - MARGIN) return { left: list.right + GAP, top, side: 'right' };
  return { left: MARGIN, top, side: 'left' };
}
