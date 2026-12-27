# 517: general cleanup (rules 218, unmoved)

Nine readers audited the repo by area; every finding was then checked against the code before
anything was edited. 140 findings (154 raw, 14 raised by two readers), 122 fixed. No rules,
content or config number moved: the golden game's fingerprint and `RULES_REVISION` are main's, and the rebuilt
debug checkpoints hold the same games (`scripts/checkpoint_diff.py`).

## Plain bugs fixed

| Where | What went wrong | Now |
|---|---|---|
| `crates/xtask/src/main.rs` `build_fast` | `cargo build-fast --target-dir X` still went through the shared build cache, against its own header, and could overwrite the shared seed | Skips the cache with `--target-dir` or `--manifest-path`, as the test lanes do |
| `crates/hh-core/src/content/check.rs` | A flag needed by a quest trigger, a nav tile, a research row or an achievement row, and an id reused by a wave achievement, passed the load check | Checked |
| `hh-sim handsfree` | A career that ran out of ticks was scored and printed as an ordinary one | Says so, in the text and in `--json` (`short`) |
| `scripts/text_batches.py` | Exited 1: the hover sentences (`panels:now.*`) were in no batch | In one |
| `scripts/warning_checks.py` | A branch that only reworded an engine sentence never ran the text check | It runs |
| `scripts/prose.py export` | Rows for removed strings stayed in the two review ledgers for good (15 of them) | Dropped at each export |
| `scripts/unused_web.py`, `web/scripts/names.mjs` | Saw only the top level of `web/scripts/` | See its folders |

## Files split (moves only)

| Was | Now |
|---|---|
| `web/scripts/unit.mjs` (1,859 lines) | A runner over 12 topic files in `web/scripts/unit/`; the same 1,378 checks |
| `scripts/prose.py` (843) | `prose.py`, `text_strings.py` (the content scanner), `text_forms.py` (the export and import forms) |
| `crates/hh-core/src/modules/projects.rs` (974) | `projects.rs` and `projects/{funding,drain,rewards}.rs` |
| `crates/hh-sim/src/checkpoints.rs` (1,215), `timelines.rs` (1,252), `lab.rs` (872) | `checkpoints/vs.rs`, `timelines/report.rs`, `lab/trace.rs` taken out |
| `web/src/ui/ProgramLogic.tsx` (1,319), `Cortex.tsx` (850), `EarthTechView.tsx` (900) | `programWords.ts` (a line in words), `CortexSocket.tsx` and `EarthTechNode.tsx` (one node drawn) taken out |
| `docs/rulings/game.md` | `launches.md` |
| `docs/rulings/programs.md`, `programs-panels.md`, `cortex.md`, `sim-knobs.md` | `programs-running.md`, `programs-status.md`, `cortex-setups.md`, `sim-knobs-act2.md` |
| `docs/qa-findings.md`, `docs/seeds.md` | `qa-findings-older.md` (rows 1-351), `seeds-4595-5290.md` |

## What 515 left behind

Nothing in the rules: no param, modifier key or content field was left without a reader. Left were
12 docs lines and comments still tying a price, a tag or the Focus share to a rank (`scaffold.md`,
`commands.md`, `numbers.md`, `boredom.md`, `rulings/programs.md`, `rules/README.md` and others),
three ledger rows, a test search for a function that is gone, and a test naming the part 513
removed. All fixed but one line that is Matt's (the Theorems as the Rationalist's lever: the report).

## Added so the next item needn't work it out again

- `driver().editSave(fn)` and `setIdeology({ humanist: 510 })` in `web/scripts/cdp.mjs`: change the
  saved game in a browser check (rewritten by hand in 155, 237, 437, 448, 514 and 516).
- The score each ideology rank starts at, generated: [docs/tables/ideology.md](../../../docs/tables/ideology.md).
- Test helpers `ended` (a timeline record), `near`, `hold`, `var`, `red`, `everything_open`, listed at
  the head of `crates/hh-core/src/tests/mod.rs`; about 45 hand copies replaced. The Focus tests now
  take their Focus from a record instead of three grants.
- Doc lines: `configs/sim/` comments in CLAUDE.md's grep list; the literal check in
  `docs/rules-changes.md`; what a scenario's completed quests pay in `docs/scenarios.md`; the list of files
  a new program line touches, linked from `docs/rules/programs.md`; that the hands-free sets'
  strengths are an old read, in `docs/handsfree.md` and the achievement sets' README.

## Left as it is

Deferred calls are in the report. Found and left, being small or tied to another item: three
files that could each split again (`style.css`, `warning_checks.py`, the verb editors in
`ProgramLogic.tsx`), and the expert's hand-plan fields no committed plan sets
(`agents/plan.rs`).
