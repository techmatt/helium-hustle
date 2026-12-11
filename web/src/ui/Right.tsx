// Right column: the main quest, program tabs (processors, command lines), Events (this
// run's one-off events and project completions), the open side quests, Recent Activity
// (filling the height left, truncated, "Show all" to expand) and at the foot the active
// main quest's picture (the lunar-base horizon when it has none).

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Activity, View } from '../engine';
import { num, runDateText, slotLetter } from '../format';
import { storageGet, storageSet } from '../save';
import {
  act,
  eventItems,
  eventLines,
  markRead,
  replayEvent,
  replayProject,
  showSideQuest,
  store,
  unreadIn,
  type EventSection,
  type Store,
} from '../store';
import { daysPerWake } from '../clock';
import { PanelLine, ProgressBar, Quest, ResChip, Section, name } from './common';
import { QuestPicture, questPicture } from './art';
import { Horizon } from './icons';
import { AddLogic } from './ProgramLogic';
import { Library, type LibraryMode } from './Library';
import { elseDepth } from './programEdit';
import { editProgram } from './programStore';
import { ProgramLines } from './ProgramLines';
import { typeName } from './spaceDraw';
import { tip } from './helpText';

export function Right({
  s,
  program,
  setProgram,
}: {
  s: Store;
  program: number;
  setProgram: (i: number) => void;
}) {
  return (
    <aside class="col-right">
      {/* The main-story quest's own slot: nothing else is ever drawn here. */}
      {s.view.quest && (
        <div class="quest-pin" data-testid="quest-pin">
          <div class="quest-pin-label">Main quest</div>
          <Quest v={s.view} />
        </div>
      )}
      {/* The program, from day 1: Programming opens only the full editor (the Programs view). */}
      <Programs s={s} program={program} setProgram={setProgram} />
      <Events s={s} />
      {/* The active main quest's picture; the lunar-base horizon when it has none. */}
      {questPicture(s.view.quest?.picture) ? (
        <div class="horizon quest-scene" data-quest={s.view.quest?.id} aria-hidden="true">
          <QuestPicture stem={s.view.quest?.picture} at="scene" />
        </div>
      ) : (
        <Horizon v={s.view} />
      )}
    </aside>
  );
}

/** Whether Side Quests is unfolded, kept while the section is gone (none open) as Events'
 * fold is kept while it is mounted: for this page's life, not saved. */
let sideQuestsOpen = true;

/** The open side quests (started, not done), a fold styled like Events: the header counts
 * those done of those started and, folded, shows the closest-to-done one's progress; each
 * line its title and progress, a click opens its popup. Nothing when none is open: a
 * finished one lives only in the Story view. */
function SideQuests({ v }: { v: View }) {
  const [unfolded, setUnfolded] = useState(sideQuestsOpen);
  const open = v.side_quests.filter((q) => !q.done);
  if (open.length === 0) return null;
  const done = v.side_quests.length - open.length;
  const frac = (q: (typeof open)[number]) => (q.progress ? Number(q.progress.now) / Number(q.progress.target) : -1);
  const closest = open.reduce((a, b) => (frac(b) > frac(a) ? b : a));
  const title = (
    <>
      Side Quests ({done}/{v.side_quests.length})
      {!unfolded && closest.progress && (
        <span class="side-fold-peek muted">
          {' '}
          {closest.title}: {num(closest.progress.now)} / {num(closest.progress.target)}
        </span>
      )}
    </>
  );
  return (
    <Section
      title={title}
      dark
      testid="side-quests"
      open={unfolded}
      onToggle={(o) => {
        sideQuestsOpen = o;
        setUnfolded(o);
      }}
    >
      {open.map((q) => (
        <button type="button" key={q.id} class="side-pin-item" data-side-quest={q.id} {...tip('Show this side quest')} onClick={() => showSideQuest(q)}>
          <span class="side-pin-title">{q.title}</span>
          {q.progress && <ProgressBar p={q.progress} />}
        </button>
      ))}
    </Section>
  );
}

function Programs({
  s,
  program,
  setProgram,
}: {
  s: Store;
  program: number;
  setProgram: (i: number) => void;
}) {
  const v = s.view;
  const p = v.programs[program];
  const [library, setLibrary] = useState<LibraryMode | null>(null);
  if (!p) return null;
  const entries = p.entries;
  const perRedraw = daysPerWake(s.speed);
  const span = perRedraw > 1;
  const procs = (by: number) => {
    const now = store.view.programs[program]?.processors ?? 0;
    act({ type: 'set_processors', program, processors: Math.max(0, now + by) });
  };
  return (
    <div class="programs" data-testid="programs">
      <div class="prog-tabs" role="tablist">
        {v.programs.map((q, i) => (
          <button
            type="button"
            role="tab"
            key={i}
            data-program={i}
            aria-selected={i === program}
            class={q.processors > 0 ? 'running' : 'idle'}
            {...tip(q.status?.tip ?? `Program ${slotLetter(i)}: no processors`)}
            onClick={() => setProgram(i)}
          >
            {/* The light: how yesterday's steps went (the engine's judgment and hover). A
                slot with no processors shows its letter alone, so the active ones stand out. */}
            {q.status && <span class={`prog-light ${q.status.light}`} data-light={q.status.light} />}
            {/* 311: a while went round yesterday (the hover names it). */}
            {q.status?.looping != null && (
              <span class="prog-looping" data-looping={q.status.looping} aria-label="looping">
                ↻
              </span>
            )}
            {slotLetter(i)}
            {q.processors > 0 && <span class="prog-count"> ⚙{q.processors}</span>}
          </button>
        ))}
      </div>
      <div class="prog-procs">
        <span>
          ⚙ {p.processors} assigned
          {p.running < p.processors && <span class="neg" {...tip('Data Centers short of upkeep: the rest wait until it is paid')}>, {p.running} running</span>} (
          {v.processors_free} free)
        </span>
        <button
          type="button"
          class="tiny"
          data-testid="proc-minus"
          disabled={p.processors === 0}
          onClick={() => procs(-1)}
        >
          −
        </button>
        <button
          type="button"
          class="tiny"
          data-testid="proc-plus"
          disabled={v.processors_free === 0}
          onClick={() => procs(1)}
        >
          +
        </button>
        <button type="button" class="tiny" {...tip('Clear this program')} disabled={entries.length === 0} onClick={() => editProgram(program, () => [])}>
          Reset
        </button>
        <button
          type="button"
          class="tiny"
          data-testid="loadout-save"
          {...tip('Save this program to the library (kept across retirements)')}
          aria-pressed={library === 'save'}
          disabled={entries.length === 0}
          onClick={() => setLibrary(library === 'save' ? null : 'save')}
        >
          Save
        </button>
        <button
          type="button"
          class="tiny"
          data-testid="loadout-load"
          {...tip('Load a saved program into this one')}
          aria-pressed={library === 'load'}
          onClick={() => setLibrary(library === 'load' ? null : 'load')}
        >
          Load{v.library.length > 0 ? ` (${v.library.length})` : ''}
        </button>
      </div>
      {/* Keyed: a new tab or run starts its own default save name (134: it kept the first's). */}
      {library && <Library key={`${program}:${v.run}`} v={v} program={program} mode={library} close={() => setLibrary(null)} />}
      {entries.length === 0 && (
        <p class="muted hint">
          <PanelLine id="programs.empty" />
        </p>
      )}
      {span && entries.length > 0 && (
        <p class="muted hint" data-testid="lines-span">
          <PanelLine id="programs.lines_span" vars={{ days: String(perRedraw) }} />
        </p>
      )}
      <ProgramLines s={s} program={program} />
      <AddLogic v={v} elseAt={elseDepth(entries)} add={(e) => editProgram(program, (now) => [...now, e])} />
    </div>
  );
}

// ---- Recent Activity's filter --------------------------------------------------------

/** Recent Activity's groups, each a checkbox under the list, in order: [id, label]. */
const ACTIVITY_GROUPS: [string, string][] = [
  ['shipments', 'Shipments'],
  ['quests', 'Quests'],
  ['story', 'Story'],
  ['research', 'Research'],
  ['projects', 'Projects'],
  ['achievements', 'Achievements'],
  ['adversaries', 'Adversaries'],
];
const OTHER_GROUP = 'other';

/** Each kind of Recent Activity line: its group (an ACTIVITY_GROUPS id) and its tone (good
 * unless given). A kind not here files under Other, good; its wording is `describe`'s. */
const ACTIVITY_KINDS: Record<string, { group: string; tone?: 'bad' | 'info' }> = {
  shipment: { group: 'shipments' },
  quest: { group: 'quests' },
  event: { group: 'story', tone: 'info' },
  research: { group: 'research' },
  project: { group: 'projects' },
  achievement: { group: 'achievements' },
  achievement_row: { group: 'achievements' },
  wave_achievement: { group: 'achievements' },
  speculator_burst: { group: 'adversaries', tone: 'bad' },
  adversary_arrived: { group: 'adversaries', tone: 'bad' },
  adversary_left: { group: 'adversaries' },
  atlas_met: { group: 'adversaries' },
  atlas_land_rush: { group: 'adversaries', tone: 'bad' },
  atlas_grid_disruption: { group: 'adversaries', tone: 'bad' },
  atlas_lunar_fracking: { group: 'adversaries', tone: 'bad' },
};

function activityGroup(kind: string): string {
  return ACTIVITY_KINDS[kind]?.group ?? OTHER_GROUP;
}

/** Where the hidden groups are kept: per browser, a UI preference, not game state. */
const HIDDEN_KEY = 'hh-activity-hidden';

function savedHidden(): string[] {
  try {
    const raw = JSON.parse(storageGet(HIDDEN_KEY) ?? '[]');
    return Array.isArray(raw) ? raw.filter((x): x is string => typeof x === 'string') : [];
  } catch {
    return [];
  }
}

/** Events (this run's one-off events and project completions) and Recent Activity, each
 * with its unread count. */
function Events({ s }: { s: Store }) {
  const v = s.view;
  const [hidden, setHidden] = useState<string[]>(savedHidden);
  const toggle = (group: string) => {
    const next = hidden.includes(group) ? hidden.filter((g) => g !== group) : [...hidden, group];
    setHidden(next);
    // A private window may refuse storage: the filter still applies until reload.
    storageSet(HIDDEN_KEY, JSON.stringify(next));
  };
  const keys = eventItems(v);
  const unread = (sec: EventSection) => unreadIn(v, sec);
  const events = unread('events');
  // Newest first; a hidden group's lines are left out of the list and its counts.
  const texts = eventLines(v).reverse();
  const all = v.activity.map((a, i) => ({ a, key: keys.activity[i], group: activityGroup(a.kind) })).reverse();
  const recent = all.filter((x) => !hidden.includes(x.group));
  const shownKeys = new Set(recent.map((x) => x.key));
  const activity = unread('activity').filter((k) => shownKeys.has(k));
  // A checkbox only for a kind already in this run's feed, hidden or not (a kind hidden in
  // another career shows no box until it happens here): nothing upcoming is telegraphed
  // (ui.md).
  const present = new Set(all.map((x) => x.group));
  const labels: [string, string][] = [...ACTIVITY_GROUPS, [OTHER_GROUP, 'Other']];
  const groups = labels.filter(([id]) => present.has(id));
  // Recent Activity fills the height left above the scene art, newest first, cut off at
  // the bottom; "Show all" lets it run its full length (the column scrolls).
  const [all_, setAll] = useState(false);
  const list = useRef<HTMLUListElement>(null);
  const [clipped, setClipped] = useState(false);
  useLayoutEffect(() => {
    const el = list.current;
    if (!el) return;
    const check = () => setClipped(el.scrollHeight > el.clientHeight + 1);
    check();
    const ro = new ResizeObserver(check);
    ro.observe(el);
    return () => ro.disconnect();
  });
  return (
    <div class={`events${all_ ? ' show-all' : ''}`} data-testid="events">
      <Section
        title={`Events (${texts.length})`}
        dark
        testid="events-list"
        unread={events.length}
        onRead={() => markRead(events)}
      >
        {texts.length === 0 && (
          <p class="muted hint">
            <PanelLine id="events.empty" />
          </p>
        )}
        {/* One line each, newest first: a click opens its popup again. */}
        {texts.map((l) =>
          'event' in l ? (
            <button
              type="button"
              key={l.key}
              class={`event-item${events.includes(l.key) ? ' is-unread' : ''}`}
              data-event={l.event.id}
              {...tip('Show this event')}
              onClick={() => replayEvent(l.event)}
            >
              <span class="event-title">{l.event.title}</span>
              {l.event.summary && <span class="muted"> {l.event.summary}</span>}
            </button>
          ) : (
            <button
              type="button"
              key={l.key}
              class={`event-item${events.includes(l.key) ? ' is-unread' : ''}`}
              data-project-done={l.project.id}
              {...tip('Show this project')}
              onClick={() => replayProject(l.project)}
            >
              <span class="event-title">{l.project.name}</span>
              <span class="muted"> Project complete.</span>
            </button>
          ),
        )}
      </Section>
      <SideQuests v={v} />
      <Section
        title={`Recent Activity (${recent.length})`}
        dark
        cls="activity-fold"
        testid="events-activity"
        unread={activity.length}
        onRead={() => markRead(activity)}
      >
        <ul class={`plain activity${clipped && !all_ ? ' clipped' : ''}`} ref={list} data-testid="activity-list">
          {recent.map(({ a, key }) => (
            <li key={key} class={`act-${tone(a)}${activity.includes(key) ? ' is-unread' : ''}`} data-kind={a.kind} data-day={a.day}>
              {runDateText(v, a.day)}: {describe(v, a)}
            </li>
          ))}
        </ul>
        {(clipped || all_) && (
          <button type="button" class="link-button activity-more" data-testid="activity-show-all" onClick={() => setAll(!all_)}>
            {all_ ? 'Show fewer' : 'Show all'}
          </button>
        )}
        {groups.length > 0 && (
          <div class="activity-filter" data-testid="activity-filter">
            {groups.map(([id, label]) => (
              <label key={id}>
                <input type="checkbox" data-group={id} checked={!hidden.includes(id)} onChange={() => toggle(id)} /> {label}
              </label>
            ))}
          </div>
        )}
      </Section>
    </div>
  );
}

function tone(a: Activity): 'good' | 'bad' | 'info' {
  return ACTIVITY_KINDS[a.kind]?.tone ?? 'good';
}

function describe(v: View, a: Activity): ComponentChildren {
  switch (a.kind) {
    case 'shipment':
      return (
        <>
          <ResChip v={v} id={a.id} /> {name(v, a.id)} × {num(a.quantity ?? '0')} → <ResChip v={v} id="credits" /> {num(a.amount ?? '0')} credits
        </>
      );
    case 'speculator_burst':
      return (
        <>
          Speculator burst: {num(a.amount ?? '0')} speculators target <ResChip v={v} id={a.id} /> {name(v, a.id)}
          {Number(a.quantity ?? '0') > 0 && <>, {num(a.quantity ?? '0')} more spill onto the other markets</>}
        </>
      );
    case 'adversary_arrived':
    case 'adversary_left': {
      const now = `Speculators: ${Number(a.quantity ?? '0')}`;
      if (a.kind === 'adversary_arrived') return `A speculator has arrived (${now})`;
      return `A speculator drifted away (${now})`;
    }
    // ATLAS (306): met, then his three actions.
    case 'atlas_met':
      return `ATLAS has taken notice of you (${num(a.amount ?? '0', 0)} land owned)`;
    case 'atlas_land_rush':
      return `ATLAS: Land rush, land costs ${num(a.amount ?? '0')} more (${num(a.quantity ?? '0')} in all)`;
    case 'atlas_grid_disruption':
      return `ATLAS: Grid disruption, ${num(Number(a.amount ?? '0') * 100, 0)}% more of Solar Panel energy drained each day (${num(Number(a.quantity ?? '0') * 100, 0)}% in all)`;
    case 'atlas_lunar_fracking': {
      const n = Number(a.quantity ?? '0');
      return `ATLAS: Lunar fracking, ${n} ${name(v, a.id)} ${n === 1 ? 'copy' : 'copies'} off for ${num(a.amount ?? '0')} days`;
    }
    case 'quest':
      return `Quest complete: ${name(v, a.id)}`;
    case 'achievement':
      return `Achievement: ${name(v, a.id)}`;
    case 'achievement_row':
      return `Achievement row complete: ${name(v, a.id)}`;
    case 'wave_achievement':
      return `Wave achievement: ${name(v, a.id)}`;
    case 'research':
      return `Researched ${name(v, a.id)}`;
    case 'project':
      return `Project complete: ${name(v, a.id)}`;
    case 'unlock':
      // 328: the Fringe Institute opens program variables (`program_variables`).
      if (a.id === 'program_variables') return 'Programs can now use variables: named numbers every program shares';
      // The program instructions (`program_logic`).
      return 'Programs can now use Build, Buy Land and verb lines';
    // The timeline's lines (165: their ids showed, "swarm_overloaded").
    case 'timeline':
      return `Timeline ${a.id.replace(/^timeline_/, '')} began`;
    case 'victory':
      return 'Victory: the swarm overloaded';
    case 'swarm_repelled':
      return 'The swarm was driven back';
    case 'earth_tech':
      return `Earth Tech: ${name(v, a.id)}`;
    // The swarm's scouts (225): `wave_<n>_<count>`, `destroyed_<number>`, `escaped_<number>`,
    // `cleared_<wave>`.
    case 'scouts': {
      const [what, x, y] = a.id.split('_');
      if (what === 'wave') return `Scouts: wave ${x} came (${y} ${y === '1' ? 'scout' : 'scouts'})`;
      if (what === 'destroyed') return `Scout #${x} destroyed by Earth's warships`;
      if (what === 'cleared') return `Scouts: wave ${x} closed, its last scout gone`;
      return `Scout #${x} teleported away`;
    }
    // Earth's yards (250): `launched_<type>`.
    case 'warships':
      return `Warship launched: ${typeName(a.id.replace(/^launched_/, ''))}`;
    // The arrival's battle (232): `arrived`, `won_<wave>`, `lost_<wave>` (a wave unfinished
    // at the battle's tick limit is a loss too).
    case 'battle': {
      if (a.id === 'arrived') return 'The swarm has arrived: the battle begins';
      const [what, w] = a.id.split('_');
      return what === 'won' ? `Wave ${w} beaten` : `Wave ${w} lost: Earth falls`;
    }
    default:
      return name(v, a.id);
  }
}
