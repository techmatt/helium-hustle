# 397 general cleanup

A whole-repo audit at 6162de77 (five read-only sweeps: hh-core; hh-sim and the small crates;
web; docs; scripts, configs and tests), the earlier items' audit notes (385, 386, 392, 393, 394,
396) checked against the code, and what was clear carried out. No rules change:
`RULES_REVISION` and the golden game did not move. This page is what the next cleanup needs:
what was handled, and what was left on purpose.

## Handled

**Engine (hh-core)**

- The pad verbs' run path is gone (393's note). `Verb::LoadPads` and `Verb::LaunchPads` stay
  only so lines saved before 393 read (`Op::unlegacy` turns them into command lines on every
  load path); `set_program` now refuses a line handed in as either verb, and the interpreter's
  branch, `pad_command`, the lock arm and `op_text`'s arm for them are removed. The three
  tests that built them use command lines. The page's `Verb` type and `VERB_LABELS` drop the
  two names.
- Four flow sources read raw in a breakdown (`achievements`, `atlas`, `scout_study`,
  `mass_driver`): they have labels now ("Achievements", "ATLAS", "Scout study", "Mass
  Driver"), and `every_bare_flow_source_has_a_label` holds the list (392's note).
- `program_text.rs` (1,745 lines) keeps the grammar; the instruction panel's list moved to
  `program_text/instructions.rs` (the public path `program_text::instructions` is unchanged).
  `content.rs` (1,788 lines) keeps 1,512: Earth Tech's types are `content/earth_tech.rs` and
  the achievements' `content/achievements.rs`, re-exported as `content/cortex.rs` is.
- Small: `pads_verb` is `pads_line`; ten functions used only in their own file are private;
  `act` lost an unused parameter and its `too_many_arguments` allow; stale comments
  (`attention::produce`, `RunStats::atlas_paid`), the serde aliases' "older saves" notes, a
  two-dot case in the panels test, `pay atlas` and `set speed` in the round-trip test.

**Simulator (hh-sim) and the small crates**

- `hh-sim farm handsfree --save DIR` is refused on a farm's file tree, as `timelines --save`
  already was (a worker's files are never handed back).
- `every_achievement_set_reads`: the 16 program sets under `configs/sim/achievements/` were
  parsed by no test.
- One `test_config()` for the unit tests (nine copies of the embedded-baseline loader);
  `timelines::career_sending` inlined; `ship_funding::class_open` (computed twice);
  `handsfree::Result1` is `Played`; `HandsFree.every` is the constant `HANDS_OFF_LOOK`.
- `handsfree.rs` (1,586 lines) keeps the player, the watch and the command (1,023); the set
  (`handsfree/set.rs`), the hand-over and hand actions (`handsfree/hand.rs`) and the report
  (`handsfree/report.rs`) moved out, the public names re-exported.
- Not touched, on purpose: the files in `checkpoints.rs` `PLAYER_SOURCES` (the generalist,
  `agents/mod.rs`, `career.rs`...). Any edit there, a comment too, makes the debug
  checkpoints stale and moves `hh-sim ab`'s batch keys, so kept reads stop matching.

**Web**

- `web/src/storageKeys.ts`: every localStorage key and `NOT_SETTINGS` in one file (they were
  declared in ten; three were repeated as raw strings in `NOT_SETTINGS`). No key string changed.
- A dead CSS rule (`.mech-cost .cost-line`); "greyed" is "grayed" (a function, comments, docs).

**Scripts**

- `scripts/warning_checks.py` checks what CLAUDE.md asked for by hand: a `RULES_REVISION`
  with no rules-history row, golden constants behind the revision, a golden fingerprint moved
  since main with no bump.
- `scripts/tab.py`: a usage check (an unknown mode ran `ck` silently) and blank lines skipped.
- `scripts/shipcal/`: `bars.py` and `to_starts.py` read farm records, as their docstrings now
  say, and a bare career too; docstring fixes in `bar238.py`, `calib.py`, `battlecfg.py` (and a
  no-op statement removed); `scripts/art/README.md` names `spacePlace.ts`.

**Docs**

- Four pages near the 14,336 B cap, split or folded:

  | Page | Before | After | Where it went |
  |---|---|---|---|
  | `docs/rules/programs.md` | 13,870 | 12,140 | `docs/rules/programs-library.md` (loadouts, unsaved edits, the editor's lists) |
  | `docs/qa-findings.md` | 13,774 | 9,644 | fixed rows 291-313 folded into the by-kind summary |
  | `docs/experiments.md` | 13,482 | 11,273 | `docs/experiments-baseline.md` (reads against another revision) |
  | `docs/rulings/programs.md` | 13,369 | 11,946 | `docs/rulings/programs-library.md` (four rulings, whole) |
  | `README.md` | 13,227 | 12,930 | test-lane mechanics to `docs/build-machine.md` |

- Lines the earlier notes asked for: a kept read's fit (experiments.md, *Kept outputs*); a
  queue of farms pins one sha (farming.md); `rank_force` needs `act2_rank=5` and the
  speed-up check's pointer (generalist.md); research rows opened by Earth Tech rows
  (research-rows.md); grep `docs/rulings/` before designing (rulings.md); a fresh worktree's
  web steps and the second `#[ignore]` form (README); `prose.py export` in the text-only
  content route (CLAUDE.md); `driver()` against `launch()` (cdp.mjs, web/TESTING.md); the
  view's first day and timeline day (web/README.md).
- Stale lines: `earth_tech::lever_sources` (extending.md), who sets a content variant
  (architecture.md), which commands have their own `help` and `cortex-read`/`odds`
  (simulator.md), Lean Fleet's quoted text (qa-deferred.md), and a dozen sentences of past
  state in current pages.

## Left on purpose

Each with the reason; the decisions among them are in the item's report under *Deferred*.

- **Splitting `agents/generalist.rs` (1,974 lines):** mechanical (`programs()` and
  `fund_project` to siblings of `generalist/view.rs`), but it is a player source (above). Do
  it with the next change to the player. `timelines::text` (192 lines of one function) too.
- **One shared library row** for `Library.tsx`, `TalentsLibrary.tsx` and `Saves.tsx` (~55
  lines three times): the three behave differently (Saves keeps its menu open when focus
  leaves, and asks before Delete); they need one behavior first, and a browser pass.
- **A farm queue script:** only two items wrote one (342, 385), and `hh-sim ab --farm`
  already pins a sha, names its batches and keys them; it cannot yet take a `handsfree` read
  or a `--battle-config` arm. Extending `ab` is the better tool; a design choice.
- **`deny_unknown_fields` on `agents/strategy.rs` `File`/`Found`:** the expert's file, off
  routine work; its fields carry `serde(default)` for older files.
- **Unused value exports in `web/src`** (~27): write-up scripts read `web/src` as text.
- **`scripts/shipcal/`'s repeated plumbing** (root finders, `EXE`, the cost loader): the
  pipeline is dormant and has no test.
- **`docs/rules-history.md` rows over its own ~400 B guide** (143, 144, 145, 150, 151):
  their items wrote them; trimming is rewriting history rows.
- Test-only callers left `pub` in hh-core (`drawn_ships`, `keel_etas_daily`,
  `Rules::is_legal`, `Entry::targeted`, `guarded_factor_keys`).

## Checked and clean

Every relative link and `#anchor` in the docs; every repo path, script flag, `npm run` name,
cargo alias and `hh-sim` subcommand the docs name; the rulings and rules indexes; `.gitignore`
against the tree; `web/src/engine.ts` against hh-core's `View` (all 100 interfaces, no field
without a Rust counterpart); unused modules, scripts and assets in `web/` (three quest
pictures aside); `TODO`/`FIXME` (none); `#[allow]`s (three left, all `too_many_arguments` on
functions that have them).
