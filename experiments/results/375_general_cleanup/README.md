# 375 general cleanup: docs near the cap

Every doc within ~1 KB of the 14,336 B cap on main (0b77888179), and `docs/rulings/programs.md`
(1.3 KB under), split or trimmed so the next items can add without splitting mid-item. Bytes by
`wc -c`. Rulings were split whole, never trimmed.

| Page | Before | After | Moved to (bytes) |
|---|---|---|---|
| `README.md` | 13,902 | 12,542 | `docs/build-machine.md` (build speed, profiling, disk) |
| `docs/rules/README.md` | 13,459 | 8,471 | `docs/rules/day.md` (*The day*) |
| `docs/rules/programs.md` | 14,227 | 11,782 | `docs/rules/programs-blocks.md` (blocks, loops, `until done`) |
| `docs/rules/research.md` | 13,395 | 9,911 | `docs/rules/research-rows.md` (*Content*) |
| `docs/rules-history.md` | 13,972 | 8,919 | `docs/rules-history-61-100.md` (its own part rule) |
| `docs/rulings/story-ui.md` | 14,130 | 10,780 | `docs/rulings/story-popups.md` (right panel, popups, activity filter) |
| `docs/rulings/game.md` | 13,959 | 11,303 | `docs/rulings/achievements.md` |
| `docs/rulings/ui.md` | 13,948 | 11,629 | `docs/rulings/ui-options.md` (Options page, cheats) |
| `docs/rulings/battle.md` | 13,579 | 9,971 | `docs/rulings/battle-fleets.md` (mixed fleets, scale) |
| `docs/rulings/programs.md` | 13,002 | 10,464 | `docs/rulings/programs-blocks.md` (`else`, `while`, `until done:`) |
| `docs/generalist.md` | 14,324 | 12,257 | dated asides cut (knobs: `docs/rulings/sim-knobs.md`); rank-5 funding to `docs/generalist-ships.md` |
| `docs/agents.md` | 13,512 | 12,079 | *Plans* to `docs/author.md` |
| `docs/architecture.md` | 13,631 | 10,156 | `docs/architecture-view.md` (*The view*) |
| `docs/experiments-costs.md` | 13,760 | 10,453 | `docs/experiments-costs-battle.md` (ship cost, odds, battle-config arms) |
| `web/README.md` | 13,615 | 8,546 | `web/SCREEN.md` (*The screen*) |
| `docs/storyline.md` | 13,787 | 9,009 | `docs/storyline-beats.md` (the beats tables) |
| `docs/scaffold.md` | 13,695 | 12,118 | `docs/scaffold-targets.md` (Matt's targets); dated values cut, relations kept |

Each old page keeps a one-line pointer (or a stub heading) where the text was; links and
`page.md, *Section*` references were repointed, and `scripts/warning_checks.py` now warns on a
section reference that no longer resolves.
