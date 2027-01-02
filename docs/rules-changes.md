# Rules changes

How to land a change to how games play out (the
engine rule is CLAUDE.md's *`RULES_REVISION` and a pinned golden game*).

## Numbers only

For an item that changes only values already in `content/` or `configs/` rows (a cost, a rate,
a param): no new mechanic, field, row, id or text. The steps, in place of the list below:

1. Edit the values. Bump `RULES_REVISION` in `crates/hh-core/src/lib.rs` and the revision line in
   `docs/rules/README.md`; add a one-line row to `docs/rules-history.md`.
2. `git grep` the old number beside the row's name in `docs/`, `content/`, `configs/sim/` and
   `web/src/ui`. A hand-written page that states it loses the number and links the table; a `content/` text
   that states it takes the new one, then `python scripts/prose.py export`.
3. `python scripts/rules_change.py` (in the background: the full tests are most of it): regenerates the golden
   constants, the cost, param and design tables and `prose.md`, formats the Rust, runs the static warning checks and
   clippy, makes the debug checkpoints if they are stale, then runs the full tests once, which write the sim
   players' games. It stops at the first failure and names it.
4. If only the players' pins are red, `python scripts/rules_change.py --pins` sets them and goes on from there.
   A red tiers' guard or "the career does not fit" isn't a broken rule either: do what its
   bullet below says.
5. `python scripts/warning_checks.py`, then commit, checkpoints included. (It flags a number typed
   into `crates/hh-core/src/modules/`: rounding for display belongs in `view/`.)

**Skipped:** opening the page, the diff review if conductor's instructions allow it, the
two-timeline comparison (but for a project's cost: 538's stalled the sim players with every test green) and any balance read,
rewording rulings, and write-ups.

**Report:** what changed, from what to what, and anything that went red or surprised you: a few
lines, no other section unless one is needed.

**Not light after all:** any other red test, if it shows the change broke something real. Say
so, and handle it as any rules change.

## Any rules change

**No hidden mechanics (Matt):** whatever changes a number the player gets is shown where that
number is shown, in the same item; a balance goal that seems to need a hidden factor is asked,
never added ([rulings.md](rulings.md)).

**One script runs the steps that are commands**, the quick ones before the full tests:
`python scripts/rules_change.py`, then `--pins` once you have said why each pinned game moved. The bump, the history
row and the docs stay yours; the bullets below say what each step is for.

The `golden_game` test (`crates/hh-core/src/tests/mod.rs`) pins the final
state of one fixed game (`driver.rs`'s scripted policy from the `golden_start` scenario).

- **An intended play change, in order:** bump `RULES_REVISION` (`crates/hh-core/src/lib.rs`,
  and the revision line in `docs/rules/README.md`) and add its `docs/rules-history.md` row;
  run `python scripts/set_golden.py` (the test lanes' hh-sim: seconds after `cargo test-fast`), which writes the
  golden constants into `crates/hh-core/src/tests/mod.rs` and `scripts/wasm-smoke.mjs` (never
  type them); then the sim players' pins (below). Before pinning, compare `hh-sim timelines
  --timelines 2` with main's (`scripts/baseline.py`): a rule can quietly stall the skilled
  player (267's first cap form took it from timeline 2 to 21 to open the Cortex). An Act 2
  economy change (launch pay, command credits, speculators) runs `cargo test-all -p hh-sim`
  with its first candidate, before tuning on it: the tier, autopilot, live and hands-off tests
  play Act 1's one long run and show tutorial fallout first (310 gated its levers to Act 2).
  A change to a launch pad's size, return or fuel, or to anything else the first run is played
  by, also runs `npm run e2e`: it plays that opening (501's 80-cargo pad stalled it). e2e needs
  a served build and no cargo beside it (web/TESTING.md).
  A change to how programs run reworks the generalist before any hands-free read: it plays
  every career up to the hand-over, so a set read behind a stalled generalist says nothing
  about the set (430). It also runs `npm run e2e` (~2.5-3.5 min; its program sections
  count a line's runs, and four were stale after 430) and greps the pages that state the
  rule in prose: `docs/ui/programs.md`, `docs/ui/programs-text-mode.md`, `docs/ui/programs-instructions.md`, `docs/rulings/programs-editor.md`,
  `docs/rulings/ui-cards.md` and the hovers in `web/src/ui/Commands.tsx` and
  `ProgramLines.tsx`. A change to what a reading reads runs `cargo test-fast -p hh-core` with the
  filters `logic`, `line_reasons` and `energy_reading`, one at a time, before the whole lane.
- **What moves which constant:** the content hash moves with any byte of a `content/*.json`
  file or `configs/battle.json` (the game plays their rows; `prose*.md` and `panels.json`, the
  panels' intros and help lines, are not hashed: a text edit there moves no constant), the
  config hash with any
  `configs/baseline.json` value; the fingerprint only with play the golden game reaches. So an
  edit that plays the same (a description) runs `set_golden.py` alone: no bump, no row. But
  a change to what the state holds (display-only fields included: `today.flows`, 392) moves
  the fingerprint of games that reach it, golden or not, so it bumps, with a row: a log's
  exact replay goes by revision. The
  exceptions are display tallies `GameState::fingerprint` strips, so they moved no fingerprint and bumped nothing:
  `Run::ideology_moves` (423, Matt), and `Run::boredom_recent` and `Run::boredom_line` (643, Matt), and an
  activity line's `tier`, `Run::demand_history` (644, default) and `Run::level_history` (650).
- **The design tables** ([tables/](tables/README.md)) are generated from the talents, Earth Tech,
  achievements, ideology and what they open (projects, research, buildings): after an edit to
  any, `python scripts/design_tables.py`. The `tables` warning names a page left behind.
- **Removing or renaming a content id** (a quest, say): `git grep` `scenarios/` too; a
  scenario naming a missing id panics at first use and fails every test (258); its art moves
  with it. Every building, project, research, nav and resource row needs its file under
  `web/src/assets/` (`projects/`, `research/<id>.svg`, `chips/` for resources...), checked in
  the fast lane (`crates/hh-core/src/tests/art.rs`).
- **The sim players' pinned games** live in `crates/hh-sim/tests/cli.rs`. Run `cargo test-all
  -p hh-sim` (failing pins write their games to `out/hh-sim-tests/`), then `python
  scripts/set_pins.py` copies them in, whatever the build plays, so first say why each game
  moved: one that shouldn't have is a bug (457; a change to what the state holds moves them all, and
  *Golden plays the same* in [experiments-baseline.md](experiments-baseline.md) shows play didn't).
  For a rule behind a new param, set the param to its off value and run the pin tests before `set_pins.py`
  (`cargo test-fast -p hh-sim --test cli pinned -- --include-ignored`, then the same with `the_handsoff_loadout`;
  ~10 s and a rebuild): every old pin green means the rule alone moved them (627). Then set it back.
  A change that also adds a display-only state field leaves pins red there: for that trial alone, take the field out in `GameState::fingerprint` too (667).
  The trial leaves its own games in `out/hh-sim-tests/`: run `cargo test-all -p hh-sim` again before `set_pins.py`, or it copies those.
  A change to what a new run starts with (549: the program tabs kept) moves them with no player's code
  touched: `scripts/farm_diff.py`, then `scripts/farm_pair.py`, on a few paired seeds tells changed play from
  changed state. (`set_pins.py` prints each games file's time and warns on one older
  than the rest: the ladder's and hands-off files are written only by the slow lane). A removed or new state field
  also reddens the tests that load a checkpoint ("bad state JSON") in a bare `cargo test-all`, which rebuilds them for the next run; the script makes them first (634). A red hands-off loadout test needs a new loadout, not a
  patch (a search: `experiments/results/113_handsoff_loadout_research/`): `hh-sim trace --agents handsoff --at T` shows the wall; report it.
  The tiers' guard (`agents::tiers::no_tier_passes_the_one_above_it`, slow lane: one seed, three
  retirements, quests done then rank) is a check, not a pin: `set_pins.py` does not move it, and a small economy
  change can flip it (428's Depot stores did). Red, first tell noise from a stall: `HH_TIER_SEEDS=16
  cargo test-fast -p hh-sim the_guard_over -- --ignored --nocapture` (~1 min) gives the red seeds of 16,
  and with `HH_TIER_CONFIG=<absolute path>` a config's before side (0 red at revision 214). Many more reds than
  before: the new rule stalls a player; `hh-sim trace --player medium --seed 1 --retirements 3
  --max-ticks 8000` on both sides shows where, and where the prompt allows a retune, the stall is fixed for every
  seed, never tuned to one (501: a lone pad left on a good hardly made). Either way take the tiers' measure
  (`scripts/farm_pair.py`, [experiments-costs-careers.md](experiments-costs-careers.md), *A tier's fleet*) and report it.
- **The sim players need nothing regenerated** (Matt, 2026-12-03; 221): casual, medium and
  skilled are the generalist, plain heuristics with no stored strategy. The full lane
  rebuilds stale debug checkpoints into the tree (another revision, config, spec, player
  code, content or engine code: docs/checkpoints.md; commit them with the change). A
  `configs/baseline.json` change leaves them stale until then: the page's Set current quest
  says so in `#notice` and stays on a new game (a driver loads one with `checkpoint()` in
  `web/scripts/cdp.mjs`, which throws on that notice), so a browser check before the full
  lane runs `checkpoints make` first. The expert's stored strategies are re-searched only when Matt asks
  ([docs/strategies.md](strategies.md)).
- **The checkpoint career may stop fitting** when the sim players' play moves (393): the rebuild then
  sets the next seed that fits in `configs/sim/checkpoints.json` and says so in one line (512); commit it
  too. It fails only when none of the next 100 does (docs/checkpoints.md, *Regenerating*), after some minutes of search, which the script does before the full tests.
  A wave made stronger, or a dearer fleet, can do that (625): first try `hh-sim checkpoints make --find A..B --all --threads 6` on ~24 seeds (~1 min).
- **A param** added, removed or re-ranged: `target/debug/hh-sim.exe params --write` (after a
  `cargo test-fast`) regenerates the `docs/rules/` param tables, before `cargo test-all` (a test
  checks the tables).
- **A new `Unlock` or `Condition`:** the files it touches are in [extending.md](extending.md), under
  *A new module*.
- **Names outside `content/`:** content ids appear in `configs/sim/`, the sim agents, tests and
  `web/scripts/e2e.mjs`, and program text in write-ups that tests read: `git grep` before
  removing or renaming. A content change re-checks the scenarios tests assert on
  ([docs/scenarios.md](scenarios.md)).
- **The retirement gap, or when goals are checked:** the gap's home is [rules/career.md](rules/career.md), *The
  retirement gap*; each system's part in it is in ideology.md, earth_tech.md, scouts.md and atlas.md, its length as a
  relation in [scaffold.md](scaffold.md). Goals are checked at steps 12 and 13 of [the day](rules/day.md) and once
  more at a retirement by hand (career.md, *Goals at a retirement*).
- **A renamed or removed id, field or line form gets no alias, version branch or conversion**
  ([rulings/engine.md](rulings/engine.md#saves), *No compatibility code*): edit the repo's own uses
  once. A player's saved line that names it loads as red text, to retype. A state field removed
  makes every save holding it unreadable (`deny_unknown_fields`), so its key may be read and
  dropped, one line, while the most recent saves hold it (`deserialize_with` a function that reads
  `serde::de::IgnoredAny`).