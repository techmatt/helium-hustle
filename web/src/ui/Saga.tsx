// The later acts' panels (DRAFT, 042; docs/arc.md): Meta (the reset plan), Vault and Dyson
// (with the outcome once won), the bottom bar's calendar and the timeline summary's body. Each shows
// what the view's `saga` has; every number and rule comes from the engine. (The Timeline
// view: TimelineView.tsx; Earth Tech: EarthTechView.tsx.)

import type { EndSummary, View } from '../engine';
import { capitalize, num, slotLetter } from '../format';
import { panelEntries } from './resourceOrder';
import { act, type Store } from '../store';
import { Bar, PanelLine, ResChip, Section, modText, name } from './common';
import { Project } from './Projects';
import { Chip } from './icons';
import { useRetireHover } from './retireHover';

/** The tag on every draft panel's header. */
function Draft() {
  return (
    <span class="draft-tag" title="A draft: rough mechanics and placeholder numbers">
      DRAFT
    </span>
  );
}

function Head({ title }: { title: string }) {
  return (
    <h2>
      {title} <Draft />
    </h2>
  );
}

// ---- The bottom bar's calendar (249) ------------------------------------------------

const CALENDAR_TIP = 'The calendar: a day is a day; a retirement costs years';

/** Whether the bottom bar's calendar shows (216: from Act 2's start in timeline 1 and from
 * the first day of every later one). */
export function calendarShown(v: View): boolean {
  return v.saga.revealed && v.saga.timeline !== null;
}

/** The bottom bar's "Timeline N", before the date (249: the calendar strip folded into the
 * bar, "Timeline 1 · 2125, day 354 · Run 5"; 258 dropped the years until arrival). */
export function CalendarHead({ v }: { v: View }) {
  const t = v.saga.timeline;
  if (!calendarShown(v) || !t) return null;
  return (
    <span class="status-timeline" data-testid="calendar-strip" title={CALENDAR_TIP}>
      {t.super_timeline ? 'Super timeline' : 'Timeline'} <b data-testid="calendar-timeline">{t.number}</b>
    </span>
  );
}

/** While a Retire button is hovered (243), the bottom bar's "retire now: back online 2130",
 * after the run; nothing otherwise (258, parked P1: the years until arrival left the bar,
 * they stay on the Timeline view and the Space screen). */
export function CalendarRetire({ v }: { v: View }) {
  const g = v.saga;
  const retiring = useRetireHover();
  if (!calendarShown(v) || !retiring || g.back_online_year === null) return null;
  return (
    <span class="status-arrival" title={CALENDAR_TIP}>
      <span class="status-sep"> · </span>
      <span class="calendar-retire" data-testid="calendar-retire">
        retire now: back online {g.back_online_year}
      </span>
    </span>
  );
}

// ---- The timeline summary (216) -------------------------------------------------

/** The timeline summary's body (216): this timeline against the one before, and the records
 * before and after its end. The modal (App) shows it. */
export function EndSummaryBody({ v, sum }: { v: View; sum: EndSummary }) {
  const e = sum.end;
  const prior = sum.prior;
  const better = (now: string, was: string | undefined) => was !== undefined && Number(now) > Number(was);
  return (
    <>
      <table class="grid-table kv" data-testid="timeline-summary-table">
        <thead>
          <tr>
            <th />
            <th class="num">Timeline {e.number}</th>
            <th class="num">{prior ? `Timeline ${prior.number}` : 'Before'}</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td>Credits earned</td>
            <td class={`num${better(e.credits_earned, prior?.credits_earned) ? ' pos' : ''}`}>{num(e.credits_earned)}</td>
            <td class="num muted">{prior ? num(prior.credits_earned) : '—'}</td>
          </tr>
          {v.saga.records.axes.map((a) => {
            const now = e.invested[a.axis] ?? '0';
            const was = prior ? (prior.invested[a.axis] ?? '0') : undefined;
            return (
              <tr key={a.axis}>
                <td>
                  <Chip id={a.axis} title={capitalize(a.axis)} /> Invested in {capitalize(a.axis)}
                </td>
                <td class={`num${better(now, was) ? ' pos' : ''}`}>{num(now)}</td>
                <td class="num muted">{was !== undefined ? num(was) : '—'}</td>
              </tr>
            );
          })}
          <tr>
            <td>
              <Chip id="insight" title="Insight" /> Insight held at the end
            </td>
            <td class={`num${better(e.insight, prior?.insight) ? ' pos' : ''}`}>{num(e.insight)}</td>
            <td class="num muted">{prior ? num(prior.insight) : '—'}</td>
          </tr>
          <tr>
            <td>Earth Tech made</td>
            <td class="num">{num(e.earth_tech_made)}</td>
            <td class="num muted">{prior ? num(prior.earth_tech_made) : '—'}</td>
          </tr>
          <tr title="An estimate (258): each warship's hull and fire, counters and pairs ignored">
            <td>Fleet strength at the arrival (est.)</td>
            <td class={`num${better(e.fleet_strength, prior?.fleet_strength) ? ' pos' : ''}`} data-testid="timeline-summary-fleet">
              {num(e.fleet_strength, 0)}
            </td>
            <td class="num muted">{prior ? num(prior.fleet_strength, 0) : '—'}</td>
          </tr>
        </tbody>
      </table>
      {(e.wave_achievements ?? []).length > 0 && (
        <p data-testid="timeline-summary-waves">
          Wave achievements earned:{' '}
          {(e.wave_achievements ?? []).map((n) => v.achievements.waves.find((w) => w.wave === n)?.name ?? `Wave ${n}`).join(', ')}{' '}
          <span class="muted">(kept for good: the Achievements view)</span>
        </p>
      )}
      <h3>What passes down</h3>
      <table class="grid-table kv" data-testid="timeline-summary-records">
        <tbody>
          <tr>
            <td>Credits paid (best timeline's credits)</td>
            <td class="num">
              {modText(sum.after.credit_mult)}
              {sum.after.credit_mult !== sum.before.credit_mult && <span class="pos"> (was {modText(sum.before.credit_mult)})</span>}
            </td>
          </tr>
          {sum.after.axes.map((a, i) => {
            const b = sum.before.axes[i];
            return (
              <tr key={a.axis}>
                <td>{capitalize(a.axis)} record rank: what funding another axis takes from it</td>
                <td class="num">
                  rank {a.rank}, {modText(a.cross_factor)}
                  {b && b.rank !== a.rank && <span class="pos"> (was rank {b.rank})</span>}
                </td>
              </tr>
            );
          })}
          <tr>
            <td>Earth Tech control a new timeline starts with (best timeline's {num(sum.after.earth_tech)} Earth Tech made)</td>
            <td class="num">
              {(Number(sum.after.focus_base) * 100).toFixed(2)}%
              {sum.after.focus_base !== sum.before.focus_base && <span class="pos"> (was {(Number(sum.before.focus_base) * 100).toFixed(2)}%)</span>}
            </td>
          </tr>
          <tr>
            <td>Insight a new timeline starts with ({Math.round(100 * Number(sum.after.insight_carry))}% of the best timeline's)</td>
            <td class="num">
              {num(sum.after.insight_start)}
              {sum.after.insight_start !== sum.before.insight_start && <span class="pos"> (was {num(sum.before.insight_start)})</span>}
            </td>
          </tr>
        </tbody>
      </table>
      {sum.after.credit_mult === sum.before.credit_mult && sum.after.insight_start === sum.before.insight_start && sum.after.focus_base === sum.before.focus_base && sum.after.axes.every((a, i) => a.rank === sum.before.axes[i]?.rank) && (
        <p class="muted" data-testid="timeline-summary-same">
          <PanelLine id="timeline.summary_same" />
        </p>
      )}
    </>
  );
}

// ---- Meta ----------------------------------------------------------------------

export function MetaController({ s }: { s: Store }) {
  const v = s.view;
  const plan = v.saga.reset_plan;
  return (
    <div class="panel" data-panel="meta">
      <Head title="Meta" />
      <p class="muted">
        <PanelLine id="meta.intro" />
      </p>
      {!v.saga.reset_plan_open && (
        <p class="muted">
          <PanelLine id="meta.locked" />
        </p>
      )}
      {v.library.length === 0 && (
        <p class="muted">
          <PanelLine id="meta.library_empty" />
        </p>
      )}
      <table class="grid-table kv">
        <tbody>
          {v.programs.map((_, i) => {
            const slot = plan[String(i)];
            return (
              <tr key={i}>
                <td>Program {slotLetter(i)}</td>
                <td>
                  <select
                    aria-label={`Program ${slotLetter(i)} at each new run`}
                    disabled={!v.saga.reset_plan_open}
                    value={slot === undefined ? '' : String(slot)}
                    onChange={(e) => {
                      const x = e.currentTarget.value;
                      act({ type: 'set_reset_plan', program: i, loadout: x === '' ? null : Number(x) });
                    }}
                  >
                    <option value="">none</option>
                    {v.library.map((l, j) => (
                      <option key={j} value={String(j)}>
                        {l.name}
                      </option>
                    ))}
                  </select>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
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
      <Head title="Vault" />
      <p class="muted">
        <PanelLine id="vault.intro" />
      </p>
      {!g.vault_open && (
        <p class="muted">
          <PanelLine id="vault.locked" />
        </p>
      )}
      <Section title="In the vault">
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
      <Section title="Deposit">
        <p>
          <ResChip v={v} id={TACHYON} /> {name(v, TACHYON)} on hand: <strong>{num(g.tachyon_here)}</strong>{' '}
          <button
            type="button"
            disabled={g.deposit_blocker !== null}
            title={g.deposit_blocker ?? undefined}
            onClick={() => act({ type: 'deposit', resource: TACHYON })}
          >
            Deposit
          </button>
        </p>
      </Section>
      <Section title="Super timeline">
        <div class="saga-bar">
          <Bar frac={Number(stored) / Number(g.super_tachyon)} label={`${num(stored)} / ${num(g.super_tachyon)}`} />
        </div>
        <p class="muted small">
          <PanelLine id="vault.super" vars={{ amount: num(g.super_tachyon), resource: name(v, TACHYON) }} />
        </p>
        {g.super_blocker && <p class="muted small">{g.super_blocker}</p>}
        <button type="button" class="big" disabled={g.super_blocker !== null} onClick={() => act({ type: 'begin_super_timeline' })}>
          Begin Super Timeline
        </button>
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
      <Head title="Dyson Sphere" />
      <p class="muted">
        <PanelLine id="dyson.intro" />
      </p>
      {p ? (
        <Project v={v} p={p} fresh={s.fresh} />
      ) : (
        <p class="muted">
          <PanelLine id="dyson.locked" />
        </p>
      )}
      {v.saga.victory && (
        <Section title="The ending">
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
const ENDING_FALLBACK = 'The swarm overloads everywhere it has ever been. The calendar stops. The Moon is quiet.';

/** The outcome's paragraphs (a blank line apart in the text; one panel's). */
function endingText(v: View) {
  // The Epilogue is the quest in progress after victory (`story` lists completed ones).
  const ep = v.story.find((e) => e.id === OUTCOME_QUEST) ?? (v.quest?.id === OUTCOME_QUEST ? v.quest : undefined);
  const text = ep?.story?.join('\n\n') || ENDING_FALLBACK;
  return text
    .split(/\n\s*\n/)
    .filter((p) => p.trim())
    .map((p) => <p key={p}>{p}</p>);
}
