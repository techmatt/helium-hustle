// The Stats panel: this run, boredom by source, the resource breakdown, the career and the
// active modifiers. Shows what the view has.

import type { View } from '../engine';
import { dateText, mult, num, perDay } from '../format';
import type { Store } from '../store';
import { Breakdown, ResChip, Rows, Section, name } from './common';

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
        What drives boredom and by how much: this run's total by source (reducers negative), then per day, the last day and a rolling average
        over about {v.flow_average_days} days.
        {Number(b.escalation) !== 1 && ` Past the last phase it escalates each year: growth is now ${mult(b.escalation)}.`}
      </p>
      <div class="breakdown-grid">
        <div class="breakdown-card" data-testid="boredom-run-sources" data-res="boredom">
          <h4>
            <ResChip v={v} id="boredom" /> This run
          </h4>
          {b.sources.length === 0 ? (
            <p class="muted breakdown-empty">No boredom yet this run.</p>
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
  const mods = Object.entries(v.modifiers).filter(([, x]) => Number(x) !== 1);
  return (
    <div class="panel" data-panel="stats">
      <h2>Stats</h2>
      <Section title={`This run (run ${v.run}, ${dateText(v.day, v.days_per_year)})`}>
        <Rows
          rows={[
            ['Credits earned', num(v.run_stats.credits_earned)],
            ['Shipments', v.run_stats.shipments],
            ['Buildings built', v.run_stats.buildings_built],
            ['Research completed', v.run_stats.research_completed],
            ['Peak energy production', perDay(v.run_stats.peak_energy)],
            ['Base boredom growth (before buildings’ relief and commands)', `${perDay(v.boredom.rate, 2)} (phase ${v.boredom.phase} of ${v.boredom.phases})`],
          ]}
        />
      </Section>
      <BoredomStats v={v} />
      <Section title="Resource breakdown" testid="stats-breakdown">
        <p class="muted hint">
          Per day, by source (+) and sink (−): the last day, and a rolling average over about {v.flow_average_days} days. Each day
          Solar Panels produce, programs are paid next, and buildings with upkeep share what is left.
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
            ['Longest run (finished runs)', `${num(c.best_run_days)} days`],
            ['Best run credits (finished runs)', num(c.best_run_credits)],
            ['Best run shipments (finished runs)', c.best_run_shipments],
            ['Peak energy production (finished runs)', perDay(c.peak_power)],
          ]}
        />
      </Section>
      <Section title="Active modifiers">
        {mods.length === 0 ? (
          <p class="muted">None yet: achievements, projects and career bests add them.</p>
        ) : (
          <Rows rows={mods.map(([k, x]) => [k.replace(/_/g, ' '), mult(x)])} />
        )}
        {v.overclocks.length > 0 && (
          <Rows rows={v.overclocks.map((o, i) => [`Overclock ${i + 1}: ${o.target}`, `+${num(Number(o.bonus) * 100)}% through ${dateText(o.until_day - 1, v.days_per_year)}`])} />
        )}
        <h4>Project rewards</h4>
        {v.live_rewards.length === 0 ? (
          <p class="muted">None yet</p>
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
