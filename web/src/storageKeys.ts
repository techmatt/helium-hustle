// Every key the page keeps in localStorage, in one place (397). Read and write them through save.ts (`storageGet`,
// `storageSet`, `storageRemove`). All start `hh` (`STORAGE_PREFIX`): the Menu's Wipe
// everything removes every such key, and Export everything keeps the ones that are settings,
// which is every key not in `NOT_SETTINGS`. A new key goes here, and in `NOT_SETTINGS` when a
// backup's settings must not carry it. Two prefixes are in use, `hh.` and `hh-`. A key
// is not renamed: the old one would not be read (464), and what it held would be lost.
//
// Not through this file: index.html's inline script reads `hh.theme` before the first paint,
// and the browser scripts (web/scripts/e2e.mjs, qa.mjs, cdp.mjs) write keys as plain strings.
// The checkpoints, and the slots' action lists, are in IndexedDB (savedb.ts).

/** (632) Slots deleted on a visit whose IndexedDB did not open: their checkpoints go on the next. */
export const UNCLEARED_KEY = 'hh.uncleared';
/** What every key starts with. */
export const STORAGE_PREFIX = 'hh';

// ---- the game and its debug copies (no settings) ------------------------------------------

/** (632) The save slots, one career each. */
export const SLOTS = [1, 2, 3] as const;
export type Slot = (typeof SLOTS)[number];
/** A slot's game (save.ts): `hh.save`, `hh.save.2`, `hh.save.3`. Since 398 its action list is in
 * IndexedDB (gameActions.ts): the key holds `actionsKey`, `actionsStored` and `actionsTail` in
 * place of `actions` (`actions` inline only where the browser gives no IndexedDB). */
export const slotKey = (slot: Slot): string => (slot === 1 ? 'hh.save' : `hh.save.${slot}`);
/** (632) The slot last played: the splash screen's Continue. */
export const SLOT_KEY = 'hh.slot';
/** Slots' games the engine couldn't load, set aside to study (save.ts, 290). */
export const ASIDE_KEY = 'hh.save.aside';
/** (399) The page that last opened the game: written before it reads `hh.save`, so the tab
 * playing stops before its save is read, not after the read (store.ts `start`). */
export const CLAIM_KEY = 'hh.claim';
/** The debug autoplayer's saves (save.ts `PilotSave`, 158). */
export const CHECKPOINTS_KEY = 'hh.checkpoints';
/** The steps the autopilot has met in this career (autoplay.ts). */
export const PILOT_MET_KEY = 'hh.pilotMet';
/** The program library kept outside the save (344): the engine's `library`, as JSON. */
export const LIBRARY_KEY = 'hh.library';
/** (360) The Talents library's copy, kept as the program library's. */
export const TALENTS_KEY = 'hh.talents';
/** (435) The startup program's slot in the program library's copy (startupMark.ts): the
 * slot's number, empty for none chosen, absent until first stored. */
export const STARTUP_KEY = 'hh.library.startup';
/** A stored library this build's engine refused, kept aside (`hh.library.refused`), and
 * (435) the startup mark kept with it (`hh.library.startup.refused`). */
export const refusedKey = (library: string) => `${library}.refused`;

// ---- settings -----------------------------------------------------------------------------

export const CHEATS_KEY = 'hh.cheats';
/** Settings' "Hide popups for events you've already seen" ('0': off; on by default). */
export const HIDE_SEEN_POPUPS_KEY = 'hh-hide-seen-popups';
/** (416) Settings' "Break on load failure" ('0': off; on by default). */
export const BREAK_ON_LOAD_KEY = 'hh-break-on-load';
/** (632) "Skip splash screen" ('1': on; off by default). */
export const SKIP_SPLASH_KEY = 'hh-skip-splash';
/** (435) Settings' "Speed after retirement": `pause` (the default), `keep` or a speed. */
export const SPEED_AFTER_RETIREMENT_KEY = 'hh-speed-after-retirement';
/** The debug autoplayer's choices (autoplay.ts). */
export const AUTOPLAY_KEY = 'hh.autoplay';
/** The debug toolbar's Click through (219). */
export const CLICK_THROUGH_KEY = 'hh.autoplay.clickThrough';
/** The color theme (theme.ts; index.html reads it too). */
export const THEME_KEY = 'hh.theme';
/** Ideologies' Show score breakdown checkbox. */
export const IDEOLOGY_BREAKDOWN_KEY = 'hh.ideologyBreakdown';
/** The Programs view's last mode, Text or Blocks. */
export const PROGRAMS_MODE_KEY = 'hh-programs-mode';
/** (509) All instructions' "Show all forms" ('1': on; off by default). */
export const ALL_FORMS_KEY = 'hh-programs-all-forms';
/** Recent Activity's hidden groups. */
export const ACTIVITY_HIDDEN_KEY = 'hh-activity-hidden';
/** (578) The right column's program shown Compact ('1': on; off by default). */
export const COMPACT_PROGRAM_KEY = 'hh-program-compact';
/** A folded panel of the Programs view's right column (ui/SidePanel.tsx): `hh-fold-<panel>`. */
export const foldKey = (panel: string) => `hh-fold-${panel}`;
/** Hide completed, on Projects and on Research. */
export const HIDE_COMPLETED_PROJECTS_KEY = 'hh.hideCompleted.projects';
export const HIDE_COMPLETED_RESEARCH_KEY = 'hh.hideCompleted.research';
/** (663) The Projects page's Reserve panel stands open ('1'). */
export const RESERVES_OPEN_KEY = 'hh.reservesOpen';

// ---- sessionStorage (this tab only; not swept by Wipe everything, never in a backup) --------

/** (632) What the page opens on after a reload it asks for itself, read and removed as it starts
 * (slots.ts `Opening`): the splash screen (the Menu's Title screen), or a new game in a slot. */
export const OPENING_KEY = 'hh.opening';
/** (638) The slot this tab plays: a refresh stays in it, though another tab moved `hh.slot` since. */
export const TAB_SLOT_KEY = 'hh.tab_slot';
/** (465) The dev server only: why this tab's last page left (reloadLog.ts). */
export const LEAVING_KEY = 'hh.leaving';

/** Storage keys that are no setting: the slots, the game, its debug copies, the libraries. */
export const NOT_SETTINGS: ReadonlySet<string> = new Set([
  ...SLOTS.map(slotKey),
  SLOT_KEY,
  UNCLEARED_KEY,
  ASIDE_KEY,
  CLAIM_KEY,
  CHECKPOINTS_KEY,
  PILOT_MET_KEY,
  LIBRARY_KEY,
  TALENTS_KEY,
  STARTUP_KEY,
  refusedKey(LIBRARY_KEY),
  refusedKey(TALENTS_KEY),
  refusedKey(STARTUP_KEY),
]);
