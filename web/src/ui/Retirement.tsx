// The Retirement panel: this run's totals, the next run's bonuses and the Retire button.
// Shows what the view has.

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import type { Fx, View } from '../engine';
import { capitalize, mult, num, perDay, resistanceText, runDateText, signed } from '../format';
import { runKey } from '../freshKeys';
import { act, type Store } from '../store';
import { PanelHeader, PanelLine, Rows, Section, navShown, panelText } from './common';
import { andList, trackNames } from './earthTechData';
import { Chip } from './icons';
import { retireHoverProps, setRetireHover, useRetireHoverCleared } from './retireHover';

function changeText(now: Fx, next: Fx, fmt: (x: Fx) => string): string {
  return Number(now) === Number(next) ? fmt(next) : `${fmt(now)} → ${fmt(next)}`;
}

export function NextRunRows({ v }: { v: View }) {
  const c = v.career;
  const n = v.next_run;
  const rows: [ComponentChildren, string][] = [
    ['Starting credits', changeText(c.starting_credits, n.starting_credits, (x) => num(x))],
    // 371: boredom resistance, from the career's longest run (kept through falls).
    [
      'Longest run',
      c.best_run_days === n.best_run_days
        ? resistanceText(n.best_run_days, n.boredom_resistance, v.saga.days_per_year)
        : `${resistanceText(c.best_run_days, c.boredom_resistance, v.saga.days_per_year)} → ${resistanceText(n.best_run_days, n.boredom_resistance, v.saga.days_per_year)}`,
    ],
  ];
  if (Number(n.buy_power_mult) !== 1) rows.push(['Buy Power scaling', changeText(c.buy_power_mult, n.buy_power_mult, mult)]);
  // A carried score either way once Ideologies is open: a negative one costs (m below 1;
  // 134: only scores above 0 were listed, and before the panel opened too).
  for (const a of navShown(v, 'ideologies') ? n.ideology : []) {
    if (signed(a.score) !== '0') rows.push([
      <>
        <Chip id={a.axis} title={capitalize(a.axis)} /> {capitalize(a.axis)} carried
      </>,
      `score ${signed(a.score)} (rank ${signed(a.rank)})`,
    ]);
  }
  return <Rows rows={rows} />;
}

/** What a retirement keeps (357, Matt): `retirement.carries_over`'s items, one bullet each
 * (split at "; "), Programming once Programs is open; 429 (Matt): the Cortex's and Earth
 * Tech's bullets, each once its view is open. */
function CarriesOver({ v }: { v: View }) {
  const items = panelText('retirement.carries_over', {
    programming: navShown(v, 'programs') ? 'Programming' : '',
    cortex: navShown(v, 'cortex') ? panelText('retirement.carries_cortex') : '',
    earth_tech: navShown(v, 'earth_lab') ? panelText('retirement.carries_earth_tech') : '',
  })
    .split('; ')
    .map((x) => x.trim())
    .filter((x) => x.length > 0);
  return (
    <ul class="carries-over" data-testid="carries-over">
      {items.map((x) => (
        <li key={x}>{x}</li>
      ))}
    </ul>
  );
}

/** What Earth's scientists do through the gap (444, Matt): the ticked tracks with some Focus
 * held, else an even split; the engine says which. Nothing when a retirement costs no days. */
function GapResearch({ v }: { v: View }) {
  const et = v.earth_tech;
  if (!et?.gap || et.gap.tracks.length === 0) return null;
  const tracks = andList(trackNames(et, et.gap.tracks));
  return (
    <p class="small" data-testid="gap-research">
      <PanelLine id={et.gap.focused ? 'retirement.gap_focused' : 'retirement.gap_even'} vars={{ tracks }} />
    </p>
  );
}

export function Retirement({ s }: { s: Store }) {
  const v = s.view;
  // The run the confirm was opened in: a run that ended meanwhile (boredom) drops it, so
  // a stale "Yes, retire" can't end the next run on its first day.
  const [confirmRun, setConfirmRun] = useState<string | null>(null);
  const confirming = confirmRun === runKey(v);
  useRetireHoverCleared();
  // The button under the pointer is replaced, and no mouseleave fires: clear the preview.
  const setConfirming = (on: boolean) => {
    setConfirmRun(on ? runKey(v) : null);
    setRetireHover(false);
  };
  return (
    <div class="panel" data-panel="retirement">
      <PanelHeader title="Retirement" help="retirement.intro" />
      <Section title={`This run (${runDateText(v, v.day)})`}>
        <Rows
          rows={[
            ['Credits earned', num(v.run_stats.credits_earned)],
            ['Shipments completed', v.run_stats.shipments],
            ['Buildings built', v.run_stats.buildings_built],
            ['Peak energy production', perDay(v.run_stats.peak_energy)],
            ['Research completed', v.run_stats.research_completed],
            // The day being run counts, as the header's date and the run-length achievements do.
            ['Run length', `${num(v.day + 1)} ${v.day + 1 === 1 ? 'day' : 'days'}`],
          ]}
        />
      </Section>
      <Section title="Next run bonuses (if you retire now)">
        <NextRunRows v={v} />
      </Section>
      <Section title="What carries over">
        <CarriesOver v={v} />
        <GapResearch v={v} />
      </Section>
      {!confirming ? (
        <button type="button" class="big" data-testid="retire" disabled={!v.can_retire} onClick={() => setConfirming(true)} {...retireHoverProps}>
          Retire Now
        </button>
      ) : (
        <div class="confirm">
          <span>Retire and start run {v.run + 1}?</span>
          <button
            type="button"
            class="big danger"
            data-testid="retire-confirm"
            disabled={!v.can_retire}
            {...retireHoverProps}
            onClick={() => {
              setConfirming(false);
              setRetireHover(false);
              act({ type: 'retire' });
            }}
          >
            Yes, retire
          </button>
          <button type="button" onClick={() => setConfirming(false)}>
            Cancel
          </button>
        </div>
      )}
      {s.cheatsEnabled && <TestModes v={v} />}
    </div>
  );
}

/** Cheats only (256): Sandbox, the base's economy on its own, off the clock. */
function TestModes({ v }: { v: View }) {
  return (
    <div class="test-modes" data-testid="test-modes">
      <h3>Test modes</h3>
      <label>
        <input
          type="checkbox"
          id="sandbox-toggle"
          checked={v.sandbox}
          onChange={(e) => act({ type: 'cheat', cheat: { kind: 'sandbox', on: (e.target as HTMLInputElement).checked } })}
        />{' '}
        Sandbox run
      </label>
      <p class="muted">
        <PanelLine id="retirement.sandbox" />
      </p>
    </div>
  );
}
