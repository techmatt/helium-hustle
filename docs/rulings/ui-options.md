# Rulings: the splash screen, the Menu and cheats

Part of Matt's standing rulings ([index](../rulings-tools.md): what **locked** and **default**
mean). Split from [ui.md](ui.md) (375), since that part was near the size margin. The cheats
as built: [rules/cheats.md](../rules/cheats.md); the rest as built: [ui/menu.md](../ui/menu.md), [ui/saves.md](../ui/saves.md).

- **The splash screen and three slots (locked; Matt, Dec 31; 632).** A visit opens on it: a
  full-window painting, the title at the upper left, Continue, three slots, Settings, About. The game
  loads behind it and no day passes. A refresh, and every reload the page does itself, goes straight back
  into the game; "Skip splash screen" (off by default) has a visit do so too. One slot is one career: its
  game, its checkpoints, its mode; a new game starts only in an empty one. The libraries, the startup mark
  and the settings are shared by every slot. The background is one still image for now
  (`splash_background_r1` is being painted), kept easy to swap, with room for small overlays later.
- **The mode view (Matt, Dec 31; 632).** New game shows the four modes in his words, Programmer alone to be
  chosen, the others faded with no "coming soon". The slot records its mode; nothing else about the
  others is built.
- **Checkpoints (locked; Matt, Dec 31; 632; they replace 396's named saves, autosave list and two restart
  points).** The Saves tab is one list for the slot in play: Kept, Latest, Quests (every main quest's opening) and Timelines
  (every run of the current timeline and the previous one, folded; the start alone of the three before). *His reasons:* one
  list does both jobs, saving and going back; and the screen is simpler. **Keep** on any row names it and it never rolls off;
  "Keep this moment" keeps the present; there is no Overwrite. **Load lands paused** and the
  present is autosaved first, so a jump can be undone; checkpoints later than the one loaded stay
  until play reaches that quest, run or timeline again. In Act 1 nothing mentions a timeline; once a
  career has reached Act 2, its later timelines stay listed after a jump back into Act 1, whose run is one
  plain "Act 1" row, not one of the five. A checkpoint holds the state alone; a jump forward or onto another
  branch may lose the action list. If room runs short the oldest runs go first, never a quest or a
  kept one. Going back costs nothing: no penalty, no achievement lockout (396).
  *Defaults (632):* a name already kept becomes "name (2)"; Keep leaves the row it copies in its section; the newest 5
  autosaves, one every 5 minutes of play and one before a load (none of a game loaded from a checkpoint and not
  played since, 399); a new game in a slot whose game could not be read keeps that slot's kept checkpoints.
- **The Menu (locked; Matt, Dec 18; 396).** Options is the Menu, with tabs Saves, Settings
  and About, and a Title screen button (632). *Libraries are global:* the
  Programs Library and the Talents library persist outside any slot, and no load or
  new game changes them (435: nor the startup mark,
  [programs-startup.md](programs-startup.md); a stored library a game's engine refuses
  is set aside, its mark with it). *Files:* Export and Import libraries (one file for both; import
  merges, new names added, the clashes listed once and overwritten or skipped for the lot; a
  line the game no longer knows still imports, marked as any bad line); Export and Import
  everything (all three slots, both libraries and the settings in one backup file; the import is a
  restore, after a confirmation); Export on any checkpoint, and Import save, which adds to the kept ones. *Older saves:* one that still reads loads as it is; one that does not is
  marked "older version" and cannot be loaded; no conversion code. "New game from…" (with Cheats on, 372's gate) loads into the slot in play. *Settings* holds what
  Options showed and **Wipe everything**, behind a confirmation. *About:* the version, the
  rules revision, the build stamp (date and short commit; Matt, Dec 19; 407) and the
  keyboard shortcuts that exist. Not asked: pausing when the Menu
  opens, a desktop build, other new settings, sound. Where each thing is kept: [ui/saves.md](../ui/saves.md).
- **The test deployment (Matt, Dec 19; 407).** A copy on GitHub Pages,
  techmatt.github.io/helium-hustle, from this repo's `gh-pages` branch (only the built site,
  one fresh commit force-pushed each deploy). Not continuous: it changes only when Matt runs
  the deploy (`npm run deploy` in `web/`, web/README.md); public but unlinked (`noindex`),
  usually stale is fine. The developer switch (`?dev`) and cheats stay there.
- **The Settings tab (Matt, Dec 15; 372: the Options page).** What Matt sees is only what he
  asked for or needs for play: the settings (Theme, Hide popups for events you've seen, Break
  on load failure (Dec 20; 416: [programs-status.md](programs-status.md), *Breaks*), Speed
  after retirement (Dec 21; 435, below)) and Cheats (the switch; Set current
  quest; Play scene; the autoplayer's Player and Ideology), and the saves set
  aside whenever there is one (Matt, Dec 18; 401: where the set-aside notice sends every
  player). Executors' tools (scenarios, seed and replay check, the engine line, the play-log line,
  the debug timeline, Insight grants, saved autoplayer checkpoints, Telescope run) sit behind
  a developer switch he never sees (`?dev` in the URL, web/README.md), kept for executors'
  checks and scripts; code nothing uses is deleted (the space battle mock).
- **A new game always plays its opening (Matt, Dec 31; 628):** Act 1's scene, then First
  Light's intro, with no setting to turn it off. Esc skips the scene's slides; to start later,
  "New game from…" (with Cheats on) has Act 2 and Mid-Act 2.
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
  or cheat dimming in any view; Matt checks the real hidden states with Cheats off. **Cheats on gives no research and no
  speed (Matt, Dec 29; 563; it replaces 293's programming unlocks and 216's fast-speeds toggle):** a new
  game with Cheats on starts at 10x with no programs until they are bought; the saved Act 2 starts
  own them ([programs-startup.md](programs-startup.md)).
