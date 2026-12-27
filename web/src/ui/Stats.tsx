// The Stats panel: this run, boredom by source, the resource breakdown, the career and the
// active modifiers. Shows what the view has.

import type { View } from '../engine';
import { mult, num, perDay, runDateText, uptimeDays, uptimeText } from '../format';
import type { Store } from '../store';
import { Breakdown, PanelHeader, PanelLine, ResChip, Rows, Section, name } from './common';
import { EffectGroups } from './effectLines';
import { tip } from './helpText';
import { panelText } from '../panelText';

/** Stats' Boredom section: this run's boredom by source (the view's, signed, totaling the
 * current boredom), then the per-day sources, last day and rolling average. */
function BoredomStats({ v }: { v: View }) {
  const b = v.boredom;
  // Boredom rising is bad news: a source adding it reads red, a reducer green.
  const tone = (x: number) => (x > 0 ? 'neg' : x < 0 ? 'pos' : '');
  const signed = (x: number) => `${x < 0 ? '−' : x > 0 ? '+' : ''}${num(Math.abs(x), 2)}`;
  return (
    <Section title="Boredom" testid="stats-boredom">
      {/* 337 (Matt): no intro paragraph; the escalation's state stays, once past the last phase. */}
      {Number(b.escalation) !== 1 && (
        <p class="muted hint">{panelText('stats.boredom_escalation', { growth: mult(b.escalation) })}</p>
      )}
      <div class="breakdown-grid">
        <div class="breakdown-card" data-testid="boredom-run-sources" data-res="boredom">
          <h4>
            <ResChip v={v} id="boredom" /> <PanelLine id="stats.boredom_run" />
          </h4>
          {b.sources.length === 0 ? (
            <p class="muted breakdown-empty">
              <PanelLine id="stats.boredom_empty" />
            </p>
          ) : (
            <table class="breakdown-table">
              <tbody>
                {b.sources.map(([k, label, x]) => (
                  <tr key={k} data-source={k}>
                    <td>{label}</td>
                    <td class={`num ${tone(Number(x))}`}>{signed(Number(x))}</td>
                  </tr>
                ))}
              </tbody>
              <tfoot>
                <tr class="total" data-source="total">
                  <td><PanelLine id="stats.boredom_total" /></td>
                  <td class="num">{num(b.amount, 2)}</td>
                </tr>
              </tfoot>
            </table>
          )}
        </div>
        <div class="breakdown-card" data-testid="boredom-per-day">
          <h4>
            <ResChip v={v} id="boredom" /> Per day
          </h4>
          <Breakdown v={v} id="boredom" avg net />
        </div>
      </div>
    </Section>
  );
}

export function Stats({ s }: { s: Store }) {
  const v = s.view;
  const c = v.career;
  const years = num(Number(c.lifetime_days) / v.saga.days_per_year);
  return (
    <div class="panel" data-panel="stats">
      <PanelHeader title="Stats" help="stats.intro" />
      <Section title={panelText('stats.this_run', { run: v.run, time: runDateText(v, v.day) })}>
        <Rows
          rows={[
            [panelText('stats.credits_earned'), num(v.run_stats.credits_earned)],
            ['Shipments', v.run_stats.shipments],
            [panelText('stats.buildings_built'), v.run_stats.buildings_built],
            [panelText('stats.research_completed'), v.run_stats.research_completed],
            [panelText('retirement.peak_energy'), perDay(v.run_stats.peak_energy)],
            [panelText('stats.boredom_base'), panelText('stats.phase', { rate: perDay(v.boredom.rate, 2), phase: v.boredom.phase, phases: v.boredom.phases })],
          ]}
        />
      </Section>
      <BoredomStats v={v} />
      <Section title={panelText('stats.breakdown')} testid="stats-breakdown">
        <div class="breakdown-grid">
          {/* Boredom's table is in the Boredom section above. */}
          {v.breakdown.filter((b) => b.resource !== 'boredom').map((b) => (
            <div class="breakdown-card" key={b.resource}>
              <h4>
                <ResChip v={v} id={b.resource} /> {name(v, b.resource)}
              </h4>
              <Breakdown v={v} id={b.resource} avg net />
            </div>
          ))}
        </div>
      </Section>
      <Section title="Career">
        <Rows
          rows={[
            ['Retirements', c.retirements],
            // Finished runs' totals; no qualifiers on the labels (Matt, Dec 14).
            [panelText('stats.years_played'), `${years} ${years === '1' ? 'year' : 'years'}`],
            [panelText('stats.credits_earned'), num(c.lifetime_credits_earned)],
            ['Shipments', c.lifetime_shipments],
            [panelText('stats.buildings_built'), c.lifetime_buildings_built],
            [panelText('stats.research_completed'), c.lifetime_research_completed],
          ]}
        />
      </Section>
      {/* Act 1's run sets no record (288): the bests are Act 2's runs (297), said once in the
          heading, the labels plain (Matt, Dec 14; 398). The best run credits Act 1's end sets
          (`act1_best_run_credits`) are no run's (489): the Retirement page says what they give. */}
      <Section title={panelText('stats.career_bests')} testid="stats-bests">
        <Rows
          rows={[
            [panelText('stats.longest_run'), <span {...tip(uptimeDays(c.best_run_days))}>{uptimeText(c.best_run_days, v.saga.days_per_year)}</span>],
            [panelText('stats.best_credits'), c.best_from_act1 ? panelText('stats.none_yet') : num(c.best_run_credits)],
            [panelText('stats.best_shipments'), c.best_run_shipments],
            [panelText('retirement.peak_energy'), perDay(c.peak_power)],
          ]}
        />
      </Section>
      <Section title={panelText('stats.modifiers')}>
        {v.active_modifiers.length === 0 ? (
          <p class="muted">
            <PanelLine id="stats.modifiers_empty" />
          </p>
        ) : (
          // In display names (297: the keys showed).
          <EffectGroups v={v} groups={v.active_modifiers} pctDigits={1} />
        )}
        {v.overclocks.length > 0 && (
          <Rows rows={v.overclocks.map((o) => [o.name, panelText(o.runs === 1 ? 'stats.overclock' : 'stats.overclocks', { bonus: num(Number(o.bonus) * 100), runs: o.runs, date: runDateText(v, o.until_day - 1) })])} />
        )}
        <h4><PanelLine id="stats.rewards" /></h4>
        {v.live_rewards.length === 0 ? (
          <p class="muted">
            <PanelLine id="stats.rewards_empty" />
          </p>
        ) : (
          <ul class="plain" data-testid="live-rewards">
            {v.live_rewards.map((p) => (
              <li key={p.id}>
                {p.name}
                <EffectGroups v={v} groups={p.effects} sentences bullets />
              </li>
            ))}
          </ul>
        )}
      </Section>
    </div>
  );
}
