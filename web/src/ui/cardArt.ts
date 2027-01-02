// Card art: one painted cut-out per building (`src/assets/buildings/<id>.webp`, made by
// experiments/results/020_building_card_art/) and per project (`src/assets/projects/<id>.webp`,
// experiments/results/100_wire_project_art_and_research_glyphs/; the Earth Tech era's buildings
// and projects by experiments/results/275_wire_new_buildings_art/wire.py), each 192 px square, 2x the
// card's 96 px box, transparent around the subject. Originals are in the shared art/ folder.
// Presentation only: a card with no file simply shows no picture.

import { byName, stems } from './assets';

const BUILDINGS = stems(import.meta.glob<string>('../assets/buildings/*.webp', { eager: true, query: '?url', import: 'default' }));
// A placeholder `<id>.svg` stands in until a picture is painted (Core Reconstruction's).
const PROJECTS = {
  ...byName(import.meta.glob<string>('../assets/projects/*.svg', { eager: true, query: '?url', import: 'default' }), '.svg'),
  ...stems(import.meta.glob<string>('../assets/projects/*.webp', { eager: true, query: '?url', import: 'default' })),
};
// The ships' own art (spaceDraw.ts), lent to their Ships-group projects below.
const SHIPS = stems(import.meta.glob<string>('../assets/space/*.webp', { eager: true, query: '?url', import: 'default' }));

/** The URL of a building's card picture, if it has one. */
export function buildingArt(id: string): string | undefined {
  return BUILDINGS[id];
}

/** The URL of a project's card picture, if it has one: a Ships-group project
 * (`ship_<class>`, 299, and `aegis`) shows that ship's space art (`space/<ship>.webp`;
 * 311), so its card (480) and its completion popup show the ship the Space screen draws. */
export function projectArt(id: string): string | undefined {
  return PROJECTS[id] ?? SHIPS[id.replace(/^ship_/, '')];
}

// Ideology emblems: one painted panel per axis (`src/assets/ideology/<axis>.webp`, 320x400, 2x
// the Ideologies card's 160 px slot; made by experiments/results/119_no_partial_purchases/emblems.py,
// Nationalist since by experiments/results/157_ship_ideology_art_r2/emblems.py).
const EMBLEMS = stems(import.meta.glob<string>('../assets/ideology/*.webp', { eager: true, query: '?url', import: 'default' }));

/** The URL of an ideology axis's emblem, if it has one. */
export function emblemArt(axis: string): string | undefined {
  return EMBLEMS[axis];
}
