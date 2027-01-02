# Debug checkpoints

Saved games the Menu loads (Saves' *New game from…*, Settings' *Set current quest*) instead of playing to them in the page (Matt,
2026-12-01; 193; the ruling: [rulings/sim-debug.md](rulings/sim-debug.md), *Set current quest*). A debug
tool: no rule or content reads one.

## What they are

One career of the generalist (Matt, 2026-12-03; 221) as the medium tier (`agents::medium`, committed to the
Nationalist; 625, `checkpoint_player`: no casual career beats wave 1 by timeline 4 since it grew), on one
fixed seed, played natively, with a save written:

- **as each Act 1 quest becomes current, and Act 2's first** (The Lunar Frontier, 234;
  no later quest's, 372; file `<quest id>.json`): Cheats' *Set current quest* loads it,
  and qa's Act 2 phase starts from The Lunar Frontier's. A quest with no checkpoint (the later ones) is
  still played live in the page (`gameAtQuest`, `web/src/autoplay.ts`).
- **for each named checkpoint** in `configs/sim/checkpoints.json`: a moment in that same
  career (`when`: the first moment of run `run` or a later one, or with `finishes` the first
  moment that project is open in the run that completes it, whichever run that is, or `after_win`) and its
  **overrides**, a list of cheat actions (`Action::Cheat`'s JSON) applied to the save. The Menu
  lists it under Saves' *New game from…* (Cheats on); a row with `"dev": true` is listed only behind the
  developer switch (`?dev` in the page's URL, `web/src/dev.ts`). Matt's three (372, 664) and a developer's:
  - `act2_start` ("Act 2 start", `when: {run: 2}`): right after the Telescope retires Act 1,
    at timeline 1's start. The Lunar Frontier's quest checkpoint is the same moment and takes the same
    overrides (its `as_quest`, 563). It owns the five researches kept for good that open the
    program language and the fast speeds ([rules/research.md](rules/research.md)), as `mid_act2` does; an
    Act 1 quest's save owns only what the player bought.
  - `mid_act2` ("Mid-Act 2 (Timeline 4)", `when: {timeline: 4, quest, open}`; 501): the first
    moment of timeline 4, the career played on through three timelines by the same player; due
    only if no timeline was won before it (the mothership never destroyed), the main quest then
    is `quest` (Silence the Resonator, so wave 1 was beaten) and no quest of `open` (2.b, 2.e,
    2.f, 2.g) is done: a seed where any fails doesn't fit. It owns the same five researches;
    side quests 2.a, 2.c, 2.d and 2.h the career didn't finish are granted (`side_quest`).
    The career then runs on to its first win over the mothership.
  - `act3_start` ("Act 3 start", `when: {after_win: true}`; 664): the first day after the career first destroys the
    mothership, so Chorus Tech's first ([rules/chorus.md](rules/chorus.md)); it owns the same five researches. Only about a
    third of these careers win by timeline 6, where `max_ticks` ends them, so a seed fits less often than it did and
    the career is longer: `make` takes ~60 s. This file and `mid_act2`'s are the big ones, several MB each.
  - `telescope_run` ("Telescope run", dev only; Matt's P1 ruling,
    [rulings/sim-players.md](rulings/sim-players.md); kept for `strategy read telescope_run`):
    the first moment the Telescope is open in the run that finishes it (run 1), with its four
    costs overridden.

An override changes that one game only: it is a cheat in the game's own state and action
list (`project_costs` sets `GameState::cost_overrides`, docs/rules/cheats.md), so
content and config are untouched and the game still replays from its seed.

A checkpoint is the career's whole state, so a new career-level field (376's
`Career.unlocked`, the Programs editor's lists) is filled in for New game from… by the rebuild
alone: the player's own career sets it, no per-act list.

Files live in `web/public/checkpoints/` (served as `checkpoints/`; `index.json` lists them).
**What each start holds** (512): the index's `holds` lists the game's finished `quests` and
`side_quests` (an override's granted ones too), its `achievements`, and `waves_beaten` by timeline.
Each carries the rules revision and config hash it was made on, the seed, its tick, run and
day, the player's spec and code (`player_code`), the overrides, the career's actions to that moment and the state.

## Regenerating

```
target/debug/hh-sim.exe checkpoints make
```

The test lanes' build (`cargo test-fast` or `test-all` makes it); a release or `build-fast`
one takes minutes to build first (5 in 488). About a minute on it (the career to its first win); it rewrites every file and the index, and checks each file's actions replay
to its state. It reports the career's first rank 5 (run and day). It names any file an earlier career left
that the index no longer lists (delete it).

**The seed moves on by itself** (512). A career fits when its arc completes (the main quest moves past Act
1), every named checkpoint comes due, and the expert played on from its Deep Space Telescope file does an Act 2 quest
(`live::expert_past_act_1`, which the slow test `the_live_players_play_past_act_1` asks too). When the spec's
seed no longer does, `make`, and so the full lane's rebuild, tries up to the next 100 seeds (521), sets the first that fits in
`configs/sim/checkpoints.json` and says so in one line; commit that file too. Most seeds fit (625: 20 of 24), so that search
rarely misses.
Only if none does it fails, the old seed's files written; where that leaves a named checkpoint missing, the test lanes'
other tests that need one fail with the same message in that run, searching no more. `make --seed N` or `--dir D` never searches.
By hand, `checkpoints make --find FIRST..LAST`
plays seeds in turn and names the first that fits; its line a seed says which timelines won which waves, the side
quests done and why a timeline checkpoint didn't fit (501). To choose among fits, `--find
FIRST..LAST --all --threads 6` plays every seed and prints the lines in order (511).

**Rebuilt automatically (Matt, 2026-12-03; 221).** One made on another rules revision,
config, player spec, player code, content or engine code is *stale* (`checkpoints::stale`), and so are all when the
spec's seed moves or a named row is missing from the index or its `dev` flipped (372; another
`when` alone is not noticed: regenerate by hand; other overrides are, 476). The content (457, `content_code`) is hashed
less its prose (`checkpoints::PROSE_KEYS`), so a text edit rebuilds nothing. The player code (273,
`player_code` in each file and the index) is a hash over the sources compiled in that decide
the generalist's play (`checkpoints::PLAYER_SOURCES`: the generalist and its tables, the
agents' seat and helpers, `agents/buy.rs`, the builder's research list, the planner's
`model.rs`, the look loop), less their comments and closing test modules (547), so a change to
that code under the same spec reads stale. The engine code (495, `rules_code`, in the index alone) is a hash over all of `hh-core`'s
sources but its tests, comment lines left out (`crates/hh-sim/build.rs`), so a second engine edit under a
revision already bumped reads stale (493's left the timeline 4 one a day off, unseen); where play didn't
move, the rebuild changes the index only. The full lane (`cargo test-all`, the
slow test `stale_checkpoints_are_rebuilt`, in its own binary `tests/checkpoints.rs` so it
starts with the lane, 383) rebuilds stale ones into the tree, to commit with
the change that moved them, under a file lock (`checkpoints::current`) that a test reading
them takes too, so one running beside the rebuild waits for it (229). `python
scripts/checkpoint_diff.py` says whether the rebuilt files hold the same games as HEAD's. `make` plays the
player built into the binary: rebuild `hh-sim` after editing it. As a backstop New game from… and Set current quest mark one from another revision,
and still load it when the engine can read its state (it plays on under today's rules but
keeps the config in its state, and its log no longer replays from the seed); `python
scripts/warning_checks.py` reports stale ones by the same test (`hh-sim checkpoints stale`; kind
`checkpoints`).

**Adding one.** A row in `named` (id, name, `when`, `overrides`, optional `dev`), then regenerate. A new
kind of moment is a field on `When` in `crates/hh-sim/src/checkpoints.rs`; a new kind of
override is a `Cheat`.

## Playing from one, and the comparison

**The startup program (Matt, Dec 23; 476).** Matt's three starts open with the player's startup
program in Program A ([programs-startup.md](rules/programs-startup.md)): one
`load_loadout` action, logged after the checkpoint's own. The files hold none.

Loading a checkpoint reloads the page to it, paused, under a new play log
([web/README.md](../web/README.md), *Play logs*). The log's header names the checkpoint
(`checkpoint`: id, name, the revision and config it was made on, its tick), carries the
log's own `rules_revision` and the career's actions so far (`prior_actions`), and reads the
human from the checkpoint's tick (`human_from_tick`). So at the same revision `hh-sim playlog
LOG` replays it from the seed, and `vs-human LOG --skilled` judges only what came after.

**Exporting a log** needs no step: the dev server and `vite preview` write
`<career>.jsonl` as the game plays, in `C:\Code\gdrive-sync\helium-hustle\playlogs\` on
Matt's machine. The Menu's Developer section shows the career id. `python scripts/playlogs.py` tables the newest
logs (rules revision, checkpoint, each run's days and credits earned, quests completed, what
the last snapshot had paid into each project), so the log a prompt means is one read; `--runs LOG` tables one
log's runs (days, credits, Insight, ranks) from its lines, where `hh-sim playlog` replays it.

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
