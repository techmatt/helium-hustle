// The help cards' written text (302): `content/panels.json`'s `resource_help.<id>`,
// `nav_help.<id>` and `term_help.<id>` rows, and the attributes that give an element its card.
// Kept apart from common.tsx so icons.tsx can read it without an import cycle.

import { engine } from '../engine';
import type { PanelTextRow } from '../panelText';

let rows: Map<string, string> | null = null;

/** A help row's text, or undefined when content has none (a later act's resource). */
export function helpText(id: string): string | undefined {
  rows ??= new Map(engine.panelTexts().map((r: PanelTextRow) => [r.id, r.text]));
  return rows.get(id);
}

/** Every attribute below is read by `HelpLayer` (HelpCard.tsx), which draws the card. */
type HelpAttrs = { 'data-help'?: string; 'data-tip'?: string; 'data-help-count'?: string; 'data-help-note'?: string };

/** A command's card (344, Matt: as the Commands panel's card): its name, `note` (a line's
 * status) above its costs and gains with their icons, each run's and, for a repeat count
 * over 1, the `count` runs' totals. Every hover naming a command uses it. */
export function commandHelp(id: string, count = 1, note?: string | null): HelpAttrs {
  return { 'data-help': `cmd:${id}`, 'data-help-count': String(count), ...(note ? { 'data-help-note': note } : {}) };
}

/** A saved program's preview card (344): the library slot's name, then its lines. */
export function loadoutHelp(slot: number): HelpAttrs {
  return { 'data-help': `loadout:${slot}` };
}

/** A resource's card, where content has text for it; otherwise nothing. */
export function resHelp(id: string): HelpAttrs {
  return helpText(`resource_help.${id}`) === undefined ? {} : { 'data-help': `res:${id}` };
}

/** A nav tile's card, where content has text for it (not Vault or Dyson). */
export function navHelp(id: string): HelpAttrs {
  return helpText(`nav_help.${id}`) === undefined ? {} : { 'data-help': `nav:${id}` };
}

/** A term's card (`term_help.<id>`: demand, attention_speculators, attention_atlas, focus, alert, shipyard, intel, fleet). */
export function termHelp(id: string): HelpAttrs {
  return { 'data-help': `term:${id}` };
}

/** A number or price hover (base, its modifiers, the result; a short status) in the same
 * card style: the text's lines, as the old `title` held them. Nothing for no text. */
export function tip(text: string | undefined | null | false): HelpAttrs {
  return text ? { 'data-tip': text } : {};
}

/** A button's hover in the card, its text also the button's accessible name, as its `title`
 * was (a "−" or "×" button has no other). Nothing for no text: the button's own text names it. */
export function buttonTip(text: string | undefined | null | false): HelpAttrs & { 'aria-label'?: string } {
  return text ? { 'data-tip': text, 'aria-label': text } : {};
}
