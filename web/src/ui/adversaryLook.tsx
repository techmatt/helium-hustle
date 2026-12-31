// How an adversary looks wherever it is drawn: its portrait and its name (its color is the theme's
// `--adv-<id>`). The Adversaries view, the left column's tracker and a system card's picture
// (CardPicture.tsx) all take them from here by id.

import { stems } from './assets';
import { NavIcon } from './icons';
import { panelText } from '../panelText';

export const PORTRAITS = stems(import.meta.glob<string>('../assets/adversaries/*.webp', { eager: true, query: '?url', import: 'default' }));

/** The adversary's portrait (`src/assets/adversaries/<id>.webp`; speculators: Matt's pick 4,
 * huddle, adversary_art_r2); until an adversary's art ships (ATLAS's, the swarm's), the
 * Adversaries nav painting stands in (a placeholder). */
export function Portrait({ id }: { id: string }) {
  const src = PORTRAITS[id];
  return (
    <div class="adv-art" data-testid={`adv-art-${id}`} data-placeholder={src ? undefined : ''}>
      {src ? <img src={src} alt="" draggable={false} /> : <NavIcon id="adversaries" />}
    </div>
  );
}

/** Its name: the `adversaries.name_<id>` row of content/panels.json. */
export const adversaryName = (id: string): string => panelText(`adversaries.name_${id}`);
