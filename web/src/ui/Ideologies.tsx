// The Ideologies panel: one card a faction, its rank, progress to the next rank and one
// plain line on what it gives now; a Show every effect checkbox lists every effect in force from the
// ideologies, each with its formula on hover (242). Shows what the view has: the numbers
// are the engine's (`view.ideology_effects`), this only words them.

import { useState } from 'preact/hooks';
import type { IdeologyEffect, MilestoneView } from '../engine';
import { capitalize, num, signed } from '../format';
import { storageGet, storageSet } from '../save';
import { IDEOLOGY_DETAILS_KEY as DETAILS_KEY } from '../storageKeys';
import type { Store } from '../store';
import { Bar, PanelHeader, PanelLine, modText, panelText } from './common';
import { emblemArt } from './cardArt';
import { Chip } from './icons';
import { tip } from './helpText';

/** "A", "A and B", "A, B and C". */
function listText(names: string[]): string {
  return names.length < 2 ? (names[0] ?? '') : `${names.slice(0, -1).join(', ')} and ${names[names.length - 1]}`;
}

/** A price factor (1 ÷ m) as "25% cheaper" or "21% more expensive", whole percents. */
function priceText(factor: number): string {
  const pct = Math.round(Math.abs(1 - factor) * 100);
  return factor <= 1 ? `${pct}% cheaper` : `${pct}% more expensive`;
}

/** Three places, trailing zeros trimmed: 1.331, 0.75, 1.1. */
function exact(x: string | number): string {
  return String(Number(Number(x).toFixed(3)));
}

/** A building's name in the plural, for "Data Centers and Batteries 38% cheaper" (every
 * tagged building's name takes -s, or -y to -ies). */
function plural(name: string): string {
  return /[^aeiou]y$/.test(name) ? `${name.slice(0, -1)}ies` : `${name}s`;
}

/** A faction's card line: its tagged buildings' price, then each other effect (the
 * sentences of `content/panels.json`, 309). One part stands as it is; several each end
 * with a period (a price or milestone passive is a phrase without one). */
export function cardLine(effects: IdeologyEffect[]): string {
  const prices = effects.filter((e) => e.kind === 'price');
  const parts: string[] = [];
  if (prices.length > 0) parts.push(`${listText(prices.map((e) => plural(e.subject ?? '')))} ${priceText(Number(prices[0].value))}`);
  for (const e of effects) {
    if (e.kind !== 'price') parts.push(effectText(e));
  }
  if (parts.length < 2) return parts[0] ?? '';
  return parts.map((p) => (p.endsWith('.') ? p : `${p}.`)).join(' ');
}

/** One effect in words (no formula): a price or milestone passive by its name, the rest
 * by their `ideologies.effect_*` line (content/panels.json). */
function effectText(e: IdeologyEffect): string {
  const m = modText(e.value);
  switch (e.kind) {
    case 'price':
      return `${e.subject} ${priceText(Number(e.value))}`;
    case 'passive':
      return `${e.subject} ${m}`;
    case 'cap':
      return panelText('ideologies.effect_cap', { building: plural(e.subject ?? ''), m });
    case 'relief':
      return panelText('ideologies.effect_relief', { command: e.subject ?? '', m });
    case 'insight':
      return panelText('ideologies.effect_insight', { m });
    case 'active':
      return panelText('ideologies.effect_active', { m });
    case 'fade_talent':
      return panelText('ideologies.effect_fade_talent', { m });
    case 'focus':
      return panelText('ideologies.effect_focus', { pct: `${Math.round(Number(e.value) * 100)}%` });
    case 'concern':
      return panelText('ideologies.effect_concern', { n: num(e.value) });
    case 'fade':
      return panelText('ideologies.effect_fade', { days: num(e.value) });
  }
}

/** The effect's formula, the engine's numbers (the hover). */
function formula(e: IdeologyEffect): string {
  const m = `${exact(e.step)}^${e.rank}`;
  switch (e.kind) {
    case 'price':
      return `Price ÷ m (a building's next copy, a research's science), m = ${m} = ${exact(e.factor)}: × ${exact(e.value)}, rounded to whole units`;
    case 'cap':
    case 'relief':
      return `m = ${m} = ${exact(e.value)}`;
    case 'passive':
      return `Milestone passive: on while this faction's rank is ${e.rank} or more`;
    case 'insight':
    case 'active':
      return `1 + ${exact(e.step)} × rank ${e.rank} = ${exact(e.value)}`;
    case 'focus':
      return `${exact(e.step)} × ${e.rank} positive ranks over all three factions = ${exact(e.value)} (at most 1)`;
    case 'concern':
      return `${exact(e.step)} a day × rank ${e.rank}${Number(e.factor) === 1 ? '' : ` × ${exact(e.factor)} (alert level growth: Cortex talents, Society's track passive)`} = ${exact(e.value)}: a higher alert level runs the shipyards nearer their full output`;
    case 'fade':
      return `Half-life ${num(e.step)} days × ${exact(e.factor)} = ${num(e.value)} days: each day away, every score × 0.5^(1 ÷ ${num(e.value)})`;
    case 'fade_talent':
      return `Each day away, the score lost (1 − 0.5^(1 ÷ half-life)) × ${exact(e.value)}`;
  }
}

/** A faction's milestones (283) as a track (349, Earth Tech's row look): a line from rank 0
 * filling to the current rank (never left of 0: a negative rank shows it empty), a circle
 * at each slot's rank with a short label under it and the slot's whole text on hover. A
 * circle fills as the engine's `lit` says (a project once reached, the passive while it
 * holds); a slot with nothing in it ("Requires Act 3") shows dimmed. */
function MilestoneTrack({ s, rank, axis, milestones }: { s: Store; rank: number; axis: string; milestones: MilestoneView[] }) {
  const end = milestones.length > 0 ? milestones[milestones.length - 1].rank : 1;
  const at = (r: number) => `${(Math.min(Math.max(r, 0), end) / end) * 100}%`;
  return (
    <div class="axis-track" data-testid={`axis-milestones-${axis}`} data-rank={rank}>
      <div class="axis-track-line">
        <div class="axis-track-fill" data-testid={`axis-track-fill-${axis}`} style={{ width: at(rank) }} />
        <span class="axis-track-zero" style={{ left: '0%' }}>
          0
        </span>
        {milestones.map((m, i) => {
          // 381: a label is never wider than the room to its nearest neighbor (ranks 5 and 10
          // on a 20 track at 1280 drew "Lunar Power Exchange" over "Shipyard output ×1.2").
          const room = Math.min(...[milestones[i - 1], milestones[i + 1]].filter((x) => x !== undefined).map((x) => Math.abs(x.rank - m.rank)), end);
          // Cheats on (Matt, 289): an unrevealed slot's text shows as a player sees it once
          // revealed, unmarked (Matt, Dec 14); display only. One with nothing in it (15, 20)
          // always reads "Requires Act 3" (the engine's text).
          const cheat = s.cheatsEnabled && m.text === null && m.cheat_text != null;
          const act3 = m.cheat_text == null;
          const shown = m.text !== null || cheat;
          const full = cheat ? (m.cheat_text ?? '??') : (m.text ?? '??');
          const hidden = !m.revealed && !cheat;
          return (
            <div
              key={m.rank}
              class={`axis-milestone${m.lit ? ' axis-milestone-on' : ''}${act3 ? ' axis-milestone-act3' : ''}${hidden ? ' axis-milestone-hidden' : ''}`}
              style={{ left: at(m.rank), width: `calc(${(room / end) * 100}% - 6px)` }}
              data-rank={m.rank}
              data-revealed={m.revealed ? '1' : '0'}
              data-lit={m.lit ? '1' : '0'}
              tabIndex={0}
              {...tip(`Rank ${m.rank}: ${full}`)}
            >
              <span class="axis-milestone-dot">{m.rank}</span>
              <span class="axis-milestone-label">
                {shown ? m.label : '??'}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}

// The Show every effect checkbox: kept per browser (`DETAILS_KEY`), as Hide completed (off
// by default).

export function Ideologies({ s }: { s: Store }) {
  const v = s.view;
  const [details, setDetails] = useState(() => storageGet(DETAILS_KEY) === '1');
  const toggle = (on: boolean) => {
    setDetails(on);
    storageSet(DETAILS_KEY, on ? '1' : '0');
  };
  const effects = v.ideology_effects;
  return (
    <div class="panel" data-panel="ideologies">
      <PanelHeader title="Ideologies" help="ideologies.intro">
        <label class="hide-completed" data-testid="ideology-details-toggle">
          <input type="checkbox" checked={details} onChange={(e) => toggle((e.target as HTMLInputElement).checked)} /> <PanelLine id="ideologies.details" />
        </label>
      </PanelHeader>
      {/* 297: Unity (Society's capstone) cuts that cost; the factor is the engine's. A body
          line since 415 (the header's help line is one sentence). */}
      {v.saga.timeline?.earth_tech.reached.unity !== undefined && (
        <p class="muted" data-testid="ideologies-unity">
          <PanelLine id="ideologies.intro_unity" vars={{ pct: `${num(Number(v.modifiers.ideology_cross_mult) * 100)}%` }} />
        </p>
      )}
      {details && (
        <ul class="plain ideology-details" data-testid="ideology-details">
          {effects.map((e, i) => (
            <li key={i} {...tip(formula(e))} data-kind={e.kind} data-axis={e.axis ?? ''}>
              {e.axis && <Chip id={e.axis} title={capitalize(e.axis)} />} {effectText(e)}
            </li>
          ))}
        </ul>
      )}
      {v.ideology.map((a) => {
        const lo = Number(a.rank_score);
        const hi = Number(a.next_rank_score);
        const sc = Math.abs(Number(a.score));
        // Below rank 1 either way the rank is 0: the score's sign says which way it heads, as
        // shown (a score showing 0 doesn't read "0/−39").
        const down = signed(a.score).startsWith('−');
        const mine = effects.filter((e) => e.axis === a.axis);
        const line = a.rank === 0 || mine.length === 0 ? panelText('ideologies.no_effect') : cardLine(mine);
        // Each axis a bold card (117): its emblem fills the left edge (a 160 px slot: the
        // axis's painted emblem, 119, or its chip with none), its name centered in its color,
        // a large rank numeral, and a full-width rank bar. The emblem is decorative (242: its
        // alt beside the heading read "Nationalist Nationalist").
        const emblem = emblemArt(a.axis);
        return (
          <div class={`axis axis-tone-${a.axis}`} key={a.axis} data-axis={a.axis}>
            <div class="axis-emblem" data-testid={`axis-emblem-${a.axis}`} aria-hidden="true">
              {emblem ? <img class="axis-emblem-art" src={emblem} alt="" /> : <Chip id={a.axis} title="" size={112} />}
            </div>
            <div class="axis-body">
              <h3 class={`axis-name axis-${a.axis}`}>{capitalize(a.axis)}</h3>
              <div class="axis-rank">
                <span class="axis-rank-label">Rank</span>
                <span class={`axis-rank-num axis-${a.axis}`}>{signed(a.rank)}</span>
                {/* Each card shows its ×m (Matt, 129; ui.md). */}
                <span class="axis-mod" data-testid={`axis-mod-${a.axis}`} {...tip("This faction's modifier now: its tagged buildings cost \u00f7 this, its boredom tool works \u00d7 this")}>
                  {modText(a.modifier)}
                </span>
              </div>
              <Bar
                frac={(sc - lo) / (hi - lo)}
                tone={down ? 'red' : 'green'}
                label={`score ${signed(a.score)} · next rank at ${down ? '−' : ''}${num(a.next_rank_score)}`}
              />
              <div class={`axis-effect${a.rank < 0 ? ' axis-effect-down' : ''}`} data-testid={`axis-effect-${a.axis}`}>
                {line}
              </div>
              <MilestoneTrack s={s} rank={a.rank} axis={a.axis} milestones={a.milestones} />
              <div class="axis-best muted">Career best rank: {v.career.max_ideology_ranks[a.axis] ?? 0}</div>
            </div>
          </div>
        );
      })}
    </div>
  );
}
