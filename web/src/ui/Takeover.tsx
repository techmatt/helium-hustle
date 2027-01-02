// The takeover view: a large view (the Cortex, Programs, Earth Tech, Chorus Tech, Space, the Timeline)
// that covers the middle and right columns while the left column stays.
// Each opens from its nav tile (the Cortex's too, since 290; Programs also from the right
// column's Editor link, App.tsx); the opener again or Esc closes it. The game keeps running
// behind it: the columns it covers stay mounted, only hidden. Its head is every panel's
// one-row header (415, `PanelHeader`): no status strip, Pause or Close (the left column and
// the bottom bar show the date, boredom and resources; Space and Game Speed pause).

import type { ComponentChildren } from 'preact';
import { useEffect } from 'preact/hooks';
import { held as clockHeld, type Store } from '../store';
import { PanelHeader } from './common';

/** One takeover view. `shown` says whether it can show now (its tile is open). */
export type Takeover = {
  id: string;
  /** Its name. */
  label: string;
  /** The heading over the view. */
  title: ComponentChildren;
  /** Its help line on the header row, a `content/panels.json` row (349: what the nav tile's
   * card said). */
  intro?: string;
  /** The help line's placeholders, from the view (the Timeline's years and arrival). */
  introVars?: (s: Store) => Record<string, ComponentChildren> | undefined;
  /** Its stat chip, if any (Earth Tech, the Cortex). */
  chip?: (s: Store) => ComponentChildren;
  /** The chip's hover text. */
  chipTip?: (s: Store) => string | undefined;
  /** What stands at the header row's right end, if anything (Programs' hands-free marker). */
  controls?: (s: Store) => ComponentChildren;
  /** The view draws edge to edge: no padding, and it fits itself to the body (no scrolling). */
  bleed?: boolean;
  shown: (s: Store) => boolean;
  render: (s: Store) => ComponentChildren;
};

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
  /** No closing by Esc (250: an arrival wave fought on the Space screen). */
  locked?: boolean;
}) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || e.ctrlKey || e.altKey || e.metaKey) return;
      if (locked) return;
      // Nothing behind the run summary or a story modal acts: closing would try to save a
      // draft to a run that has ended, or that the modal holds (refused).
      if (clockHeld()) return;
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
        <PanelHeader title={t.title} help={t.intro} vars={t.introVars?.(s)} chip={t.chip?.(s)} chipTip={t.chipTip?.(s)}>
          {t.controls?.(s)}
        </PanelHeader>
      </div>
      {/* The notice, which the hidden middle column would hold. */}
      <div class="takeover-banners">{banners}</div>
      <div class={`takeover-body${t.bleed ? ' takeover-bleed' : ''}`}>{t.render(s)}</div>
    </section>
  );
}
