# Rulings: the Options page and cheats

Part of Matt's standing rulings ([index](../rulings-tools.md): what **locked** and **default**
mean). Split from [ui.md](ui.md) (375), since that part was near the size margin. The cheats
as built: [rules/cheats.md](../rules/cheats.md).

- **The Options page (Matt, Dec 15; 372).** What Matt sees is only what he asked for or needs
  for play: Options (Theme, Hide popups for events you've seen, Skip intro, Start a new
  career) and Cheats (the switch; Start from: Act 2 start and Act 2 Timeline 4; Set current
  quest; All speeds; Play scene; the autoplayer's Player and Ideology). Executors' tools
  (scenarios, seed and replay check, the engine line, saves set aside, the play-log line,
  the debug timeline, Insight grants, saved autoplayer checkpoints, Telescope run) sit behind
  a developer switch he never sees (`?dev` in the URL, web/README.md), kept for executors'
  checks and scripts; code nothing uses is deleted (the space battle mock).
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
  Logic, Process Telemetry's readings and Bootstrap, so Matt can test them at once. Turning
  Cheats off needn't take them back. It does not mark the game `accelerated` (his play logs
  stay readable). *Defaults (293):* it is a cheat action, so it sets `cheated` like every
  cheat ([rules/cheats.md](../rules/cheats.md)); e2e and browser scripts switch Cheats off
  where they test locked program lines.
