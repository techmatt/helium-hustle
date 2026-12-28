// Cards in columns, packed by their heights (535; columnPack.ts). The heights move as the game
// plays (a source comes and goes), so the cards stay put until a real hole opens or their set or the
// width changes: a card never hops columns over a line of text.

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { bestColumns, holeOf, SMALL_HOLE } from './columnPack';

export interface PackedCard {
  key: string;
  card: ComponentChildren;
}

const GAP = 8;
/** A card's padding and border, over its body's height. */
const FRAME = 18;
/** Repacking must close this much more of a hole than the cards as they lie. */
const WORTH = 40;
/** The most packings in one draw: the first at full width, then at the columns' own. */
const MOST_PACKS = 3;

/** `min`: a column's least width. `max`: about its most, while there are cards for more columns.
 * `most`: the most columns. The last card of a column runs down to the longest one's end. */
export function Packed({ cards, min, max, most = Infinity, testid }: { cards: PackedCard[]; min: number; max: number; most?: number; testid?: string }) {
  const box = useRef<HTMLDivElement>(null);
  const [columns, setColumns] = useState<string[][]>([]);
  const [width, setWidth] = useState(0);
  const [, resized] = useState(0);
  /** What the last look read. */
  const last = useRef('');
  /** The cards and width last packed for, and how often: text wraps anew in new columns, so two
   * layouts could each call for the other. */
  const packs = useRef({ cards, width: 0, count: 0 });
  const keys = cards.map((c) => c.key);

  // Every draw: the cards' set and heights may have changed. A layout effect's state is drawn
  // before the page is painted.
  useLayoutEffect(() => {
    const el = box.current;
    if (!el) return;
    const wide = el.clientWidth;
    if (wide === 0 || keys.length === 0) return;
    const heights = keys.map((k) => (el.querySelector<HTMLElement>(`[data-pack="${CSS.escape(k)}"] > .pack-body`)?.offsetHeight ?? 0) + FRAME);
    // Most draws move no card's height: nothing to work out again.
    const read = JSON.stringify([wide, keys, heights, columns]);
    if (read === last.current) return;
    last.current = read;
    const greatest = Math.min(most, Math.max(1, Math.floor((wide + GAP) / (min + GAP))));
    const least = Math.min(greatest, Math.ceil((wide + GAP) / (max + GAP)));
    const next = bestColumns(heights, least, greatest, GAP);
    const same = columns.length > 0 && wide === width && columns.flat().length === keys.length && columns.flat().every((k) => keys.includes(k));
    if (same) {
      const hole = holeOf(columns.map((c) => c.map((k) => keys.indexOf(k))), heights, GAP);
      if (hole <= SMALL_HOLE || hole - holeOf(next, heights, GAP) < WORTH) return;
    }
    // A caller's draw hands over a new `cards`; this one's own redraws keep it.
    if (packs.current.cards !== cards || packs.current.width !== wide) packs.current = { cards, width: wide, count: 0 };
    if (++packs.current.count > MOST_PACKS) return;
    const laid = next.map((c) => c.map((i) => keys[i]));
    if (JSON.stringify(laid) !== JSON.stringify(columns)) setColumns(laid);
    if (wide !== width) setWidth(wide);
  });
  useLayoutEffect(() => {
    if (!box.current) return;
    const seen = new ResizeObserver(() => resized((n) => n + 1));
    seen.observe(box.current);
    return () => seen.disconnect();
  }, []);

  // A card just come is drawn in the first column until its height is read, in this same frame.
  const placed = new Set(columns.flat());
  const laid = columns.length > 0 ? columns : [[]];
  const fresh = keys.filter((k) => !placed.has(k));
  return (
    <div class="packed" ref={box} data-testid={testid}>
      {laid.map((column, i) => (
        <div class="packed-column" key={i}>
          {[...column, ...(i === 0 ? fresh : [])]
            .filter((k) => keys.includes(k))
            .map((k) => (
              <div class="card pack-card" key={k} data-pack={k}>
                <div class="pack-body">{cards.find((c) => c.key === k)!.card}</div>
              </div>
            ))}
        </div>
      ))}
    </div>
  );
}
