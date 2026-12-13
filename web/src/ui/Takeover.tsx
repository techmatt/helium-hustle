// The takeover view: a large view (the Cortex, Programs, Earth Tech, Space, the Timeline,
// the battle mock) that covers the middle and right columns while the left column stays.
// Each opens from its nav tile (the Cortex's too, since 290) or Cheats (App.tsx); the opener
// again, Esc or ✕ closes it. The game keeps
// running behind it: the columns it covers stay mounted, only hidden, and a slim status
// strip on top shows the day, boredom, a few key resources and pause (a `noStrip` view
// keeps only pause).

import type { ComponentChildren } from 'preact';
import { useEffect } from 'preact/hooks';
import { boredomRate, calendarDateText, dateText, held } from '../format';
import { isFrozen, shownCalendarDay, store, togglePause, type Store } from '../store';
import { BoredomBar, PanelLine, RateCell } from './common';
import { Chip } from './icons';
import { battleNow } from './SpaceView';
import { tip } from './helpText';

/** One takeover view. `shown` says whether it can show now (its tile is open). */
export type Takeover = {
  id: string;
  /** Its name. */
  label: string;
  /** The heading over the view. */
  title: ComponentChildren;
  /** Its intro line under the head, a `content/panels.json` row (349: what the nav tile's
   * card said); none for a view that draws its own (Timeline) or none (the battle). */
  intro?: string;
  /** The view draws edge to edge: no padding, and it fits itself to the body (no scrolling). */
  bleed?: boolean;
  /** No status strip: the head keeps only its title, Pause and Close (181: the bottom bar
   * already shows the date, boredom and resources). */
  noStrip?: boolean;
  shown: (s: Store) => boolean;
  render: (s: Store) => ComponentChildren;
};

/** The resources the status strip shows, when visible, in this order. */
const STRIP_RESOURCES = ['energy', 'credits', 'he3', 'science'];

/** The view itself, over the middle and right columns. Esc closes it. */
export function TakeoverView({
  s,
  t,
  close,
  banners,
  locked,
}: {
  s: Store;
  t: Takeover;
  close: () => void;
  banners?: ComponentChildren;
  /** No close (250: an arrival wave fought on the Space screen). */
  locked?: boolean;
}) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || e.ctrlKey || e.altKey || e.metaKey) return;
      if (locked) return;
      // Nothing behind the run summary or a story modal acts: closing would try to save a
      // draft to a run that has ended, or that the modal holds (refused).
      if (store.summary || store.storyPages.length > 0 || store.fall) return;
      e.preventDefault();
      // A field being typed in commits as it would on a click away (its change fires on
      // blur): removed while focused, it would drop what was typed.
      (document.activeElement as HTMLElement | null)?.blur?.();
      close();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [close, locked]);
  return (
    <section class="takeover" data-takeover={t.id} aria-label={t.label}>
      <div class="takeover-head">
        <h2>{t.title}</h2>
        {/* No Pause while the clock is frozen or an arrival wave is fought here (250's Space
            screen, a fall's last wave too: 280): nothing could resume then (252). */}
        {t.noStrip ? !isFrozen() && !battleNow(s) && <PauseButton s={s} /> : <StatusStrip s={s} />}
        {!locked && (
          <button type="button" class="takeover-close" data-takeover-close={t.id} {...tip('Close (Esc)')} onClick={close}>
            ✕ Close
          </button>
        )}
      </div>
      {t.intro && (
        <p class="takeover-intro muted" data-testid="takeover-intro">
          <PanelLine id={t.intro} />
        </p>
      )}
      {/* The notice, which the hidden middle column would hold. */}
      <div class="takeover-banners">{banners}</div>
      <div class={`takeover-body${t.bleed ? ' takeover-bleed' : ''}`}>{t.render(s)}</div>
    </section>
  );
}

/** Day, boredom, a few key resources and pause, so the game behind stays in view. */
function StatusStrip({ s }: { s: Store }) {
  const v = s.view;
  return (
    <div class="takeover-strip" data-testid="takeover-strip">
      {/* The status bar's date: the calendar's from Act 2 on (292: it read the run's
          "Year 1, day 32" over a status bar's "2120, day 32"). */}
      <span class="takeover-day">
        {v.saga.timeline ? calendarDateText(shownCalendarDay(s) ?? v.saga.timeline.day, v.saga.start_year, v.saga.days_per_year) : dateText(v.day, v.days_per_year)}
      </span>
      <span class="takeover-bored" {...tip('Boredom')}>
        <span class="status-label">Boredom</span>
        <BoredomBar v={v} />
        {/* Its daily rate, as the status bar shows it (Act 1's plain number, 288). */}
        {!v.retires_next && <span class="muted" data-testid="strip-boredom-rate"> {boredomRate(v.resources.find((r) => r.id === 'boredom')?.per_day ?? '0')}</span>}
      </span>
      {STRIP_RESOURCES.flatMap((id) => v.resources.filter((r) => r.id === id && r.visible)).map((r) => (
        <span key={r.id} class="takeover-res" data-strip-res={r.id} {...tip(r.name)}>
          <Chip id={r.id} title={r.name} /> {held(r.amount)}
          <span class="muted">
            {' '}
            <RateCell r={r} compact />
          </span>
        </span>
      ))}
      <PauseButton s={s} />
    </div>
  );
}

function PauseButton({ s }: { s: Store }) {
  const paused = s.speed === 0;
  return (
    <button
      type="button"
      class="takeover-pause"
      id="takeover-pause"
      aria-pressed={paused}
      {...tip(paused ? 'Resume (space)' : 'Pause (space)')}
      onClick={togglePause}
    >
      {paused ? '▶ Resume' : `❚❚ Pause (${s.speed}x)`}
    </button>
  );
}
