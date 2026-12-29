// The summary over the page when a run ends, and the one when a timeline ends.

import type { View } from '../engine';
import { capitalize, dateText, delta, num, perDay, resistanceCut, resistanceText, runDateText, signed, uptimeDays, uptimeText } from '../format';
import { panelText } from '../panelText';
import { continueAfterFall, continueAfterRetirement, justMoved, type Store } from '../store';
import { LastCredits, PanelLine, PopupPause, ResChip, Section, name, navShown } from './common';
import { tip } from './helpText';
import { Chip } from './icons';
import { EndSummaryBody } from './Saga';

/** A next-run value's change from what the ended run started with: " (+10)", green when
 * up, red when down. The change is rounded to the row's `places` first (credits 0,
 * multipliers 2), and one that rounds to zero shows nothing, as does an unknown start. */
function Delta({ now, was, places, show = String }: { now: string; was: string | undefined; places: number; show?: (d: number) => string }) {
  const d = delta(now, was, places);
  if (d === null) return null;
  const text = show(Math.abs(d));
  return (
    <span class={`summary-delta ${d > 0 ? 'pos' : 'neg'}`} data-testid="summary-delta">
      {' '}
      ({d > 0 ? '+' : '−'}
      {text})
    </span>
  );
}

/** The timeline summary (216), after a fall's battle and story: what improved against the
 * timeline before and which next-timeline bonuses changed (357: terse, the details on the
 * Timeline page). Continue starts the new timeline at Settings' Speed after retirement (435). */
export function TimelineSummary({ s }: { s: Store }) {
  const sum = s.fall!.summary;
  const v = s.view;
  return (
    <div class="modal-back">
      <div class="modal" role="dialog" aria-label={panelText('timeline.summary_title')} data-testid="timeline-summary">
        <h2><PanelLine id="timeline.ended" vars={{ number: sum.end.number, year: sum.end.year }} />
        </h2>
        {sum.end.outcome === 'super' ? (
          // The draft vault's way out (Acts 3 to 5): no battle, no fall.
          <p><PanelLine id="timeline.super_next" vars={{ number: sum.end.number + 1 }} /></p>
        ) : sum.end.outcome === 'won' ? (
          // 232 (Matt, message 7409): the mothership's fall ends the timeline too.
          <p><PanelLine id="timeline.won_next" vars={{ number: sum.end.number + 1, start_year: v.saga.start_year }} /></p>
        ) : (
          <p><PanelLine id="timeline.fell_next" vars={{ number: sum.end.number + 1, start_year: v.saga.start_year }} /></p>
        )}
        <EndSummaryBody v={v} sum={sum} />
        {/* Read before it goes: the second click of a double-click on the arrival's Continue
            or the fall's last page lands here (227; pointer clicks only, as story-next). */}
        <button type="button" class="big" data-testid="continue-timeline" onClick={(e) => (e.detail > 0 && justMoved() ? undefined : continueAfterFall())}>
          Continue
        </button>
        <PopupPause onPause={() => continueAfterFall(true)} />
      </div>
    </div>
  );
}

/** The retirement just taken, as the summary's first next-run row (357, Matt): the years
 * the calendar moved from the ended run's last day (the backdrop) to this run's start, and
 * the year it is back in; the view's retirement length when no backdrop is kept. None
 * without a calendar (Act 1). */
function timeAway(v: View, before: View | null): string | null {
  const now = v.saga.timeline;
  if (v.saga.year == null || !now) return null;
  const from = before?.saga.timeline;
  const years = from && from.number === now.number ? (now.day - from.day) / v.saga.days_per_year : Number(v.saga.retire_years);
  const shown = Math.round(years * 10) / 10;
  return panelText('retirement.time_away_for', { years: shown, unit: shown === 1 ? 'year' : 'years', back: v.saga.year });
}

export function Summary({ s }: { s: Store }) {
  const r = s.summary!;
  const v = s.view;
  const base = s.summaryBase;
  const away = timeAway(v, s.backdrop);
  return (
    <div class="modal-back">
      <div class="modal" role="dialog" aria-label={panelText('retirement.summary_title')} data-testid="summary">
        <h2>
          {/* The date in the hover of the status bar behind (the ended run's last day): `days` counts the
              days played, one past a retirement inside a day's tick (boredom cap, `retire`). */}<PanelLine id="retirement.run_ended" vars={{ run: r.run, time: s.backdrop ? runDateText(s.backdrop, s.backdrop.day) : dateText(Math.max(0, r.days - 1), v.days_per_year) }} />
        </h2>
        {/* (363) A warning that fired on the day the cap retired the run (Running on Fumes):
            the new run replaced it before its popup could show, so it shows here, first. */}
        {(v.last_run_unseen ?? []).map((w) => (
          <p class="summary-warning" data-testid="summary-warning" key={w.id}>
            <PanelLine id="retirement.warning" vars={{ title: <strong>{w.title}.</strong>, summary: w.summary, body: w.body }} />
          </p>
        ))}
        <p data-testid="summary-why">{v.last_run_why}</p>
        <LastCredits sent={r.sent} testid="summary-last-credits" />
        <Section title={`Run ${r.run}`}>
          <table class="grid-table kv">
            <tbody>
              {/* 475 (Matt): the count Longest run below records (`best_run_days`). */}
              <tr data-testid="summary-uptime">
                <td>Uptime</td>
                <td class="num">
                  <span {...tip(uptimeDays(r.days))}>{uptimeText(r.days, v.saga.days_per_year)}</span>
                </td>
              </tr>
              <tr>
                <td><PanelLine id="stats.credits_earned" /></td>
                <td class="num">{num(r.stats.credits_earned)}</td>
              </tr>
              <tr>
                <td>Shipments</td>
                <td class="num">{r.stats.shipments}</td>
              </tr>
              <tr>
                <td><PanelLine id="stats.buildings_built" /></td>
                <td class="num">{r.stats.buildings_built}</td>
              </tr>
              <tr>
                <td><PanelLine id="stats.research_completed" /></td>
                <td class="num">{r.stats.research_completed}</td>
              </tr>
              <tr>
                <td><PanelLine id="retirement.peak_energy" /></td>
                <td class="num">{perDay(r.stats.peak_energy)}</td>
              </tr>
            </tbody>
          </table>
        </Section>
        {/* A run retired on the fall's tick (234): what comes next is a new timeline, which
            the fall's screens after this tell; its wiped career is no next-run comparison. */}
        {!s.fall && (
        <Section title={panelText('retirement.run_starts_with', { run: v.run })}>
          <table class="grid-table kv">
            <tbody>
              {away && (
                <tr data-testid="summary-away">
                  <td><PanelLine id="retirement.time_away" /></td>
                  <td class="num">{away}</td>
                </tr>
              )}
              <tr>
                <td><PanelLine id="retirement.stipend" /></td>
                <td class="num" data-testid="summary-stipend">
                  <PanelLine
                    id="retirement.stipend_amounts"
                    vars={{
                      credits: (
                        <>
                          <span {...tip(v.career.starting_credits_rule)}>
                            <ResChip v={v} id="credits" /> {num(v.career.starting_credits)} {name(v, 'credits')}
                          </span>
                          <Delta now={v.career.starting_credits} was={base?.starting_credits} places={0} show={(d) => num(d)} />
                        </>
                      ),
                      propellant: (
                        <span data-testid="summary-stipend-propellant">
                          <ResChip v={v} id="propellant" /> {num(v.career.starting_propellant)} {name(v, 'propellant')}
                        </span>
                      ),
                    }}
                  />
                </td>
              </tr>
              <tr>
                <td data-testid="summary-longest"><PanelLine id="stats.longest_run" /></td>
                {/* May wrap: years, days, the cut and its change are wider than the box (445). */}
                <td class="num" style={{ whiteSpace: 'normal' }}>
                  <span {...tip(uptimeDays(v.career.best_run_days))}>
                    {resistanceText(v.career.best_run_days, v.career.boredom_resistance, v.saga.days_per_year)}
                  </span>
                  <Delta
                    now={String(resistanceCut(v.career.boredom_resistance))}
                    was={base ? String(resistanceCut(base.boredom_resistance)) : undefined}
                    places={1}
                    show={(d) => `${num(d)} pts`}
                  />
                </td>
              </tr>
              {/* A carried score either way once Ideologies is open (as Retirement's rows). */}
              {(navShown(v, 'ideologies') ? v.ideology : [])
                .filter((a) => signed(a.score) !== '0')
                .map((a) => (
                  <tr key={a.axis}>
                    <td>
                      <Chip id={a.axis} title={capitalize(a.axis)} /> <PanelLine id="retirement.carried" vars={{ axis: capitalize(a.axis) }} />
                    </td>
                    <td class="num"><PanelLine id="retirement.axis_carried" vars={{ score: signed(a.score), rank: signed(a.rank) }} /></td>
                  </tr>
                ))}
            </tbody>
          </table>
          {/* 532: a score that ended below 0 has no row above: it is 0 now. */}
          {navShown(v, 'ideologies') && r.ideology_reset && (
            <p class="muted" data-testid="ideology-below-zero"><PanelLine id="ideologies.below_zero" /></p>
          )}
        </Section>
        )}
        <button type="button" class="big" data-testid="continue" onClick={(e) => (e.detail > 0 && justMoved() ? undefined : continueAfterRetirement())}>
          Continue
        </button>
        <PopupPause onPause={() => continueAfterRetirement(true)} />
      </div>
    </div>
  );
}
