// The Commands panel: one card a command (a per-target verb folded into one), each added
// to the program in hand, and Build's card once program instructions open (348). Shows what
// the view has.

import { useState } from 'preact/hooks';
import type { Amounts, CommandView, View } from '../engine';
import { boredomText, capitalize, num, slotLetter } from '../format';
import { justMoved, seen, type Store } from '../store';
import { AxisMark, FlowLines, ModMark, PanelHeader, PanelLine, ResChip, freshClass, mathText, navShown } from './common';
import { fundFormula } from './Ideologies';
import { editProgram } from './programStore';
import { grayed } from './ProgramLogic';
import { commandHelp, tip } from './helpText';
import { panelText } from '../panelText';

export function Commands({ s, program }: { s: Store; program: number }) {
  const v = s.view;
  // 351: a parameterized command's row (Buy, Promote) adds a line naming its group and target.
  const add = (c: CommandView) =>
    editProgram(program, (now) => [
      ...now,
      c.group && c.target_id ? { op: 'command', command: c.group, target: c.target_id, count: 1 } : { op: 'command', command: c.id, count: 1 },
    ]);
  // Per-target commands fold into one card per verb, its target picked from a dropdown.
  const [picked, setPicked] = useState<Record<string, string>>({});
  const shown = v.commands.filter((c) => c.visible);
  const cards = shown.filter((c, i) => !c.verb || shown.findIndex((x) => x.verb === c.verb) === i);
  return (
    <div class="panel" data-panel="commands">
      <PanelHeader title="Commands" help="commands.intro" vars={{ program: slotLetter(program) }} />
      {/* 348 (Matt): Commands is the beginner page; Programs adds the rest. Shown only once
          both the instructions and the Programs view are open (nothing upcoming telegraphed,
          never pointing at a closed view). */}
      {v.program_logic && navShown(v, 'programs') && (
        <p class="muted hint" data-testid="commands-logic-hint">
          <PanelLine id={v.if_open ? 'commands.logic_hint' : 'commands.logic_hint_early'} />
        </p>
      )}
      <div class="cards">
        {cards
          .map((first) => {
            const group = first.verb ? shown.filter((x) => x.verb === first.verb) : [first];
            const c = group.find((x) => x.id === picked[first.verb ?? '']) ?? first;
            // The card is new while any of its commands is; hovering it sees them all.
            const keys = group.map((x) => `command:${x.id}`);
            const fresh = keys.map((k) => freshClass(s.fresh, k)).find((f) => f !== '') ?? '';
            return (
              <div key={first.verb ?? c.id} class={`card command${fresh}`} data-id={c.id} onMouseEnter={() => keys.forEach((k) => seen(k))}>
                <div class="card-head">
                  {first.verb && group.length > 1 ? (
                    <h3>
                      {first.verb}{' '}
                      <select
                        aria-label={`${first.verb} target`}
                        data-testid={`target-${first.verb}`}
                        value={c.id}
                        onChange={(ev) => {
                          const id = ev.currentTarget.value;
                          setPicked((p) => ({ ...p, [first.verb ?? '']: id }));
                        }}
                      >
                        {group.map((x) => (
                          <option key={x.id} value={x.id}>
                            {x.target ?? x.name}
                          </option>
                        ))}
                      </select>
                    </h3>
                  ) : (
                    <h3>{c.name}</h3>
                  )}
                </div>
                <CommandBody v={v} c={c} />
                <div class="card-actions">
                  <button
                    type="button"
                    data-testid={`add-${c.id}`}
                    disabled={!c.unlocked}
                    {...commandHelp(c.id)}
                    // A double-click's second click on a modal's last button that lands
                    // here is not an add (as a card's buy, #31).
                    onClick={(e) => (e.detail > 0 && justMoved() ? undefined : add(c))}
                  >
                    {c.unlocked ? panelText('commands.add_group') : 'Locked'}
                  </button>
                </div>
              </div>
            );
          })}
        <BuildCard v={v} program={program} />
      </div>
    </div>
  );
}

/** 348 (Matt): Build as a Commands card, once program instructions open: a building
 * dropdown, adding a `build` line (no count to stop at; the line sets one). Buy Land stays
 * in the Programs view only (it spends every credit). */
function BuildCard({ v, program }: { v: View; program: number }) {
  const [picked, setPicked] = useState<string | null>(null);
  if (!v.program_logic) return null;
  // 376: every building unlocked this career, grayed while locked this run.
  const options = v.buildings.filter((b) => b.known);
  const building = options.find((b) => b.id === picked)?.id ?? options.find((b) => b.unlocked)?.id ?? options[0]?.id;
  return (
    <div class="card command" data-id="build" data-testid="command-build">
      <div class="card-head">
        <h3>
          Build{' '}
          <select aria-label={panelText('commands.build_target')} data-testid="target-build" value={building} onChange={(ev) => setPicked(ev.currentTarget.value)}>
            {options.map((b) => (
              <option key={b.id} value={b.id} {...grayed(!b.unlocked)}>
                {b.name}
              </option>
            ))}
          </select>
        </h3>
      </div>
      <p class="desc">
        <PanelLine id="commands.build" />
      </p>
      <div class="card-actions">
        <button
          type="button"
          data-testid="add-build"
          disabled={!building}
          {...tip(panelText('commands.add_build', { program: slotLetter(program) }))}
          onClick={(e) =>
            e.detail > 0 && justMoved() ? undefined : building && editProgram(program, (now) => [...now, { op: 'build', building, up_to: null }])
          }
        ><PanelLine id="commands.add" /></button>
      </div>
    </div>
  );
}

/** A boredom tool's relief as its math for the hover (289; Theorize's 499): every upgrade in, each
 * source named (Dream's Gardens and rank, research and talents); none for another command
 * or unmodified. */
function reliefHow(c: CommandView): string | undefined {
  return c.boredom_math ? mathText(c.boredom_math, (x) => boredomText(x)) : undefined;
}

/** What makes the figures in a Fund's or a Promote's description (489), for its hover: the
 * score gained and what each other faction loses, or the points of demand; none unmodified. */
function describedHow(v: View, c: CommandView): string | undefined {
  if (c.promote_math) return mathText(c.promote_math, (x) => `${num(x, 2)} points`);
  const own = c.rank_target ? v.ideology_funding.find((f) => c.id === `fund_${f.axis}`) : undefined;
  if (!own) return undefined;
  const line = (axis: string, formula: string | null) => (formula ? [`${capitalize(axis)}: ${formula}`] : []);
  const lines = [
    ...line(own.axis, fundFormula(own.gain_base, own.gain_factors, own.gain)),
    ...v.ideology_funding.filter((f) => f !== own).flatMap((f) => line(f.axis, fundFormula(f.loss_base, f.loss_factors, f.loss))),
  ];
  return lines.length > 0 ? lines.join('\n') : undefined;
}

/** A command card's description and flows (the Commands panel's, the instruction list's). */
export function CommandBody({ v, c }: { v: View; c: CommandView }) {
  const how = describedHow(v, c);
  return (
    <>
      <p class={`desc${how ? ' modified' : ''}`} {...tip(how)}>
        {c.description}
        {how && (
          <>
            {' '}
            <ModMark />
          </>
        )}
      </p>
      <CommandFlows v={v} c={c} />
    </>
  );
}

/** Amounts times `n`, for a repeat count's days on one processor: display only (the view's figures). */
function times(a: Amounts, n: number): Amounts {
  return n === 1 ? a : Object.fromEntries(Object.entries(a).map(([k, x]) => [k, String(Number(x) * n)]));
}

/** One run's (or `n` runs') costs and gains: a resource's icon, red for a cost, green for a
 * gain, then the boredom line. */
function FlowBlock({ v, c, n }: { v: View; c: CommandView; n: number }) {
  const boredom = Number(c.boredom) * n;
  const how = n === 1 ? reliefHow(c) : undefined;
  // 489: credits as they are really paid, with every bonus on them.
  const made = c.pays ? { ...c.produces, credits: c.pays.value } : c.produces;
  // 513: Buy Energy's own two figures.
  const math = n === 1 ? { ...c.flow_math, ...(c.pays && { credits: c.pays }), ...(c.science_math && { science: c.science_math }) } : undefined;
  // The figure its axis's rank scales as a boredom tool: Dream's relief, Theorize's Science (522).
  const mark = c.ideology && c.tool_scales ? { res: c.tool_scales, axis: c.ideology } : undefined;
  return (
    <>
      <FlowLines v={v} amounts={times(c.costs, n)} sign={-1} suffix="" math={n === 1 ? c.flow_math : undefined} />
      <FlowLines v={v} amounts={times(made, n)} sign={1} suffix="" math={math} mark={mark} />
      {/* Signed: a reducer (Dream, Theorize) reads "−2 Boredom", good news, Dream's with
          the icon of the axis that scales it. */}
      {boredomText(boredom) && (
        <div class={`flow ${boredom > 0 ? 'neg' : 'pos'}${how ? ' modified' : ''}`} data-testid="command-boredom" {...tip(how)}>
          <ResChip v={v} id="boredom" /> {boredomText(boredom)} Boredom
          {how && <ModMark />}
          {mark?.res === 'boredom' && (
            <>
              {' '}
              <AxisMark v={v} axis={mark.axis} />
            </>
          )}
        </div>
      )}
    </>
  );
}

/** A command's flows (344: the one component for its card and every hover naming it): each
 * run's, and for a repeat `count` over 1 headed "Each run" then the totals of `count` days on
 * one processor (430: the count is days on the line, each day a run per processor). */
export function CommandFlows({ v, c, count = 1 }: { v: View; c: CommandView; count?: number }) {
  if (count <= 1)
    return (
      <div class="effects">
        <FlowBlock v={v} c={c} n={1} />
      </div>
    );
  return (
    <div class="effects">
      <div class="effects-head"><PanelLine id="commands.each_run" /></div>
      <FlowBlock v={v} c={c} n={1} />
      <div class="effects-head"><PanelLine id="commands.days_on_one" vars={{ days: count }} /></div>
      <FlowBlock v={v} c={c} n={count} />
    </div>
  );
}
