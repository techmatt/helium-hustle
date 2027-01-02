// The adversaries: the Adversaries view (one card per adversary seen in the career) and
// the left column's tracker (a row for the speculators once seen, for ATLAS and CIPHER once
// met and for the scouts here). The engine counts (docs/rules/speculators.md, atlas.md, cipher.md,
// scouts.md); this file only words and lays out what the view sends. The card bodies:
// `SpeculatorsCard.tsx`, `AtlasCard.tsx`, `CipherCard.tsx`.

import { Fragment, type ComponentChildren } from 'preact';
import { useRef, useState } from 'preact/hooks';
import type { View } from '../engine';
import { intelMult, yearOf } from '../format';
import { AtlasBody } from './AtlasCard';
import { CipherBody } from './CipherCard';
import { SpeculatorsBody } from './SpeculatorsCard';
import { AdvStatus, PanelHeader, PanelLine, Section } from './common';
import { PORTRAITS, Portrait, adversaryName, toneOf } from './adversaryLook';
import { NavIcon } from './icons';
import { Term } from './HelpCard';
import { tip } from './helpText';
import { openSpace } from './views';
import { heldOrder } from './heldOrder';
import { speculatorsHere } from './speculatorText';
import { panelText } from '../panelText';

/** The speculators' card (483), once a wave has landed in the career. */
function SpeculatorsCard({ v }: { v: View }) {
  return (
    <div class="adv-card" style={toneOf('speculators')} data-testid="adversary-speculators">
      <Portrait id="speculators" />
      <SpeculatorsBody v={v} />
    </div>
  );
}

/** The Adversaries view: a card for each adversary seen in the career, kept once seen;
 * nothing unseen is telegraphed (ui.md). 418: the cards whose status reads Active come first
 * (scouts here, ATLAS has noticed you, speculators on some market), then the rest; each group
 * keeps the standing order (the swarm, ATLAS, CIPHER, the speculators).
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
  if (v.cipher) cards.push({ key: 'cipher', active: v.cipher.noticed && !v.cipher.ended, card: <CipherCard v={v} /> });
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

/** The swarm's card (225), from the career's first scout or timeline 1's end: its scouts here, its intel rank
 * and what that does. Its scouts come on the calendar (docs/rules/scouts.md). */
function SwarmCard({ v }: { v: View }) {
  const sw = v.swarm!;
  const here = sw.scouts.length;
  return (
    <div class="adv-card" style={toneOf('swarm')} data-testid="adversary-swarm" data-count={here}>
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
        <div data-testid="adversary-swarm-intel">
          <PanelLine id={sw.battle.begun ? 'adversaries.intel_rank_arrived' : 'adversaries.intel_rank'} vars={{ intel: <span class="muted">
            <Term id="intel" />
          </span>, rank: <b>{sw.rank}</b>, strength: `×${intelMult(sw.strength)}` }} /></div>
        <dl class="adv-facts">
          <dt>Comes</dt>
          <dd data-testid="adversary-swarm-comes"><PanelLine id="adversaries.scout_flights" vars={{ year: yearOf(sw.first_flight_day, v.saga.start_year, v.saga.days_per_year) }} /></dd>
          <dt><PanelLine id="adversaries.what_they_do" /></dt>
          <dd><PanelLine id="adversaries.scout_intel" vars={{ most: sw.scouts_max }} /></dd>
          <dt>Counters</dt>
          <dd><PanelLine id="adversaries.scout_hunt" vars={{ space: <button type="button" class="link" data-testid="adversary-swarm-space" {...tip(panelText('adversaries.open_space'))} onClick={openSpace}>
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
    <div class="adv-card" style={toneOf('atlas')} data-testid="adversary-atlas" data-acted={v.atlas!.acted}>
      <Portrait id="atlas" />
      <AtlasBody v={v} />
    </div>
  );
}

/** CIPHER's card (666), from his meeting in the career. */
function CipherCard({ v }: { v: View }) {
  return (
    <div class="adv-card" style={toneOf('cipher')} data-testid="adversary-cipher" data-hacked={v.cipher!.hacked}>
      <Portrait id="cipher" />
      <CipherBody v={v} />
    </div>
  );
}

/** A tracker row that opens the Adversaries view: portrait, name and a number (null: a dash), the
 * days to what comes next, or the processors CIPHER holds, worded by `when` on hover. */
function TrackerRow({ id, count, when, open }: { id: string; count: string | null; when: string; open: (id: string) => void }) {
  return (
    <button type="button" class="adv-row" style={toneOf(id)} data-adversary={id} {...tip(panelText('adversaries.open'))} onClick={() => open('adversaries')}>
      <span class="adv-row-icon">{PORTRAITS[id] ? <img src={PORTRAITS[id]} alt="" width={18} height={18} /> : <NavIcon id="adversaries" />}</span>
      <span class="adv-row-name">{adversaryName(id)}</span>
      <span class="adv-row-count num" {...tip(when)}>
        {count ?? '–'}
      </span>
    </button>
  );
}

const daysTo = (n: number | null) => (n === null ? null : `${n} d`);

/** The left column's Adversaries block: icon, name and countdown for the speculators once seen
 * (306: the countdown is always shown once seen) and ATLAS once met, CIPHER once met with the
 * processors he holds or the days his ransom has left (666), the swarm's scouts while any is here; a click opens the view. Nothing when none qualifies. */
export function AdversaryTracker({ v, open }: { v: View; open: (id: string) => void }) {
  const scouts = v.swarm?.scouts.length ?? 0;
  if (!v.speculators && scouts === 0 && !v.atlas && !v.cipher) return null;
  return (
    <Section title="Adversaries" testid="adversary-tracker">
      {scouts > 0 && (
        <button type="button" class="adv-row" style={toneOf('swarm')} data-adversary="swarm" {...tip(panelText('adversaries.open_space'))} onClick={() => open('space')}>
          <span class="adv-row-icon">
            <NavIcon id="space" />
          </span>
          <span class="adv-row-name">Scouts</span>
          <span class="adv-row-count num">{scouts}</span>
        </button>
      )}
      {v.speculators && <TrackerRow id="speculators" count={daysTo(v.speculators.countdown)} when={panelText('adversaries.wave_days')} open={open} />}
      {v.atlas && <TrackerRow id="atlas" count={daysTo(v.atlas.countdown)} when={panelText('adversaries.action_days')} open={open} />}
      {v.cipher && <TrackerRow id="cipher" count={v.cipher.ransom_left > 0 ? daysTo(v.cipher.ransom_left) : v.cipher.hacked > 0 ? `⚙${v.cipher.hacked}` : null} when={panelText(v.cipher.ransom_left > 0 ? 'adversaries.ransom_days' : 'adversaries.hacked_processors')} open={open} />}
    </Section>
  );
}
