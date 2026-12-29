// The page: left column, the active panel, the right column, the status bar, and the
// retirement summary over everything when a run ends.

import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import { boredomRate, calendarDateText, capitalize, dateText, delta, held, num, perDay, resistanceCut, resistanceText, runDateText, signed, uptimeDays, uptimeText, yearOf } from '../format';
import {
  allScenes,
  arrivalBattleDone,
  clickingThrough,
  continueAfterFall,
  continueAfterRetirement,
  justMoved,
  nextStoryPage,
  noteOpened,
  setAfterStory,
  setNotice,
  keepBreakNotice,
  playerSetSpeed,
  playerTogglePause,
  shownCalendarDay,
  store,
  useStore,
  waveBattleDone,
  type Store,
} from '../store';
import { QuestPicture, Sky, scenePanel } from './art';
import { Buildings } from './Buildings';
import { Bar, BoredomBar, Mechanics, PopupPause, RateCell, Section, isCapped, navShown, onPopupPause, surplusUsed, LastCredits, PanelLine, ResChip, name } from './common';
import { projectArt } from './cardArt';
import { EffectGroups } from './effectLines';
import type { View } from '../engine';
import { endsScene, paragraphsOf, type StoryPage } from '../story';
import { Chip } from './icons';
import { HelpLayer } from './HelpCard';
import { Left } from './Left';
import { Menu } from './Menu';
import { AutoplayBar } from './Autoplay';
import { Adversaries } from './adversaries';
import { Commands } from './Commands';
import { Ideologies } from './Ideologies';
import { LaunchPads } from './LaunchPads';
import { Research } from './Research';
import { Retirement } from './Retirement';
import { Stats } from './Stats';
import { Projects } from './Projects';
import { Right } from './Right';
import { Achievements, Story } from './Story';
import { CALENDAR_TIP, CalendarHead, CalendarRetire, calendarShown, Dyson, EndSummaryBody, Vault } from './Saga';
import { TakeoverView } from './Takeover';
import { Scene } from './Scene';
import { cortexTakeover } from './Cortex';
import { plannerAway } from './cortexPlanner';
import { programsTakeover } from './Programs';
import { timelineTakeover } from './TimelineView';
import { earthTechTakeover } from './EarthTechView';
import { battleNow, spaceTakeover } from './SpaceView';
import { Beats } from './Beats';
import { ArrivalBattle } from './ArrivalBattle';
import { summaryFor } from './BattleSummary';
import { setViewOpener } from './views';
import { tip } from './helpText';
import { panelText } from '../panelText';

/** Keys 1-5 pick the speeds after pause, in order (the view's `game_speeds`, 398). */
function keySpeed(key: string): number | undefined {
  const n = /^[1-9]$/.test(key) ? Number(key) : 0;
  return n > 0 ? store.view?.game_speeds[n] : undefined;
}

export function App() {
  const live = useStore();
  // Behind the run summary the screen keeps the ended run (its last day) until Continue, and
  // behind a fall's battle and story the fallen timeline's (252); the timeline summary reads
  // the new timeline's view. Act 1's end keeps its run's last day behind the Telescope's
  // card and Act 2's scene until their last page (297); no other story chain has a backdrop.
  const behind =
    live.summary || (live.fall && live.fall.phase !== 'summary') || (!live.fall && live.storyPages.length > 0 && !!live.backdrop);
  const s: Store = behind && live.backdrop ? { ...live, view: live.backdrop } : live;
  const [panel, setPanel] = useState('buildings');
  const [program, setProgram] = useState(0);
  const [takeoverId, setTakeoverRaw] = useState<string | null>(null);
  // 250: while an arrival wave is fought on the Space screen nothing switches away from it
  // (Esc, a nav tile, the Editor link): closing would unmount the fight and restart it.
  const spaceLocked = useRef(false);
  const setTakeoverId = useCallback((next: string | null | ((cur: string | null) => string | null)) => {
    setTakeoverRaw((cur) => (spaceLocked.current ? spaceTakeover.id : typeof next === 'function' ? next(cur) : next));
  }, []);
  // The right column's Editor link opens Programs (344).
  useEffect(() => setViewOpener(setTakeoverId), []);
  // First Contact's slides (timeline 1's first scouts) end on the Space screen (225).
  useEffect(
    () =>
      setAfterStory((id) => {
        if (id === 'scouts_first') setTakeoverId(spaceTakeover.id);
      }),
    [],
  );
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement;
      if (t && (t.tagName === 'INPUT' || t.tagName === 'SELECT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
      // Browser shortcuts (Ctrl+1 picks a tab) are not ours.
      if (e.ctrlKey || e.altKey || e.metaKey) return;
      if (e.key === ' ') {
        e.preventDefault();
        // A held space repeats: one press, one toggle.
        if (!e.repeat) playerTogglePause();
      } else {
        const sp = keySpeed(e.key);
        if (sp !== undefined) playerSetSpeed(sp);
      }
    };
    window.addEventListener('keydown', onKey);
    // 446: a checkbox clicked with the pointer (or by its label) gives the focus back, so the
    // next Space pauses the game instead of flipping it (Planner mode) and the speed keys work;
    // a list picked from with the pointer likewise, whose options the keys would type (Settings'
    // "1x", "3x"). One reached with Tab keeps it. Capture: a card's own box stops its click.
    const onBox = (e: MouseEvent) => {
      if (e.detail === 0 || !(e.target as Element | null)?.closest?.('label, input[type="checkbox"]')) return;
      window.setTimeout(() => {
        const a = document.activeElement;
        if (a instanceof HTMLInputElement && a.type === 'checkbox') a.blur();
      });
    };
    let pointed: EventTarget | null = null;
    const onPoint = (e: Event) => {
      pointed = e.type === 'pointerdown' ? e.target : null;
    };
    const onPick = (e: Event) => {
      if (e.target instanceof HTMLSelectElement && e.target === pointed) e.target.blur();
    };
    window.addEventListener('click', onBox, true);
    window.addEventListener('pointerdown', onPoint, true);
    window.addEventListener('keydown', onPoint, true);
    window.addEventListener('change', onPick);
    // The second click of a double-click on a modal's last button lands on whatever was
    // under it once the modal is gone: no click outside a modal counts for a moment after
    // one moves (`justMoved`), whatever is there (122: Options' "Start a new career…", the Saves tab's since 396,
    // opened its confirm; cards, beats and Add to Program had their own guards). Pointer
    // clicks only: a key or a script's click() (detail 0) still acts.
    const onClick = (e: MouseEvent) => {
      if (e.detail === 0 || !justMoved()) return;
      if ((e.target as Element | null)?.closest?.('.modal')) return;
      e.preventDefault();
      e.stopPropagation();
    };
    window.addEventListener('click', onClick, true);
    // Its press, too: a double-click's second press selected the text it landed on (165:
    // a whole panel highlighted after a double-click on the run summary's Continue).
    const onDown = (e: MouseEvent) => {
      if (!justMoved() || (e.target as Element | null)?.closest?.('.modal')) return;
      e.preventDefault();
    };
    window.addEventListener('mousedown', onDown, true);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('click', onBox, true);
      window.removeEventListener('pointerdown', onPoint, true);
      window.removeEventListener('keydown', onPoint, true);
      window.removeEventListener('change', onPick);
      window.removeEventListener('click', onClick, true);
      window.removeEventListener('mousedown', onDown, true);
    };
  }, []);
  // A panel whose tile hides (a new run re-gates it) falls back to Buildings.
  const shown = navShown(s.view, panel) ? panel : 'buildings';
  const pickProgram = useCallback((i: number) => {
    noteOpened('program_tab', i);
    setProgram(i);
  }, []);
  // The Programs view works on the program tab the right column shows; its nav tile opens it.
  const programs = programsTakeover(program, pickProgram);
  /** The takeovers; a nav tile opens each (its tile shows as active while open): Programs, Earth Tech
   * (the engine's `earth_lab` tile, 224), Space (its `space` tile, 225), the Timeline (its
   * `timeline` tile, 243) and the Cortex (an ordinary tile since 290). */
  const takeovers = [cortexTakeover, programs, earthTechTakeover, spaceTakeover, timelineTakeover];
  // A takeover whose button hides closes with it.
  const takeover = takeovers.find((t) => t.id === takeoverId && t.shown(s)) ?? null;
  // ...for good: its button showing again later doesn't reopen it.
  useEffect(() => {
    if (takeoverId !== null && takeover === null) setTakeoverId(null);
  }, [takeoverId, takeover]);
  // 434 (Matt, Dec 21): planner mode ends once the Cortex is left and time runs (a held
  // clock, a modal's included, is speed 0); the plan is kept.
  plannerAway(takeover?.id === cortexTakeover.id, live.speed > 0);
  const closeTakeover = useCallback(() => setTakeoverId(null), []);
  // 250: an arrival wave is fought on the Space screen: on its day the game switches there
  // (and back there if it's closed mid-fight). Without the Space tile (a cheat's arrival
  // before any scout) it keeps its own panel, below.
  const spaceBattle = battleNow(s) && spaceTakeover.shown(s);
  spaceLocked.current = spaceBattle;
  useEffect(() => {
    if (spaceBattle && takeoverId !== spaceTakeover.id) setTakeoverRaw(spaceTakeover.id);
  }, [spaceBattle, takeoverId]);
  // 416: a break (a `breakpoint` line, a failed `load`) opens Programs on its tab, once; a space
  // battle holding the screen opens it when the battle ends.
  const breakOpened = useRef(0);
  useEffect(() => {
    const b = live.programBreak;
    if (!b || b.id === breakOpened.current || spaceBattle) return;
    breakOpened.current = b.id;
    b.opened = true;
    // 446: a number half typed in a line of the program shown is that line's, as when the player
    // clicks another tab: committed before the tab moves.
    const typing = document.activeElement;
    if (b.program !== program && typing instanceof HTMLInputElement && typing.closest('.lines')) keepBreakNotice(() => typing.blur());
    pickProgram(b.program);
    setTakeoverId(programs.id);
  }, [live.programBreak, spaceBattle]);
  // The notice: over the middle column, or over a takeover while one hides that column
  // (a failed save mustn't wait for it to close).
  const banners = (
    <>
      {s.notice && (
        <p id="notice" class="notice">
          {s.notice}{' '}
          <button type="button" class="tiny" onClick={() => setNotice(null)}>
            ×
          </button>
        </p>
      )}
    </>
  );
  return (
    <div class={`app${takeover ? ' taking-over' : ''}`}>
      <Left
        s={s}
        panel={takeover ? takeover.id : shown}
        open={(id) => {
          noteOpened('panel', id);
          // The Programs tile (and Earth Tech's, Space's, the Timeline's and the Cortex's) opens its
          // takeover (again: closes it); the middle panel stays.
          if (takeovers.some((t) => t.id === id)) {
            setTakeoverId((cur) => (cur === id ? null : id));
            return;
          }
          setPanel(id);
          // A panel picked from the nav replaces an open takeover.
          setTakeoverId(null);
        }}
      />
      <main class="col-mid">
        <Sky />
        {!takeover && banners}
        <Panel id={shown} s={s} program={program} />
      </main>
      <Right s={s} program={program} setProgram={pickProgram} />
      {takeover && <TakeoverView s={s} t={takeover} close={closeTakeover} banners={banners} locked={spaceBattle} />}
      <StatusBar s={s} />
      <HelpLayer v={s.view} />
      <Beats s={s} />
      {live.summary && <Summary s={live} />}
      {/* A timeline's end at its arrival (216, 232: a fall, or the mothership destroyed):
          its last wave's battle takes over first, then the fall's story (Dr. Quinn's scene
          or modal), then the timeline summary. */}
      {!spaceBattle && !s.summary && s.fall?.phase === 'battle' && s.fall.summary.end.battles.length > 0 && (
        <div class="modal-back arrival-back">
          <ArrivalBattle
            year={s.fall.summary.end.year}
            fight={s.fall.summary.end.battles[s.fall.summary.end.battles.length - 1]}
            onDone={arrivalBattleDone}
            auto={clickingThrough()}
            ending
            {...summaryFor(s, s.fall.summary.end.battles[s.fall.summary.end.battles.length - 1])}
          />
        </div>
      )}
      {/* An arrival wave beaten (232): its battle, then the calendar plays on. */}
      {!spaceBattle && !s.summary && !s.fall && s.wave && (
        <div class="modal-back arrival-back">
          <ArrivalBattle
            key={`wave-${s.wave.wave}-${s.wave.day}`}
            year={yearOf(s.wave.day, s.view.saga.start_year, s.view.saga.days_per_year)}
            fight={s.wave}
            onDone={waveBattleDone}
            auto={clickingThrough()}
            held={s.storyPages.length > 0}
            {...summaryFor(s, s.wave)}
          />
        </div>
      )}
      {!s.summary && s.fall?.phase === 'summary' && s.storyPages.length === 0 && <TimelineSummary s={s} />}
      {/* Never two modals at once: a story chain that came with a retirement waits for
          the summary's Continue (the clock stays stopped throughout). */}
      {/* The backdrop stays for the whole scene, so each slide fades in over black, never
          over the game behind it. A fall's battle goes first; an arrival wave's (232) holds
          behind a story page that came on its day (338: it holds no clock of its own). */}
      {!s.summary && s.fall?.phase !== 'battle' && s.storyPages.length > 0 && s.storyPages[0].slide && (
        <div class="scene-back" data-testid="scene-back">
          <Scene slide={s.storyPages[0].slide} scene={s.storyPages[0].quest} ends={endsScene(s.storyPages, allScenes())} />
        </div>
      )}
      {!s.summary && s.fall?.phase !== 'battle' && s.storyPages.length > 0 && !s.storyPages[0].slide && <StoryModal s={s} />}
    </div>
  );
}

/** The middle column's panel for a nav id (content/nav.json). Each is in the file of its name
 * but Achievements (`Story.tsx`), Vault and Dyson (`Saga.tsx`) and Adversaries
 * (`adversaries.tsx`). The takeovers' tiles (Programs, Earth Tech, Space, Timeline, Cortex)
 * open a view defined in its own file (`Programs.tsx`, `EarthTechView.tsx`, `SpaceView.tsx`,
 * `TimelineView.tsx`, `Cortex.tsx`), listed in `App`'s `takeovers` above. */
function Panel({ id, s, program }: { id: string; s: Store; program: number }) {
  switch (id) {
    case 'commands':
      return <Commands s={s} program={program} />;
    case 'launch_pads':
      return <LaunchPads s={s} />;
    case 'research':
      return <Research s={s} />;
    case 'projects':
      return <Projects s={s} />;
    case 'ideologies':
      return <Ideologies s={s} />;
    case 'adversaries':
      return <Adversaries v={s.view} />;
    case 'stats':
      return <Stats s={s} />;
    case 'story':
      return <Story s={s} />;
    case 'achievements':
      return <Achievements s={s} />;
    case 'vault':
      return <Vault s={s} />;
    case 'dyson':
      return <Dyson s={s} />;
    case 'retirement':
      return <Retirement s={s} />;
    case 'menu':
      return <Menu s={s} />;
    default:
      return <Buildings s={s} />;
  }
}

function StatusBar({ s }: { s: Store }) {
  const v = s.view;
  const energy = v.resources.find((r) => r.id === 'energy');
  const bored = v.resources.find((r) => r.id === 'boredom');
  // A forced retirement's summary up: the backdrop is its last day, just under the cap, but
  // boredom reached it (the bar full, "at the cap").
  const forcedUp = !!s.summary?.forced && v.boredom.cap !== null;
  const shown = calendarShown(v);
  const day = shownCalendarDay(s);
  // The bar has the year alone; the full date is in the hover (445).
  const date = day !== null ? calendarDateText(day, v.saga.start_year, v.saga.days_per_year) : dateText(v.day, v.days_per_year);
  const year = date.split(',')[0];
  return (
    <footer class="status">
      {/* One line (249): "Timeline 4 · 2124 · Run 2 · Uptime: 9 years, 113 days" (445: the day
          of the year in the hover, with the uptime in days, the number `run day` reads); the
          timeline from Act 2 on (Saga.tsx), the year, run and uptime always, the retire
          preview while a Retire button is hovered. */}
      <span
        class={`status-when${shown ? ' revealed' : ''}`}
        data-testid="status-when"
        {...tip([date, `Uptime: ${uptimeDays(v.day)}`, shown && CALENDAR_TIP()].filter(Boolean).join('\n'))}
      >
        {shown && (
          <>
            <CalendarHead v={v} />
            <span class="status-sep"> · </span>
          </>
        )}
        <span id="day" class="status-day" data-day={v.day}>
          {/* Act 2 on: the calendar year (Matt, Dec 3; 234). The year alone is `calendar-year`. */}
          {day !== null ? <span data-testid="calendar-year">{year}</span> : year}
        </span>
        <span class="status-sep"> · </span>
        <span id="run" class="status-run">
          Run {v.run}
        </span>
        <span class="status-sep uptime-sep"> · </span>
        {/* Both forms; the stylesheet shows the short one where the slot has no room. */}
        <span class="status-uptime" data-testid="uptime">
          Uptime: <span class="uptime-full">{uptimeText(v.day, v.days_per_year)}</span>
          <span class="uptime-short">{uptimeText(v.day, v.days_per_year, true)}</span>
        </span>
        <CalendarRetire v={v} />
      </span>
      {/* Sandbox (256): shown whenever on, Cheats on or off. */}
      {v.sandbox && (
        <span class="status-sandbox" data-testid="sandbox-tag" {...tip(panelText('status.sandbox'))}>
          SANDBOX
        </span>
      )}
      <span class="status-label">Boredom</span>
      <BoredomBar v={v} full={forcedUp} />
      <span class="status-rate">
        {/* The day that retires the run (boredom's cap, or a `retire` line) has no rate to
            show: say what comes. */}
        {/* In Act 1 (no cap, 288) the only retirement is the Telescope's, which the act
            scene tells. */}
        {/* Under a forced retirement's summary the bar is full: "at the cap" (292). */}
        {forcedUp ? (
          <span class="neg"><PanelLine id="status.at_cap" /></span>
        ) : v.retires_next ? (
          v.boredom.cap === null ? (
            '—'
          ) : (
            <span class="neg">{Number(v.boredom.amount) >= Number(v.boredom.cap) ? panelText('status.at_cap') : panelText('status.retires_tomorrow')}</span>
          )
        ) : (
          boredomRate(bored?.per_day ?? '0')
        )}
      </span>
      <span class="status-label">Energy</span>
      <Bar
        frac={Number(energy?.amount ?? 0) / Number(energy?.cap ?? 1)}
        tone="blue"
        label={`${held(energy?.amount ?? '0')} / ${num(energy?.cap ?? '0')}`}
      />
      <span class="status-rate" data-testid="energy-rate">
        {/* At its cap, Resources' own "+7 CAP" and hover (496, Matt); a surplus that all goes to
            projects or is sold reads as a plain rate (Resources marks each). */}
        {v.retires_next ? '—' : energy !== undefined && (isCapped(energy) || !surplusUsed(energy)) ? <RateCell r={energy} compact={isCapped(energy)} /> : perDay(energy?.per_day ?? '0')}
      </span>
      {s.cheatsEnabled && <AutoplayBar s={s} />}
    </footer>
  );
}

/** The story modal: one panel a page, under the quest's picture when it has one. Queued
 * pages make a chain of modals (a quest's completion, then the next one's intro: story.ts
 * `StoryPage`); each redraws fresh and ends on its own button (`close`); the clock is
 * stopped until the last. */
function StoryModal({ s }: { s: Store }) {
  const p = s.storyPages[0];
  const last = s.storyPages.length === 1;
  const next = s.storyPages[1];
  const ends = !next || next.quest !== p.quest || next.kind !== p.kind;
  // Each page takes the keyboard (Enter reads on): `autoFocus` only works on a page
  // load, so the first modal of a visit had it and later ones didn't.
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => button.current?.focus(), [p]);
  // Enter reads on wherever the focus went since (a click behind the backdrop, a remount
  // taking it): the modal holds the game, so the key is its.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Enter' || e.ctrlKey || e.altKey || e.metaKey || document.activeElement === button.current || onPopupPause(e)) return;
      e.preventDefault();
      if (!e.repeat && !justMoved()) nextStoryPage();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  return (
    <div class="modal-back">
      <div
        key={`${p.quest}:${p.kind}`}
        class="modal story-modal"
        role="dialog"
        aria-label={p.title}
        data-testid="story-modal"
        data-quest={p.quest}
        data-kind={p.kind}
      >
        <h2>
          {p.title}
          {p.kind === 'payoff' && <span class="muted story-done"> complete</span>}
        </h2>
        {p.doneGoal && (
          <div class="story-done-goal" data-testid="story-done-goal">
            <Mechanics goal={`${p.doneGoal.replace(/\.$/, '')} ✓`} />
          </div>
        )}
        <QuestPicture stem={p.picture} at="modal" />
        {p.panel && scenePanel(p.panel) && (
          <img class="modal-scene-panel" data-testid="modal-scene-panel" data-panel={p.panel} src={scenePanel(p.panel)} alt="" draggable={false} />
        )}
        {p.project ? (
          <ProjectDone v={s.view} p={p.project} />
        ) : (
          paragraphsOf(p.text).map((t, i) => (
            <p key={i} class="story-text">
              {t}
            </p>
          ))
        )}
        {(p.reward || p.effect) && <Mechanics reward={p.reward} permanent={p.rewardPermanent} effect={p.effect} />}
        {p.arrival && s.view.saga.arrival_year !== null && (
          <div class="story-arrival" data-testid="story-arrival"><PanelLine id="story.arrival" vars={{ year: s.view.saga.arrival_year, day: s.view.saga.arrival_day }} />
          </div>
        )}
        {p.task && (
          <div class="story-task">
            <Mechanics goal={p.task} />
          </div>
        )}
        <button
          type="button"
          class="big"
          data-testid="story-next"
          ref={button}
          // A page is read before it goes: the second click of a double-click, a click
          // just as the modal came up, a held Enter's repeats or an Enter in the moment
          // after a page turned would each turn one unread (pointer clicks only; a click
          // with no pointer behind it, detail 0, was aimed).
          onClick={(e) => (e.detail > 0 && justMoved() ? undefined : nextStoryPage())}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && (e.repeat || justMoved())) e.preventDefault();
          }}
        >
          {ends ? (p.close ?? (last ? 'Begin' : 'Continue')) : 'Continue'}
        </button>
        {ends && <PopupPause onPause={() => nextStoryPage(true)} />}
      </div>
    </div>
  );
}

/** A project completion's popup body: its card's description (Matt, 150), then its card
 * picture beside what it gives, under one "Now:" as bullets (357, Matt: no Cost line; the card
 * keeps it): the card's own sentences, drawn from the same `effects` (471, Matt); a repeatable
 * project's are all its copies together. */
function ProjectDone({ v, p }: { v: View; p: NonNullable<StoryPage['project']> }) {
  const art = projectArt(p.id);
  const card = v.projects.find((x) => x.id === p.id);
  const body = card?.description ?? '';
  // A later copy of a repeatable project (552): "Now:" is all its copies together, as Stats has
  // it. A ship's popup is about the one that joins.
  const live = card?.repeatable && !card.ship ? v.live_rewards.find((x) => x.id === p.id)?.effects : undefined;
  const now = live?.length ? live : (card?.effects ?? []);
  return (
    <>
      {body && (
        <p class="story-text" data-testid="project-done-body">
          {body}
        </p>
      )}
      <div class="project-done" data-testid="project-done">
        {art && <img class="card-art" src={art} alt="" width={128} height={128} draggable={false} />}
        <span class="mechanics" data-testid="mechanics">
          {now.length > 0 && (
            <>
              <span class="mech-line mech-key">Now:</span>
              <EffectGroups v={v} groups={now} sentences bullets />
            </>
          )}
        </span>
      </div>
    </>
  );
}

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
function TimelineSummary({ s }: { s: Store }) {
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

function Summary({ s }: { s: Store }) {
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
