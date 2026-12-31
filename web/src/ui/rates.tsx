// A resource's rate as Resources, the status bar and the tooltips show it: capped, sold or going to
// projects at its cap, short, or plain.

import type { Fx, ResourceView } from '../engine';
import { num, perDay } from '../format';
import { panelText } from '../panelText';
import { tip } from './helpText';

/** Where a full store's surplus goes besides what is lost: "; 5 a day goes to projects; 12 a
 * day is sold for credits". */
function surplusUse(toProjects: Fx, sold: Fx): string[] {
  return [
    ...(Number(toProjects) > 0 ? [panelText('resources.to_projects', { amount: num(toProjects) })] : []),
    ...(Number(sold) > 0 ? [panelText('resources.sold', { amount: num(sold) })] : []),
  ];
}

/** A resource's net rate while it sits at its cap: muted, marked capped (the surplus the
 * cap throws away). `compact` (the narrow Resources column, where several can be capped
 * at once): "+6" and a small "cap" tag, no wider than an ordinary "+0.2/day". */
function CappedRate({ net, lost, toProjects, sold, compact = false, spare = false }: { net: Fx; lost: Fx; toProjects: Fx; sold: Fx; compact?: boolean; spare?: boolean }) {
  const rate = perDay(net);
  const amt = num(lost);
  const title = [spare ? panelText('resources.cap_power', { amount: amt }) : panelText('resources.cap_lost', { amount: amt }), ...surplusUse(toProjects, sold)].join('; ');
  // (`lost` is the engine's overflow, also when the cap is reached within the day.)
  return (
    <span class={`capped-rate${compact ? ' compact' : ''}${spare ? ' spare' : ''}`} {...tip(title)} data-capped>
      {compact ? rate.replace('/day', '') : rate} <span class="cap-mark">{compact ? 'cap' : '(capped)'}</span>
    </span>
  );
}

/** A resource's net rate while it sits at its cap and none of its surplus is lost: it funds
 * projects ("Send excess production to projects"), marked "to projects" (329; it read a plain
 * "+12/day" at 500/500), or sells for credits (the Power Export Treaty), marked "sold" (489). */
function UsedRate({ net, toProjects, sold, compact = false }: { net: Fx; toProjects: Fx; sold: Fx; compact?: boolean }) {
  const rate = perDay(net);
  const selling = Number(sold) > 0;
  const mark = selling ? (compact ? 'sold' : '(sold)') : compact ? 'proj' : panelText('resources.to_projects_tag');
  return (
    <span
      class={`capped-rate${compact ? ' compact' : ''}${selling ? ' spare' : ''}`}
      {...tip(panelText('resources.at_cap', { where: surplusUse(toProjects, sold).join('; ') }))}
      data-to-projects={Number(toProjects) > 0 ? '' : undefined}
      data-sold={selling ? '' : undefined}
    >
      {compact ? rate.replace('/day', '') : rate} <span class="cap-mark">{mark}</span>
    </span>
  );
}

/** A rate below the stock's change: demand the day leaves unmet (a brownout reads its
 * shortfall, not 0). The actual change is in the tooltip. */
function ShortRate({ rate, unmet, change, compact = false }: { rate: Fx; unmet: Fx; change: Fx; compact?: boolean }) {
  const shown = perDay(rate);
  const title = panelText('resources.short', { unmet: num(unmet), change: perDay(change) });
  return (
    <span class={`short-rate${compact ? ' compact' : ''}`} {...tip(title)} data-short>
      {compact ? shown.replace('/day', '') : shown} <span class="cap-mark">{compact ? 'short' : '(short)'}</span>
    </span>
  );
}

/** Whether a resource's rate reads as capped: production thrown away at its cap (never
 * boredom, whose cap ends the run). */
export function isCapped(r: ResourceView): boolean {
  return r.id !== 'boredom' && Number(r.overflow) > 0;
}

/** Whether a resource sits at its cap with its surplus going to projects or sold (489). */
export function surplusUsed(r: ResourceView): boolean {
  return r.id !== 'boredom' && (Number(r.to_projects) > 0 || Number(r.sold) > 0);
}

/** A resource's engine rate as shown in Resources and the status bar: capped (the
 * surplus, muted; Energy's green as spare energy), short (demand left unmet) or plain. */
export function RateCell({ r, compact = false }: { r: ResourceView; compact?: boolean }) {
  if (isCapped(r)) return <CappedRate net={r.per_day} lost={r.overflow} toProjects={r.to_projects} sold={r.sold} compact={compact} spare={r.id === 'energy'} />;
  if (surplusUsed(r)) return <UsedRate net={r.per_day} toProjects={r.to_projects} sold={r.sold} compact={compact} />;
  if (Number(r.unmet) > 0) return <ShortRate rate={r.per_day} unmet={r.unmet} change={r.change_per_day} compact={compact} />;
  return <>{perDay(r.per_day)}</>;
}
