// The engine's sentences as text (512, 581; hh-core `said::Said`): each names a
// content/panels.json row and what fills it. Every word and value is the engine's; this only
// writes the numbers as the panels do. Pure, for Node.

import type { Fill, Said } from './engine';
import { held, num, numBelow, perDay, signed } from './format.ts';
import { panelText, type TextVars } from './panelText.ts';
import { demandPercent } from './ui/speculatorText.ts';

/** A filled placeholder, written as the panels write that kind of number. */
export function fillWords(f: Fill): string {
  if ('text' in f) return f.text;
  if ('stock' in f) return held(f.stock);
  if ('stock_percent' in f) return `${held(f.stock_percent)}%`;
  if ('amount' in f) return signed(f.amount, 2);
  if ('percent' in f) return `${num(f.percent, 1)}%`;
  if ('demand' in f) return demandPercent(f.demand);
  if ('rate' in f) return perDay(f.rate);
  if ('cost' in f) return num(f.cost);
  // What there was never reads as what was needed.
  if ('had' in f) return numBelow(f.had.had, f.had.need);
  // Nor a number a condition compared as what it was held against, when it wasn't.
  if ('against' in f) return apart(f.against.value, f.against.against);
  if ('resource' in f) return f.resource.name;
  return saidText([f.said]);
}

/** `value`'s words, but where they would be `against`'s and the two differ, all its places. */
function apart(value: Fill, against: Fill): string {
  const words = fillWords(value);
  const [n, m] = [value, against].map((f) => ('text' in f ? NaN : Number(Object.values(f)[0])));
  if (words !== fillWords(against) || Number.isNaN(n) || n === m) return words;
  const whole = Math.abs(n).toLocaleString('en-US', { maximumFractionDigits: 6 });
  return `${n < 0 ? '−' : ''}${whole}${words.endsWith('%') ? '%' : ''}`;
}

/** The engine's sentences, one a line, or with `between` between them. */
export function saidText(said: Said[], between = '\n'): string {
  return said
    .map((s) => {
      const vars: TextVars = {};
      for (const [k, f] of Object.entries(s.vars)) vars[k] = fillWords(f);
      // The engine names the row; its tests hold the rows it names to the content.
      return panelText(s.row, vars);
    })
    .join(between);
}
