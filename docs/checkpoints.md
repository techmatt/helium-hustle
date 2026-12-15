# Debug checkpoints

Saved games the web debug menu loads instead of playing to them in the page (Matt,
2026-12-01; 193; the ruling: [rulings/sim.md](rulings/sim.md), *Set current quest*). A debug
tool: no rule or content reads one.

## What they are

One career of the skilled player, the generalist (`agents::skilled`, committed to the
Nationalist: `vs::skilled_player`; Matt, 2026-12-03; 221), on one fixed seed, played
natively, with a save written:

- **as each Act 1 quest becomes current, and Act 2's first** (2.1 The Lunar Frontier, the
  career's last moment: 234; file `<quest id>.json`): Debug's *Set current quest* loads it,
  and qa's Act 2 phase starts from 2.1's. A quest with no checkpoint (the later ones) is
  still played live in the page (`gameAtQuest`, `web/src/autoplay.ts`).
- **for each named checkpoint** in `configs/sim/checkpoints.json`: a moment in that same
  career (`when`: the first moment of run `run` or a later one, or with `project_unfunded`
  the first at which that project is open with nothing paid, or with `finishes` the first
  moment that project is open in the run that completes it, whichever run that is) and its
  **overrides**, a list of cheat actions (`Action::Cheat`'s JSON) applied to the save. The
  debug menu lists it under *Start from* (Cheats on). `telescope_run` ("Telescope run";
  `run3_telescope` before 255, Matt's P1 ruling, [rulings/sim-players.md](rulings/sim-players.md))
  is the first moment the Telescope is open in the run that finishes it (since 288 always
  Act 1's one run: run 1; its day in `index.json`), holding what the runs before left (its funding so far
  included: the Telescope is global), with the Telescope's four costs overridden.

An override changes that one game only: it is a cheat in the game's own state and action
list (`project_costs` sets `GameState::cost_overrides`, docs/rules/cheats.md), so
content and config are untouched and the game still replays from its seed.

Files live in `web/public/checkpoints/` (served as `checkpoints/`; `index.json` lists them).
Each carries the rules revision and config hash it was made on, the seed, its tick, run and
day, the player's spec and code (`player_code`), the overrides, the career's actions to that moment and the state.

## Regenerating

```
cargo run --release -p hh-sim -- checkpoints make
```

About a second; it rewrites every file and the index, and checks each file's actions replay
to its state. It reports the career's first rank 5 (run and day). It fails (files still
written) when the career no longer fits: the arc must complete (the main quest moves past
Act 1) and every named checkpoint must come due. It names any file an earlier career left
that the index no longer lists (delete it). Then `checkpoints make --find FIRST..LAST`
plays seeds in turn and names the first that fits, to set as `seed` in
`configs/sim/checkpoints.json`.

**Rebuilt automatically (Matt, 2026-12-03; 221).** One made on another rules revision,
config, player spec or player code is *stale* (`checkpoints::stale`). The player code (273,
`player_code` in each file and the index) is a hash over the sources compiled in that decide
the generalist's play (`checkpoints::PLAYER_SOURCES`: the generalist and its tables, the
agents' seat and helpers, `agents/buy.rs`, the builder's research list, the planner's
`model.rs`, the look loop), so a change there under the same spec, a comment
too, reads stale. The full lane (`cargo test-all`, the
slow test `stale_checkpoints_are_rebuilt`) rebuilds stale ones into the tree, to commit with
the change that moved them, under a file lock (`checkpoints::current`) that a test reading
them takes too, so one running beside the rebuild waits for it (229). `make` plays the
player built into the binary: rebuild `hh-sim` after editing it. As a backstop the debug menu marks one from another revision,
and still loads it when the engine can read its state (it plays on under today's rules but
keeps the config in its state, and its log no longer replays from the seed); `python
scripts/warning_checks.py` reports ones made on another rules revision (kind
`checkpoints`).

**Adding one.** A row in `named` (id, name, `when`, `overrides`), then regenerate. A new
kind of moment is a field on `When` in `crates/hh-sim/src/checkpoints.rs`; a new kind of
override is a `Cheat`.

## Playing from one, and the comparison

Loading a checkpoint reloads the page to it, paused, under a new play log
([web/README.md](../web/README.md), *Play logs*). The log's header names the checkpoint
(`checkpoint`: id, name, the revision and config it was made on, its tick), carries the
log's own `rules_revision` and the career's actions so far (`prior_actions`), and reads the
human from the checkpoint's tick (`human_from_tick`). So at the same revision `hh-sim playlog
LOG` replays it from the seed, and `vs-human LOG --skilled` judges only what came after.

**Exporting a log** needs no step: the dev server and `vite preview` write
`<career>.jsonl` as the game plays, in `C:\Code\gdrive-sync\helium-hustle\playlogs\` on
Matt's machine. Options shows the career id. `python scripts/playlogs.py` tables the newest
logs (rules revision, checkpoint, each run's days and credits earned, quests completed, what
the last snapshot had paid into each project), so the log a prompt means is one read.

```
cargo run --release -p hh-sim -- checkpoints vs telescope_run LOG.jsonl
```

plays the skilled player (the generalist) on from the checkpoint file (the same state, so
the same seed and override; `--agent SPEC` for the expert on that checkpoint's stored
strategies, [strategies.md](strategies.md)) for as many days as the log has (`--days N`;
with no log, the skilled side alone)
and prints, every `--every` days (default 10), what each side has paid of each of the
project's costs (priced by the checkpoint's own config, the rules its sides play: 316) and the
credits each has earned since the checkpoint (`--project` for another project than the override's). Both sides are read
from play record snapshots (the `funding` field, about every 10 run days), the human's
straight from the log with no replay, so an old log still reads after a rules change. It
warns when the log names another checkpoint or the revisions differ: the skilled side always
plays today's rules from today's file. That side is deterministic for a given file and
build, so one read of it serves every log on that revision. `vs` prints totals only;
`--dump FILE` also writes the sim side's play as JSON lines, in order: its record lines
(snapshots, events), each action it applied (`kind: action`: purchases, research, program
edits) and its note whenever that changed (`kind: note`, written ahead of that look's actions). Which
run and day each checkpoint sits at: `index.json`.
