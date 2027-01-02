# Rulings: debug starts and the autoplayer

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [sim.md](sim.md) in 372: the tools that start or play a game for Matt.

- **Set current quest (Matt, 2026-11-29; 173).** A debug dropdown (Cheats on) of every main
  quest in chain order. A pick starts a fresh career that the skilled player (`agents::skilled`,
  the generalist since 221, whatever the autoplayer's Player; *default, 191:* committed to the
  Nationalist) plays headless, no boost, until that quest is
  current (autopilot target `current:<quest>`), with a progress line. Where it stalls short
  (`STALL` days with no main quest done), the game is taken from the day it last finished
  one (a scout run finds it; play is deterministic) and the complete-quest cheat finishes
  each quest left; the notice says so. Every scene up to the quest's act counts as seen.
  *Checkpoints (Matt, 2026-12-01; 193):* a quest with a saved checkpoint loads it instead
  (live play in the page took minutes from 191 until 197's rollout-free player); a quest with none keeps the
  behavior above.
- **Debug checkpoints (Matt, 2026-12-01; 193;** [checkpoints.md](../checkpoints.md)**).** A
  checkpoint is a saved game at the moment a quest becomes current, made natively by the
  generalist (221; its tier: *Default (625)*, below), committed to the Nationalist, on one fixed
  seed: one career, a save as each Act 1 quest starts and at The Lunar Frontier (234; 563: owning what Act 2 start does); the seed's arc
  completes. Each records the rules revision, config and player it was made with; the full
  lane rebuilds them when one moves (Matt, 2026-12-03; 221), and Cheats marks one
  from another revision stale and still loads it if the save loads. A checkpoint may also
  be named, not tied to a quest, and carry
  debug overrides that apply only to games started from it (cheats on), with no rules or
  content change for any override. *Start from (Matt, 2026-12-15; 372):* two, replacing
  Telescope run there: **Act 2 start** (right after the Telescope retires Act 1, at timeline
  1's start) and **Mid-Act 2 (Timeline 4)** (Matt, Dec 26; 501: timeline 4's start as a good
  player would have it, a baseline Matt iterates toward strong and exploiting play from). Wave 1
  is truly beaten in an earlier timeline, the mothership never; Silence the Resonator is the main quest; side
  quests 2.a, 2.c, 2.d and 2.h are done (granted where the career didn't, 2.d with no ship), 2.b
  and 2.e to 2.g are not; achievements are the career's own. Both rebuild with the rest.
  When the seed stops fitting, the rebuild sets the next that does (512).
  *Default (625, open; it replaces 519's casual):* the checkpoints' career is the medium tier's: since wave 1 grew to 1.3
  times its strength no casual career beats it by timeline 4 (0 of 149 seeds), and 20 of 24 medium ones do without destroying the mothership.
  **Act 3 start** (Matt, Jan 1; 664): the first day after the career first beats the Resonator.
  `telescope_run` ("Telescope run"; 255, P1, [sim-players.md](sim-players.md): the first
  moment the Telescope is open in the run that finishes it, its four costs at 20,000 each)
  stays for the tools, listed only behind the developer switch. A play log started
  from one names its checkpoint and rules revision, and the sim player can start from the
  same checkpoint, seed and override to be read beside it. *Defaults (193):* an override is
  a cheat action in the game's state; a stale one that loads plays as this build's save.
- **The live autoplayer (Matt, 2026-11-28; 158).** A sim player Matt hands his live game to
  and takes back (web/README.md, *The autoplayer*), cheats on only: On/Off and Click through
  on the bottom bar, its settings in Settings' Cheats (Matt, Dec 4; 249; under Cheats since 372): Player (casual, medium, skilled, strong: the generalist, 221; strong the default, 354; then expert, last
  and never the default, on its stored strategies with no rollouts, 197; *default:* with no
  ideology, the Nationalist, every tier since 200), Ideology (none or an axis, the axis it commits to); more
  parameters may come. It plays live at the speed set, through the UI's action path, with
  no stop conditions, waiting while a modal is open. Off keeps a named save that
  reloads (372: only behind the developer switch, where they are listed). It writes its own programs into the loadouts and sets how many of each building run
  (249: the generalist idles a glutted maker; its tooltip says so). The
  player runs in wasm through `hh-wasm`, no agent logic in TypeScript. One bot: the autopilot shares its seat. Its moves are tagged `by: autoplayer`;
  `vs-human` reads a mixed career as human only from where Matt took over. *Defaults
  (158):* not marked `accelerated`; Off after a reload; the 10 newest checkpoints kept.
  Every tier with an ideology plays committed to it from the start. *Click through (Matt,
  2026-12-03; 219, message 6911):* a checkbox, off by default, presses on through every
  screen that holds the clock (run summaries, popups and scenes, a fall's battle and timeline
  summary), then resumes the speed set before it, so timelines loop unattended.
- **The autopilot's every-step test (Matt, 042_1; 203_1; 206).** A fresh career on the
  autopilot must meet every main quest before Busy Skies (The Base Runs Itself too, since 602), whose fleet strength its fleets can't reach
  (258, 281), and prints the side steps it missed (203_1; 206: the side driver,
  [simulator-measuring.md](../simulator-measuring.md), *Accelerators*, plays side content; the autopilot's
  only, never a tier). Nothing plays the quests past it.
