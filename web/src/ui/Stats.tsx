// The Stats panel (laid out in 535, Matt): this run's tiles beside boredom by source, the resource
// breakdown, this run against the timeline's others, and what modifies the numbers. Shows what the
// view has.

import type { ComponentChildren } from 'preact';
import type { EffectGroup, FlowRow, View } from '../engine';
import { mult, num, perDay, runDateText, signedAt, uptimeDays, uptimeText } from '../format';
import type { Store } from '../store';
import { Breakdown, BreakdownNotes, FlowCell, sourceHelp, SourceName } from './Breakdown';
import { PanelHeader, PanelLine, ResChip, Section, name } from './common';
import { EffectGroups } from './effectLines';
import { resHelp, tip } from './helpText';
import { NavIcon } from './icons';
import { Packed } from './Packed';
import { RunTiles, Tile } from './RunTiles';
import { panelText } from '../panelText';

/** A resource's icon and name over its table: both open its help card (641, Matt). */
function ResourceTitle({ v, id }: { v: View; id: string }) {
  return (
    <span class="stats-res" {...resHelp(id)}>
      <ResChip v={v} id={id} /> {name(v, id)}
    </span>
  );
}

/** Boredom by source in one table: this run (the view's, signed, totaling the current boredom),
 * the last day and the rolling average, then the net of each and the boredom held now. */
function BoredomStats({ v }: { v: View }) {
  const b = v.boredom;
  const flow = v.breakdown.find((x) => x.resource === 'boredom');
  const day = (r: FlowRow | undefined) => (r ? Number(r.produced) - Number(r.consumed) : 0);
  const mean = (r: FlowRow | undefined) => (r ? Number(r.avg_produced) - Number(r.avg_consumed) : 0);
  // The run's sources, largest first, then any only the last days have.
  const rows = [
    ...b.sources.map(([key, label, run]) => ({ key, label, run: Number(run), flow: flow?.rows.find((r) => r.source === key) })),
    ...(flow?.rows ?? []).filter((r) => !b.sources.some(([key]) => key === r.source)).map((r) => ({ key: r.source, label: r.label, run: 0, flow: r })),
  ].map((r) => ({ ...r, cells: [r.run, day(r.flow), mean(r.flow)] }));
  const shown = rows.filter((r) => r.cells.some((x) => signedAt(x, 2)));
  const net = [0, 1, 2].map((k) => rows.reduce((sum, r) => sum + r.cells[k], 0));
  // Boredom rising is bad news: a source adding it reads red, a reducer green.
  const cells = (xs: number[]) => xs.map((x, k) => <FlowCell key={k} x={x} digits={2} bad />);
  return (
    <Section title={<ResourceTitle v={v} id="boredom" />} testid="stats-boredom" cls="card stats-card stats-boredom">
      {/* 337 (Matt): no intro paragraph; the escalation's state stays, once past the last phase. */}
      {Number(b.escalation) !== 1 && (
        <p class="muted hint">{panelText('stats.boredom_escalation', { growth: mult(b.escalation) })}</p>
      )}
      {shown.length === 0 ? (
        <p class="muted breakdown-empty">
          <PanelLine id="stats.boredom_empty" />
        </p>
      ) : (
        <table class="breakdown-table" data-testid="boredom-sources" data-res="boredom">
          <thead>
            <tr>
              <th />
              <th class="num"><PanelLine id="stats.boredom_run" /></th>
              <th class="num"><PanelLine id="resources.last_day" /></th>
              <th class="num">Avg {v.flow_average_days}d</th>
            </tr>
          </thead>
          <tbody>
            {shown.map((r) => (
              <tr key={r.key} data-source={r.key} {...sourceHelp(v, r.key)}>
                <td><SourceName v={v} source={r.key} label={r.label} /></td>
                {cells(r.cells)}
              </tr>
            ))}
          </tbody>
          <tfoot>
            <tr class="boredom-net" data-source="net">
              <td>Net</td>
              {cells(net)}
            </tr>
            <tr data-source="total">
              <td><PanelLine id="stats.boredom_total" /></td>
              <td class="num">{num(b.amount, 2)}</td>
              <td colSpan={2} class="muted">{b.cap !== null && panelText('stats.boredom_cap', { cap: num(b.cap) })}</td>
            </tr>
          </tfoot>
        </table>
      )}
      {flow && <BreakdownNotes v={v} b={flow} />}
    </Section>
  );
}

/** This run against the timeline's best and total (`view.timeline_runs`): all of it starts again
 * with a new timeline, so the one figure kept through a fall, the longest run, stands apart. No
 * other run and no timeline to compare with before the calendar starts. */
function RunsCompared({ v }: { v: View }) {
  const x = v.run_stats;
  const { best, total } = v.timeline_runs;
  const c = v.career;
  const first = !best && c.retirements === 0;
  const uptime = (days: number) => <span {...tip(uptimeDays(days))}>{uptimeText(days, v.days_per_year)}</span>;
  // This run, the best run, the total: a day's peak adds up to nothing over runs.
  const rows: [string, ComponentChildren, ComponentChildren, ComponentChildren][] = [
    [panelText('stats.credits_earned'), num(x.credits_earned), best && num(best.credits_earned), num(total.credits_earned)],
    [panelText('stats.shipments_completed'), num(x.shipments), best && num(best.shipments), num(total.shipments)],
    [panelText('stats.buildings_built'), num(x.buildings_built), best && num(best.buildings_built), num(total.buildings_built)],
    [panelText('stats.research_completed'), num(x.research_completed), best && num(best.research_completed), num(total.research_completed)],
    [panelText('retirement.peak_energy'), perDay(x.peak_energy), best && perDay(best.peak_energy), <span class="muted">—</span>],
    [panelText('stats.uptime'), uptime(v.day), best && uptime(best.days), uptime(total.days)],
  ];
  return (
    <Section title={panelText('stats.runs_compared')} testid="stats-runs">
      <div class="runs-compared">
        <div class="card stats-card">
          <table class="runs-table">
            <thead>
              <tr>
                <th />
                <th><PanelLine id="stats.boredom_run" /></th>
                <th><PanelLine id="stats.best_run" /></th>
                <th><PanelLine id="stats.timeline_total" /></th>
              </tr>
            </thead>
            <tbody>
              {rows.map(([label, run, top, sum], i) => (
                <tr key={label}>
                  <td class="muted">{label}</td>
                  <td>{run}</td>
                  {/* Words, never a total of 0, where there is no other run yet. */}
                  {first ? (
                    i === 0 && <td class="runs-none muted" colSpan={2} rowSpan={rows.length}><PanelLine id="stats.first_run" /></td>
                  ) : (
                    <>
                      {best ? <td>{top}</td> : i === 0 && <td class="runs-none muted" rowSpan={rows.length}><PanelLine id="stats.none_yet" /></td>}
                      <td>{sum}</td>
                    </>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <Tile icon={<NavIcon id="retirement" />} value={c.retirements || panelText('stats.none_yet')} label={panelText('stats.retirements')} />
        <Tile icon={<NavIcon id="timeline" />} value={c.best_run_days > 0 ? uptime(c.best_run_days) : panelText('stats.none_yet')} label={panelText('stats.longest_kept')} />
      </div>
    </Section>
  );
}

/** The engine's areas (`EffectGroup.area`) and their cards' titles. */
const AREA_TITLES: Record<string, string> = {
  base: 'stats.area_base',
  commands: 'stats.area_commands',
  trade: 'stats.area_trade',
  time: 'stats.area_time',
  earth: 'stats.area_earth',
  swarm: 'stats.area_swarm',
};

/** What modifies the numbers now, a card for each thing affected (the engine's areas, in its
 * order), then what each completed project gives. */
function Modifiers({ v }: { v: View }) {
  const areas = new Map<string, EffectGroup[]>();
  for (const g of v.active_modifiers) areas.set(g.area ?? 'base', [...(areas.get(g.area ?? 'base') ?? []), g]);
  const card = (key: string, title: string, body: ComponentChildren) => ({ key, card: <><h4>{title}</h4>{body}</> });
  const cards = [...areas].map(([area, groups]) => card(area, panelText(AREA_TITLES[area] ?? AREA_TITLES.base), <EffectGroups v={v} groups={groups} pctDigits={1} />));
  if (v.overclocks.length > 0) {
    cards.push(
      card(
        'overclocks',
        panelText('stats.area_overclocks'),
        <div class="effect-groups">
          {v.overclocks.map((o) => (
            <div class="effect-group" key={o.name}>
              <div class="effect-target">{o.name}:</div>
              <div class="flow effect-item pos">
                {panelText(o.runs === 1 ? 'stats.overclock' : 'stats.overclocks', { bonus: num(Number(o.bonus) * 100), runs: o.runs, date: runDateText(v, o.until_day - 1) })}
              </div>
            </div>
          ))}
        </div>,
      ),
    );
  }
  return (
    <Section title={panelText('stats.modifiers')} testid="stats-modifiers">
      {cards.length === 0 ? (
        <p class="muted">
          <PanelLine id="stats.modifiers_empty" />
        </p>
      ) : (
        <Packed cards={cards} min={280} max={520} most={3} />
      )}
      <h4 class="stats-rewards"><PanelLine id="stats.rewards" /></h4>
      {v.live_rewards.length === 0 ? (
        <p class="muted">
          <PanelLine id="stats.rewards_empty" />
        </p>
      ) : (
        <Packed testid="live-rewards" cards={v.live_rewards.map((p) => card(p.id, p.name, <EffectGroups v={v} groups={p.effects} sentences bullets />))} min={280} max={520} most={3} />
      )}
    </Section>
  );
}

export function Stats({ s }: { s: Store }) {
  const v = s.view;
  // Boredom's rows are in the Boredom card.
  const resources = v.breakdown.filter((b) => b.resource !== 'boredom');
  return (
    <div class="panel" data-panel="stats">
      <PanelHeader title="Stats" help="stats.intro" />
      <div class="stats-top">
        <section class="stats-run">
          <h3>{panelText('stats.this_run', { run: v.run, time: runDateText(v, v.day) })}</h3>
          <RunTiles v={v} boredom />
        </section>
        <BoredomStats v={v} />
      </div>
      <Section title={panelText('stats.breakdown')} testid="stats-breakdown">
        {/* 641: wide enough that no row wraps because of its building's count. */}
        <Packed
          min={340}
          max={400}
          cards={resources.map((b) => ({
            key: b.resource,
            card: (
              <>
                <h4>
                  <ResourceTitle v={v} id={b.resource} />
                </h4>
                <Breakdown v={v} id={b.resource} avg net />
              </>
            ),
          }))}
        />
      </Section>
      {v.saga.timeline && <RunsCompared v={v} />}
      <Modifiers v={v} />
    </div>
  );
}
