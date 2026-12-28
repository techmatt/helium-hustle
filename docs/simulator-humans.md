# Simulator: human play logs

`hh-sim`'s reads of a human's web play log ([web/README.md](../web/README.md), *Play logs*),
split from [simulator.md](simulator.md) (the commands, `$S` and the sim players' reads).

## `playlog`

**`playlog`** replays a web play log ([web/README.md](../web/README.md), *Play logs*) and
checks the fingerprint logged at its last tick (exit 1 on a mismatch). It measures the
career with a sim player's `Meter` (`career.rs`), so its tables are the ladder's for one
human row; its real time is
the log's wall clock (time with the page closed doesn't count). Then where the time went,
the replayed career log as `trace` prints it, each run's events, and the projects' progress
at the end. `--json` prints the career's `GameResult` with the time use and the runs.
**`## Runs`** (528, `playlog/runs.rs`), a row a run: *left* is what was held as the run ended, or
as its last day began when the day itself ended it; a `*` marks runs played before the human
took over; the last run is marked `going`. A log whose page was reloaded onto newer
rules (`rebased` lines: any landing while Matt plays) replays exactly only to there: the report
says where and checks the state then, and later runs' rows (`†`) come from the log's own lines.

## Against a human

**`vs-human LOG`** replays the log, plays each sim player (the ladder's, or `--agents`) on the
log's config, seed and scenario for as many ticks as the human played (`--ticks N` for more),
and prints them beside the human: ticks, retirements, each run's length, credits and
decisions (`+` marks the run under way), decisions and ticks a decision, buildings and
commands used; the milestones in career ticks and retirements; real time (the human's from
the log's clock, each player's under the ladder's human models or `--humans`), with minutes
a decision. Then the human against the **best player** (most milestones, then most credits
earned): buildings and commands only one side used, and where the human first parted from it,
matching the two build orders purchase by purchase, run by run (a purchase in a run's last
tick counts in the next run): first in **when** (the same building further apart than
`vs_human`'s bounds in `configs/sim/milestones.json`) and first in **what** (a different building, or one side
bought nothing), with each side's next five purchases. `--json`: one line, every row's
`GameResult` and the divergence. Exit 1 if the log doesn't replay to its fingerprint.
**`--skilled`** (131; from the record since 135) reads the log's **play record** instead
of replaying it, so it works on a log from any revision, beside the skilled player
(`agents::skilled`, Nationalist: [agents.md](agents.md)) on today's rules, the log's config
and seed, for as many ticks: each milestone's run and day, each main quest's completion and
research's first purchase (147: the record's `event` lines; the skilled career's actions
are played again under the same recorder, so both sides read alike), each global project's
first completion and the first, the first rank 5 this run (its axis), projects done and
credits a day by run. **Human floor** (Matt, 147; a warning, never gating): an `At/ahead`
column (`yes`: met at or before the human by run then day, or the human never did) on the
milestones, main quests and first project; a run-1 one the skilled player is behind on
prints `warning: human floor: ...` (`--json`: `human_floor`), and `warning_checks.py --human` runs it over every recorded, unaccelerated
log. The skilled side's play: `trace --agents skilled --first-seed <seed>` when
the log's config is the baseline's (146). Alone: no `--agents` or `--humans` (`--agent SPEC`: that player instead). A log from
before 135 has no record and says so; one from before 147 has no quest or research rows on
its side. Logs land where web/README.md, *Play logs*, says (Matt's in
`C:\Code\gdrive-sync\helium-hustle\playlogs\`, kept for good).

## Old logs

Loading is tolerant: a header config key added since takes today's default
(`configs/baseline.json`), one since removed is dropped, each with a `warning:` line. Exact replay is still the log's own revision's
(`python scripts/baseline.py <commit> --playlog`: that commit's rules under this tree's `playlog`, so its
table of runs prints too; run it with `configs/sim/` paths from the copy's root); **`playlog LOG --today`** plays the actions best-effort on today's
rules, skipping what today's game refuses, and prints where they first stop working
("run 2 day 412 (tick 1630): Buy Smelter skipped, 22 credits short") and the skips by action.
