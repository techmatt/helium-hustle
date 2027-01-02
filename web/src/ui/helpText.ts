// The help cards' written text (302): `content/panels.json`'s `resource_help.<id>` and
// `term_help.<id>` rows (349: the nav tiles have no card), and the attributes that give an element its card.
// Kept apart from common.tsx so icons.tsx can read it without an import cycle.

import { engine, type LineFix, type Opened, type VariableLife, type View } from '../engine';
import { panelText, type PanelTextRow } from '../panelText';
import { isVariable } from './programEdit';
import { multiValues } from './multiTarget';

let rows: Map<string, string> | null = null;

/** A help row's text, or undefined when content has none (a later act's resource). */
export function helpText(id: string): string | undefined {
  rows ??= new Map(engine.panelTexts().map((r: PanelTextRow) => [r.id, r.text]));
  return rows.get(id);
}

/** Every attribute below is read by `HelpLayer` (HelpCard.tsx), which draws the card. */
type HelpAttrs = { 'data-help'?: string; 'data-tip'?: string; 'data-help-count'?: string; 'data-help-note'?: string; 'data-help-locked'?: string };

/** A command's card (344, Matt: as the Commands panel's card): its name, `note` (a line's
 * status) above its description and costs and gains with their icons, each run's and, for a
 * repeat count over 1, the totals of `count` days on one processor; `locked` (401: a program line's "requires
 * X", the view's `locked`) a last line "Locked: …". Every hover naming a command uses it. */
export function commandHelp(id: string, count = 1, note?: string | null, locked?: string | null): HelpAttrs {
  return {
    'data-help': `cmd:${id}`,
    'data-help-count': String(count),
    ...(note ? { 'data-help-note': note } : {}),
    ...(locked ? { 'data-help-locked': locked } : {}),
  };
}

/** The kinds of program row with a card: a building, research item or project (401: its
 * panel's card); a Focus line's tracks (`id` their ids, a comma between) and a Pick line's part
 * (424: the text cards of earthTechCards.tsx). */
export type ThingKind = 'building' | 'research' | 'project' | 'track' | 'part' | 'chorus';

/** (401) A program row's card for the building, research item or project it names: `note`
 * (the line's status, as a command line's card has it), that panel's own card, read-only,
 * then "Locked: …" from `locked` (the view's line reason). 424: a Focus line's tracks' cards
 * (all it names) and a Pick line's part's (664: or Chorus Tech pick's) card, framed the same way. */
export function thingHelp(kind: ThingKind, id: string, note?: string | null, locked?: string | null): HelpAttrs {
  return {
    'data-help': `${kind}:${id}`,
    ...(note ? { 'data-help-note': note } : {}),
    ...(locked ? { 'data-help-locked': locked } : {}),
  };
}

/** (482) The card of a thing another card opens: that thing's own, as its panel draws it. */
export function openedHelp(o: Opened): HelpAttrs {
  return o.kind === 'command' ? commandHelp(o.id) : thingHelp(o.kind, o.id);
}

/** (401) A locked line's hover card line (after "Locked: "): what the thing it names waits on
 * (the view's `requires`), then the line's own reason (`locked`) when its kind is locked too
 * ("requires Basic Blueprints; program logic opens at …"); null when the line isn't locked. */
function lockedLine(locked: string | null, requires: string | null): string | null {
  if (locked === null) return null;
  return requires && requires !== locked ? `${requires}; ${locked}` : locked;
}

/** (437) A row's hover card's Locked line: `lockedLine`, and for a `fund` line, which its
 * project never locks (405: it runs and waits), still what that project waits on ("requires
 * Humanist rank 2; yours is 0 (opened at rank 5 this timeline)"). */
export function cardLockedLine(e: { op: string; verb?: string }, locked: string | null, requires: string | null): string | null {
  const line = lockedLine(locked, requires);
  if (line !== null) return line;
  return e.op === 'act' && e.verb === 'fund' && requires?.startsWith('requires ') ? requires : null;
}

/** (401) The building, research item or project a program line names, if it is a Build,
 * Run (512), Research or Fund line (a `research cheapest` line names none); 424: a Focus line's tracks
 * (its whole target) and a Pick line's part, only while the view has Earth Tech to draw them
 * from (`earthTech`; with none the line names nothing, so it keeps its plain hover). */
export function lineThing(e: { op: string; building?: string; verb?: string; target?: string | null }, earthTech: boolean, picks: string[] = []): { kind: ThingKind; id: string } | null {
  if (e.op === 'build' && e.building) return { kind: 'building', id: e.building };
  if (e.op === 'act' && e.verb === 'run' && e.target) return { kind: 'building', id: e.target };
  if (e.op === 'act' && e.verb === 'research' && e.target && e.target !== 'cheapest') return { kind: 'research', id: e.target };
  // 487: what a variable names is the engine's to say.
  if (e.op === 'act' && e.verb === 'fund' && isVariable(e.target)) return null;
  if (e.op === 'act' && e.verb === 'fund' && e.target) return { kind: 'project', id: e.target };
  if (earthTech && e.op === 'act' && e.verb === 'focus' && e.target) return { kind: 'track', id: e.target };
  // 664: a Chorus Tech pick's (`picks`, once it is open); the track a leap names follows a comma.
  const pick = e.op === 'act' && e.verb === 'pick' ? multiValues(e.target)[0] : undefined;
  if (pick && picks.includes(pick)) return { kind: 'chorus', id: pick };
  if (earthTech && e.op === 'act' && e.verb === 'pick' && e.target) return { kind: 'part', id: e.target };
  return null;
}

/** (665) Research or a project the player hasn't met has no card on the line that names it; the rest do. */
export function thingMet(v: View, { kind, id }: { kind: ThingKind; id: string }): boolean {
  if (kind === 'research') return [...v.research, ...v.kept_research].some((x) => x.id === id && x.met);
  if (kind === 'project') return v.projects.some((x) => x.id === id && x.met);
  return true;
}

/** A saved program's preview card (344): the library slot's name, then its lines. */
export function loadoutHelp(slot: number): HelpAttrs {
  return { 'data-help': `loadout:${slot}` };
}

/** (404) A Cortex branch's Axiom card: its name in the branch's color, held and free counts. */
export function axiomHelp(branch: string): HelpAttrs {
  return { 'data-help': `axiom:${branch}` };
}

/** (578) An open side quest's card: its name, goal and reward. */
export function questHelp(id: string): HelpAttrs {
  return { 'data-help': `quest:${id}` };
}

/** A resource's card, where content has text for it; otherwise nothing. */
export function resHelp(id: string): HelpAttrs {
  return helpText(`resource_help.${id}`) === undefined ? {} : { 'data-help': `res:${id}` };
}

/** A term's card (`term_help.<id>`: demand, strength_atlas, focus, alert, shipyard, intel, fleet, variables). */
export function termHelp(id: string): HelpAttrs {
  return { 'data-help': `term:${id}` };
}

/** A number or price hover (base, its modifiers, the result; a short status) in the same
 * card style: the text's lines, as the old `title` held them. Nothing for no text. */
export function tip(text: string | undefined | null | false): HelpAttrs {
  return text ? { 'data-tip': text } : {};
}

/** (615) How long the value of each kind of `var` line lasts, a line each: `lives`, the kinds there are (the
 * view's `variable_lives`). */
export function lifeLines(lives: VariableLife[]): string[] {
  return lives.map((life) => panelText(`variables.lasts_${life}`));
}

/** (615) The hover of a line's click-to-fix: what the click does, for a missing variable how long each
 * kind of `var` line lasts, then why the line is red or (616) what it is warned of (`why`). */
export function fixTip(fix: LineFix, why: string | null, lives: VariableLife[]): HelpAttrs {
  const line = fix.text.trim();
  if (fix.kind === 'line') return tip([panelText('editor.fix_line', { line }), why].filter(Boolean).join(' '));
  const box = [panelText('editor.fix_var_title'), panelText('editor.fix_var', { line }), ...lifeLines(lives), why];
  return tip(box.filter(Boolean).join('\n'));
}

/** A button's hover in the card, its text also the button's accessible name, as its `title`
 * was (a "−" or "×" button has no other). Nothing for no text: the button's own text names it. */
export function buttonTip(text: string | undefined | null | false): HelpAttrs & { 'aria-label'?: string } {
  return text ? { 'data-tip': text, 'aria-label': text } : {};
}
