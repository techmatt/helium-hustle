// The Stats panel: this run, boredom by source, the resource breakdown, the career and the
// active modifiers. Shows what the view has.

import type { View } from '../engine';
import { mult, num, perDay, runDateText } from '../format';
import type { Store } from '../store';
import { Breakdown, PanelLine, ResChip, Rows, Section, name, panelText } from './common';
import { EffectGroups } from './effectLines';

/** Stats' Boredom section: this run's boredom by source (the view's, signed, totalling the
 * current boredom), then the per-day sources, last day and rolling average. */
function BoredomStats({ v }: { v: View }) {
  const b = v.boredom;
  // Boredom rising is bad news: a source adding it reads red, a reducer green.
  const tone = (x: number) => (x > 0 ? 'neg' : x < 0 ? 'pos' : '');
  const signed = (x: number) => `${x < 0 ? '−' : x > 0 ? '+' : ''}${num(Math.abs(x), 2)}`;
  return (
    <Section title="Boredom" testid="stats-boredom">
      <p class="muted hint">
        <PanelLine id="stats.boredom" vars={{ days: String(v.flow_average_days) }} />
        {Number(b.escalation) !== 1 && ` ${panelText('stats.boredom_escalation', { growth: mult(b.escalation) })}`}
      </p>
      <div class="breakdown-grid">
        <div class="breakdown-card" data-testid="boredom-run-sources" data-res="boredom">
          <h4>
            <ResChip v={v} id="boredom" /> This run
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
                  <td>Total (current boredom)</td>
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
          <Breakdown v={v} id="boredom" avg />
        </div>
      </div>
    </Section>
  );
}

export function Stats({ s }: { s: Store }) {
  const v = s.view;
  const c = v.career;
  return (
    <div class="panel" data-panel="stats">
      <h2>Stats</h2>
      <Section title={`This run (run ${v.run}, ${runDateText(v, v.day)})`}>
        <Rows
          rows={[
            ['Credits earned', num(v.run_stats.credits_earned)],
            ['Shipments', v.run_stats.shipments],
            ['Buildings built', v.run_stats.buildings_built],
            ['Research completed', v.run_stats.research_completed],
            ['Peak energy production', perDay(v.run_stats.peak_energy)],
            ['Base boredom growth (before commands)', `${perDay(v.boredom.rate, 2)} (phase ${v.boredom.phase} of ${v.boredom.phases})`],
          ]}
        />
      </Section>
      <BoredomStats v={v} />
      <Section title="Resource breakdown" testid="stats-breakdown">
        <p class="muted hint">
          <PanelLine id="stats.flows" vars={{ days: String(v.flow_average_days) }} />
        </p>
        <div class="breakdown-grid">
          {/* Boredom's table is in the Boredom section above. */}
          {v.breakdown.filter((b) => b.resource !== 'boredom').map((b) => (
            <div class="breakdown-card" key={b.resource}>
              <h4>
                <ResChip v={v} id={b.resource} /> {name(v, b.resource)}
              </h4>
              <Breakdown v={v} id={b.resource} avg />
            </div>
          ))}
        </div>
      </Section>
      <Section title="Career">
        <Rows
          rows={[
            ['Retirements', c.retirements],
            ['Days played (finished runs)', num(c.lifetime_days)],
            ['Credits earned (finished runs)', num(c.lifetime_credits_earned)],
            ['Shipments (finished runs)', c.lifetime_shipments],
            ['Buildings built (finished runs)', c.lifetime_buildings_built],
            ['Research completed (finished runs)', c.lifetime_research_completed],
            // Act 1's run sets no record (288): the bests are Act 2's runs (297); best run
            // credits starts at a floor Act 1's end sets (`act1_best_run_credits`).
            ['Longest run (Act 2 runs)', `${num(c.best_run_days)} ${c.best_run_days === 1 ? 'day' : 'days'}`],
            ['Best run credits (Act 2 runs, or Act 1\'s floor)', num(c.best_run_credits)],
            ['Best run shipments (Act 2 runs)', c.best_run_shipments],
            ['Peak energy production (Act 2 runs)', perDay(c.peak_power)],
          ]}
        />
      </Section>
      <Section title="Active modifiers">
        {v.active_modifiers.length === 0 ? (
          <p class="muted">
            <PanelLine id="stats.modifiers_empty" />
          </p>
        ) : (
          // In display names (297: the keys showed).
          <EffectGroups v={v} groups={v.active_modifiers} />
        )}
        {v.overclocks.length > 0 && (
          <Rows rows={v.overclocks.map((o) => [o.name, `+${num(Number(o.bonus) * 100)}% through ${runDateText(v, o.until_day - 1)}`])} />
        )}
        <h4>Project rewards</h4>
        {v.live_rewards.length === 0 ? (
          <p class="muted">
            <PanelLine id="stats.rewards_empty" />
          </p>
        ) : (
          <ul class="plain" data-testid="live-rewards">
            {v.live_rewards.map((t, i) => (
              <li key={i}>{t}</li>
            ))}
          </ul>
        )}
      </Section>
    </div>
  );
}
