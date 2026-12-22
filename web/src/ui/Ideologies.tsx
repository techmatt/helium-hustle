// The Ideologies panel. On top, three columns, one a faction (423): its ×m and score,
// this run's net score change, then every effect it has in force; the lines of no faction
// (Focus, the fade) under them. A Show score breakdown checkbox (437) adds the change's
// rows by source with what one Fund does now and why, and each line's formula (an effect's
// is on hover without it). Under those, one card a faction: its emblem, rank, progress to
// the next rank and milestone track (a project's circle locked while it can't be funded). Shows what the view has:
// the numbers are the engine's (`view.ideology_effects`, `view.ideology_funding`), this only
// words them.

import { useState } from 'preact/hooks';
import type { AxisFunding, AxisView, FundFactor, IdeologyEffect, MilestoneView } from '../engine';
import { capitalize, fadeYears, num, signed } from '../format';
import { storageGet, storageSet } from '../save';
import { IDEOLOGY_BREAKDOWN_KEY as BREAKDOWN_KEY } from '../storageKeys';
import type { Store } from '../store';
import { Bar, PanelHeader, PanelLine, modText, panelText } from './common';
import { emblemArt } from './cardArt';
import { Chip } from './icons';
import { thingHelp, tip } from './helpText';

/** A price factor (1 ÷ m) as "25% cheaper" or "21% more expensive", whole percents. */
function priceText(factor: number): string {
  const pct = Math.round(Math.abs(1 - factor) * 100);
  return factor <= 1 ? `${pct}% cheaper` : `${pct}% more expensive`;
}

/** Three places, trailing zeros trimmed: 1.331, 0.75, 1.1. */
function exact(x: string | number): string {
  return String(Number(Number(x).toFixed(3)));
}

/** A building's name in the plural, for "Data Centers 38% cheaper" (every tagged building's
 * name takes -s, or -y to -ies). */
function plural(name: string): string {
  return /[^aeiou]y$/.test(name) ? `${name.slice(0, -1)}ies` : `${name}s`;
}

/** One effect in words (no formula): a price or milestone passive by its name, the rest
 * by their `ideologies.effect_*` line (content/panels.json). */
function effectText(e: IdeologyEffect, daysPerYear: number): string {
  const m = modText(e.value);
  switch (e.kind) {
    case 'price':
      return `${plural(e.subject ?? '')} are ${priceText(Number(e.value))}.`;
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
      return panelText('ideologies.effect_focus', { pct: `${+(Number(e.value) * 100).toFixed(2)}%` });
    case 'concern':
      return panelText('ideologies.effect_concern', { n: num(e.value) });
    case 'fade':
      return panelText('ideologies.effect_fade', { years: fadeYears(e.value, daysPerYear) });
  }
}

/** A per-fund figure, up to two places, trailing zeros trimmed: 1, 0.5, 0.38; one too small
 * for two places keeps two figures (0.0031), never "0". */
function perFund(x: string | number): string {
  const n = Number(x);
  return String(Number(n !== 0 && Math.abs(n) < 0.005 ? n.toPrecision(2) : n.toFixed(2)));
}

/** A score change with its sign: "+12", "−4.6", "0". */
function change(x: string | number): string {
  const t = signed(x);
  return Number(x) > 0 && t !== '0' ? `+${t}` : t;
}

/** A per-fund figure's named factors: " (record ×0.76, Unity ×0.50)", nothing with none. */
function factorsText(fs: FundFactor[]): string {
  return fs.length === 0 ? '' : ` (${fs.map((f) => `${f.label} ${modText(f.value)}`).join(', ')})`;
}

/** A per-fund figure's formula: "0.5 × 0.76 (record) = 0.38"; none with no factor on it. */
function fundFormula(base: string, fs: FundFactor[], result: string): string | null {
  if (fs.length === 0) return null;
  return `${[exact(base), ...fs.map((f) => `${exact(f.value)} (${f.label})`)].join(' × ')} = ${exact(result)}`;
}

/** One line of a column or of the shared list, its formula under it with Show score
 * breakdown on and on hover without. */
function Line({ text, formula, details, kind }: { text: string; formula: string; details: boolean; kind: string }) {
  return (
    <li data-kind={kind} {...(details ? {} : tip(formula))}>
      {text}
      {details && <div class="ideo-formula muted">{formula}</div>}
    </li>
  );
}

/** "A", "A and B", "A, B and C". */
function listText(names: string[]): string {
  return names.length < 2 ? (names[0] ?? '') : `${names.slice(0, -1).join(', ')} and ${names[names.length - 1]}`;
}

/** A faction's column (423): ×m and score (426: no rank, the card's large numeral is its
 * one place; the line keeps its `-rank-` test id); this run's net change; with Show score
 * breakdown on (437, `details`) that change by source, each with what one Fund does now,
 * the factors on it by name and its formula; then its effects in force. */
function Column({ a, f, effects, details, daysPerYear }: { a: AxisView; f: AxisFunding | undefined; effects: IdeologyEffect[]; details: boolean; daysPerYear: number }) {
  const who = capitalize(a.axis);
  // Its tagged prices share one factor and one line ("Data Centers and Batteries are 38% cheaper.").
  const prices = effects.filter((e) => e.kind === 'price');
  const rest = effects.filter((e) => e.kind !== 'price');
  // A loss's hover: its formula, then what "record" is when it is one of the factors.
  const lossFormula = f ? fundFormula(f.loss_base, f.loss_factors, f.loss) : null;
  const lossTip = lossFormula && f?.loss_factors.some((x) => x.label === 'record') ? `${lossFormula}\n${panelText('ideologies.record_hint')}` : lossFormula;
  const tone = (x: string | number) => (change(x).startsWith('+') ? ' pos' : change(x).startsWith('−') ? ' neg' : '');
  return (
    <div class={`ideo-col axis-tone-${a.axis}`} data-testid={`ideology-col-${a.axis}`} data-axis={a.axis}>
      <h3 class={`ideo-col-name axis-${a.axis}`}>
        <Chip id={a.axis} title="" /> {who}
      </h3>
      <div class="ideo-col-rank" data-testid={`ideology-col-rank-${a.axis}`}>
        {modText(a.modifier)} · score {signed(a.score)}
      </div>
      {f && (
        <>
          <div class="ideo-col-head" data-testid={`ideology-change-${a.axis}`} {...tip(`This faction's score started this run at ${signed(f.start)} and stands at ${signed(a.score)}`)}>
            This run: <span class={`ideo-amt${tone(f.change)}`}>{change(f.change)}</span>
          </div>
          {details && (
          <ul class="plain ideo-moves">
            <li data-testid={`ideology-gain-${a.axis}`} data-moved={f.gained} data-per-fund={f.gain}>
              <span class={`ideo-amt${tone(f.gained)}`}>{change(f.gained)}</span> from funding {who}s
              <div class="ideo-rate muted" {...tip(fundFormula(f.gain_base, f.gain_factors, f.gain))}>
                +{perFund(f.gain)} per {who} fund{factorsText(f.gain_factors)}
                {f.gain_factors.length > 0 && <div class="ideo-formula">{fundFormula(f.gain_base, f.gain_factors, f.gain)}</div>}
              </div>
            </li>
            {f.losses.map((l) => (
              <li key={l.axis} data-testid={`ideology-loss-${a.axis}-${l.axis}`} data-moved={l.moved} data-per-fund={f.loss}>
                <span class={`ideo-amt${tone(l.moved)}`}>{change(l.moved)}</span> from funding {capitalize(l.axis)}s
                <div class="ideo-rate muted" {...tip(lossTip)}>
                  −{perFund(f.loss)} per {capitalize(l.axis)} fund{factorsText(f.loss_factors)}
                  {f.loss_factors.length > 0 && <div class="ideo-formula">{fundFormula(f.loss_base, f.loss_factors, f.loss)}</div>}
                </div>
              </li>
            ))}
            {Number(f.other) !== 0 && (
              <li data-testid={`ideology-other-${a.axis}`}>
                <span class={`ideo-amt${tone(f.other)}`}>{change(f.other)}</span> from a source this save didn't record
              </li>
            )}
          </ul>
          )}
        </>
      )}
      <div class="ideo-col-head">Effects now</div>
      {effects.length === 0 ? (
        <div class="ideo-none muted" data-testid={`axis-effect-${a.axis}`}>
          {panelText('ideologies.no_effect')}
        </div>
      ) : (
        <ul class={`plain ideo-effects${a.rank < 0 ? ' axis-effect-down' : ''}`} data-testid={`axis-effect-${a.axis}`}>
          {prices.length > 0 && (
            <Line
              text={`${listText(prices.map((e) => plural(e.subject ?? '')))} are ${priceText(Number(prices[0].value))}.`}
              formula={formula(prices[0])}
              details={details}
              kind="price"
            />
          )}
          {rest.map((e, i) => (
            <Line key={i} text={effectText(e, daysPerYear)} formula={formula(e)} details={details} kind={e.kind} />
          ))}
        </ul>
      )}
    </div>
  );
}

/** A small padlock (437): the mark on an opened project's circle while it can't be funded. */
function LockMark() {
  return (
    <svg viewBox="0 0 12 12" width="10" height="10" aria-hidden="true">
      <path d="M3.5 5.5V4a2.5 2.5 0 0 1 5 0v1.5" fill="none" stroke="currentColor" stroke-width="1.4" />
      <rect x="2.2" y="5.3" width="7.6" height="5.4" rx="1" fill="currentColor" />
    </svg>
  );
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
 * at each slot's rank with a short label under it and the slot's whole text on hover (423:
 * a shown project slot's hover is that project's Projects card, the text its note). A
 * circle fills as the engine's `lit` says (a project once reached, the passive while it
 * holds); a slot with nothing in it ("Requires Act 3") shows dimmed. 437: a project's
 * hover names the rank that opens it, the rank that funds it and, under that, the
 * player's own (the engine's `gate`), and its filled circle carries a small lock while the
 * project can't be funded (`locked`). */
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
          // 437: opened this timeline, the engine's sentence is the whole line ("Opened at
          // rank 5 this timeline. Funding it needs Humanist rank 2; yours is 0."); before,
          // it follows what the slot opens.
          const note = !shown || m.gate === null ? `Rank ${m.rank}: ${full}` : m.opened ? m.gate : `Rank ${m.rank}: ${full}. ${m.gate}`;
          return (
            <div
              key={m.rank}
              class={`axis-milestone${m.lit ? ' axis-milestone-on' : ''}${act3 ? ' axis-milestone-act3' : ''}${hidden ? ' axis-milestone-hidden' : ''}`}
              style={{ left: at(m.rank), width: `calc(${(room / end) * 100}% - 6px)` }}
              data-rank={m.rank}
              data-revealed={m.revealed ? '1' : '0'}
              data-lit={m.lit ? '1' : '0'}
              data-locked={m.locked ? '1' : '0'}
              tabIndex={0}
              {...(shown && m.project ? thingHelp('project', m.project, note) : tip(note))}
            >
              <span class="axis-milestone-dot">
                {m.rank}
                {m.locked && (
                  <span class="axis-milestone-lock" data-testid={`axis-milestone-lock-${axis}-${m.rank}`} aria-label="Funding locked">
                    <LockMark />
                  </span>
                )}
              </span>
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

// The Show score breakdown checkbox: kept per browser (`BREAKDOWN_KEY`), as Hide completed
// (off by default). Its test id is the old box's, which earlier write-ups' scripts click.

export function Ideologies({ s }: { s: Store }) {
  const v = s.view;
  const [details, setDetails] = useState(() => storageGet(BREAKDOWN_KEY) === '1');
  const toggle = (on: boolean) => {
    setDetails(on);
    storageSet(BREAKDOWN_KEY, on ? '1' : '0');
  };
  const effects = v.ideology_effects;
  // The lines of no faction: Focus's share, the fade while retired.
  const shared = effects.filter((e) => e.axis === null);
  return (
    <div class="panel" data-panel="ideologies">
      <PanelHeader title="Ideologies" help="ideologies.intro">
        <label class="hide-completed" data-testid="ideology-details-toggle">
          <input type="checkbox" checked={details} onChange={(e) => toggle((e.target as HTMLInputElement).checked)} /> <PanelLine id="ideologies.breakdown" />
        </label>
      </PanelHeader>
      {/* 297: Unity (Society's capstone) cuts that cost; the factor is the engine's. A body
          line since 415 (the header's help line is one sentence). */}
      {v.saga.timeline?.earth_tech.reached.unity !== undefined && (
        <p class="muted" data-testid="ideologies-unity">
          <PanelLine id="ideologies.intro_unity" vars={{ pct: `${num(Number(v.modifiers.ideology_cross_mult) * 100)}%` }} />
        </p>
      )}
      <div class="ideo-cols" data-testid="ideology-columns">
        {v.ideology.map((a) => (
          <Column
            key={a.axis}
            a={a}
            f={v.ideology_funding.find((x) => x.axis === a.axis)}
            effects={effects.filter((e) => e.axis === a.axis)}
            details={details}
            daysPerYear={v.days_per_year}
          />
        ))}
      </div>
      {shared.length > 0 && (
        <ul class="plain ideo-shared" data-testid="ideology-shared">
          {shared.map((e, i) => (
            <Line key={i} text={effectText(e, v.days_per_year)} formula={formula(e)} details={details} kind={e.kind} />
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
                <span class="axis-mod" data-testid={`axis-mod-${a.axis}`} {...tip("This is the faction's modifier now: its tagged buildings cost \u00f7 this, and its boredom tool works \u00d7 this.")}>
                  {modText(a.modifier)}
                </span>
              </div>
              <Bar
                frac={(sc - lo) / (hi - lo)}
                tone={down ? 'red' : 'green'}
                label={`score ${signed(a.score)} · next rank at ${down ? '−' : ''}${num(a.next_rank_score)}`}
              />
              <MilestoneTrack s={s} rank={a.rank} axis={a.axis} milestones={a.milestones} />
              <div class="axis-best muted">Career best rank: {v.career.max_ideology_ranks[a.axis] ?? 0}</div>
            </div>
          </div>
        );
      })}
    </div>
  );
}
