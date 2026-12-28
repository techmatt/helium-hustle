// The later acts' panels (DRAFT, 042; docs/arc.md): Vault and Dyson
// (with the outcome once won), the bottom bar's calendar and the timeline summary's body. Each shows
// what the view's `saga` has; every number and rule comes from the engine. (The Timeline
// view: TimelineView.tsx; Earth Tech: EarthTechView.tsx.)

import type { ComponentChildren } from 'preact';
import type { EndSummary, View } from '../engine';
import { capitalize, num, otherFactions, percentLess, sharePercent as pct } from '../format';
import { panelEntries } from './resourceOrder';
import { act, type Store } from '../store';
import { paragraphsOf } from '../story';
import { Bar, PanelHeader, PanelLine, ResChip, Section, modText, name } from './common';
import { Project } from './Projects';
import { Chip } from './icons';
import { Term } from './HelpCard';
import { tip } from './helpText';
import { useRetireHover } from './retireHover';
import { bonusText } from './timelineData';
import { panelText } from '../panelText';

/** The tag on every draft panel's header. */
function Draft() {
  return (
    <span class="draft-tag" {...tip(panelText('vault.draft'))}>
      <PanelLine id="vault.draft_tag" />
    </span>
  );
}

// ---- The bottom bar's calendar (249) ------------------------------------------------

/** In the hover of the bar's whole line (445), under the date and the uptime. */
export const CALENDAR_TIP = () => panelText('status.calendar');

/** Whether the bottom bar's calendar shows (216: from Act 2's start in timeline 1 and from
 * the first day of every later one). */
export function calendarShown(v: View): boolean {
  return v.saga.revealed && v.saga.timeline !== null;
}

/** The bottom bar's "Timeline N", before the date (249: the calendar strip folded into the
 * bar, "Timeline 1 · 2125 · Run 5 · Uptime: 113 days"; 258 dropped the years until arrival). */
export function CalendarHead({ v }: { v: View }) {
  const t = v.saga.timeline;
  if (!calendarShown(v) || !t) return null;
  return (
    <span class="status-timeline" data-testid="calendar-strip">
      {t.super_timeline ? <><PanelLine id="status.super" /><span class="super-word"> <PanelLine id="status.super_word" /></span></> : <PanelLine id="status.timeline" />} <b data-testid="calendar-timeline">{t.number}</b>
    </span>
  );
}

/** While a Retire button is hovered (243), the bottom bar's "retire now: back online 2130",
 * after the uptime; nothing otherwise (258, parked P1: the years until arrival left the bar,
 * they stay on the Timeline view and the Space screen). */
export function CalendarRetire({ v }: { v: View }) {
  const g = v.saga;
  const retiring = useRetireHover();
  if (!calendarShown(v) || !retiring || g.back_online_year === null) return null;
  return (
    <span class="status-arrival">
      <span class="status-sep"> · </span>
      <span class="calendar-retire" data-testid="calendar-retire"><PanelLine id="status.retire_now" vars={{ year: g.back_online_year }} />
      </span>
    </span>
  );
}

// ---- The timeline summary (216) -------------------------------------------------

/** The timeline summary's body (216; 357, Matt: much terser): this timeline's figures against
 * the one before (an ideology's and Insight's rows only when this timeline's is not zero, the "Before" column
 * only when there was one), the next timeline's bonuses that changed, each "(was …)", and one
 * closing line on the wave bonus. The records' formulas and what passes back are on the
 * Timeline page. The modal (App) shows it. */
export function EndSummaryBody({ v, sum }: { v: View; sum: EndSummary }) {
  const e = sum.end;
  const prior = sum.prior;
  const better = (now: string, was: string | undefined) => was !== undefined && Number(now) > Number(was);
  // "was" compares the shown text (329): an exact change too small to show read
  // "×0.33 (was ×0.33)".
  const changed: { key: string; label: string; now: string; was: string }[] = [];
  const push = (key: string, label: string, now: string, was: string) => {
    if (now !== was) changed.push({ key, label, now, was });
  };
  push('credits', panelText('timeline.summary_credits'), modText(sum.after.credit_mult), modText(sum.before.credit_mult));
  sum.after.axes.forEach((a, i) => {
    const b = sum.before.axes[i];
    const cut = percentLess(a.cross_factor);
    const was = b ? percentLess(b.cross_factor) : cut;
    // The figure sits inside the sentence.
    if (cut !== was) changed.push({ key: `axis-${a.axis}`, label: panelText('timeline.summary_axis', { others: otherFactions(sum.after.axes, a.axis), axis: capitalize(a.axis), cut }), now: '', was });
  });
  push('focus', panelText('timeline.summary_control'), pct(sum.after.focus_base), pct(sum.before.focus_base));
  push('insight', panelText('timeline.summary_starting_insight'), num(sum.after.insight_start), num(sum.before.insight_start));
  const nonZero = (x: string | undefined) => x !== undefined && Number(x) !== 0;
  // A row: this timeline's figure, the one before's ("–" without one), green when better.
  const row = (key: string, label: ComponentChildren, now: string, was: string | undefined, show: (x: string) => string, up = true, testid?: string) => (
    <tr key={key}>
      <td>{label}</td>
      <td class={`num${up && better(now, was) ? ' pos' : ''}`} data-testid={testid}>
        {show(now)}
      </td>
      {prior && <td class="num muted">{was !== undefined ? show(was) : '–'}</td>}
    </tr>
  );
  return (
    <>
      <table class="grid-table kv" data-testid="timeline-summary-table">
        {prior && (
          <thead>
            <tr>
              <th />
              <th class="num"><PanelLine id="timeline.name" vars={{ number: e.number }} /></th>
              <th class="num"><PanelLine id="timeline.name" vars={{ number: prior.number }} /></th>
            </tr>
          </thead>
        )}
        <tbody>
          {row('credits', panelText('stats.credits_earned'), e.credits_earned, prior?.credits_earned, (x) => num(x))}
          {row('tech', panelText('timeline.summary_tech'), e.earth_tech_made, prior?.earth_tech_made, (x) => num(x), false)}
          {row(
            'fleet',
            <span {...tip(panelText('timeline.summary_fleet_help'))}>
              <PanelLine id="timeline.summary_fleet" vars={{ fleet: <Term id="fleet" /> }} /></span>,
            e.fleet_strength,
            prior?.fleet_strength,
            (x) => num(x, 0),
            true,
            'timeline-summary-fleet',
          )}
          {v.saga.records.axes
            .filter((a) => nonZero(e.invested[a.axis]))
            .map((a) =>
              row(
                `axis-${a.axis}`,
                <>
                  <Chip id={a.axis} title={capitalize(a.axis)} /> <PanelLine id="timeline.summary_invested" vars={{ axis: capitalize(a.axis) }} />
                </>,
                e.invested[a.axis] ?? '0',
                prior ? (prior.invested[a.axis] ?? '0') : undefined,
                (x) => num(x),
              ),
            )}
          {nonZero(e.insight) &&
            row(
              'insight',
              <>
                <Chip id="insight" title={panelText('timeline.summary_insight')} /> <PanelLine id="timeline.summary_insight_made" />
              </>,
              e.insight,
              prior?.insight,
              (x) => num(x),
            )}
        </tbody>
      </table>
      {(e.wave_achievements ?? []).length > 0 && (
        <p data-testid="timeline-summary-waves"><PanelLine id="timeline.summary_achievements" vars={{ names: (e.wave_achievements ?? []).map((n) => v.achievements.waves.find((w) => w.wave === n)?.name ?? panelText('timeline.summary_wave', { wave: n })).join(', ') }} />
        </p>
      )}
      {changed.length > 0 ? (
        <>
          <h3><PanelLine id="timeline.summary_next" /></h3>
          <ul class="summary-changes" data-testid="timeline-summary-records">
            {changed.map((c) => (
              <li key={c.key}>
                {c.label}{c.now && ` ${c.now}`} <span class="muted"><PanelLine id="timeline.summary_was" vars={{ was: c.was }} /></span>
              </li>
            ))}
          </ul>
        </>
      ) : (
        <p class="muted" data-testid="timeline-summary-same">
          <PanelLine id="timeline.summary_same" />
        </p>
      )}
      <p class="muted small" data-testid="timeline-summary-wave-bonus">
        <PanelLine id="timeline.summary_records" vars={{ waves: sum.waves === 0 ? panelText('timeline.summary_no_waves') : sum.waves === 1 ? panelText('timeline.summary_wave_won') : panelText('timeline.summary_waves_won', { waves: sum.waves }), bonus: bonusText(sum.wave_bonus) }} /></p>
    </>
  );
}

// ---- Vault ---------------------------------------------------------------------

const TACHYON = 'tachyon';

export function Vault({ s }: { s: Store }) {
  const v = s.view;
  const g = v.saga;
  const stored = g.vault[TACHYON] ?? '0';
  return (
    <div class="panel" data-panel="vault">
      <PanelHeader
        title={
          <>
            <PanelLine id="vault.title" /> <Draft />
          </>
        }
        help="vault.intro"
      />
      {!g.vault_open && (
        <p class="muted">
          <PanelLine id="vault.locked" />
        </p>
      )}
      <Section title={panelText('vault.section')}>
        {Object.keys(g.vault).length === 0 ? (
          <p class="muted">
            <PanelLine id="vault.empty" />
          </p>
        ) : (
          <table class="grid-table kv">
            <tbody>
              {panelEntries(v.resources, g.vault).map(([res, amt]) => (
                <tr key={res}>
                  <td>
                    <ResChip v={v} id={res} /> {name(v, res)}
                  </td>
                  <td class="num">{num(amt)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </Section>
      <Section title={panelText('vault.deposit')}>
        <p>
          <ResChip v={v} id={TACHYON} /> <PanelLine id="vault.on_hand" vars={{ resource: name(v, TACHYON), amount: <strong>{num(g.tachyon_here)}</strong> }} />{' '}
          <button
            type="button"
            disabled={g.deposit_blocker !== null}
            {...tip(g.deposit_blocker ?? undefined)}
            onClick={() => act({ type: 'deposit', resource: TACHYON })}
          >
            <PanelLine id="vault.deposit" />
          </button>
        </p>
      </Section>
      <Section title={panelText('vault.super_title')}>
        <div class="saga-bar">
          <Bar frac={Number(stored) / Number(g.super_tachyon)} label={`${num(stored)} / ${num(g.super_tachyon)}`} />
        </div>
        <p class="muted small">
          <PanelLine id="vault.super" vars={{ amount: num(g.super_tachyon), resource: name(v, TACHYON) }} />
        </p>
        {/* Why it can't begin is the engine's refusal: the disabled button's tooltip, as
            Deposit's is, never panel text. */}
        <button
          type="button"
          class="big"
          disabled={g.super_blocker !== null}
          {...tip(g.super_blocker ?? undefined)}
          onClick={() => act({ type: 'begin_super_timeline' })}
        ><PanelLine id="vault.begin" /></button>
      </Section>
    </div>
  );
}

// ---- Dyson ---------------------------------------------------------------------

const DYSON = 'dyson_sphere';

export function Dyson({ s }: { s: Store }) {
  const v = s.view;
  const p = v.projects.find((x) => x.id === DYSON);
  return (
    <div class="panel" data-panel="dyson">
      <PanelHeader
        title={
          <>
            <PanelLine id="dyson.title" /> <Draft />
          </>
        }
        help="dyson.intro"
      />
      {p ? (
        <Project v={v} p={p} fresh={s.fresh} />
      ) : (
        <p class="muted">
          <PanelLine id="dyson.locked" />
        </p>
      )}
      {v.saga.victory && (
        <Section title={panelText('dyson.ending')}>
          <blockquote data-testid="ending">{endingText(v)}</blockquote>
        </Section>
      )}
    </div>
  );
}

// ---- The ending ----------------------------------------------------------------
// No modal of its own (Matt, 165): the Epilogue's popup tells the outcome; the Dyson
// panel keeps it after.

/** The quest whose story tells the outcome: the Epilogue's since 150 moved it there
 * (Overload's story is its setup; 165: the ending showed the setup). */
const OUTCOME_QUEST = 'qepilogue';
const ENDING_FALLBACK = () => panelText('dyson.ending_fallback');

/** The outcome's paragraphs (a blank line apart in the text; one panel's). */
function endingText(v: View) {
  // The Epilogue is the quest in progress after victory (`story` lists completed ones).
  const ep = v.story.find((e) => e.id === OUTCOME_QUEST) ?? (v.quest?.id === OUTCOME_QUEST ? v.quest : undefined);
  const text = ep?.story?.join('\n\n') || ENDING_FALLBACK();
  return paragraphsOf(text).map((p) => <p key={p}>{p}</p>);
}
