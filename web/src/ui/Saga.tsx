// The later acts' panels (DRAFT, 042; docs/arc.md): Timeline, Earth Lab, Meta-Controller,
// Vault and Dyson (with the outcome once won), the calendar strip. Each shows what the view's
// `saga` has; every number and rule comes from the engine.

import type { EndSummary, TechView, View } from '../engine';
import { capitalize, num, slotLetter } from '../format';
import { panelEntries } from './resourceOrder';
import { act, type Store } from '../store';
import { Bar, ResChip, Section, name } from './common';
import { Project } from './Projects';
import { Chip } from './icons';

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

// ---- Calendar strip ------------------------------------------------------------

/** Years, one decimal (display only; the engine's year length). */
function years(days: number, perYear: number): string {
  return (days / perYear).toFixed(1);
}

/** "Timeline N · 2134 · the swarm arrives 2200 (66 years)", from Act 2 on (216: the arrival
 * date shows from Act 2's start in timeline 1 and from the first day of every later one). */
export function CalendarStrip({ v }: { v: View }) {
  const g = v.saga;
  const t = g.timeline;
  if (!g.revealed || !t) return null;
  const head = `${t.super_timeline ? 'Super timeline' : 'Timeline'} ${t.number}`;
  const left = g.days_left ?? 0;
  return (
    <div class="calendar-strip" data-testid="calendar-strip" title="The calendar: a day is a day; a retirement costs years">
      {head} · <b data-testid="calendar-year">{g.year}</b> ·{' '}
      {g.victory ? (
        'the swarm is gone'
      ) : left > 0 ? (
        <span data-testid="calendar-arrival">
          the swarm arrives {g.arrival_year} ({years(left, g.days_per_year)} years)
        </span>
      ) : (
        <span class="neg">the swarm is here</span>
      )}
    </div>
  );
}

// ---- Timeline records (216) ------------------------------------------------------

const factor = (x: string) => `×${Number(x).toFixed(2)}`;

/** The timeline records' strip: what passes down from the best timelines, and what it does. */
export function RecordsStrip({ v }: { v: View }) {
  const rec = v.saga.records;
  return (
    <div class="records-strip" data-testid="records-strip">
      <span class="records-head" title="Timeline records: automatic and permanent, the best of any timeline (not run bests)">
        Timeline records
      </span>
      <span class="records-item" data-testid="record-credits" title={`Credits paid ×this. The best timeline's credits earned; at most ${factor(rec.credit_mult_max)}`}>
        <Chip id="credits" title="Credits" /> {num(rec.credits)} earned → credits {factor(rec.credit_mult)}
      </span>
      {rec.axes.map((a) => (
        <span
          key={a.axis}
          class="records-item"
          data-record-axis={a.axis}
          title={`The most invested in ${capitalize(a.axis)} in one timeline, as a rank (at most ${rec.rank_max}): funding another axis takes ${factor(a.cross_factor)} as much from it`}
        >
          <Chip id={a.axis} title={capitalize(a.axis)} /> {capitalize(a.axis)} rank {a.rank} → loss {factor(a.cross_factor)}
        </span>
      ))}
      <span
        class="records-item"
        data-testid="record-insight"
        title={`The most Insight one timeline ended with: each new timeline starts with ${Math.round(100 * Number(rec.insight_carry))}% of it`}
      >
        <Chip id="insight" title="Insight" /> {num(rec.insight)} Insight → starts with {num(rec.insight_start)}
      </span>
    </div>
  );
}

/** The timeline summary's body (216): this timeline against the one before, and the records
 * before and after its end. The modal (App) and the Timeline panel both show it. */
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
            <td class="num">{num(e.science_made)}</td>
            <td class="num muted">{prior ? num(prior.science_made) : '—'}</td>
          </tr>
        </tbody>
      </table>
      <h3>What passes down</h3>
      <table class="grid-table kv" data-testid="timeline-summary-records">
        <tbody>
          <tr>
            <td>Credits paid (best timeline's credits)</td>
            <td class="num">
              {factor(sum.after.credit_mult)}
              {sum.after.credit_mult !== sum.before.credit_mult && <span class="pos"> (was {factor(sum.before.credit_mult)})</span>}
            </td>
          </tr>
          {sum.after.axes.map((a, i) => {
            const b = sum.before.axes[i];
            return (
              <tr key={a.axis}>
                <td>{capitalize(a.axis)} record rank: what funding another axis takes from it</td>
                <td class="num">
                  rank {a.rank}, {factor(a.cross_factor)}
                  {b && b.rank !== a.rank && <span class="pos"> (was rank {b.rank})</span>}
                </td>
              </tr>
            );
          })}
          <tr>
            <td>Insight a new timeline starts with ({Math.round(100 * Number(sum.after.insight_carry))}% of the best timeline's)</td>
            <td class="num">
              {num(sum.after.insight_start)}
              {sum.after.insight_start !== sum.before.insight_start && <span class="pos"> (was {num(sum.before.insight_start)})</span>}
            </td>
          </tr>
        </tbody>
      </table>
      {sum.after.credit_mult === sum.before.credit_mult && sum.after.insight_start === sum.before.insight_start && sum.after.axes.every((a, i) => a.rank === sum.before.axes[i]?.rank) && (
        <p class="muted" data-testid="timeline-summary-same">
          No record improved this timeline: what passes down is as it was.
        </p>
      )}
    </>
  );
}

// ---- Timeline ------------------------------------------------------------------

const OUTCOMES: Record<string, string> = { fell: 'Earth fell', super: 'Spent the vault', victory: 'Victory' };

export function Timeline({ s }: { s: Store }) {
  const v = s.view;
  const g = v.saga;
  const t = g.timeline;
  return (
    <div class="panel" data-panel="timeline">
      <Head title="Timeline" />
      <p class="muted">
        A swarm is coming, on a date the Deep Space Telescope's data gave. Each retirement costs {num(g.retire_years)} years. When the swarm arrives
        its battle is lost, Earth falls and the mind goes back to its first moment: a new timeline begins in {g.start_year}, toward the same date.
        The best timelines' records pass down.
      </p>
      <RecordsStrip v={v} />
      {t ? (
        <Section title={`${t.super_timeline ? 'Super timeline' : 'Timeline'} ${t.number}: ${g.year}`}>
          <div class="saga-bar">
            <Bar
              frac={t.arrival > 0 ? t.day / t.arrival : 1}
              tone="red"
              label={`${g.year} / ${g.arrival_year}`}
            />
          </div>
          <table class="grid-table kv">
            <tbody>
              <tr>
                <td>The swarm arrives</td>
                <td class="num">{`${g.arrival_year} (in ${years(g.days_left ?? 0, g.days_per_year)} years)`}</td>
              </tr>
              <tr>
                <td>Credits earned this timeline</td>
                <td class="num">{num(g.credits_earned)}</td>
              </tr>
              <tr>
                <td>Earth Tech made this timeline</td>
                <td class="num">{num(t.science_made)}</td>
              </tr>
              <tr>
                <td>Swarm strength</td>
                <td class="num">{num(t.strength)}</td>
              </tr>
              {g.entangled && (
                <tr>
                  <td colSpan={2} class="neg">
                    The swarm is entangled across timelines.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </Section>
      ) : (
        <p class="muted">No timeline yet.</p>
      )}
      <Section title={`Past timelines (${g.history.length})`}>
        {g.history.length === 0 ? (
          <p class="muted">None yet.</p>
        ) : (
          <table class="grid-table" data-testid="timeline-history">
            <thead>
              <tr>
                <th>#</th>
                <th class="num">Ended</th>
                <th class="num">Credits earned</th>
                <th class="num">Earth Tech</th>
                <th>Outcome</th>
              </tr>
            </thead>
            <tbody>
              {g.history.map((h) => (
                <tr key={h.number}>
                  <td>{h.number}</td>
                  <td class="num">{h.year}</td>
                  <td class="num">{num(h.credits_earned)}</td>
                  <td class="num">{num(h.science_made)}</td>
                  <td>{OUTCOMES[h.outcome] ?? capitalize(h.outcome)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </Section>
      {g.last_end && (
        <Section title={`Timeline ${g.last_end.end.number}'s end`}>
          <EndSummaryBody v={v} sum={g.last_end} />
        </Section>
      )}
    </div>
  );
}

// ---- Earth Lab -----------------------------------------------------------------

const SCOPES: Record<string, string> = { timeline: 'this timeline', next_timeline: 'next timeline too', forever: 'for good' };

export function EarthLab({ s }: { s: Store }) {
  const v = s.view;
  return (
    <div class="panel" data-panel="earth_lab">
      <Head title="Earth Lab" />
      <p class="muted">
        Earth Tech to spend: <strong>{num(v.saga.science)}</strong>. Earth techs are kept for this timeline, the next one too, or for good.
      </p>
      <div class="cards">
        {v.saga.techs.map((t) => (
          <Tech key={t.id} t={t} />
        ))}
      </div>
    </div>
  );
}

function Tech({ t }: { t: TechView }) {
  return (
    <div class={`card tech${t.held ? ' done' : t.blocker ? '' : ' can-buy'}`} data-id={t.id}>
      <div class="card-head">
        <h3>{t.name}</h3>
        {t.held && <span class="ok">✓ Held</span>}
      </div>
      <p class="desc">{t.description}</p>
      <p class="small">
        Cost {num(t.cost)} Earth Tech · kept {SCOPES[t.scope] ?? t.scope}
        {t.held && t.ends_left !== null && <span class="muted"> · survives {t.ends_left} more timeline ends</span>}
      </p>
      {!t.held && (
        <>
          {t.blocker && <p class="muted small">{t.blocker}</p>}
          <button type="button" disabled={t.blocker !== null} onClick={() => act({ type: 'buy_earth_tech', tech: t.id })}>
            Buy
          </button>
        </>
      )}
    </div>
  );
}

// ---- Meta-Controller -----------------------------------------------------------

export function MetaController({ s }: { s: Store }) {
  const v = s.view;
  const plan = v.saga.reset_plan;
  return (
    <div class="panel" data-panel="meta">
      <Head title="Meta-Controller" />
      <p class="muted">The reset plan: at the start of every run, each program tab loads the saved program picked here.</p>
      {!v.saga.reset_plan_open && <p class="muted">Needs the Meta-Controller tech (Earth Lab).</p>}
      {v.library.length === 0 && <p class="muted">The loadout library is empty: save a program first (Save, in a program tab).</p>}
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
      <p class="muted">A repository outside time: what is deposited here survives every timeline.</p>
      {!g.vault_open && <p class="muted">Needs the Temporal Vault tech (Earth Lab).</p>}
      <Section title="In the vault">
        {Object.keys(g.vault).length === 0 ? (
          <p class="muted">Empty.</p>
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
          Spend {num(g.super_tachyon)} {name(v, TACHYON)} on a super timeline: a far-off swarm, and resources and projects that survive every
          retirement inside it.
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
      <p class="muted">Enclose the Sun, and be at the finished sphere when the swarm arrives.</p>
      {p ? <Project v={v} p={p} fresh={s.fresh} /> : <p class="muted">Not unlocked yet.</p>}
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
