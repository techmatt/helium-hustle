// The game's content as the Node scripts read it (unit, e2e, qa): `content/` rows, and the
// lists derived from them in one place, so a moved quest moves every script's list at once.
import { readFileSync } from 'node:fs';

/** A content file's rows: `content('events.json')`. */
export const content = (file) => JSON.parse(readFileSync(new URL(`../../content/${file}`, import.meta.url), 'utf8'));

/** The main quests (events of category `story`), in content order: the chain. */
export const storyQuests = () => content('events.json').filter((e) => e.category === 'story');

/** Act 1's main quests: the chain before content/acts.json's Act 2 `opens_with` (its last
 * is the quest whose completion opens Act 2). */
export function act1Quests() {
  const chain = storyQuests();
  const opener = content('acts.json').find((a) => a.act === 2).opens_with;
  return chain.slice(0, chain.findIndex((e) => e.id === opener));
}
