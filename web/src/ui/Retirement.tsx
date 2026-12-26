// The Retirement panel: this run's totals, the next run's bonuses and the Retire button.
// Shows what the view has.

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import type { Fx, StartRow, View } from '../engine';
import { andList, capitalize, held, mult, num, perDay, resistanceText, runDateText, sharePercent, signed, uptimeDays, uptimeText } from '../format';
import { runKey } from '../freshKeys';
import { act, nextStart, type Store } from '../store';
import { PanelHeader, PanelLine, ResChip, Rows, Section, modText, navShown } from './common';
import { trackNames } from './earthTechData';
import { Chip } from './icons';
import { tip } from './helpText';
import { retireHoverProps, setRetireHover, useRetireHoverCleared } from './retireHover';
import { panelText } from '../panelText';

function changeText(now: Fx, next: Fx, fmt: (x: Fx) => string): string {
  return Number(now) === Number(next) ? fmt(next) : `${fmt(now)} → ${fmt(next)}`;
}

function NextRunRows({ v }: { v: View }) {
  const c = v.career;
  const n = v.next_run;
  const longest = (x: { best_run_days: number; boredom_resistance: Fx }) => (
    <span {...tip(`${uptimeDays(x.best_run_days)}\n${n.resistance_hint}`)}>{resistanceText(x.best_run_days, x.boredom_resistance, v.saga.days_per_year)}</span>
  );
  const rows: [ComponentChildren, ComponentChildren][] = [
    // 371: boredom resistance, from the career's longest run (kept through falls).
    [
      'Longest run',
      c.best_run_days === n.best_run_days ? (
        longest(n)
      ) : (
        // Two lines: both on one ran past the panel at 1280 (445).
        <>
          {longest(c)}
          <br />→ {longest(n)}
        </>
      ),
    ],
  ];
  if (Number(n.buy_power_mult) !== 1) rows.push([panelText('retirement.buy_power'), changeText(c.buy_power_mult, n.buy_power_mult, mult)]);
  // 489: the timeline records at work, each with how its bonus levels off on hover.
  const rec = v.saga.records;
  const hints = v.saga.record_hints;
  if (v.saga.ended > 0) {
    if (rec.credits.timeline > 0) rows.push(['Credits record', <span {...tip(hints.credits)}><PanelLine id="retirement.credit_mult" vars={{ mult: modText(rec.credit_mult) }} /></span>]);
    for (const a of rec.axes)
      if (a.rank > 0) rows.push([`${capitalize(a.axis)} record`, <span {...tip(hints.axis)}><PanelLine id="retirement.cross_factor" vars={{ factor: modText(a.cross_factor) }} /></span>]);
    if (rec.earth_tech.timeline > 0)
      rows.push([panelText('retirement.earth_tech_record'), <span {...tip(hints.earth_tech)}><PanelLine id="retirement.focus_starts" vars={{ share: sharePercent(rec.focus_base) }} /></span>]);
  }
  return <Rows rows={rows} />;
}

/** A start row's amount: a resource's (493: floored, as Resources shows a stock), a building's copies, a score with its rank. */
function startAmount(v: View, x: StartRow): string {
  if (x.kind === 'ideology') {
    const rank = v.next_run.ideology.find((a) => a.axis === x.id)?.rank;
    return `score ${signed(x.amount)}${rank === undefined ? '' : ` (rank ${signed(rank)})`}`;
  }
  if (x.kind === 'resource') return held(x.amount);
  return x.kind === 'research' || x.kind === 'program' ? '' : num(x.amount);
}

/** "Your next base will start with…" (489, Matt): everything the next run starts with if this
 * one retired now, each part by where it comes from (the engine's `next_start`, which plays the
 * retirement on a copy: asked only while this section is open). Research from one source is
 * one row. */
function NextStart({ v }: { v: View }) {
  const rows = nextStart(v).filter((x) => {
    // A carried score either way once Ideologies is open: a negative one costs (134).
    if (x.kind === 'ideology') return navShown(v, 'ideologies') && signed(x.amount) !== '0';
    return x.kind === 'research' || x.kind === 'program' || num(x.amount) !== '0';
  });
  const from = (x: StartRow) => x.parts.map((p) => p.label).join('; ');
  const research = new Map<string, string[]>();
  for (const x of rows) if (x.kind === 'research') research.set(from(x), [...(research.get(from(x)) ?? []), x.name]);
  const line = (key: string, label: ComponentChildren, amount: string, parts: ComponentChildren[]) => (
    <tr key={key} data-start={key} data-amount={amount}>
      <td>
        {label}
        {parts.map((p, i) => (
          <div class="start-part small" key={i}>
            {p}
          </div>
        ))}
      </td>
      <td class="num">{amount}</td>
    </tr>
  );
  return (
    <table class="grid-table start-table" data-testid="next-start">
      <tbody>
        {rows
          .filter((x) => x.kind !== 'research')
          .map((x) =>
            line(
              `${x.kind}:${x.id}`,
              <>
                {x.kind === 'resource' && <ResChip v={v} id={x.id} />}
                {x.kind === 'ideology' && <Chip id={x.id} title={x.name} />} {x.kind === 'program' ? panelText('retirement.startup_program', { name: x.name }) : x.name}
              </>,
              startAmount(v, x),
              x.parts.map((p) => (x.parts.length > 1 ? `${x.kind === 'ideology' ? signed(p.amount) : x.kind === 'resource' ? held(p.amount) : num(p.amount)}: ${p.label}` : p.label)),
            ),
          )}
        {[...research].map(([label, names]) => line(`research:${label}`, names.join(', '), 'researched', [label]))}
      </tbody>
    </table>
  );
}

/** What a retirement keeps (357, Matt): `retirement.carries_over`'s items, one bullet each
 * (split at "; "); 458 (Matt): the research bought for good is one, once any is owned; 429 (Matt): the Cortex's and Earth
 * Tech's bullets, each once its view is open; 493: the variables' once there is one, ATLAS's and the swarm's each once met. */
function CarriesOver({ v }: { v: View }) {
  const items = panelText('retirement.carries_over', {
    variables: v.variables.length > 0 ? panelText('retirement.carries_variables') : '',
    research: v.kept_research ? panelText('retirement.carries_research') : '',
    cortex: navShown(v, 'cortex') ? panelText('retirement.carries_cortex') : '',
    earth_tech: navShown(v, 'earth_lab') ? panelText('retirement.carries_earth_tech') : '',
    ideology: panelText(v.swarm?.battle.begun ? 'retirement.carries_ideology_whole' : 'retirement.carries_ideology'),
    atlas: v.atlas ? panelText('retirement.carries_atlas') : '',
    swarm: v.swarm ? panelText('retirement.carries_swarm') : '',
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
            [panelText('retirement.peak_energy'), perDay(v.run_stats.peak_energy)],
            ['Research completed', v.run_stats.research_completed],
            // 445: the bottom bar's number, a program's `run day` (the days finished: the day
            // being run is not in it).
            ['Uptime', <span {...tip(uptimeDays(v.day))}>{uptimeText(v.day, v.days_per_year)}</span>],
          ]}
        />
      </Section>
      <Section title={panelText('retirement.next_base')} testid="next-start-section">
        <NextStart v={v} />
      </Section>
      <Section title={panelText('retirement.next_bonuses')}>
        <NextRunRows v={v} />
      </Section>
      <Section title={panelText('retirement.what_carries')}>
        <CarriesOver v={v} />
        <GapResearch v={v} />
      </Section>
      {!confirming ? (
        <button type="button" class="big" data-testid="retire" disabled={!v.can_retire} onClick={() => setConfirming(true)} {...retireHoverProps}>
          Retire Now
        </button>
      ) : (
        <div class="confirm">
          <span><PanelLine id="retirement.confirm" vars={{ run: v.run + 1 }} /></span>
          <button
            type="button"
            class="big danger"
            data-testid="retire-confirm"
            disabled={!v.can_retire}
            {...retireHoverProps}
            onClick={() => {
              setConfirming(false);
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
