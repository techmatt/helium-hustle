// The Cortex's Grand Theorems (Cortex.tsx's side column): a plaque a Theorem, clicked to learn it.

import type { CortexView } from '../engine';
import { axiomHelp } from './helpText';
import { planNumbers } from './cortexPlanner';
import { GLOW, SECTORS, THEOREMS, axGlow, color, live, type Theorem } from './cortexTree';
import { panelText } from '../panelText';
import { PanelLine } from './common';

/** The Grand Theorems' case. A brass display case: a frame with corner studs, a title plate on its top edge, and
 * the plaques in a recessed well. */
export function Theorems({
  cx,
  plan,
  setLit,
  learn,
  unlearn,
}: {
  cx: CortexView;
  /** Planner mode: the plaques show the plan. */
  plan: boolean;
  /** Lights a hovered Theorem's sectors on the wheel. */
  setLit: (sectors: string[]) => void;
  learn: (t: Theorem) => void;
  unlearn: (t: Theorem) => void;
}) {
  return (
    <div class="cx-case" data-testid="cortex-theorems">
      <span class="cx-corner cx-corner-tl" />
      <span class="cx-corner cx-corner-tr" />
      <span class="cx-corner cx-corner-bl" />
      <span class="cx-corner cx-corner-br" />
      <div class="cx-case-plate">
        <h3 class="cx-case-title"><PanelLine id="cortex.grand_theorems" /></h3>
      </div>
      <div class="cx-case-well">
        {THEOREMS.map((t) => {
          const have = live.theorems.has(t.id);
          // Learned in the build, not yet working (or the other way round): at the next retirement (224).
          const works = live.activeTheorems.has(t.id);
          // The Unified Theorem's bigger plaque: the one that spans every sector.
          const unified = t.branches.length === SECTORS.length;
          const can = live.canLearn.has(t.id);
          const light = (ids: string[]) => () => setLit(ids);
          return (
            <button
              type="button"
              key={t.id}
              class={`cx-plaque${have ? ' cx-have' : ''}${have !== works ? ' cx-plaque-pending' : ''}${live.draft.has(t.id) ? ' cx-draft' : ''}${can ? ' cx-can' : ''}${unified ? ' cx-unified' : ''}`}
              data-theorem={t.id}
              data-learned={have ? '1' : '0'}
              data-active={works ? '1' : '0'}
              data-draft={live.draft.has(t.id) ? '1' : '0'}
              data-plan-number={plan ? (planNumbers(t.id)[0] ?? '') : undefined}
              aria-disabled={!can}
              // Elsewhere a plaque keeps the browser's own menu.
              onContextMenu={
                plan || live.canUnlearn.has(t.id)
                  ? (e) => {
                      e.preventDefault();
                      unlearn(t);
                    }
                  : undefined
              }
              onMouseEnter={light(t.branches)}
              onMouseLeave={light([])}
              onFocus={light(t.branches)}
              onBlur={light([])}
              onClick={() => learn(t)}
            >
              <span class="cx-rivet cx-rivet-l" />
              <span class="cx-rivet cx-rivet-r" />
              {/* 455 (Matt, Dec 22): one diamond a branch, each with its Axiom's hover (404): a
                  hollow outline in the branch's color, filled and glowing while one of that
                  branch's Axioms is free or is paying for this Theorem (learned, or working
                  until the next retirement). */}
              <span class="cx-plaque-studs">
                {t.branches.map((b) => {
                  const lit = have || works || axGlow(b);
                  return (
                    <span key={b} class={`cx-stud${lit ? ` cx-stud-full${GLOW}` : ''}`} data-axiom-branch={b} data-lit={lit ? '1' : '0'} style={{ color: color(b) }} {...axiomHelp(b)}>
                      <svg viewBox="0 0 20 20" aria-hidden="true">
                        <path d="M10 2.2 17.8 10 10 17.8 2.2 10z" />
                      </svg>
                    </span>
                  );
                })}
              </span>
              <span class="cx-plaque-name">{t.name}</span>
              <span class="cx-plaque-text">{t.text}</span>
              {/* Its standing, when there is one to say. */}
              {(have || works || can) && (
                <span class="cx-plaque-state">
                  {plan && have ? (
                    // 432: its number in the plan's order; a right-click takes it out.
                    <><PanelLine id="cortex.theorem_talent" vars={{ number: <b class="cx-plan-n">{planNumbers(t.id)[0]}</b> }} /></>
                  ) : have ? (
                    works ? 'Learned' : live.draft.has(t.id) ? panelText('cortex.theorem_drafted') : cx.waits ? panelText('cortex.theorem_next') : panelText('cortex.theorem_waits')
                  ) : works ? (
                    panelText('cortex.theorem_unlearned')
                  ) : plan ? (
                    'plan'
                  ) : (
                    'learn'
                  )}
                </span>
              )}
            </button>
          );
        })}
      </div>
    </div>
  );
}
