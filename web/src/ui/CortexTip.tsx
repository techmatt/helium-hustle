// The Cortex's node tooltip (Cortex.tsx places it): its name, ranks, effect and cost, what the
// next retirement does to it, and why it is locked or refused.

import { store } from '../store';
import { EffectGroups } from './effectLines';
import { Diamond } from './icons';
import { BY_ID, GLOW, axGlow, color, live, rank, sectorOf, type Node, type State } from './cortexTree';

/** The tooltip's status line for a node (or one part of a split socket). */
function why(n: Node, st: State, tpFree: number, part: number | null): string {
  const nearName = (id: string) => {
    const p = BY_ID.get(id);
    if (!p) return id;
    const r = rank(id);
    // A socket by its parts, "A / B": its own name ("Pick one: A or B") would run into the list's "or"s.
    const name = p.parts && !p.named ? p.parts.map((x) => x.name).join(' / ') : p.name;
    return `${name}${p.ranks > 1 && r > 0 ? ` (${r}/${p.ranks})` : ''}`;
  };
  const pick = live.picks[n.id];
  // 432: a plan's own lines: nothing in it is owned or bought.
  if (live.planning && st === 'owned') {
    if (n.parts && part !== null && part !== pick) return `Click to switch the plan from ${n.parts[pick].name} to this part. Right-click takes the socket out of the plan.`;
    return n.kind === 'end' ? 'In the plan: it grants an Axiom there. Right-click to remove it.' : 'In the plan. Right-click to remove it.';
  }
  if (live.planning && (st === 'buyable' || st === 'partial')) return n.parts ? 'Click a part to add it to the plan.' : 'Click to add it to the plan.';
  switch (st) {
    case 'owned':
      if (n.parts && part !== null && part !== pick) return `Click to switch from ${n.parts[pick].name} to this part, free. Right-click frees the socket.`;
      if (n.parts) return 'Lit. Click another part to switch, free; right-click to remove.';
      return n.kind === 'end' ? 'Owned: it granted an Axiom. Right-click to remove.' : 'Owned. Right-click to remove.';
    case 'locked':
      return `Locked: needs ${n.near.map(nearName).join(' or ')} at full rank.`;
    case 'partial':
      return tpFree < 1 ? 'No free talent point for the next rank.' : 'Click for the next rank. The talents joined to it open at full rank.';
    case 'open':
      return 'Open, but no free talent point.';
    default:
      return n.parts ? 'Click a part to take it; the others stay dim, and a click switches to one later, free.' : n.ranks > 1 ? 'Click to buy. Fill every rank to open what lies beyond.' : 'Click to buy.';
  }
}

/** The tooltip: name (in its sector's color), ranks, effect, cost, and why it's locked or refused. */
export function Tip({ n, part, st, tpFree, refusal }: { n: Node; part: number | null; st: State; tpFree: number; refusal: string | null }) {
  const s = sectorOf(n.sector);
  const pp = n.parts && part !== null ? n.parts[part] : null;
  const price = n.parts ? '1 talent point, one part lit at a time (switching is free)' : n.ranks > 1 ? `1 talent point a rank, ${n.ranks} ranks` : '1 talent point';
  // An end node's Axiom is a rule fact, kept when the kind line went (373).
  // "Grants a ◆ Vigilance Axiom", the symbol and name in the branch's color (Matt, Dec 18; 404).
  const cost =
    n.kind === 'end' ? (
      <>
        {price} · Grants a{' '}
        <span class="cx-tip-axiom" style={{ color: `color-mix(in srgb, ${color(s.id)} var(--cx-ink-mix), var(--cx-strong))` }}>
          {/* 434: the mark in the branch's full color, glowing while one is free. */}
          <span class={`cx-ax-mark${axGlow(s.id) ? GLOW : ''}`} data-lit={axGlow(s.id) ? '1' : '0'} style={{ color: color(s.id) }}>
            <Diamond />
          </span>{' '}
          {s.name} Axiom
        </span>
      </>
    ) : (
      price
    );
  const pend = live.pending[n.id];
  const removing = pend === 'removing';
  // A talent pending removal: a click on it keeps it (re-adding cancels the removal).
  const keep = removing && (st === 'buyable' || (st === 'partial' && tpFree >= 1));
  const activePick = live.activePicks[n.id];
  const keepLine = n.parts && part !== activePick ? 'Click to switch to this part at your next retirement instead.' : 'Click to keep it: that cancels the removal.';
  const line = refusal ?? (keep ? keepLine : why(n, st, tpFree, part));
  const waits = store.view.cortex?.waits;
  // What the next retirement does here (224), above the status line.
  const pendLine = live.draft.has(n.id)
    ? pend === 'removing'
      ? 'Draft: removing at your next retirement once you resume; works until then.'
      : pend === 'switching'
        ? `Draft: switching at your next retirement once you resume${n.parts && activePick !== undefined ? `: ${n.parts[activePick].name} works until then` : ''}.`
        : pend !== 'adding'
          ? // The draft undid a removal, a switch or an addition queued before it (458).
            live.ranks[n.id] > 0
            ? 'Draft: kept as it works now.'
            : 'Draft: taken back, so it will not start.'
          : `Draft: not yet committed. Committed when you resume, it starts ${waits ? 'at your next retirement' : 'once a point is free'}; undo it free until then.`
    : pend === 'removing'
      ? 'Removing at your next retirement: works until then.'
      : pend === 'adding'
        ? `Adding: ${waits ? 'starts at' : 'waits for a free point or'} your next retirement.`
        : pend === 'switching'
          ? `Switching at your next retirement${n.parts && activePick !== undefined ? `: ${n.parts[activePick].name} works until then` : ''}.`
          : null;
  const switchable = !!n.parts && st === 'owned' && part !== null && part !== live.picks[n.id];
  const tone = refusal ? 'cx-tip-bad' : keep || st === 'buyable' || (st === 'partial' && tpFree >= 1) || switchable ? 'cx-tip-ok' : st === 'owned' ? 'cx-tip-own' : 'cx-tip-muted';
  return (
    <>
      {/* The title only (Matt, Dec 15; 373): its name, or an unnamed talent's effect; the
          sector shows by its color (a bridge, between two, in the plain ink). */}
      <div class="cx-tip-name" style={{ color: n.kind === 'bridge' ? undefined : `color-mix(in srgb, ${color(s.id)} var(--cx-ink-mix), var(--cx-strong))` }}>
        {pp ? pp.name : n.name}
      </div>
      {n.parts?.some((q) => q.named) && (
        <div class="cx-tip-parts">
          {n.parts.map((q, i) => (
            <span key={i} class={`${i === part ? 'cx-cur' : ''}${live.picks[n.id] === i ? ' cx-picked' : ''}`}>
              {(q.name)}
            </span>
          ))}
        </div>
      )}
      {n.ranks > 1 && (
        <div class="cx-tip-ranks">
          {Array.from({ length: n.ranks }, (_, k) => (
            <span key={k} class={k < rank(n.id) ? 'cx-on' : ''} />
          ))}{' '}
          Rank {rank(n.id)} of {n.ranks}
        </div>
      )}
      {/* What one rank does, as effect lines (289): the engine's, the cards' style. */}
      <div class="cx-tip-text">
        <EffectGroups v={store.view} groups={pp ? pp.lines : n.lines} />
      </div>
      <div class="cx-tip-cost">Cost: {cost}</div>
      {pendLine && (
        <div class={`cx-tip-pend cx-tip-pend-${live.draft.has(n.id) ? 'draft' : pend}`} data-testid="cortex-tip-pending">
          {pendLine}
        </div>
      )}
      <div class={`cx-tip-why ${tone}`} data-testid="cortex-tip-why">
        {line}
      </div>
    </>
  );
}
