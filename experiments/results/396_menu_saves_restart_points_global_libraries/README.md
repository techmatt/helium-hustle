# 396: the Menu, saves, restart points, global libraries

Dec 18. The web client's Options view became the Menu (tabs Saves, Settings, About) with
named saves, rolling autosaves, two free restart points, libraries that belong to the player,
and files. No engine change: `RULES_REVISION` stays 151 and the golden fingerprint did not
move (only the content hash, for the Menu's text rows and the nav id `options` → `menu`).
The Menu as built: [docs/ui/menu.md](../../../docs/ui/menu.md).

## Premises checked

| Premise in the prompt | What the repo held |
|---|---|
| Libraries belong to one save | Half wrong. Since 344 (programs) and 360 (talents) the page has kept both libraries in localStorage (`hh.library`, `hh.talents`) and laid them over every game as it loads, as "a debugging special case". 396 makes that the rule and adds the files; the mechanism is unchanged, so the hand-over "once" already happened in any browser that has played since 344, and happens on the first load in one that has not. |
| The engine or sim might have to hold libraries differently | Not needed. The library stays in the career's state, where a program's `load` line reads it; no sim pin moved. |
| Options has a "Start from" | Yes, inside Cheats (372). It moved to Saves as "New game from…", still shown only with Cheats on; "Start a new career…" moved there too and is always shown. |
| One save | Yes: one localStorage autosave, `hh.save`. It stays the game in play. |

## Storage and sizes

The game in play stays in localStorage (it must be written as the page closes). Named saves,
autosaves and the restart points are in IndexedDB.

Measured in the browser check on the shipped Act 2 Timeline 4 start (the strong sim player's
career: 56,879 days, 11,236 actions), played 10 days on, in characters of JSON
(`out/…/check/sizes.json`):

| Thing | Size | Of which |
|---|---|---|
| A named save or an autosave | 1.97 M | actions 1.68 M, state 0.13 M, its two restart points 0.15 M each |
| A restart point | 0.15 M | the state, plus what a save keeps beside it |
| The game in play (`hh.save`) | 1.67 M | actions and state; no points |
| The same early in Act 2 (day 26 of timeline 1) | 0.15 M a save | |

The two restart points and the five autosaves are about 10.1 M characters at that point in a
career. Chrome reported a quota of 10.7 GB for the page and 1.9 MB on disk for eight saves
(3.0 M characters; it compresses), so they sit far inside it: under 0.2% of the quota even
at two bytes a character.

**Not comfortable, and not new:** the game in play. localStorage holds about 5 M characters
for the whole page, and `hh.save` alone is 1.67 M at Timeline 4 for a sim player's action
count (its 11,236 actions over Act 1 and three timelines), and it only grows; the debug
checkpoints share that room. A hand
player makes fewer actions, by how much is not measured. When it fills, the page already
says "Autosave failed" and plays on unsaved; the Menu's saves still work then, since they
are elsewhere. A fix (the action list moved to IndexedDB, `hh.save` keeping the state) is
noted for a later item.

## Done-when

`saves_check.mjs` drives the page's own controls against `vite preview`; its result is
45 of 45 checks passed on the final build (Dec 18, 10:02am).

| Bar | Result |
|---|---|
| From a running Act 2 game: Save as "A", play on, Save as "B", Load "A" lands paused at A's day; a program saved to the Library after "A" is still there | Met: A at 2120 day 21, B at day 36, Load A lands on day 21 at speed 0 and stays; "after A" is in the Library. |
| "Restart this timeline" lands paused on the first day of the current timeline, "Restart this run" on the first day of the current run | Met: after a retirement into run 3, Restart this run lands on run 3's day 0 (2128, day 27), paused; Restart this timeline on run 2's day 0 (2120, day 1), paused. |
| Export libraries, Wipe everything, Import libraries brings every program and talent setup back; Export everything then Import everything after a wipe brings back the saves too | Met: two programs and one talent setup come back; the three named saves come back and load. |

Beside the bars the check covers: Overwrite quiet, Rename, Delete's confirmation, the
autosave written before a load, the clash prompt with Skip and Overwrite on a program that
differs from the file's, one save exported and imported under "A (2)", Act 1 showing no
timeline row, a Timeline 4 start giving both restart points, and no page error.

`paths_check.mjs` (14 of 14, 10:08am) covers the paths the bars do not: a page reload
mid-run keeps both points; a timeline's end (Timeline 4 jumped to its fall) replaces both
with Timeline 5's first day, and Restart this timeline lands there paused; a save file
stamped rules revision 100 whose state still reads loads as it is; the same file with two
state fields removed is listed marked "older version" with Load disabled, and still is after
a page reload; a game from before 396 (only `hh.save`, written partway into a run) loads on
its day with both restart buttons disabled and a line saying the next run's and timeline's
first days will be kept.

`files_check.mjs` (24 of 24, 10:19am): a libraries file with a program line this build does
not know (`{"op":"frobnicate"}`) imports with that line kept as a bad line and shown marked
in the editor once loaded from the Library; a file that is not JSON, or is another kind of
file, is refused by each of the three imports with a notice and changes nothing; Import
everything brings the theme back after a wipe; with Cheats off only "Start a new career…" is
offered, it asks first and keeps the replaced game as an autosave, saves and libraries
staying; an autosave landed by itself after 301 s of play at 1x.

`points_check.mjs` (12 of 12): a save loaded from a later run shows and restarts to its own
run's first day; its points travel in its exported file through a wipe; a browser with no
IndexedDB plays, saves and loads, and its Saves tab says the list will not survive a page
reload. That last check found the line first said "until you close the page" when a load
(which reloads the page) already empties the list; the line now says so.

## Decisions taken here

Recorded as defaults in [docs/rulings/ui-options.md](../../../docs/rulings/ui-options.md):
IndexedDB for saves; 5 autosaves, one every 5 minutes of play and one before the game in
play is replaced; Save as under a held name replaces it; the saved starts stay behind
Cheats; Import everything is a restore, Import save keeps both; a game loaded partway
through a run has no point for that run; every load, a restart included, reloads the page
and opens a new play log.
