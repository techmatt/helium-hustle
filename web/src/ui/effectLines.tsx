// Effect lines (Matt, Dec 7; 289; docs/rulings/ui-cards.md, *Effect lines*): the one component
// every card uses to show what it changes. The engine's `view::effects` writes each group
// (its target, its items' icons, numbers and labels) from content's effect data; this only
// formats the numbers, so a number changed in content changes everywhere.

import type { EffectGroup, EffectItem, Fx, View } from '../engine';
import { num } from '../format';
import { mathText, ResChip } from './common';
import { tip } from './helpText';
import { sentenceTone } from './effectTone';

/** A signed display number: "+50", "−0.4" (the cards' minus sign). */
function signed(x: number, digits: number): string {
  const s = num(Math.abs(x), digits);
  return `${x < 0 ? '−' : '+'}${s}`;
}

/** An item's number as it reads: "+50%", "−0.4", "7", or nothing for a name. */
export function itemNumber(i: EffectItem): string {
  const x = Number(i.value);
  switch (i.form) {
    case 'pct':
      return `${signed(x * 100, Math.max(0, i.digits - 2))}%`;
    case 'add':
      return signed(x, i.digits);
    case 'num':
      return num(x, i.digits);
    case 'name':
      return '';
  }
}

/** An item in words: "+50% Circuit Boards", "Buy Power". */
export function itemText(i: EffectItem): string {
  const n = itemNumber(i);
  return n ? `${n} ${i.label}` : i.label;
}

/** A group in words, one line: "Fabricator upgrade: +50% Circuit Boards" (hovers, tests). */
export function groupText(g: EffectGroup): string {
  const when = g.when ? ` (${g.when})` : '';
  return `${g.target}${when}: ${g.items.map(itemText).join(', ')}`;
}

/** Every group of a card, each its target line then its items in the cards' icon-and-number
 * style (a modified number with its ▲ and math on hover, as the building lines). */
export function EffectGroups({
  v,
  groups,
  dim = false,
  sentences = false,
  bullets = false,
}: {
  v: View;
  groups: EffectGroup[];
  dim?: boolean;
  sentences?: boolean;
  /** Each group a bullet, under a heading the caller draws (357: a project card's "When completed:"). */
  bullets?: boolean;
}) {
  if (groups.length === 0) return null;
  return (
    <div class={`effect-groups${dim ? ' dim' : ''}${bullets ? ' effect-bullets' : ''}`}>
      {groups.map((g) =>
        // 334: a project's card reads each group as the engine's sentence, led by its first icon.
        sentences && g.sentence ? (
          // A merged group's sentences mixing a gain and a cost (AI Consciousness Act's
          // Introspect: less boredom, more Circuit Boards) take neither tone (341).
          <div class={`effect-group effect-sentence ${sentenceTone(g)}`} key={`${g.target}|${g.when ?? ''}`} data-effect-target={g.target} data-effect-sentence={g.sentence}>
            {g.items.find((i) => i.icon)?.icon && <ResChip v={v} id={g.items.find((i) => i.icon)!.icon!} />} {g.sentence}
          </div>
        ) : (
        <div class="effect-group" key={`${g.target}|${g.when ?? ''}`} data-effect-target={g.target}>
          <div class="effect-target">
            {g.target}
            {g.when && <span class="effect-when"> ({g.when})</span>}:
          </div>
          {g.items.map((i, k) => {
            const how = i.math ? mathText(i.math, (x: Fx) => itemNumber({ ...i, value: x })) : undefined;
            const tone = i.form === 'name' ? 'name' : i.good ? 'pos' : 'neg';
            return (
              <div class={`flow effect-item ${tone}${how ? ' modified' : ''}`} key={k} {...tip(how)} data-effect-item={itemText(i)}>
                {i.icon && <ResChip v={v} id={i.icon} />} {itemText(i)}
                {how && (
                  <span class="mod-mark" aria-label="modified">
                    ▲
                  </span>
                )}
              </div>
            );
          })}
        </div>
        ),
      )}
    </div>
  );
}
