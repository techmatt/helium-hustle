// The save slots and the way between them (632): what a page opens on, the splash screen's lines, and
// playing, starting and deleting a slot.
//
// A visit opens on the splash screen (ui/Splash.tsx), the slot last played loaded behind it, its
// clock not started. A reload of the page goes straight back into the game: the player's refresh,
// and every one the page asks for itself (a load, a slot switched to). A page plays one slot, so
// every way to another slot is a reload.
//
// The game in play is `store.ts`'s, as are entering it, beginning one and `start`, which acts on the
// opening read here; what this needs of it is `initSlots`'s.

import { PILOT_PLAYING, pilotRunning } from './autoplay';
import type { View } from './engine';
import { calendarDateText, dateText } from './format';
import { isPaged } from './gameActions';
import { panelText } from './panelText.ts';
import * as playlog from './playlog';
import { activeSlot, isMode, peekSlot, setActiveSlot, slotEmpty, storageGet, storageRemove, storageSet, type Mode, type Save } from './save';
import { clearSlot, dropActions, savesView, storeIdle } from './saves';
import { OPENING_KEY, SKIP_SPLASH_KEY, SLOTS, UNCLEARED_KEY, slotKey, type Slot } from './storageKeys';
import type { Store } from './store';

/** What of the store the slots use. */
export interface SlotHooks {
  store(): Store;
  emit(): void;
  setNotice(text: string): void;
  /** Another tab plays the career, or this page is leaving: nothing may be written. */
  stoodDown(): boolean;
  /** From now on this page writes its game nowhere. */
  writeNoMore(): void;
  /** Storage refused the last save. */
  saveFailed(): boolean;
  /** A save's view; throws if this build can't read it. */
  viewOfSave(s: Pick<Save, 'revision' | 'configHash' | 'state'>): View;
  enterGame(): void;
  begin(slot: Slot, mode: Mode, how: string): void;
  /** The game saved and held still before the page goes, and played on when it doesn't. */
  settle(): void;
  resume(): void;
  leavePage(why: string): void;
}

let h: SlotHooks;

export function initSlots(hooks: SlotHooks): void {
  h = hooks;
}

const ANOTHER_TAB = () => panelText('notice.another_tab');

/** What the page opens on after a reload it asks for itself (`OPENING_KEY`). */
export type Opening = { screen: 'title' } | { newGame: Slot; mode: Mode };

export function openNext(o: Opening): boolean {
  try {
    sessionStorage.setItem(OPENING_KEY, JSON.stringify(o));
    return true;
  } catch {
    return false;
  }
}

/** The opening asked for, read once. */
export function takeOpening(): Opening | null {
  try {
    const raw = sessionStorage.getItem(OPENING_KEY);
    sessionStorage.removeItem(OPENING_KEY);
    const o = JSON.parse(raw ?? 'null') as (Partial<Record<'screen', string>> & { newGame?: Slot; mode?: unknown }) | null;
    if (o?.screen === 'title') return { screen: 'title' };
    if (o && o.newGame !== undefined && SLOTS.includes(o.newGame) && isMode(o.mode)) return { newGame: o.newGame, mode: o.mode };
  } catch {
    // No session storage: a plain visit.
  }
  return null;
}

/** The page was reloaded, by the player or by itself; a visit, a link and a restored tab are not. */
export function reloaded(): boolean {
  const nav = performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming | undefined;
  return nav?.type === 'reload';
}

/** A browser script's page (web/scripts/cdp.mjs `launch`): never the splash screen, and a new game
 * where there is none. */
export const scripted = (): boolean => (window as unknown as { hhStraight?: boolean }).hhStraight === true;

export function setSkipSplash(on: boolean): void {
  h.store().skipSplash = on;
  storageSet(SKIP_SPLASH_KEY, on ? '1' : '0');
  h.emit();
}

/** A slot as the splash screen shows it. */
export interface SlotView {
  slot: Slot;
  /** It holds no game: New game. */
  empty: boolean;
  mode: Mode;
  /** Where its game stands ("Timeline 2, 2164 · Run 5"); null: this build can't read it. */
  progress: string | null;
  playedAt: number | null;
}

/** Each slot's line, kept while what it was read from stands (a view plays a day on a copy). */
const progressOf = new Map<Slot, { state: string; text: string | null }>();

export function slotsView(): SlotView[] {
  return SLOTS.map((slot) => {
    const s = peekSlot(slot);
    if (!s) return { slot, empty: slotEmpty(slot), mode: 'programmer', progress: null, playedAt: null };
    let line = progressOf.get(slot);
    if (line?.state !== s.state) {
      line = { state: s.state, text: null };
      try {
        line.text = progressText(h.viewOfSave(s));
      } catch {
        // Another build's: the row says so.
      }
      progressOf.set(slot, line);
    }
    return { slot, empty: false, mode: isMode(s.mode) ? s.mode : 'programmer', progress: line.text, playedAt: s.playedAt ?? null };
  });
}

/** Where a game stands, by the year: "Timeline 2, 2164 · Run 5", or in Act 1 "Year 2 · Run 1". */
function progressText(v: View): string {
  const t = v.saga.timeline;
  const date = v.saga.revealed && t ? calendarDateText(t.day, v.saga.start_year, v.saga.days_per_year) : dateText(v.day, v.days_per_year);
  const year = date.split(',')[0];
  return `${v.saga.revealed && t ? `Timeline ${t.number}, ` : ''}${year} · Run ${v.run}`;
}

/** Plays a slot's game: the one loaded behind the splash screen at once, another by a reload. */
export function playSlot(slot: Slot): void {
  if (h.stoodDown()) return h.setNotice(ANOTHER_TAB());
  if (slot === activeSlot() && h.store().loaded) return h.enterGame();
  setActiveSlot(slot);
  h.leavePage('another slot');
}

/** A new game in an empty slot (the mode view's Start). With another slot's game in hand the page
 * reloads to it: this page's belongs to that slot. */
export function startNewGame(slot: Slot, mode: Mode): void {
  if (h.stoodDown()) return h.setNotice(ANOTHER_TAB());
  if (!slotEmpty(slot)) return;
  if (!h.store().loaded) return h.begin(slot, mode, 'new');
  if (!openNext({ newGame: slot, mode })) return h.setNotice(panelText('splash.no_storage'));
  h.leavePage('a new game');
}

/** The Menu's Title screen: the game is saved, and the page reloads to the splash screen. */
export async function toTitle(): Promise<void> {
  if (h.stoodDown()) return h.setNotice(ANOTHER_TAB());
  if (pilotRunning()) return h.setNotice(PILOT_PLAYING);
  h.settle();
  // A checkpoint just made may still be on its way to the store.
  await storeIdle();
  // Storage would not take the game (the notice says so): leaving would lose what was played.
  if (h.saveFailed() || !openNext({ screen: 'title' })) {
    if (!h.saveFailed()) h.setNotice(panelText('splash.no_storage'));
    return h.resume();
  }
  playlog.log('session_end', { reason: 'title screen' });
  h.leavePage('title screen');
}

/** The slots deleted while their checkpoints could not be reached. */
export const uncleared = (): Slot[] => SLOTS.filter((x) => (storageGet(UNCLEARED_KEY) ?? '').split(' ').includes(String(x)));

/** Deletes a slot's game and its checkpoints (the player has confirmed). The one loaded behind the
 * splash screen goes from this page too, by a reload to it. */
export async function deleteSlot(slot: Slot): Promise<void> {
  if (h.stoodDown()) return h.setNotice(ANOTHER_TAB());
  const s = peekSlot(slot);
  try {
    await clearSlot(slot, false);
    // IndexedDB did not open on this visit: its rows go once it does (`start`).
    if (!savesView.durable) storageSet(UNCLEARED_KEY, [...new Set([...uncleared(), slot])].join(' '));
  } catch (e) {
    return h.setNotice(panelText('notice.store_failed', { what: panelText('saves.what_delete'), why: String(e) }));
  }
  if (h.stoodDown()) return h.setNotice(ANOTHER_TAB());
  const mine = slot === activeSlot();
  // This page writes its game nowhere again.
  if (mine) h.writeNoMore();
  storageRemove(slotKey(slot));
  if (s && isPaged(s)) await dropActions(s.actionsKey).catch((e) => console.warn('actions not dropped', e));
  if (!mine) return h.emit();
  if (s?.careerId) playlog.log('career_end', { reason: 'slot deleted' }, s.careerId);
  openNext({ screen: 'title' });
  h.leavePage('slot deleted');
}
