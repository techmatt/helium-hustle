// Opening a takeover from outside App (the right column's Programs link, the swarm card's
// Space link): App registers its opener once.

let openView: (id: string | null) => void = () => {};

/** App's takeover opener (null closes the open one). */
export function setViewOpener(f: (id: string | null) => void): void {
  openView = f;
}

/** Opens the Programs view (344: the right column's "Editor" link), on the program the
 * right column shows (App gives the view that program). */
export function openPrograms(): void {
  openView('programs');
}

/** Opens the Space view (377: the Adversaries view's swarm card links to it). */
export function openSpace(): void {
  openView('space');
}
