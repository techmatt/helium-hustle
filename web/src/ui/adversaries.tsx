// The adversaries: the Adversaries view (one card per adversary seen in the career) and
// the left column's tracker (a row for the speculators once seen, for ATLAS once met and for
// the scouts here). The engine counts (docs/rules/speculators.md, atlas.md, scouts.md); this
// file only words and lays out what the view sends. The speculators' and ATLAS's card bodies:
// `SpeculatorsCard.tsx`, `AtlasCard.tsx`.

import { Fragment, type ComponentChildren } from 'preact';
import { useRef, useState } from 'preact/hooks';
import type { View } from '../engine';
import { calendarDateText, intelMult } from '../format';
import { AtlasBody } from './AtlasCard';
import { SpeculatorsBody } from './SpeculatorsCard';
import { AdvStatus, PanelHeader, PanelLine, Section } from './common';
import { stems } from './assets';
import { NavIcon } from './icons';
import { Term } from './HelpCard';
import { tip } from './helpText';
import { openSpace } from './views';
import { heldOrder } from './heldOrder';
import { speculatorsHere } from './speculatorText';
import { panelText } from '../panelText';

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

/** The speculators' card (483), once a wave has landed in the career. */
function SpeculatorsCard({ v }: { v: View }) {
  return (
    <div class="adv-card adv-tone-speculators" data-testid="adversary-speculators">
      <Portrait id="speculators" />
      <SpeculatorsBody v={v} />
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
          <span class="adv-name"><PanelLine id="adversaries.scouts_title" /></span>
          <AdvStatus active={here > 0} />
          <span class="adv-count">
            {here} {here === 1 ? 'scout' : 'scouts'}
          </span>
        </div>
        <p class="adv-line">
          <PanelLine id="adversaries.swarm" />
        </p>
        <div class="adv-intel" data-testid="adversary-swarm-intel">
          <PanelLine id="adversaries.intel_rank" vars={{ intel: <span class="muted">
            <Term id="intel" />
          </span>, rank: <b>{sw.rank}</b>, strength: `×${intelMult(sw.strength)}` }} /></div>
        <dl class="adv-facts">
          <dt>Comes</dt>
          <dd data-testid="adversary-swarm-comes"><PanelLine id="adversaries.scout_flights" vars={{ year: calendarDateText(sw.first_flight_day, v.saga.start_year, v.saga.days_per_year) }} /></dd>
          <dt><PanelLine id="adversaries.what_they_do" /></dt>
          <dd>
            <div><PanelLine id="adversaries.scout_intel" /></div>
            <div><PanelLine id="adversaries.scout_escape" vars={{ years: sw.escape_years }} /></div>
          </dd>
          <dt>Counters</dt>
          <dd><PanelLine id={v.fleet_mix?.own_open ? 'adversaries.scout_hunt' : 'adversaries.scout_hunt_earth'} vars={{ space: <button type="button" class="link" data-testid="adversary-swarm-space" {...tip(panelText('adversaries.open_space'))} onClick={openSpace}>
              Space
            </button> }} /></dd>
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
    <button type="button" class={`adv-row adv-tone-${id}`} data-adversary={id} {...tip(panelText('adversaries.open'))} onClick={() => open('adversaries')}>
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
        <button type="button" class="adv-row adv-tone-swarm" data-adversary="swarm" {...tip(panelText('adversaries.open_space'))} onClick={() => open('space')}>
          <span class="adv-row-icon">
            <NavIcon id="space" />
          </span>
          <span class="adv-row-name">Scouts</span>
          <span class="adv-row-count num">{scouts}</span>
        </button>
      )}
      {v.speculators && <CountdownRow id="speculators" label="Speculators" countdown={v.speculators.countdown} when={panelText('adversaries.wave_days')} open={open} />}
      {v.atlas && <CountdownRow id="atlas" label="ATLAS" countdown={v.atlas.countdown} when={panelText('adversaries.action_days')} open={open} />}
    </Section>
  );
}
