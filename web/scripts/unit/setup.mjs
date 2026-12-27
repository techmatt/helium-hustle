// What every part of scripts/unit.mjs loads first.
import { setPanelSource } from '../../src/panelText.ts';
import { content } from '../content.mjs';

// The page's sentences come from the file here, from the engine in the page.
setPanelSource(() => content('panels.json'));

/** How many checks have passed, for the closing line; a part adds its own. */
export const tally = { n: 0 };
