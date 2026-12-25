// The adversaries: the Adversaries view (one card per adversary seen in the career) and
// the left column's tracker (a row for the speculators once seen, for ATLAS once met and for
// the scouts here). The engine counts (docs/rules/speculators.md, atlas.md, scouts.md); this
// file only words and lays out what the view sends (`speculatorText.ts`: the speculators'
// sentences).

import { Fragment, type ComponentChildren } from 'preact';
import { useRef, useState } from 'preact/hooks';
import type { View } from '../engine';
import { calendarDateText, daysText as days, mult, num, small } from '../format';
import { AtlasBody } from './AtlasCard';
import { PanelHeader, PanelLine, ResChip, Section, name } from './common';
import { stems } from './assets';
import { NavIcon } from './icons';
import { Term } from './HelpCard';
import { tip } from './helpText';
import { openSpace } from './views';
import { heldOrder } from './heldOrder';
import { crowdText, leaveText, promoteText, speculatorsHere, waveText } from './speculatorText';

const PORTRAITS = stems(import.meta.glob<string>('../assets/adversaries/*.webp', { eager: true, query: '?url', import: 'default' }));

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

/** The counters the player has unlocked against the speculators: only those, never hints. */
function counters(v: View): string[] {
  const out: string[] = [];
  if (v.buildings.some((b) => b.id === 'arbitrage_engine' && b.visible)) out.push('Each working Arbitrage Engine removes speculators from every market each day.');
  // 485: a Promote answers the player's own launches; only the Rhetoric talent makes it a counter.
  if (Number(v.speculators!.promote_removed) > 0 && v.commands.some((c) => c.id.startsWith('promote_') && c.unlocked)) out.push(promoteText(v.speculators!));
  if (v.research.some((r) => r.id === 'speculator_analysis' && r.done)) out.push('Speculator Analysis makes each Arbitrage Engine remove more speculators.');
  return out;
}

/** The speculators' card (483), once a wave has landed in the career: the countdown, with
 * Threat Forecasting the next wave as it stands today, and once a wave has landed this run
 * each market's speculators and how they leave. */
function SpeculatorsCard({ v }: { v: View }) {
  const s = v.speculators!;
  const here = speculatorsHere(s);
  const list = counters(v);
  const w = s.forecast;
  return (
    <div class="adv-card adv-tone-speculators" data-testid="adversary-speculators">
      <Portrait id="speculators" />
      <div class="adv-body">
        <div class="adv-head">
          <span class="adv-name">Speculators</span>
          <span class={`adv-status adv-${here ? 'active' : 'away'}`}>{here ? 'Active' : 'Away'}</span>
        </div>
        <p class="adv-line">Earth's speculators have learned that your money moves markets, and they want a piece of all of it.</p>
        <div class="adv-countdown" data-testid="speculators-countdown" data-days={s.countdown}>
          Next wave in <b>{days(s.countdown)}</b>
        </div>
        {w && (
          <div class="adv-forecast" data-testid="speculators-forecast" data-lands={w.lands}>
            {waveText(w, v.saga.days_per_year, v.day)}
            {w.lands && (
              <div class="adv-split" data-testid="speculators-split">
                {w.split.map((x) => (
                  <span key={x.good}>
                    {small(x.speculators)} to <ResChip v={v} id={x.good} /> {name(v, x.good)}
                  </span>
                ))}
              </div>
            )}
          </div>
        )}
        {s.landed && (
          <div class="adv-markets" data-testid="speculators-markets">
            {s.markets.map((m) => (
              <div key={m.good} data-good={m.good} data-speculators={small(m.speculators)}>
                <ResChip v={v} id={m.good} /> {crowdText(name(v, m.good), m)}
              </div>
            ))}
          </div>
        )}
        <dl class="adv-facts">
          <dt>Drawn by</dt>
          <dd>The credits you earn.{w ? ` One speculator comes for every ${num(w.per_speculator)} of them${Number(w.mult) < 1 ? ', before your talents make the wave smaller' : ''}.` : ' The more you earn, the bigger the next wave.'}</dd>
          <dt>What they do</dt>
          <dd>
            <div>A wave comes every {days(s.every)}. Some of it goes to every market, and more goes to the goods whose launches have paid you most since the last wave.</div>
            <div>The more speculators are on a market, the less its good pays.</div>
          </dd>
          {s.landed && (
            <>
              <dt>How they leave</dt>
              <dd data-testid="speculators-leave">{leaveText(s)}</dd>
            </>
          )}
          {list.length > 0 && (
            <>
              <dt>Counters</dt>
              <dd data-testid="speculators-counters">
                {list.map((d) => (
                  <div key={d}>{d}</div>
                ))}
              </dd>
            </>
          )}
        </dl>
      </div>
    </div>
  );
}

/** The Adversaries view: a card for each adversary seen in the career, kept once seen;
 * nothing unseen is telegraphed (ui.md). 418: the cards whose status reads Active come first
 * (scouts here, ATLAS has noticed you, speculators on some market), then the rest; each group
 * keeps the standing order (the swarm, ATLAS, the speculators).
 * 429: while the pointer is over the panel the cards keep their places (a card turning Active
 * or Away would move another under the pointer: ATLAS's slider at 10x); the order catches up
 * when the pointer leaves. */
export function Adversaries({ v }: { v: View }) {
  // The order shown while the pointer is over the panel; null when it is not.
  const held = useRef<string[] | null>(null);
  const [, redraw] = useState(0);
  const cards: { key: string; active: boolean; card: ComponentChildren }[] = [];
  if (v.swarm) cards.push({ key: 'swarm', active: v.swarm.scouts.length > 0, card: <SwarmCard v={v} /> });
  if (v.atlas) cards.push({ key: 'atlas', active: v.atlas.noticed, card: <AtlasCard v={v} /> });
  if (v.speculators) cards.push({ key: 'speculators', active: speculatorsHere(v.speculators), card: <SpeculatorsCard v={v} /> });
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
 * and what that does. Its scouts come on the calendar (docs/rules/scouts.md). */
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

/** ATLAS's card (306, 477), from his meeting in the career. */
function AtlasCard({ v }: { v: View }) {
  return (
    <div class="adv-card adv-tone-atlas" data-testid="adversary-atlas" data-acted={v.atlas!.acted}>
      <Portrait id="atlas" />
      <AtlasBody v={v} />
    </div>
  );
}

/** A tracker row that opens the Adversaries view: portrait, name and the days to what comes
 * next (null: a dash), worded by `when` on hover. */
function CountdownRow({ id, label, countdown, when, open }: { id: string; label: string; countdown: number | null; when: string; open: (id: string) => void }) {
  return (
    <button type="button" class={`adv-row adv-tone-${id}`} data-adversary={id} {...tip('Open Adversaries')} onClick={() => open('adversaries')}>
      <span class="adv-row-icon">{PORTRAITS[id] ? <img src={PORTRAITS[id]} alt="" width={18} height={18} /> : <NavIcon id="adversaries" />}</span>
      <span class="adv-row-name">{label}</span>
      <span class="adv-row-count num" {...tip(when)}>
        {countdown === null ? '–' : `${countdown} d`}
      </span>
    </button>
  );
}

/** The left column's Adversaries block: icon, name and countdown for the speculators once seen
 * (306: the countdown is always shown once seen) and ATLAS once met, the swarm's scouts while
 * any is here; a click opens the view. Nothing when none qualifies. */
export function AdversaryTracker({ v, open }: { v: View; open: (id: string) => void }) {
  const scouts = v.swarm?.scouts.length ?? 0;
  if (!v.speculators && scouts === 0 && !v.atlas) return null;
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
      {v.speculators && <CountdownRow id="speculators" label="Speculators" countdown={v.speculators.countdown} when="Days to their next wave" open={open} />}
      {v.atlas && <CountdownRow id="atlas" label="ATLAS" countdown={v.atlas.countdown} when="Days to his next action" open={open} />}
    </Section>
  );
}
