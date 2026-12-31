// The game's content as the Node scripts read it (unit, e2e, qa): `content/` rows, and the
// lists derived from them in one place, so a moved quest moves every script's list at once.
// And the client's own source files, for the checks that read them as text.
import { readFileSync, readdirSync } from 'node:fs';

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

/** The ids of the main quests before `quest`, in the chain's order; all of them with no argument. */
export function mainBefore(quest = null) {
  const ids = storyQuests().map((e) => e.id);
  if (quest === null) return ids;
  if (!ids.includes(quest)) throw new Error(`mainBefore: no main quest ${quest}`);
  return ids.slice(0, ids.indexOf(quest));
}

/** Every .ts and .tsx file of web/src but the generated wasm/, as URLs. */
export const sources = (dir = new URL('../src/', import.meta.url)) =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    if (e.isDirectory()) return e.name === 'wasm' ? [] : sources(new URL(`${e.name}/`, dir));
    return /\.tsx?$/.test(e.name) ? [new URL(e.name, dir)] : [];
  });
