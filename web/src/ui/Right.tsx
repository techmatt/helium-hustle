// Right column: the quest box (the main quest's block, the open side quests' under it), which stays
// put, and below it the part that scrolls: program tabs (processors, command lines), Events
// (this run's one-off events and project completions), Recent Activity (filling the height
// left, truncated, "Show all" to expand) and at the foot the active main quest's picture
// (the lunar-base horizon when it has none).

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Activity, SideQuestView, View } from '../engine';
import { demandClass } from './demandColor';
import { num, numBelow, runDateText, slotLetter } from '../format';
import { storageGet, storageSet } from '../save';
import { ACTIVITY_HIDDEN_KEY as HIDDEN_KEY, COMPACT_PROGRAM_KEY } from '../storageKeys';
import { eventItems, eventLines, unreadIn, type EventSection } from '../events';
import {
  breakLine,
  markRead,
  replayEvent,
  replayProject,
  showSideQuest,
  type Store,
} from '../store';
import { daysPerWake } from '../clock';
import { NoQuest, PanelLine, Quest, ResChip, Section, name, navShown, sideQuestName } from './common';
import { QuestPicture, questPicture } from './art';
import { Horizon } from './icons';
import { atlasPercent } from './AtlasCard';
import { openPrograms } from './views';
import { editProgram } from './programStore';
import { useLoadedTop } from './loadedTop';
import { ProgramLines } from './ProgramLines';
import { startupFlashClass } from './ProgramTabs';
import { ProcBadge, ProcControl, hackedTip } from './Processors';
import { typeName } from './spaceDraw';
import { waveLine } from './speculatorText';
import { questHelp, tip } from './helpText';
import { panelText } from '../panelText';
import { saidText } from '../said';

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
    <aside class="right-shell">
      <QuestBox v={s.view} />
      <div class="col-right">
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
      </div>
    </aside>
  );
}

/** The quest box, above the part that scrolls (568, Matt): the main quest's amber block, then
 * the open side quests (started, not done) in a gray block of their own (578, Matt). Nothing when
 * there is neither: a finished quest lives only in the Story view. With none open yet
 * before the arrival, or the story told, the amber block says so in a line (609: `NoQuest`). */
function QuestBox({ v }: { v: View }) {
  const open = v.side_quests.filter((q) => !q.done);
  if (!v.quest && !v.no_quest && open.length === 0) return null;
  return (
    <div class="quest-slot">
      {v.quest && (
        <div class="quest-pin" data-testid="quest-pin">
          <div class="quest-pin-label"><PanelLine id="quests.main" /></div>
          <Quest v={v} />
        </div>
      )}
      {!v.quest && v.no_quest && (
        <div class="quest-pin" data-testid="no-quest" data-why={v.no_quest}>
          <div class="quest"><NoQuest v={v} /></div>
        </div>
      )}
      {open.length > 0 && (
        <div class="quest-pin side-pin" data-testid="side-quests">
          <div class="quest-pin-label"><PanelLine id="quests.side" /></div>
          <div class="side-cells">
            {open.map((q) => <SideCell key={q.id} q={q} />)}
          </div>
        </div>
      )}
    </div>
  );
}

/** One open side quest, a cell that is its own progress bar: its name without its number, and
 * `now / target`. The hover has the name in full, the goal and the reward; a click opens its
 * intro popup. */
function SideCell({ q }: { q: SideQuestView }) {
  const p = q.progress;
  return (
    <button type="button" class="side-cell" data-side-quest={q.id} {...questHelp(q.id)} onClick={() => showSideQuest(q)}>
      {p && <span class="fill" style={{ width: `${Math.max(0, Math.min(1, Number(p.now) / Number(p.target))) * 100}%` }} />}
      <span class="side-cell-name">{sideQuestName(q)}</span>
      {p && <span class="side-cell-count">{numBelow(p.now, p.target)} / {num(p.target)}</span>}
    </button>
  );
}

/** Compact's height in plain rows (a row with its gap is `PLAIN_ROW` px), and at most this share
 * of the panel's height. */
const COMPACT_ROWS = 8;
const PLAIN_ROW = 34;
const COMPACT_SHARE = 1 / 3;

/** (578, Matt) The program's lines in a short window that scrolls, for every tab, a browser
 * preference. `tall`: the lines are taller than that window, so the button shows. The window
 * opens on the running line (`running`; the top for -1) at a tab switch, when Compact goes on
 * and when the page loads, then stays where the player leaves it. */
function useCompact(program: number, running: number, loads: number) {
  const [compact, setCompact] = useState(() => storageGet(COMPACT_PROGRAM_KEY) === '1');
  const [tall, setTall] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const line = useRef(running);
  line.current = running;
  // 667: a program loaded into the tab shown: its top, not the running line, at once or as the column
  // next has a size.
  const toTop = useRef(false);
  const again = useRef<(() => void) | null>(null);
  useLayoutEffect(() => {
    const el = box.current;
    const lines = el?.firstElementChild;
    const panel = el?.closest('.right-shell');
    if (!el || !lines || !panel) return;
    // Under a takeover the column has no size: the running line is found once it shows again.
    let toLine = compact;
    const measure = () => {
      if (panel.clientHeight === 0) return;
      const limit = Math.floor(Math.min(COMPACT_ROWS * PLAIN_ROW, panel.clientHeight * COMPACT_SHARE));
      el.style.setProperty('--compact-height', `${limit}px`);
      // The scrollbar goes in the column's side padding (10px), so rows keep their width; one drawn
      // over the page takes no room.
      el.style.setProperty('--compact-bar', `${Math.min(10, el.offsetWidth - el.clientWidth)}px`);
      setTall(lines.getBoundingClientRect().height > limit);
      if (toTop.current) {
        toTop.current = toLine = false;
        el.scrollTop = 0;
        return;
      }
      if (!toLine) return;
      toLine = false;
      const row = lines.children[line.current]?.getBoundingClientRect();
      el.scrollTop = row ? row.top - lines.getBoundingClientRect().top - (el.clientHeight - row.height) / 2 : 0;
    };
    toTop.current = false;
    measure();
    again.current = measure;
    const ro = new ResizeObserver(measure);
    ro.observe(panel);
    ro.observe(lines);
    return () => ro.disconnect();
  }, [program, compact]);
  useLoadedTop(program, loads, () => {
    toTop.current = true;
    again.current?.();
  });
  const toggle = () => {
    setCompact(!compact);
    // A private window may refuse storage: the choice still applies until reload.
    storageSet(COMPACT_PROGRAM_KEY, compact ? '0' : '1');
  };
  return { compact, tall, box, toggle };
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
  // The line a break holds, else the one that runs next (no frame shows it above 10x).
  const { compact, tall, box, toggle } = useCompact(program, breakLine(s, program)?.line ?? (p && p.running > 0 ? p.entry : -1), p?.loads ?? 0);
  if (!p) return null;
  const entries = p.entries;
  const perRedraw = daysPerWake(s.speed);
  const span = perRedraw > 1;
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
            class={`${q.processors > 0 ? 'running' : 'idle'}${i === 0 ? startupFlashClass() : ''}`}
            {...tip(q.hacked > 0 && !q.status ? hackedTip(v, i) : q.status ? saidText(q.status.tip, ' · ') : panelText('programs.no_processors', { program: slotLetter(i) }))}
            onClick={() => setProgram(i)}
          >
            {/* The light: how yesterday's runs went (the engine's judgment and hover, which
                also names a loop that went round; no icon for it, Matt, 474). A
                slot with no processors shows its letter alone, so the active ones stand out. */}
            {q.status && <span class={`prog-light ${q.status.light}`} data-light={q.status.light} />}
            {slotLetter(i)}
            <ProcBadge v={v} program={i} />
          </button>
        ))}
      </div>
      <div class="prog-procs">
        {/* 348 (Matt): −/+ sit with the count they change (Processors.tsx); the program's own
            actions (Reset, Compact, Editor) stay on the right. */}
        <ProcControl v={v} program={program} testid="proc" />
        <button type="button" class="tiny prog-reset" {...tip(panelText('programs.clear'))} disabled={entries.length === 0} onClick={() => editProgram(program, () => [])}>
          Reset
        </button>
        {tall && (
          <button type="button" class="tiny prog-compact" data-testid="prog-compact" {...tip(panelText(compact ? 'programs.full_help' : 'programs.compact_help'))} onClick={toggle}>
            {panelText(compact ? 'programs.full' : 'programs.compact')}
          </button>
        )}
        {/* 344 (Matt): saving and loading live in the Programs view's Library panel; this
            opens the view on this program's tab. 458: not before Programming opens it. */}
        {navShown(v, 'programs') && (
          <button type="button" class="link small prog-editor-link" data-testid="open-editor" {...tip(panelText('programs.edit', { program: slotLetter(program) }))} onClick={openPrograms}>
            Editor
          </button>
        )}
      </div>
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
      {/* 348 (Matt): no Add row here; Build is on Commands, the rest in the Programs view. */}
      <div class={`prog-window${compact ? ' is-compact' : ''}`} ref={box} data-testid="prog-window">
        <ProgramLines key={program} s={s} program={program} />
      </div>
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
 * unless given; a shipment's is none, its credits alone in their demand's color, 644), `good` the start of the ids whose lines are good all the same. A kind not here
 * files under Other, good; its wording is `describe`'s. */
const ACTIVITY_KINDS: Record<string, { group: string; tone?: 'bad' | 'info' | 'plain'; good?: RegExp }> = {
  shipment: { group: 'shipments', tone: 'plain' },
  quest: { group: 'quests' },
  event: { group: 'story', tone: 'info' },
  research: { group: 'research' },
  project: { group: 'projects' },
  achievement: { group: 'achievements' },
  achievement_row: { group: 'achievements' },
  wave_achievement: { group: 'achievements' },
  speculator_wave: { group: 'adversaries', tone: 'bad' },
  atlas_met: { group: 'adversaries', tone: 'bad' },
  atlas_land_tax: { group: 'adversaries', tone: 'bad' },
  atlas_grid_disruption: { group: 'adversaries', tone: 'bad' },
  atlas_lunar_fracking: { group: 'adversaries', tone: 'bad' },
  cipher_met: { group: 'adversaries', tone: 'bad' },
  cipher_takes: { group: 'adversaries', tone: 'bad' },
  cipher_gives: { group: 'adversaries' },
  cipher_paid: { group: 'adversaries', tone: 'plain' },
  // The swarm (619): its scouts and its waves.
  scouts: { group: 'adversaries', tone: 'bad', good: /^(destroyed|cleared)_/ },
  battle: { group: 'adversaries', tone: 'bad', good: /^won_/ },
};

function activityGroup(kind: string): string {
  return ACTIVITY_KINDS[kind]?.group ?? OTHER_GROUP;
}

// The hidden groups are kept under `HIDDEN_KEY`: per browser, a UI preference, not game state.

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
              {...tip(panelText('activity.show_event'))}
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
              {...tip(panelText('activity.show_project'))}
              onClick={() => replayProject(l.project)}
            >
              <span class="event-title">{l.project.name}</span>
              <span class="muted">{' '}<PanelLine id="activity.project_done" /></span>
            </button>
          ),
        )}
      </Section>
      <Section
        title={panelText('activity.title', { count: recent.length })}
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
            {all_ ? panelText('activity.show_fewer') : panelText('activity.show_all')}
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

function tone(a: Activity): 'good' | 'bad' | 'info' | 'plain' {
  const kind = ACTIVITY_KINDS[a.kind];
  return kind?.good?.test(a.id) ? 'good' : (kind?.tone ?? 'good');
}

/** A number of processors, in CIPHER's lines (666). */
function processorsText(n: string | null | undefined): string {
  return Number(n) === 1 ? panelText('activity.processors_one') : panelText('activity.processors_many', { count: num(n ?? '0', 0) });
}

/** An ATLAS action's size as it landed (477), as his card says it. */
function atlasSize(a: Activity): string {
  return atlasPercent(a.amount ?? '0');
}

function describe(v: View, a: Activity): ComponentChildren {
  switch (a.kind) {
    case 'shipment':
      return (
        <>
          <ResChip v={v} id={a.id} /> {name(v, a.id)} × {num(a.quantity ?? '0')} → <ResChip v={v} id="credits" /> <span class={demandClass(a.tier)} data-tier={a.tier}>{num(a.amount ?? '0')}</span> credits
        </>
      );
    case 'speculator_wave':
      return (
        <>
          {waveLine(a.amount ?? '0', a.quantity ?? '0')} <ResChip v={v} id={a.id} /> {name(v, a.id)}
        </>
      );
    // ATLAS (306): met, then his three actions.
    case 'atlas_met':
      return panelText('activity.atlas_notices', { land: num(a.amount ?? '0', 0) });
    case 'atlas_land_tax':
      return panelText('activity.atlas_land_tax', { share: atlasSize(a), days: num(a.quantity ?? '0', 0) });
    case 'atlas_grid_disruption':
      return panelText('activity.atlas_grid', { share: atlasSize(a), days: num(a.quantity ?? '0', 0) });
    case 'atlas_lunar_fracking':
      return panelText('activity.atlas_fracking', { share: atlasSize(a), days: num(a.quantity ?? '0', 0) });
    // CIPHER (666): met, each time he holds more or fewer processors, and each ransom.
    case 'cipher_met':
      return panelText('activity.cipher_notices', { credits: num(a.amount ?? '0', 0) });
    case 'cipher_takes':
      return panelText('activity.cipher_takes', { count: processorsText(a.amount), total: num(a.quantity ?? '0', 0) });
    case 'cipher_gives':
      return panelText('activity.cipher_gives', { count: processorsText(a.amount), total: num(a.quantity ?? '0', 0) });
    case 'cipher_paid':
      return panelText('activity.cipher_paid', { price: num(a.amount ?? '0', 0), days: num(a.quantity ?? '0', 0) });
    case 'quest':
      return panelText('activity.quest_complete', { name: name(v, a.id) });
    case 'achievement':
      return panelText('activity.achievement', { name: name(v, a.id) });
    case 'achievement_row':
      return panelText('activity.achievement_row', { row: name(v, a.id) });
    case 'wave_achievement':
      return panelText('activity.wave_achievement', { name: name(v, a.id) });
    case 'research':
      return panelText('activity.researched', { name: name(v, a.id) });
    case 'project':
      return panelText('activity.project_complete', { name: name(v, a.id) });
    case 'unlock':
      // The program instructions (`program_logic`).
      // 348: Build from its Commands card; the rest from the Programs view.
      // 516: only Build while the view is closed.
      return panelText(navShown(v, 'programs') ? 'activity.verbs' : 'activity.verbs_early');
    // The timeline's line (165: its id showed, "timeline_2").
    case 'timeline':
      return panelText('activity.timeline_began', { number: a.id.replace(/^timeline_/, '') });
    case 'earth_tech':
      return `Earth Tech: ${name(v, a.id)}`;
    case 'chorus':
      return panelText('activity.chorus', { name: name(v, a.id) });
    // The swarm's scouts (225): `wave_<n>_<count>`, `destroyed_<number>`,
    // `cleared_<wave>`.
    case 'scouts': {
      const [what, x, y] = a.id.split('_');
      if (what === 'wave') return panelText('activity.flight_arrived', { flight: x, count: y, scouts: y === '1' ? 'scout' : 'scouts' });
      if (what === 'destroyed') return panelText('activity.scout_destroyed', { number: x });
      return panelText('activity.scouts_closed', { flight: x });
    }
    // Earth's yards (250): `launched_<type>`.
    case 'warships':
      return panelText('activity.warship', { ship: typeName(a.id.replace(/^launched_/, '')) });
    // The arrival's battle (232): `arrived`, `won_<wave>`, `lost_<wave>`.
    case 'battle': {
      if (a.id === 'arrived') return panelText('activity.battle_begins');
      const [what, w] = a.id.split('_');
      return what === 'won' ? panelText('arrival.wave_beaten', { wave: w }) : panelText('activity.wave_lost', { wave: w });
    }
    default:
      return name(v, a.id);
  }
}
