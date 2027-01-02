// The page: left column, the active panel, the right column, the status bar, and the
// retirement summary over everything when a run ends.

import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import { boredomRate, calendarDateText, dateText, held, num, perDay, uptimeDays, uptimeText } from '../format';
import {
  allScenes,
  BATTLE_SPEEDS,
  battleNow,
  closeNotice,
  closeStartupNotice,
  flashStartup,
  justMoved,
  noteOpened,
  setAfterStory,
  held as clockHeld,
  keepBreakNotice,
  playerSetSpeed,
  playerTogglePause,
  setBattleSpeed,
  toggleBattlePause,
  shownCalendarDay,
  store,
  useStore,
  type Store,
} from '../store';
import { Sky } from './art';
import { Buildings } from './Buildings';
import { Bar, BoredomBar, navShown, PanelLine } from './common';
import { RateCell, isCapped, surplusUsed } from './rates';
import { endsScene, summaryUp } from '../story';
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
import { CALENDAR_TIP, CalendarHead, CalendarRetire, calendarShown } from './Saga';
import { TakeoverView } from './Takeover';
import { Scene } from './Scene';
import { cortexTakeover } from './Cortex';
import { plannerAway } from './cortexPlanner';
import { programsTakeover } from './Programs';
import { timelineTakeover } from './TimelineView';
import { earthTechTakeover } from './EarthTechView';
import { chorusTakeover } from './ChorusView';
import { spaceTakeover } from './SpaceView';
import { Beats } from './Beats';
import { Summary, TimelineSummary } from './RunSummary';
import { StoryModal } from './StoryModal';
import { FallBattle, WaveBattle } from './WaveBattle';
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
        if (!e.repeat) (battleNow(store) ? toggleBattlePause : playerTogglePause)();
      } else if (battleNow(store)) {
        // 612: the same keys, on the battle's speeds; the others do nothing.
        const sp = /^[1-9]$/.test(e.key) ? BATTLE_SPEEDS[Number(e.key)] : undefined;
        if (sp !== undefined) setBattleSpeed(sp);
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
    // one moves (`justMoved`), whatever is there (122: it reached a button of the Menu's
    // behind it; cards, beats and Add to Program had their own guards). Pointer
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
   * (the engine's `earth_lab` tile, 224), Chorus Tech (664), Space (its `space` tile, 225), the Timeline (its
   * `timeline` tile, 243) and the Cortex (an ordinary tile since 290). */
  const takeovers = [cortexTakeover, programs, earthTechTakeover, chorusTakeover, spaceTakeover, timelineTakeover];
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
  // 667: Program A's tab flashes once the ended run's summary and its popups are read.
  useEffect(() => {
    if (live.startupFlashDue && !clockHeld()) flashStartup();
  });
  const startup = live.view.startup_missed;
  // The notice: over the middle column, or over a takeover while one hides that column
  // (a failed save mustn't wait for it to close). 667: the startup program's own stands over it.
  const banners = (
    <>
      {live.startupNotice && startup && (
        <p class="notice notice-bad" role="alert" data-testid="startup-notice">
          <span aria-hidden="true">⚠ </span>
          <b>{panelText(startup === 'unsaved' ? 'notice.startup_unsaved' : 'notice.startup_refused', { program: live.view.library[live.view.startup ?? -1]?.name ?? '' })}</b>{' '}
          <button type="button" class="tiny" data-testid="startup-notice-close" onClick={closeStartupNotice}>
            ×
          </button>
        </p>
      )}
      {s.notice && (
        <p id="notice" class="notice">
          {s.notice}{' '}
          <button type="button" class="tiny" onClick={closeNotice}>
            ×
          </button>
        </p>
      )}
    </>
  );
  // A story page shows: not behind a run summary, a fall's battle or the timeline summary it waits for.
  const pageUp = !s.summary && s.fall?.phase !== 'battle' && s.storyPages.length > 0 && !summaryUp(s);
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
          or modal), then the timeline summary, then the quest it opened (609). */}
      {!spaceBattle && !s.summary && s.fall?.phase === 'battle' && s.fall.summary.end.battles.length > 0 && (
        <div class="modal-back arrival-back">
          <FallBattle s={s} />
        </div>
      )}
      {/* An arrival wave beaten (232): its battle, then the calendar plays on. */}
      {!spaceBattle && !s.summary && !s.fall && s.wave && (
        <div class="modal-back arrival-back">
          <WaveBattle s={s} />
        </div>
      )}
      {!s.summary && summaryUp(s) && <TimelineSummary s={s} />}
      {/* Never two modals at once: a story chain that came with a retirement waits for
          the summary's Continue (the clock stays stopped throughout). */}
      {/* The backdrop stays for the whole scene, so each slide fades in over black, never
          over the game behind it. A fall's battle goes first; an arrival wave's (232) holds
          behind a story page that came on its day (338: it holds no clock of its own). */}
      {pageUp && s.storyPages[0].slide && (
        <div class="scene-back" data-testid="scene-back">
          <Scene slide={s.storyPages[0].slide} scene={s.storyPages[0].quest} ends={endsScene(s.storyPages, allScenes())} />
        </div>
      )}
      {pageUp && !s.storyPages[0].slide && <StoryModal s={s} />}
    </div>
  );
}

/** The middle column's panel for a nav id (content/nav.json). Each is in the file of its name
 * but Achievements (`Story.tsx`) and Adversaries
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
