// Opening a takeover from outside App (the cheats menu's space battle): App registers its
// opener once.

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

/** Opens the space battle mock's takeover (208: its button is in the cheats menu). */
export function openBattle(): void {
  openView('space_battle');
}
