// The buttons that add a program's lines that aren't commands (if, while, else, build, buy
// land, verbs), once they unlock: the right column's, under its program's lines. What each
// opens with is the view's.

import type { Condition, Entry, View } from '../engine';
import { tip } from './helpText';
import { newAct } from './ProgramLogic';

/** The buttons adding non-command lines, once they unlock (nothing before). */
export function AddLogic({ v, add, elseAt }: { v: View; add: (e: Entry) => void; elseAt: number | null }) {
  const canElse = elseAt !== null;
  if (!v.program_logic) return null;
  const first = v.readings[0]?.reading;
  const when: Condition | null = first ? { first: { reading: first, cmp: 'gt', value: '0' }, rest: null } : null;
  const building = v.buildings.find((b) => b.visible)?.id;
  return (
    <div class="add-logic" data-testid="logic-add">
      <span class="muted">Add:</span>
      <button
        type="button"
        class="tiny"
        disabled={!when || !v.if_open}
        {...tip(v.if_open ? 'The indented lines under it run only when it is true' : 'Opens with the Conditional Logic project')}
        onClick={() => when && add({ op: 'if', when })}
      >
        If
      </button>
      <button
        type="button"
        class="tiny"
        data-testid="add-while"
        disabled={!when || !v.if_open}
        {...tip(v.if_open ? 'Its indented lines run over and over while it is true, checked after each step' : 'Opens with the Conditional Logic project')}
        onClick={() => when && add({ op: 'while', when })}
      >
        While
      </button>
      <button
        type="button"
        class="tiny"
        data-testid="add-else"
        disabled={!v.if_open || !canElse}
        {...tip(
          !v.if_open
            ? 'Opens with If'
            : canElse
              ? 'Its indented lines run when the if before it is false'
              : 'Follows an if (or its body) at the end of the program, one per if'
        )}
        onClick={() => elseAt !== null && add(elseAt > 0 ? { op: 'else', depth: elseAt } : { op: 'else' })}
      >
        Else
      </button>
      <button type="button" class="tiny" disabled={!building} {...tip('Buys one building a step')} onClick={() => building && add({ op: 'build', building, up_to: null })}>
        Build
      </button>
      <button type="button" class="tiny" {...tip('Buys land')} onClick={() => add({ op: 'buy_land' })}>
        Buy Land
      </button>
      <button
        type="button"
        class="tiny"
        data-testid="add-act"
        disabled={v.verbs.length === 0}
        {...tip("A verb line: launch, load or set pads, run a building, research, load a program, assign processors, retire, fund a project, pay ATLAS, and the Mass Driver's and Bootstrap's lines")}
        onClick={() => v.verbs[0] && add(newAct(v, v.verbs[0].verb))}
      >
        Verb
      </button>
    </div>
  );
}
