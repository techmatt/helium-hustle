// A program's lines as live blocks: the right column's list (Right.tsx) and the Programs
// view's Blocks mode (Programs.tsx, with a run gutter, a selected row and a repeat-count
// field). Each row's editors are ProgramLogic.tsx's; every edit goes to the engine at once.

import { useState } from 'preact/hooks';
import type { Above, Entry } from '../engine';
import { daysPerWake } from '../clock';
import { capitalize, num, thisTabText } from '../format';
import { breakLine, type Store } from '../store';
import { ShortNote, capText, shortText, PanelLine } from './common';
import { RunGutter, freeTitle } from './Gutter';
import { LogicBody, ProgramLine, VariableLine } from './ProgramLogic';
import { lineText } from './programWords';
import { canIndent, chainLine, depthOf, moveLines, removeLine, rowOf, setIndent } from './programEdit';
import { editProgram } from './programStore';
import { tip, buttonTip, cardLockedLine, lineThing, thingHelp } from './helpText';
import { Grip, keptNote, passSentence } from './lineResult';
import { panelText } from '../panelText';

/** Lines that never fail, so in the right column their status slot keeps no width of its own
 * (style.css, `.can-fail`): the checked blocks and a note. A free line (`freeTitle`) never fails either. */
const NEVER_FAIL = new Set(['if', 'else_if', 'while', 'note']);

/** The Blocks mode's extras over the right column's list: a selected row (the instruction
 * panel adds below it), the run gutter and a number field for repeat counts. */
interface BlockMode {
  selected: number;
  /** A row was clicked (else `selected` is the last): a drag moves it along (493). */
  picked: boolean;
  select: (i: number) => void;
}

/** A program's lines as blocks, live: the right column's list, and the Programs view's
 * Blocks mode (with `blocks`). Edits go to the engine at once. */
export function ProgramLines({ s, program, blocks }: { s: Store; program: number; blocks?: BlockMode }) {
  const v = s.view;
  const p = v.programs[program];
  const [drag, setDrag] = useState<number | null>(null);
  if (!p) return null;
  const entries = p.entries;
  // Above 10x one redraw covers several days: the pointer and "ran today" of the last
  // of them would hop around the queue (even backward), so each line instead shows what
  // it did over those days, with no pointer.
  const span = daysPerWake(s.speed) > 1;
  const spanOutcomes = s.lines?.lines[program];
  // 416: paused on a break of this tab (a `breakpoint` line, a failed or held back `load`): it is framed as the
  // current line.
  const brk = breakLine(s, program);
  const move = (from: number, to: number) => {
    if (from === to) return;
    follow(blocks?.picked ? blocks.selected : -1, (now) => moveLines(now, from, to));
  };
  // 493: an edit that moves lines, the selection following line `i` (Blocks; none: -1).
  const follow = (i: number, edit: (now: Entry[]) => Entry[]) => {
    let row = i;
    editProgram(program, (now) => {
      const next = edit(now);
      row = rowOf(next, i);
      return next;
    });
    if (i >= 0) blocks?.select(row);
  };
  // The click stops here: the row's own would select the row number the line left.
  const indentLine = (ev: Event, i: number, indent: boolean) => {
    ev.stopPropagation();
    follow(i, (now) => setIndent(now, i, indent));
  };
  // 492: the line's blank lines stay above it, whatever it becomes.
  const setLine = (i: number, e: Entry) => editProgram(program, (now) => now.map((x, j) => (j === i ? { ...e, gap: x.gap } : x)));
  const remove = (i: number) => editProgram(program, (now) => removeLine(now, i));
  const bump = (i: number, by: number) =>
    editProgram(program, (now) => now.map((x, j) => (j === i && x.op === 'command' ? { ...x, count: Math.max(1, x.count + by) } : x)));
  const setCount = (i: number, n: number) =>
    editProgram(program, (now) => now.map((x, j) => (j === i && x.op === 'command' ? { ...x, count: Math.max(1, n) } : x)));
  // 393: no target (a pad line on every pad) drops the field.
  const setTarget = (i: number, target: string) =>
    editProgram(program, (now) =>
      now.map((x, j) => {
        if (j !== i || x.op !== 'command') return x;
        const { target: _old, ...rest } = x;
        return target ? { ...rest, target } : rest;
      }),
    );
  // 431: a Fund line's `up to rank K` (none: the key dropped).
  const setRank = (i: number, rank: number | null) =>
    editProgram(program, (now) =>
      now.map((x, j) => {
        if (j !== i || x.op !== 'command') return x;
        const { up_to_rank: _old, ...rest } = x;
        return rank === null ? rest : { ...rest, up_to_rank: rank };
      }),
    );
  // 561: a Load Pads line's `above` (none: the key dropped).
  const setAbove = (i: number, above: Above | null) =>
    editProgram(program, (now) =>
      now.map((x, j) => {
        if (j !== i || x.op !== 'command') return x;
        const { above: _old, ...rest } = x;
        return above === null ? rest : { ...rest, above };
      }),
    );
  // 393: another command of the line's family (Fund, Overclock), its count kept.
  const setCommand = (i: number, command: string) =>
    editProgram(program, (now) => now.map((x, j) => (j === i && x.op === 'command' ? { ...x, command } : x)));
  return (
      <ol class={`lines ${blocks ? 'block-lines' : 'side-lines'}`} data-testid={blocks ? 'block-lines' : undefined}>
        {entries.map((e, i) => {
          const outcome = span ? (spanOutcomes?.[i] ?? null) : p.outcomes[i];
          // No processor running the program: no line runs next, so none is framed.
          const current = brk ? i === brk.line : !span && p.running > 0 && i === p.entry;
          // Valid but not unlocked this run: kept, dimmed, skipped by the engine.
          const locked = p.locked?.[i] ?? null;
          const cardLocked = cardLockedLine(e, locked, p.requires?.[i] ?? null);
          const sel = blocks?.selected === i;
          const depth = depthOf(e);
          const rowClass = `line ${outcome ? `out-${outcome}` : ''} ${current ? 'current' : ''} ${depth > 0 ? 'indented' : ''} ${locked ? 'is-locked' : ''}${sel ? ' selected' : ''}`;
          const gutter = blocks && <RunGutter s={s} program={program} j={i} />;
          const dragProps = {
            draggable: true,
            onDragStart: (ev: DragEvent) => {
              // Only the row itself: text dragged out of a field in it moves no line.
              if (ev.target !== ev.currentTarget) return;
              setDrag(i);
              ev.dataTransfer?.setData('text/plain', String(i));
            },
            // A drag let go off the list (or canceled) is over: a later drop of anything
            // else on a line must not move the line it started from.
            onDragEnd: () => setDrag(null),
            onDragOver: (ev: DragEvent) => ev.preventDefault(),
            onDrop: (ev: DragEvent) => {
              ev.preventDefault();
              if (drag !== null) move(drag, i);
              setDrag(null);
            },
            // Blocks mode: a click picks the row the instruction panel adds below.
            onClick: blocks ? () => blocks.select(i) : undefined,
            'data-selected': sel ? 'true' : undefined,
            // 311: set in a level a block (style.css `.line.indented`).
            'data-depth': depth > 0 ? depth : undefined,
            style: depth > 1 ? `--depth: ${depth}` : undefined,
          };
          // 468: its last result this pass and why, as its ⠿ handle says, at every speed. A
          // shortage of the last day the result doesn't hold (after a reload) is added.
          const lastDay = outcome === 'failed' && !p.results?.[i] && !p.kept?.[i] ? (p.shorts[i] ?? null) : null;
          const short = lastDay ? panelText('line.last_day', { why: shortText(v, lastDay, true), cap: lastDay.cap != null ? `. ${capText(v, lastDay.resource, lastDay.cap)}` : '' }) : '';
          const ranText = `${passSentence(v, p, i)}${short}`;
          // 543: the row's slot keeps the trouble of the line's last run until it runs again, a
          // partial's (amber) only where it is a shortage; softer once it is from an earlier day.
          const trouble = locked === null ? keptNote(v, p, i, outcome) : null;
          const why = trouble && trouble.kind !== 'skipped' ? trouble.result.short : null;
          // 487: a failure that is no shortage says why on its row (`promote GOOD` while GOOD is
          // energy).
          const failedWhy = trouble?.kind === 'failed' && !why ? (trouble.result.why ?? null) : null;
          const whyTone = `${trouble?.kind === 'partial' ? 'partial' : 'why'}${trouble?.fresh ? '' : ' old-note'}`;
          // In or out of the block above (a drag onto a body line does the same; 311: blocks
          // nest, so a line may go one deeper or one out). An `else` stays at its `if`'s depth
          // (438: an `else if` too).
          const deeper = canIndent(entries, i);
          const indent = !chainLine(e) && (depth > 0 || deeper) && (
            <>
              {depth > 0 && (
                <button
                  type="button"
                  class="tiny"
                  data-testid="line-outdent"
                  {...buttonTip(panelText('programs.move_out'))}
                  onClick={(ev) => indentLine(ev, i, false)}
                >
                  ⇤
                </button>
              )}
              {deeper && (
                <button
                  type="button"
                  class="tiny"
                  data-testid="line-indent"
                  {...buttonTip(panelText('programs.move_in'))}
                  onClick={(ev) => indentLine(ev, i, true)}
                >
                  ⇥
                </button>
              )}
            </>
          );
          // 328: a line naming a program variable is shown read-only, as the Text mode writes
          // it; but an `if` or `while` is edited as any (340: its reading, number and `%` take
          // a variable).
          const varText = e.op === 'if' || e.op === 'else_if' || e.op === 'while' ? null : (p.texts?.[i] ?? null);
          if (e.op !== 'command' || varText !== null) {
            // 340: a need over its resource's storage cap (waiting never meets it): amber.
            const over = why?.cap ?? null;
            // A note, an unparsed line (from the text editor) or an else never runs: no outcome.
            const kept = e.op === 'note' ? 'note-line' : e.op === 'unparsed' ? 'unparsed-line' : e.op === 'else' ? 'else-line' : '';
            const error = e.op === 'unparsed' ? (p.errors?.[i] ?? null) : null;
            // 463: a free line (`freeTitle`) has no outcome either: what it does.
            const free = freeTitle(e);
            // 399: a build's or land's "have N" slot is cut at 1280 ("have …"): the hover says it too.
            const have =
              e.op === 'build' ? `. Have ${v.buildings.find((b) => b.id === e.building)?.owned ?? 0}` : e.op === 'buy_land' ? `. Have ${num(v.land_owned)}` : '';
            // 466: what the engine warns of on a line that still runs (a locked one says that).
            const warning = locked === null ? (p.warnings?.[i] ?? null) : null;
            const tail = error
              ? panelText('line.invalid_why', { why: error })
              : locked
                ? `: ${locked}`
                : kept
                  ? ''
                  : free
                    ? free.slice(free.indexOf(':'))
                    : `. ${ranText}${warning !== null ? `. ${warning.replace(/\.$/, '')}` : ''}${have}.`;
            // 401: a Build, Research or Fund row's hover is the card of what it names (its
            // panel's, read-only; 424: a Focus row's tracks' cards, a Pick row's part's, while
            // the view has Earth Tech), the status above it and "Locked: requires X" below; the
            // line's text and status stay in `data-tip` for the scripts (the card wins).
            // 442: what `this` means on this line, said on its hover.
            const thisText = thisTabText(e, program);
            // 493: a red line's text without its indent and closing colon, before the reason's.
            const typed = varText ?? lineText(v, e);
            const said = error !== null ? typed.trim().replace(/:$/, '') : typed;
            const thing = varText === null && error === null ? lineThing(e, !!v.earth_tech) : null;
            const card = thing && thingHelp(thing.kind, thing.id, locked ? null : capitalize(tail.slice(2)), cardLocked);
            return (
              <li
                key={`${i}-${e.op}`}
                class={`${rowClass} logic ${kept}${NEVER_FAIL.has(e.op) || free !== null ? '' : ' can-fail'}${over !== null ? ' over-cap' : ''}${p.targets_met?.[i] ? ' target-met' : ''}`}
                data-target-met={p.targets_met?.[i] ? '' : undefined}
                data-line={i}
                data-op={e.op}
                data-load-break={brk?.line === i ? '' : undefined}
                {...dragProps}
                {...tip(`${said}${tail}${thisText ? `${tail.endsWith('.') ? '' : '.'} ${thisText}` : ''}`)}
                {...card}
              >
                {gutter}
                <Grip v={v} e={e} r={p.results?.[i]} />
                {/* 334 (P1; 340: the right column too): a row never changes height for its
                    status: the reason is a compact slot on the row's line (a build's "have N"
                    slot), tinted, the full message in its hover. */}
                <span class="line-main">
                  {varText !== null ? <VariableLine v={v} at={{ program, line: i }} text={varText} locked={cardLocked} /> : <LogicBody at={{ program, line: i }} v={v} e={e} now={p.conditions[i] ?? null} set={(x) => setLine(i, x)} />}
                  <span
                    class={`line-status${brk?.line === i && brk.reason || error !== null ? ' why' : locked !== null ? ' locked' : over !== null ? ` over-cap${trouble?.fresh ? '' : ' old-note'}` : why || failedWhy !== null ? ` ${whyTone}` : warning !== null ? ' warns' : ''}`}
                    data-line-why={(brk?.line === i && brk.reason) || error !== null || locked !== null || why || failedWhy !== null || warning !== null ? '' : undefined}
                  >
                    {brk?.line === i && brk.reason ? (
                      <span class={`load-break-why${brk.held ? ' held' : ''}`} data-testid="load-break-why" {...tip(`Load ${brk.held ? 'skipped' : 'failed'}: ${brk.reason}`)}>
                        {brk.reason}
                      </span>
                    ) : error !== null ? (
                      panelText('line.invalid')
                    ) : locked !== null ? (
                      'locked'
                    ) : why ? (
                      <ShortNote v={v} s={why} compact cap={over} />
                    ) : failedWhy !== null ? (
                      failedWhy
                    ) : warning !== null ? (
                      <span data-line-warning {...tip(warning)}><PanelLine id="line.done_after_first" /></span>
                    ) : e.op === 'build' ? (
                      <span class="muted" data-owned>
                        have {v.buildings.find((b) => b.id === e.building)?.owned ?? 0}
                      </span>
                    ) : e.op === 'buy_land' ? (
                      <span class="muted" data-owned>
                        have {num(v.land_owned)}
                      </span>
                    ) : null}
                  </span>
                </span>
                <span class="line-buttons">
                  {indent}
                  <button type="button" class="tiny" {...buttonTip('Remove')} onClick={() => remove(i)}>
                    ×
                  </button>
                </span>
              </li>
            );
          }
          return (
            <ProgramLine
              key={`${i}-${e.command}`}
              v={v}
              program={program}
              e={e}
              i={i}
              outcome={outcome}
              current={current}
              step={p.step}
              kept={trouble}
              result={p.results?.[i] ?? null}
              locked={locked}
              cardLocked={cardLocked}
              ranText={ranText}
              rowClass={rowClass}
              drag={dragProps}
              indent={indent}
              gutter={gutter}
              setCount={blocks ? (n) => setCount(i, n) : undefined}
              setTarget={blocks ? (t) => setTarget(i, t) : undefined}
              setCommand={blocks ? (c) => setCommand(i, c) : undefined}
              setRank={blocks ? (k) => setRank(i, k) : undefined}
              setAbove={blocks ? (a) => setAbove(i, a) : undefined}
              targetMet={!!p.targets_met?.[i]}
              bump={(by) => bump(i, by)}
              remove={() => remove(i)}
            />
          );
        })}
      </ol>
  );
}
