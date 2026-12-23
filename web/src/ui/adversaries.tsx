// The adversaries: the Adversaries view (one card per adversary seen in the career) and
// the left column's tracker (a row for each adversary seen, for ATLAS once met and for the
// scouts here). The engine counts and draws (docs/rules/attention.md); this file only words
// and lays out what the view sends.

import { Fragment, type ComponentChildren } from 'preact';
import { useRef, useState } from 'preact/hooks';
import type { AtlasAction, AtlasView, View } from '../engine';
import { calendarDateText, mult, num, small } from '../format';
import { act } from '../store';
import { Bar, PanelHeader, PanelLine, ResChip, Section, name } from './common';
import { stems } from './assets';
import { NavIcon } from './icons';
import { Term } from './HelpCard';
import { tip } from './helpText';
import { openSpace } from './views';
import { heldOrder } from './heldOrder';

type Adversary = View['adversaries'][number];

/** Each adversary's words: its name, its entity (one, many), a line in the story voice,
 * what draws it and what it does. `named`: its count reads "Name: N" (the speculators,
 * Matt 162), not "N crews". */
const ADVERSARY_TEXT: Record<string, { name: string; one: string; many: string; named?: boolean; line: string; draws: string; does: string[] }> = {
  speculators: {
    name: 'Speculators',
    one: 'speculator',
    many: 'speculators',
    named: true,
    line: "Earth's speculators have learned that your money moves markets, and they want a piece of all of it.",
    draws: 'Every credit you earn.',
    does: [
      'Each speculator joins the bursts that pile onto a good you sell, pushing its demand down; more speculators, bigger bursts.',
      'A burst spills onto your other markets too, by a different amount on each; the more speculators, the bigger the spill.',
      'With no speculator here, no burst lands.',
    ],
  },
};

/** "1 day", "12 days". */
function days(n: number): string {
  return `${num(n)} ${n === 1 ? 'day' : 'days'}`;
}

const PORTRAITS = stems(import.meta.glob<string>('../assets/adversaries/*.webp', { eager: true, query: '?url', import: 'default' }));

function text(id: string) {
  return ADVERSARY_TEXT[id] ?? { name: id, one: 'agent', many: 'agents', line: '', draws: '', does: [] };
}

/** "Speculators: 2", "1 crew", "0 crews". */
export function countText(a: Adversary): string {
  const t = text(a.id);
  if (t.named) return `${t.name}: ${a.count}`;
  return `${a.count} ${a.count === 1 ? t.one : t.many}`;
}

/** A percentage a day, to a tenth below 10%. */
function odds(x: string): string {
  return `${small(Number(x) * 100)}% a day`;
}

/** The adversary's portrait (`src/assets/adversaries/<id>.webp`; speculators: Matt's pick 4,
 * huddle, adversary_art_r2); until an adversary's art ships (ATLAS's, the swarm's), the
 * Adversaries nav painting stands in (a placeholder). */
function Portrait({ id }: { id: string }) {
  const src = PORTRAITS[id];
  return (
    <div class="adv-art" data-testid={`adv-art-${id}`} data-placeholder={src ? undefined : ''}>
      {src ? <img src={src} alt="" draggable={false} /> : <NavIcon id="adversaries" />}
    </div>
  );
}

/** The counters the player has unlocked against this adversary: only those, never hints. */
function counters(v: View, id: string): string[] {
  const out: string[] = [];
  if (id === 'speculators') {
    if (v.buildings.some((b) => b.id === 'arbitrage_engine' && b.visible)) out.push('Each Arbitrage Engine drains speculators from every market each day.');
    if (v.commands.some((c) => c.id.startsWith('promote_') && c.unlocked)) {
      out.push('Promoting a good damps the speculators on its market and wins back demand, less the more speculators are here.');
    }
    if (v.research.some((r) => r.id === 'speculator_analysis' && r.done)) out.push('Speculator Analysis: speculators weaken your promotions less.');
  }
  return out;
}

function Card({ v, a }: { v: View; a: Adversary }) {
  const t = text(a.id);
  const list = counters(v, a.id);
  // The bar fills toward the mark the next entity needs; past it, it is full.
  const frac = Number(a.next_mark) > 0 ? Number(a.attention) / Number(a.next_mark) : 0;
  const status = a.count > 0 ? 'Active' : a.building ? 'Gathering' : 'Away';
  return (
    <div class={`adv-card adv-tone-${a.id}`} data-testid={`adversary-${a.id}`} data-count={a.count}>
      <Portrait id={a.id} />
      <div class="adv-body">
        <div class="adv-head">
          {t.named ? (
            <span class="adv-name" data-testid={`adversary-count-${a.id}`}>
              {countText(a)}
            </span>
          ) : (
            <span class="adv-name">{t.name}</span>
          )}
          <span class={`adv-status adv-${status.toLowerCase()}`}>{status}</span>
          {!t.named && (
            <span class="adv-count" data-testid={`adversary-count-${a.id}`}>
              {countText(a)}
            </span>
          )}
        </div>
        <p class="adv-line">{t.line}</p>
        <div class="adv-attention" {...tip(`Attention ${num(a.attention, 0)} of the ${num(a.next_mark, 0)} the next ${t.one} needs`)}>
          <span class="muted">
            <Term id={`attention_${a.id}`} />
          </span>{' '}
          <Bar frac={frac} tone="adv" label={`${num(a.attention, 0)} / ${num(a.next_mark, 0)}`} />
        </div>
        {/* The countdown, always shown (306); with Threat Forecasting, the good leading the
            burst draw so far (it may change before the burst). */}
        <div class="adv-countdown" data-testid={`adversary-countdown-${a.id}`}>
          Next burst in <b>{days(a.countdown)}</b>
        </div>
        {a.forecasting && (
          <div class="adv-forecast" data-testid={`adversary-forecast-${a.id}`}>
            {a.forecast ? (
              <>
                Leading the draw: <ResChip v={v} id={a.forecast} /> {name(v, a.forecast)}
              </>
            ) : (
              <span class="muted">Leading the draw: no shipments since the last burst</span>
            )}
          </div>
        )}
        <div class="adv-odds muted">
          A new {t.one}: {odds(a.arrival_odds)}
          {a.count > 0 && (
            <>
              {' '}
              · drifting away: {odds(a.drift_odds)}
            </>
          )}
          . Attention fades day by day.
        </div>
        <dl class="adv-facts">
          <dt>Drawn by</dt>
          <dd>{t.draws}</dd>
          <dt>What they do</dt>
          <dd>
            {t.does.map((d) => (
              <div key={d}>{d}</div>
            ))}
          </dd>
          {list.length > 0 && (
            <>
              <dt>Counters</dt>
              <dd data-testid={`adversary-counters-${a.id}`}>
                {list.map((d) => (
                  <div key={d}>{d}</div>
                ))}
              </dd>
            </>
          )}
        </dl>
        {a.id === 'speculators' && <SpeculatorPools v={v} />}
      </div>
    </div>
  );
}

/** Each market's speculators, once some market has had them this run (the view sends
 * `null` until then): nothing upcoming is telegraphed. */
function SpeculatorPools({ v }: { v: View }) {
  if (!v.markets.some((m) => m.speculators !== null)) return null;
  return (
    <table class="grid-table" data-testid="speculator-pools">
      <tbody>
        {v.markets.map((m) => (
          <tr key={m.good}>
            <td>
              <ResChip v={v} id={m.good} /> {m.name}
            </td>
            <td>{m.speculators !== null ? `Speculators: ${small(m.speculators)}` : 'none seen'}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** The Adversaries view: a card for each adversary seen in the career, kept (at 0) once
 * seen; nothing unseen is telegraphed (ui.md). 418: the cards whose status reads Active
 * come first (scouts here, ATLAS has noticed you, an adversary's count above 0), then the
 * rest; each group keeps the standing order (the swarm, ATLAS, then the engine's list).
 * 429: while the pointer is over the panel the cards keep their places (a card turning Active
 * or Away would move another under the pointer: ATLAS's buttons at 10x); the order catches up
 * when the pointer leaves. */
export function Adversaries({ v }: { v: View }) {
  // The order shown while the pointer is over the panel; null when it is not.
  const held = useRef<string[] | null>(null);
  const [, redraw] = useState(0);
  const cards: { key: string; active: boolean; card: ComponentChildren }[] = [];
  if (v.swarm) cards.push({ key: 'swarm', active: v.swarm.scouts.length > 0, card: <SwarmCard v={v} /> });
  if (v.atlas) cards.push({ key: 'atlas', active: v.atlas.noticed, card: <AtlasCard v={v} /> });
  for (const a of v.adversaries) if (a.seen) cards.push({ key: a.id, active: a.count > 0, card: <Card v={v} a={a} /> });
  const sorted = [...cards.filter((c) => c.active), ...cards.filter((c) => !c.active)].map((c) => c.key);
  const order = heldOrder(sorted, held.current);
  if (held.current) held.current = order;
  const byKey = new Map(cards.map((c) => [c.key, c.card]));
  return (
    <div
      class="panel"
      data-panel="adversaries"
      onPointerEnter={() => (held.current = order)}
      // Redrawn on the leave: a paused game would not redraw it.
      onPointerLeave={() => {
        held.current = null;
        redraw((n) => n + 1);
      }}
    >
      <PanelHeader title="Adversaries" help="adversaries.intro" />
      {order.map((k) => (
        <Fragment key={k}>{byKey.get(k)}</Fragment>
      ))}
    </div>
  );
}

/** The swarm's card (225), from the career's first scout: its scouts here, its intel rank
 * and what that does. The swarm has no Attention: its scouts come on
 * the calendar (docs/rules/scouts.md). */
function SwarmCard({ v }: { v: View }) {
  const sw = v.swarm!;
  const here = sw.scouts.length;
  return (
    <div class="adv-card adv-tone-swarm" data-testid="adversary-swarm" data-count={here}>
      <Portrait id="swarm" />
      <div class="adv-body">
        <div class="adv-head">
          <span class="adv-name">The swarm's scouts</span>
          <span class={`adv-status adv-${here > 0 ? 'active' : 'away'}`}>{here > 0 ? 'Active' : 'Away'}</span>
          <span class="adv-count">
            {here} {here === 1 ? 'scout' : 'scouts'}
          </span>
        </div>
        <p class="adv-line">
          <PanelLine id="adversaries.swarm" />
        </p>
        <div class="adv-intel" data-testid="adversary-swarm-intel">
          <span class="muted">
            <Term id="intel" />
          </span>{' '}
          rank <b>{sw.rank}</b>: swarm ships {mult(sw.strength)} against human ships
        </div>
        <dl class="adv-facts">
          <dt>Comes</dt>
          <dd data-testid="adversary-swarm-comes">
            In flights on the calendar, from {calendarDateText(sw.first_flight_day, v.saga.start_year, v.saga.days_per_year)} until the arrival.
          </dd>
          <dt>What they do</dt>
          <dd>
            <div>Each scout here raises the swarm's intel every day; each intel rank makes swarm ships stronger against human ships, the arrival's included.</div>
            <div>A scout that isn't destroyed within {sw.escape_years} years teleports away.</div>
          </dd>
          <dt>Counters</dt>
          <dd>
            Build warships earlier in the timeline. Earth's warships hunt them on their own (see{' '}
            <button type="button" class="link" data-testid="adversary-swarm-space" {...tip('Open Space')} onClick={openSpace}>
              Space
            </button>
            ).
          </dd>
        </dl>
      </div>
    </div>
  );
}

/** ATLAS's actions in words (306): his countdown here, and the `atlas_next` reading's label
 * (ProgramLogic.tsx). */
export const ATLAS_ACTIONS: Record<AtlasAction, string> = {
  land_rush: 'Land rush',
  grid_disruption: 'Grid disruption',
  lunar_fracking: 'Lunar fracking',
};

/** ATLAS's card (306), from his meeting in the career: his Attention (no entities, no
 * mark), his countdown, the forecast with Threat Forecasting (nothing without: no hints),
 * his effects now and the appeasement control. */
function AtlasCard({ v }: { v: View }) {
  const a = v.atlas!;
  const next = a.next_action ? `${ATLAS_ACTIONS[a.next_action]}${a.next_target ? `: ${name(v, a.next_target)}` : ''}` : null;
  return (
    <div class="adv-card adv-tone-atlas" data-testid="adversary-atlas" data-acted={a.acted}>
      <Portrait id="atlas" />
      <div class="adv-body">
        <div class="adv-head">
          <span class="adv-name">ATLAS</span>
          <span class={`adv-status adv-${a.noticed ? 'active' : 'away'}`}>{a.noticed ? 'Active' : 'Away'}</span>
        </div>
        <p class="adv-line">
          A rival mining AI driven purely to maximize returns.{a.noticed ? ' He has judged you a rival big enough to get in the way.' : ''}
        </p>
        <div class="adv-attention">
          <span class="muted">
            <Term id="attention_atlas" />
          </span>{' '}
          <b class="num">{num(a.attention, 0)}</b>
          {Number(a.calm) > 0 && <span class="muted"> (of {num(a.strength, 0)}, {num(Number(a.calm) * 100, 0)}% held off by your Insight)</span>}
        </div>
        <div class="muted" data-testid="atlas-notice">
          {a.noticed
            ? `He noticed you this timeline. Land owned: ${num(a.land_owned, 0)}; he grows stronger the further past ${num(a.wake_land, 0)} it goes.`
            : `He notices you once you own more than ${num(a.notice_land, 0)} land in a timeline (now ${num(a.land_owned, 0)}).`}
        </div>
        {/* "Next action in N days" (306), only while he is counting down (377). */}
        {a.countdown !== null && (
          <div class="adv-countdown" data-testid="atlas-countdown">
            Next action in {days(a.countdown)}
          </div>
        )}
        {a.forecasting && (
          <div class="adv-forecast" data-testid="atlas-forecast">
            Next: {next ?? <span class="muted">not chosen yet</span>}
          </div>
        )}
        <dl class="adv-facts">
          <dt>Drawn by</dt>
          <dd>Land owned past {num(a.wake_land, 0)}, once he has noticed you.</dd>
          <dt>What he does</dt>
          <dd data-testid="atlas-effects">
            <div>
              {/* Through the long fade a tiny effect reads "<0.1" / "under 1%", never "+0" / "0%". */}
              Land rush: land costs more{Number(a.land_rush) > 0 ? ` (now +${small(a.land_rush)} credits)` : ''}.
            </div>
            <div>
              Grid disruption: drains a share of your energy output every day
              {Number(a.grid_drain) > 0 ? ` (now ${Number(a.grid_drain) * 100 < 0.5 ? 'under 1%' : `${num(Number(a.grid_drain) * 100, 0)}%`})` : ''}.
            </div>
            <div>Lunar fracking: shuts down part of one of your building types for a while.</div>
            {a.fracks
              .filter((f) => f.copies > 0)
              .map((f, i) => (
                <div key={i} class="muted">
                  {/* As the activity line has it: "6 Refinery copies off for 2,318 days". */}
                  {f.copies} {name(v, f.building)} {f.copies === 1 ? 'copy' : 'copies'} off for {days(f.days)}
                </div>
              ))}
          </dd>
          <dt>Appeasement</dt>
          <dd>
            <AtlasRate v={v} a={a} />
          </dd>
        </dl>
      </div>
    </div>
  );
}

/** ATLAS's daily Insight rate (306): a slider from 0 to the most allowed and "Match" (377)
 * (pay what he asks, the default); until Insight opens, the requirement in its place. */
function AtlasRate({ v, a }: { v: View; a: AtlasView }) {
  const [draft, setDraft] = useState<number | null>(null);
  const max = Number(a.max_rate);
  const s = a.settled;
  const settled = Number(s.ask) > 0 || Number(s.paid) > 0;
  return (
    <div class="atlas-rate" data-testid="atlas-rate">
      <div>
        He can be placated by providing him <ResChip v={v} id="insight" /> <b class="num">{num(a.ask, 2)}</b> {name(v, 'insight')} a day.
      </div>
      {a.rate_blocked ? (
        <div class="muted" data-testid="atlas-rate-blocked">
          {a.rate_blocked}
        </div>
      ) : (
        <>
          <div class="atlas-rate-control">
            <input
              type="range"
              aria-label="Insight a day for ATLAS"
              min={0}
              max={max}
              step={max > 0 ? max / 100 : 1}
              // While dragged, the thumb holds the draft against the daily redraws.
              value={draft ?? Number(a.rate)}
              disabled={max <= 0}
              onInput={(ev) => setDraft(Number(ev.currentTarget.value))}
              onChange={(ev) => {
                setDraft(null);
                // Six places, as the engine reads a number (as the project rates).
                const next = Math.max(0, Math.min(max, Number(ev.currentTarget.value)));
                act({ type: 'set_atlas_rate', rate: next.toFixed(6) });
              }}
            />
            <button type="button" disabled={a.rate_set === null} {...tip('Pay what he asks each day')} onClick={() => act({ type: 'set_atlas_rate' })}>
              Match
            </button>
          </div>
          <div>
            Paying <b class="num">{num(a.rate, 2)}</b> a day. Owed now:{' '}
            <span class="num">{num(a.owed, 2)}</span>, taken from your next Insight (paid so far: <span class="num">{num(a.paid, 2)}</span>).
          </div>
        </>
      )}
      {settled && (
        <div class="muted" data-testid="atlas-settled">
          Last settled ({s.days} {s.days === 1 ? 'day' : 'days'}): paid {num(s.paid, 2)} of {num(s.ask, 2)} asked, holding off {num(Number(s.calm) * 100, 0)}% of
          his strength until the next settles.
        </div>
      )}
    </div>
  );
}

/** The left column's Adversaries block: icon, name and countdown for each adversary seen
 * (306: the countdown is always shown once seen) and ATLAS once met, the swarm's scouts while
 * any is here; a click opens the view. Nothing when none qualifies. */
export function AdversaryTracker({ v, open }: { v: View; open: (id: string) => void }) {
  const rows = v.adversaries.filter((a) => a.seen);
  const scouts = v.swarm?.scouts.length ?? 0;
  const atlas = v.atlas;
  if (rows.length === 0 && scouts === 0 && !atlas) return null;
  return (
    <Section title="Adversaries" testid="adversary-tracker">
      {scouts > 0 && (
        <button type="button" class="adv-row adv-tone-swarm" data-adversary="swarm" {...tip('Open Space')} onClick={() => open('space')}>
          <span class="adv-row-icon">
            <NavIcon id="space" />
          </span>
          <span class="adv-row-name">Scouts</span>
          <span class="adv-row-count num">{scouts}</span>
        </button>
      )}
      {rows.map((a) => (
        <button type="button" key={a.id} class={`adv-row adv-tone-${a.id}`}data-adversary={a.id} {...tip('Open Adversaries')} onClick={() => open('adversaries')}>
          <span class="adv-row-icon">{PORTRAITS[a.id] ? <img src={PORTRAITS[a.id]} alt="" width={18} height={18} /> : <NavIcon id="adversaries" />}</span>
          <span class="adv-row-name">{text(a.id).named ? `${text(a.id).name}:` : text(a.id).name}</span>
          <span class="adv-row-count num">{text(a.id).named ? a.count : countText(a)}</span>
          <span class="adv-row-when muted" {...tip('Days to the next burst')}>
            burst in {a.countdown} d
          </span>
        </button>
      ))}
      {atlas && (
        <button type="button" class="adv-row adv-tone-atlas" data-adversary="atlas" {...tip('Open Adversaries')} onClick={() => open('adversaries')}>
          <span class="adv-row-icon">{PORTRAITS.atlas ? <img src={PORTRAITS.atlas} alt="" width={18} height={18} /> : <NavIcon id="adversaries" />}</span>
          <span class="adv-row-name">ATLAS</span>
          <span class="adv-row-count num" {...tip('Days to his next action')}>
            {atlas.countdown === null ? '–' : `${atlas.countdown} d`}
          </span>
        </button>
      )}
    </Section>
  );
}
