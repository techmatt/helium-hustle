// The nav grid's tiles (Left.tsx): the open ones, packed from the top in `content/nav.json`'s
// order with no reserved cells (Matt, 2026-11-26). The utility tiles (Achievements, Story,
// Stats, Menu: Matt's order, 124) are that file's last rows, so they follow the last open play tile and
// move down as panels open.

/** The tiles shown, in order. */
export function navSlots<T extends { visible: boolean }>(tiles: readonly T[]): T[] {
  return tiles.filter((t) => t.visible);
}

/** The tiles a system card's picture draws (603, CardPicture.tsx). */
export interface PictureTiles {
  /** The page's tile, and its name. */
  id: string;
  name: string;
  /** The rows around it, in the nav's order (two a row). */
  tiles: { id: string; name: string }[];
  /** It stands in the right column. */
  right: boolean;
}

/** The nav's rows around tile `id`: two above and two below it, or more on one side where the
 * other runs out (early on, too few are open for two on each side). Only the tiles shown, and `id` itself: a card opened again in a run whose page
 * hasn't opened yet still points at it, and at no other closed page. */
export function pictureTiles(nav: readonly { id: string; name: string; visible: boolean }[], id: string): PictureTiles {
  const ROWS = 5;
  const all = navSlots(nav.map((t) => (t.id === id ? { ...t, visible: true } : t)));
  const i = all.findIndex((t) => t.id === id);
  const rows = Math.ceil(all.length / 2);
  const top = Math.max(0, Math.min(Math.floor(i / 2) - 2, rows - ROWS));
  return { id, name: all[i].name, tiles: all.slice(top * 2, (top + ROWS) * 2).map((t) => ({ id: t.id, name: t.name })), right: i % 2 === 1 };
}
