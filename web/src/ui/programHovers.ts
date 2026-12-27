// (512) What a program line's words say when pointed at: the engine's read of the line
// (`program_hovers`: which words, which card, which sentences) as the attributes the help card
// reads. Text asks for the line under the pointer and Blocks for its row's parts (`nowTip`), so
// both say the same thing. Every value is the engine's; this only writes numbers as the panels do.

import type { Fill, LineHover, Said } from '../engine';
import { held, num, perDay, signed } from '../format';
import { panelText, type TextVars } from '../panelText';
import { programLineHovers } from '../store';
import { commandHelp, loadoutHelp, resHelp, thingHelp, tip } from './helpText';
import { demandPercent } from './speculatorText';

/** A filled placeholder, written as the panels write that kind of number. */
export function fillWords(f: Fill): string {
  if ('text' in f) return f.text;
  if ('stock' in f) return held(f.stock);
  if ('stock_percent' in f) return `${held(f.stock_percent)}%`;
  if ('amount' in f) return signed(f.amount, 2);
  if ('percent' in f) return `${num(f.percent, 1)}%`;
  if ('demand' in f) return demandPercent(f.demand);
  return perDay(f.rate);
}

/** A hover's sentences, one a line. */
export function saidText(said: Said[]): string {
  return said
    .map((s) => {
      const vars: TextVars = {};
      for (const [k, f] of Object.entries(s.vars)) vars[k] = fillWords(f);
      // The engine names the row: a `now.` one (its test holds them to the content) or `this`'s.
      return panelText(s.row, vars);
    })
    .join('\n');
}

/** The help card's attributes for a hover: its card with the sentences as its status lines, or
 * the sentences alone. `locked`: the line's "Locked: ..." for its own thing's card.
 * `earthTech`: the view has Earth Tech to draw a track's or a part's card from. */
export function hoverHelp(h: LineHover, locked: string | null, earthTech: boolean): Record<string, string> {
  const said = saidText(h.said);
  const c = h.card;
  const why = h.main ? locked : null;
  let help: object = {};
  if (c?.kind === 'cmd') help = commandHelp(c.id, c.count, said, why);
  else if (c?.kind === 'loadout') help = loadoutHelp(Number(c.id));
  else if (c?.kind === 'res') help = { ...resHelp(c.id), ...(said ? { 'data-help-note': said } : {}) };
  else if (c && (earthTech || (c.kind !== 'track' && c.kind !== 'part'))) help = thingHelp(c.kind, c.id, said, why);
  return { ...tip('data-help' in help ? null : said), ...help } as Record<string, string>;
}

/** Blocks' part of a line, for its hover: read when the card is drawn, so a row costs nothing
 * until it is pointed at (HelpCard.tsx). `role`: the engine's name for the part. `head` goes
 * above what it says now, `tail` below, `otherwise` in its place when it says nothing. */
export function nowTip(at: LineAt | undefined, role: string, more: { head?: string; tail?: string; otherwise?: string } = {}): Record<string, string> {
  const plain = [more.head, more.tail ?? more.otherwise].filter(Boolean).join('\n');
  return {
    ...(tip(plain) as Record<string, string>),
    ...(at ? { 'data-now': `${at.program}:${at.line}:${role}` } : {}),
    ...(at && more.head ? { 'data-now-head': more.head } : {}),
    ...(at && more.tail ? { 'data-now-tail': more.tail } : {}),
  };
}

/** A program's line, as Blocks shows it. */
export interface LineAt {
  program: number;
  line: number;
}

/** What a `data-now` part says now (null: nothing). `variable=NAME`: that variable's; `@N`: the
 * hover starting at the line's character N; (516) `all_words`: what every word of the line says, and
 * `code_words`: every word in an inline load's braces, for a part typed as one box. */
export function nowHover(now: string): LineHover | null {
  const [program, line, role] = now.split(':');
  try {
    const [kind, name] = role.split('=');
    if (role === 'all_words' || role === 'code_words') {
      // An inline load's own tab comes last (its picker has it).
      const words = programLineHovers(Number(program), Number(line)).slice(0, role === 'code_words' ? -1 : undefined);
      const said = words.flatMap((h) => h.said).filter((s, i, all) => all.findIndex((x) => JSON.stringify(x) === JSON.stringify(s)) === i);
      return said.length > 0 ? { from: 0, to: 0, role: 'all', said } : null;
    }
    const named = (h: LineHover) => Object.values(h.said[0]?.vars ?? {}).some((f) => 'text' in f && f.text === name);
    const found = programLineHovers(Number(program), Number(line)).filter((h) => (role.startsWith('@') ? h.from === Number(role.slice(1)) : h.role === kind && (name === undefined || named(h))));
    // An inline load's own tab comes after any its braces name.
    return (kind === 'tab' ? found.at(-1) : found[0]) ?? null;
  } catch {
    return null;
  }
}
