// Effect lines (Matt, Dec 7; 289; docs/rulings/ui-cards.md, *Effect lines*): the one component
// every card uses to show what it changes. The engine's `view::effects` writes each group
// (its target, its items' icons, numbers and labels) from content's effect data; this only
// formats the numbers, so a number changed in content changes everywhere.

import { createContext, Fragment, type ComponentChildren } from 'preact';
import { useContext } from 'preact/hooks';
import type { EffectGroup, EffectItem, Fx, View } from '../engine';
import { num } from '../format';
import { mathText, ModMark, ResChip } from './common';
import { openedHelp, tip } from './helpText';
import { sentenceTone } from './effectTone';

/** (482) True inside a hover card, which can't be hovered into: the names of the things a card
 * opens stay plain text there. */
export const InHoverCard = createContext(false);

/** (482) The name of a thing the card opens: hovering or focusing it shows that thing's card. */
function OpensName({ i }: { i: EffectItem }) {
  if (useContext(InHoverCard) || !i.opens) return <>{i.label}</>;
  return (
    <span class="help-term" tabIndex={0} data-opens={`${i.opens.kind}:${i.opens.id}`} {...openedHelp(i.opens)}>
      {i.label}
    </span>
  );
}

/** (482) A group's sentence with each opened thing's name in it an `OpensName`, in order. */
function Sentence({ g }: { g: EffectGroup }) {
  const out: ComponentChildren[] = [];
  let rest = g.sentence ?? '';
  for (const i of g.items) {
    const at = i.opens ? rest.indexOf(i.label) : -1;
    if (at < 0) continue;
    out.push(rest.slice(0, at), <OpensName key={i.opens!.id} i={i} />);
    rest = rest.slice(at + i.label.length);
  }
  return (
    <>
      {out}
      {rest}
    </>
  );
}

/** A signed display number: "+50", "−0.4" (the cards' minus sign). */
function signed(x: number, digits: number): string {
  const s = num(Math.abs(x), digits);
  return `${x < 0 ? '−' : '+'}${s}`;
}

/** An item's number as it reads: "+50%", "−0.4", "7", or nothing for a name. `pctDigits`
 * caps a percent's places (Stats' Active modifiers: one, Matt Dec 14). */
function itemNumber(i: EffectItem, pctDigits = 6): string {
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

/** An item in words: "+50% Circuit Boards", "Buy Energy". */
function itemText(i: EffectItem, pctDigits = 6): string {
  const n = itemNumber(i, pctDigits);
  return [n, i.label].filter(Boolean).join(' ');
}

/** A source's own change as a percent, at most `digits` places ("+25%", "−4.5%"). */
function sourcePct(x: string, digits: number): string {
  return `${signed(Number(x) * 100, digits)}%`;
}

/** The same sources (an output group's items share their key's). */
const sameSources = (a: EffectItem | undefined, b: EffectItem) => JSON.stringify(a?.sources ?? []) === JSON.stringify(b.sources ?? []);

/** The math of a sentence's modified figures, for its hover; none with none. */
function sentenceMath(g: EffectGroup): string | undefined {
  const lines = g.items.flatMap((i) => (i.math ? [mathText(i.math, (x: Fx) => num(x, i.digits))] : [])).filter(Boolean);
  return lines.length > 0 ? lines.join('\n') : undefined;
}

/** A group in words, one line: "Fabricator upgrade: +50% Circuit Boards" (hovers, tests). */
export function groupText(g: EffectGroup): string {
  const when = g.when ? ` (${g.when})` : '';
  return `${g.target ? `${g.target}${when}: ` : ''}${g.items.map((i) => itemText(i)).join(', ')}`;
}

/** Every group of a card, each its target line then its items in the cards' icon-and-number
 * style (a modified number with its ▲ and math on hover, as the building lines). */
export function EffectGroups({
  v,
  groups,
  sentences = false,
  bullets = false,
  pctDigits = 6,
}: {
  v: View;
  groups: EffectGroup[];
  sentences?: boolean;
  /** Each group a bullet, under a heading the caller draws (357: a project card's "When completed:"). */
  bullets?: boolean;
  /** At most this many places on a percent (Stats' Active modifiers: 1). */
  pctDigits?: number;
}) {
  if (groups.length === 0) return null;
  return (
    <div class={`effect-groups${bullets ? ' effect-bullets' : ''}`}>
      {groups.map((g) =>
        // 334: a project's card reads each group as the engine's sentence, led by its first icon.
        // 489: a figure in it that something changed (the Power Export Treaty's price) has its
        // math on the line's hover.
        sentences && g.sentence ? (
          // A merged group's sentences mixing a gain and a cost (AI Consciousness Act's
          // Introspect: boredom relieved, more Circuit Boards) take neither tone (341).
          <div
            class={`effect-group effect-sentence ${sentenceTone(g)}`}
            key={`${g.target}|${g.when ?? ''}`}
            data-effect-target={g.target}
            data-effect-sentence={g.sentence}
            {...tip(sentenceMath(g))}
          >
            {g.items.find((i) => i.icon)?.icon && <ResChip v={v} id={g.items.find((i) => i.icon)!.icon!} />} <Sentence g={g} />
            {sentenceMath(g) && (
              <>
                {' '}
                <ModMark />
              </>
            )}
          </div>
        ) : (
        <div class="effect-group" key={`${g.target}|${g.when ?? ''}`} data-effect-target={g.target}>
          {/* 495: no target, a production line as a building's ("+2 Science/day"). */}
          {g.target && (
            <div class="effect-target">
              {g.target}
              {g.when && <span class="effect-when"> ({g.when})</span>}:
            </div>
          )}
          {g.items.map((i, k) => {
            // At least two places: `digits` suits the result, and a −0.2 from a 0.25 base read "−0.3 base" (652).
            const how = i.math ? mathText(i.math, (x: Fx) => itemNumber({ ...i, digits: Math.max(i.digits, 2), value: x })) : undefined;
            const tone = i.form === 'name' ? 'name' : i.good ? 'pos' : 'neg';
            // One source sits on the item's own line; several, each with its share, come once,
            // under the last item sharing them (Matt, Dec 14; 535).
            const one = i.sources?.length === 1;
            const src = one || (i.sources && !sameSources(g.items[k + 1], i)) ? i.sources! : [];
            return (
              <Fragment key={k}>
                <div class={`flow effect-item ${tone}${how ? ' modified' : ''}`} {...tip(how ?? i.hover)} data-effect-item={itemText(i)}>
                  {i.icon && <ResChip v={v} id={i.icon} />} {i.opens ? <OpensName i={i} /> : itemText(i, pctDigits)}
                  {how && <ModMark />}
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
