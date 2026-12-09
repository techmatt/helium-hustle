// The Commands panel: one card a command (a per-target verb folded into one), each added
// to the program in hand. Shows what the view has.

import { useState } from 'preact/hooks';
import type { CommandView, View } from '../engine';
import { boredomText, commandTip, slotLetter } from '../format';
import { justMoved, seen, type Store } from '../store';
import { AxisMark, FlowLines, PanelLine, ResChip, freshClass, mathText } from './common';
import { editProgram } from './programStore';
import { tip } from './helpText';

export function Commands({ s, program }: { s: Store; program: number }) {
  const v = s.view;
  const add = (id: string) => editProgram(program, (now) => [...now, { op: 'command', command: id, count: 1 }]);
  // Per-target commands fold into one card per verb, its target picked from a dropdown.
  const [picked, setPicked] = useState<Record<string, string>>({});
  const shown = v.commands.filter((c) => c.visible);
  const cards = shown.filter((c, i) => !c.verb || shown.findIndex((x) => x.verb === c.verb) === i);
  return (
    <div class="panel" data-panel="commands">
      <h2>Commands</h2>
      <p class="muted">
        <PanelLine id="commands.intro" vars={{ program: slotLetter(program) }} />
      </p>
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
                    {...tip(commandTip(c, v) || undefined)}
                    // A double-click's second click on a modal's last button that lands
                    // here is not an add (as a card's buy, #31).
                    onClick={(e) => (e.detail > 0 && justMoved() ? undefined : add(c.id))}
                  >
                    {c.unlocked ? 'Add to Program' : 'Locked'}
                  </button>
                </div>
              </div>
            );
          })}
      </div>
    </div>
  );
}

/** Dream's relief as its math for the hover (289): every upgrade in, each source named (the
 * Gardens, the Humanist rank, research and talents); none for another command or unmodified. */
function dreamHow(c: CommandView): string | undefined {
  return c.boredom_math ? mathText(c.boredom_math, (x) => boredomText(x)) : undefined;
}

/** A command card's description and flows (the Commands panel's, the text editor's hover). */
export function CommandBody({ v, c }: { v: View; c: CommandView }) {
  return (
    <>
      <p class="desc">{c.description}</p>
      <div class="effects">
        <FlowLines v={v} amounts={c.costs} sign={-1} suffix="" />
        <FlowLines v={v} amounts={c.produces} sign={1} suffix="" />
        {/* Signed: a reducer (Dream, Theorize) reads "−2 Boredom", good news, with the icon of
            the axis that scales it. */}
        {boredomText(c.boredom) && (
          <div
            class={`flow ${Number(c.boredom) > 0 ? 'neg' : 'pos'}${dreamHow(c) ? ' modified' : ''}`}
            data-testid="command-boredom"
            {...tip(dreamHow(c))}
          >
            <ResChip v={v} id="boredom" /> {boredomText(c.boredom)} Boredom
            {dreamHow(c) && (
              <span class="mod-mark" aria-label="modified">
                ▲
              </span>
            )}
            {c.ideology && (
              <>
                {' '}
                <AxisMark v={v} axis={c.ideology} />
              </>
            )}
          </div>
        )}
      </div>
    </>
  );
}
