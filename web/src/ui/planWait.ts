// The loaded talent setup in words (598): its name, and why the points free in the Cortex aren't
// spent on it (the engine's reason, `cortex::plan_wait`). For Insight's bar and the Cortex's bar.

import type { CortexView } from '../engine';
import { panelText } from '../panelText.ts';

type Plan = Pick<CortexView, 'auto'>;

/** The loaded setup's name ("Dreaming"). */
export const planName = (cx: Plan): string => cx.auto?.name ?? panelText('cortex.plan_unnamed');

/** "Dreaming is waiting for you to choose a science talent"; null while nothing holds it. */
export function planWaitText(cx: Plan): string | null {
  const wait = cx.auto?.wait;
  if (!wait) return null;
  const plan = planName(cx);
  switch (wait.kind) {
    case 'complete':
      return panelText('cortex.wait_complete', { plan });
    case 'choose':
      return panelText('cortex.wait_choose', { plan, what: wait.what });
    case 'take':
      return panelText('cortex.wait_take', { plan, talent: wait.talent });
    case 'axioms':
      return panelText('cortex.wait_axioms', { plan, theorem: wait.theorem });
  }
}
