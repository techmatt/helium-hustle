// The Earthrise art: the starry sky over the center column (Earth lives in the paintings
// now: the act bands and the quest pictures), the Story act bands and the quest pictures.
// The lunar horizon at the foot of the right panel is icons.tsx's.
//
// The sky is the home for a later live view of the base (Flash/3D): replace what <Sky>
// draws and keep its box (style.css `.sky`), so nothing else on the page moves.
//
// Files: src/assets/story/act<N>.webp (the act bands' fallback when an act's scene has no
// card image) and src/assets/quests/<stem>.webp
// (a quest's `picture` in content/events.json), src/assets/scenes/<stem>.webp (an act scene
// slide's `image` in content/scenes.json, written by
// experiments/results/172_act_scenes_prototype/art/process.py, Dr. Quinn's beats by
// experiments/results/215_quinn_scenes_wiring/process.py, first contact's and the Countdown's
// by experiments/results/261_wire_first_contact_art/cut.py), written by
// experiments/results/078_ship_story_headers_title_and_picture_slots/process.py (the bands)
// and experiments/results/080_ship_act1_quest_pictures/process.py (Act 1's first set; 099
// renamed them to bare stems, and 095's new line moved beats, so that script no longer
// matches content: rerun it only after updating its beat-to-stem map).

import retireBanner from '../assets/story/retire_banner.webp';
import { stems } from './assets';

const STARS: [number, number, number][] = [
  [4, 18, 1], [11, 62, 0.8], [17, 30, 1.2], [26, 80, 0.8], [33, 12, 0.9], [41, 50, 1.1],
  [48, 88, 0.7], [55, 24, 1], [61, 66, 0.8], [68, 40, 1.2], [74, 10, 0.8], [79, 92, 0.9],
  [86, 36, 0.8], [93, 70, 1], [97, 20, 0.7],
];

export function Sky() {
  return (
    <div class="sky" aria-hidden="true">
      <svg class="stars" width="100%" height="100%">
        {STARS.map(([x, y, r], i) => (
          <circle key={i} cx={`${x}%`} cy={`${y}%`} r={r} />
        ))}
      </svg>
    </div>
  );
}

const ACT_BANDS = stems(import.meta.glob<string>('../assets/story/act*.webp', { eager: true, query: '?url', import: 'default' }));
const SCENE_PANELS = stems(import.meta.glob<string>('../assets/scenes/*.webp', { eager: true, query: '?url', import: 'default' }));
const QUEST_PICTURES = stems(import.meta.glob<string>('../assets/quests/*.webp', { eager: true, query: '?url', import: 'default' }));

/** An act band's painting: the card image of the act's scene (`card`, its slide's `image`
 * stem: the same panel the scene shows, so a newly shipped card updates the band too), else
 * the act's own side band (src/assets/story/act<N>.webp), else none (the plain band). */
export function actBand(act: number, card?: string): string | undefined {
  return (card ? SCENE_PANELS[card] : undefined) ?? ACT_BANDS[`act${act}`];
}

/** The Retirement page's banner, the old base going dark (514; made by
 * experiments/results/514_retirement_page_pass_and_two_numbers/art/banner.py). */
export const RETIRE_BANNER: string = retireBanner;

/** An act scene slide's panel (its `image` stem), undefined when there is no file yet. */
export function scenePanel(stem: string): string | undefined {
  return SCENE_PANELS[stem];
}

/** A quest's picture (its `picture` stem), undefined when it has none. */
export function questPicture(stem: string | null | undefined): string | undefined {
  return stem ? QUEST_PICTURES[stem] : undefined;
}

/** A quest's picture where it shows: the story modal (`modal`), the right panel's foot
 * (`scene`) or a finished beat's thumbnail (`thumb`); nothing when it has none. */
export function QuestPicture({ stem, at }: { stem: string | null | undefined; at: 'modal' | 'scene' | 'thumb' }) {
  const src = questPicture(stem);
  if (!src) return null;
  return <img class={`quest-pic quest-pic-${at}`} data-testid={`quest-pic-${at}`} data-picture={stem} src={src} alt="" draggable={false} />;
}
