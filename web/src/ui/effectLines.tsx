// Effect lines (Matt, Dec 7; 289; docs/rulings/ui-cards.md, *Effect lines*): the one component
// every card uses to show what it changes. The engine's `view::effects` writes each group
// (its target, its items' icons, numbers and labels) from content's effect data; this only
// formats the numbers, so a number changed in content changes everywhere.

import { Fragment } from 'preact';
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

/** An item's number as it reads: "+50%", "−0.4", "7", or nothing for a name. `pctDigits`
 * caps a percent's places (Stats' Active modifiers: one, Matt Dec 14). */
export function itemNumber(i: EffectItem, pctDigits = 6): string {
  const x = Number(i.value);
  switch (i.form) {
    case 'pct':
      return `${signed(x * 100, Math.min(pctDigits, Math.max(0, i.digits - 2)))}%`;
    case 'add':
      return signed(x, i.digits);
    case 'num':
      return num(x, i.digits);
    case 'name':
      return '';
  }
}

/** An item in words: "+50% Circuit Boards", "Buy Power". */
export function itemText(i: EffectItem, pctDigits = 6): string {
  const n = itemNumber(i, pctDigits);
  return n ? `${n} ${i.label}` : i.label;
}

/** A source's own change as a percent, at most `digits` places ("+25%", "−4.5%"). */
function sourcePct(x: string, digits: number): string {
  return `${signed(Number(x) * 100, digits)}%`;
}

/** The same sources (an output group's items share their key's). */
const sameSources = (a: EffectItem | undefined, b: EffectItem) => JSON.stringify(a?.sources ?? []) === JSON.stringify(b.sources ?? []);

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
  pctDigits = 6,
}: {
  v: View;
  groups: EffectGroup[];
  dim?: boolean;
  sentences?: boolean;
  /** Each group a bullet, under a heading the caller draws (357: a project card's "When completed:"). */
  bullets?: boolean;
  /** At most this many places on a percent (Stats' Active modifiers: 1). */
  pctDigits?: number;
}) {
  if (groups.length === 0) return null;
  return (
    <div class={`effect-groups${dim ? ' dim' : ''}${bullets ? ' effect-bullets' : ''}`}>
      {groups.map((g) =>
        // 334: a project's card reads each group as the engine's sentence, led by its first icon.
        sentences && g.sentence ? (
          // A merged group's sentences mixing a gain and a cost (AI Consciousness Act's
          // Introspect: boredom relieved, more Circuit Boards) take neither tone (341).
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
            // Its sources once, after the last item sharing them: one on the item's own line,
            // several each on its own line under it (Matt, Dec 14).
            const src = i.sources && i.sources.length > 0 && !sameSources(g.items[k + 1], i) ? i.sources : [];
            const one = src.length === 1 && (k === 0 || !sameSources(g.items[k - 1], i));
            return (
              <Fragment key={k}>
                <div class={`flow effect-item ${tone}${how ? ' modified' : ''}`} {...tip(how)} data-effect-item={itemText(i)}>
                  {i.icon && <ResChip v={v} id={i.icon} />} {itemText(i, pctDigits)}
                  {how && (
                    <span class="mod-mark" aria-label="modified">
                      ▲
                    </span>
                  )}
                  {one && <span class="effect-source muted"> · {src[0].label}</span>}
                </div>
                {!one &&
                  src.map((s, j) => (
                    <div class="effect-source muted small" key={j} data-effect-source={s.label}>
                      {s.label}: {sourcePct(s.value, pctDigits)}
                    </div>
                  ))}
              </Fragment>
            );
          })}
        </div>
        ),
      )}
    </div>
  );
}
