# Rulings: the Menu and cheats

Part of Matt's standing rulings ([index](../rulings-tools.md): what **locked** and **default**
mean). Split from [ui.md](ui.md) (375), since that part was near the size margin. The cheats
as built: [rules/cheats.md](../rules/cheats.md); the Menu as built: [ui/menu.md](../ui/menu.md).

- **The Menu (locked; Matt, Dec 18; 396).** Options is the Menu, with tabs Saves, Settings
  and About. *Saves:* named saves (Save as, Load, Overwrite, Rename, Delete, in the Programs
  Library's row layout and wording: Load and Overwrite on the row, the rest under "…";
  Overwrite is quiet, Delete confirms); autosaves, a short rolling list of their own, never
  replacing a named save; **loading anything lands paused**; "New game from…" (Start from,
  moved here). *Restart points, always free:* the game keeps exactly two automatic points,
  the start of the current run and of the current timeline; "Restart this run" and "Restart
  this timeline" each load theirs paused; a new run replaces the run's, a new timeline both;
  nothing older is kept; no cost, penalty or achievement lockout. *Libraries are global:* the
  Programs Library and the Talents library persist outside any save, and no load, restart or
  new game changes them (435: nor the startup mark,
  [programs-startup.md](programs-startup.md); a stored library a game's engine refuses
  is set aside, its mark with it). *Files:* Export and Import libraries (one file for both; import
  merges, new names added, the clashes listed once and overwritten or skipped for the lot; a
  line the game no longer knows still imports, marked as any bad line); Export and Import
  everything (all saves, both libraries and the settings in one backup file); Export and
  Import one save. *Older saves:* one that still reads loads as it is; one that does not is
  marked "older version" and cannot be loaded; no conversion code. *Settings* holds what
  Options showed and **Wipe everything**, behind a confirmation. *About:* the version, the
  rules revision, the build stamp (date and short commit; Matt, Dec 19; 407) and the
  keyboard shortcuts that exist. Not asked: pausing when the Menu
  opens, a desktop build, other new settings, sound. *Defaults (396):* saves, autosaves and
  restart points in IndexedDB, the game in play still in localStorage (its action list in
  IndexedDB since 398: [engine.md](engine.md), *Saves*); the newest 5
  autosaves, one every 5 minutes of play and one before anything replaces the game in play
  (399: none of a game loaded from a listed save and not played since);
  Save as under a held name replaces that save (as the Library's Save, 389); "New game
  from…" offers a new career always and the saved starts only with Cheats on (372's gate);
  Import everything is a restore (it replaces, after a confirmation) and Import save keeps
  both under "name (2)"; a game loaded partway through a run that brought no points has
  none until its next run (the row says so); a restart loads under a new play log, as every
  load does.
- **The test deployment (Matt, Dec 19; 407).** A copy on GitHub Pages,
  techmatt.github.io/helium-hustle, from this repo's `gh-pages` branch (only the built site,
  one fresh commit force-pushed each deploy). Not continuous: it changes only when Matt runs
  the deploy (`npm run deploy` in `web/`, web/README.md); public but unlinked (`noindex`),
  usually stale is fine. The developer switch (`?dev`) and cheats stay there.
- **The Settings tab (Matt, Dec 15; 372: the Options page).** What Matt sees is only what he
  asked for or needs for play: the settings (Theme, Hide popups for events you've seen, Break
  on load failure (Dec 20; 416: [programs-status.md](programs-status.md), *Breaks*), Speed
  after retirement (Dec 21; 435, below), Skip intro) and Cheats (the switch; Set current
  quest; All speeds (*default, 431:* while it shows 50x and 200x, the unbought Accelerated
  Scheduling card says the speeds come from Cheats); Play scene; the autoplayer's Player and Ideology), and the saves set
  aside whenever there is one (Matt, Dec 18; 401: where the set-aside notice sends every
  player). Executors' tools (scenarios, seed and replay check, the engine line, the play-log line,
  the debug timeline, Insight grants, saved autoplayer checkpoints, Telescope run) sit behind
  a developer switch he never sees (`?dev` in the URL, web/README.md), kept for executors'
  checks and scripts; code nothing uses is deleted (the space battle mock).
- **Speed after retirement (Matt, Dec 21; 435).** A Settings row: Pause (the default), Keep
  previous, and each game speed the speed bar offers (1x, 3x, 10x, 50x, 200x; only those
  unlocked). It applies at the start of every new run (a retirement by hand, forced, or by
  a program's `retire` line; a fall or a won timeline alike), on the new run's first day
  with the startup program already loaded (549: unless Program A has unsaved edits) and before any line runs. A chosen speed the new
  run does not have falls to the fastest it has. The live autoplayer ignores the setting
  (it keeps its speed). A program's later `set speed` line works as before. Stored as the
  other Settings are. *Defaults (435):* the run summary still shows, and its Continue
  takes the setting, as do the timeline summary's and Act 1's end scene (they played 1x,
  117); under Pause, Resume goes back to the last speed played; Keep previous after a
  pause stays paused; with the autoplayer on, a Continue by hand resumes the speed before,
  as Click through does; a chosen speed no longer offered stays listed in the row; the
  browser lanes store 1x. A summary's **Pause** button starts that one run paused whatever the
  setting (Matt, Dec 23; 475: [story-popups.md](story-popups.md)). As built: [ui/menu.md](../ui/menu.md).
- **Cheats (2026-11-23).** No CHEATED tag in the bottom bar; a cheated career stays marked
  in its save and files (and the debug info). The Cheat Fountain makes +1000 credits a day;
  its other +10/day incomes and −10/day boredom are unchanged. **No card** (Matt, Dec 11;
  337: he doesn't use it): hidden even with Cheats on; the cheat action stays for tests and
  browser scripts. **A lean Cheats menu (Matt,
  2026-12-02; 213):** no grant, set boredom, complete all research, autopilot row or jump
  ahead (the bottom bar's autoplay replaces the autopilot); code nothing else uses goes with
  its control, no dead code kept (it can be added back). The space battle mock went too
  (Matt, 372: wired into nothing). **On by
  default for now (Matt, 2026-12-07; 289)**, until switched off. On, the Earth Tech and
  Ideologies views and the wave achievements show everything a player sees as "??" (names,
  texts, pick options) and a track not open yet: display only, nothing recorded, not
  cheated; an undesigned milestone stays "??". **Unmarked (Matt, Dec 14; 368):** a reveal
  shows exactly as a player sees it once unlocked: no "(cheats)" tags, "cheats: ??" labels
  or cheat dimming in any view; Matt checks the real hidden states with Cheats off. **Cheats on owns every programming unlock (Matt,
  2026-12-07; 293)**, free, from day 1 and in existing saves: Programming, Conditional
  Logic and Metaprogramming, so Matt can test them at once. Turning
  Cheats off needn't take them back. It does not mark the game `accelerated` (his play logs
  stay readable). *Defaults (293):* it is a cheat action, so it sets `cheated` like every
  cheat ([rules/cheats.md](../rules/cheats.md)); e2e and browser scripts switch Cheats off
  where they test locked program lines.
