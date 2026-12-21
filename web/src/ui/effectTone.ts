// A project card's effect sentence tone (334's sentences; 341: a merged group mixing a gain
// and a cost takes neither color). Pure, for `npm run unit`.

import type { EffectGroup } from '../engine';

/** `pos` when every item is a gain (or a name), `neg` when every item is a cost, `mixed` (no
 * color) when it has both (AI Consciousness Act's Introspect: boredom relieved, more Circuit
 * Boards). */
export function sentenceTone(g: Pick<EffectGroup, 'items'>): 'pos' | 'neg' | 'mixed' {
  const toned = g.items.filter((i) => i.form !== 'name');
  if (toned.every((i) => i.good)) return 'pos';
  return toned.some((i) => i.good) ? 'mixed' : 'neg';
}
