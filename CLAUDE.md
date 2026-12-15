# CLAUDE.md

The standing contract for every executor in this repo. The game, the layout, build and test
commands and this machine's traps: the [README](README.md).

## What this repo is

- **Clients hold no rules.** The UI renders the engine's view and sends actions; it never
  computes a cost, a rate or an unlock itself.
- **`reference/` is the old Godot build: read-only, for porting rules, not ground truth.**
  Never edit it; where it and `docs/rules/` disagree, `docs/rules/` wins.
- **Read `docs/rules/README.md`**, then only the `docs/rules/` files your task touches.
- **Never describe code as doing more than it does**, in docs or reports.
- **Matt's standing rulings**, executor defaults included, are indexed by area in
  [docs/rulings.md](docs/rulings.md) and [docs/rulings-tools.md](docs/rulings-tools.md). A new
  or changed ruling updates its line there in the same commit.

## Engine rules

Locked by Matt: changing any of these is his decision, not an implementation detail.
`crates/hh-core/clippy.toml` enforces the clock, hash-map and platform-float bans.

- **`hh-core` holds every rule, with no I/O, no clock, no global RNG.** Time is a tick count
  passed in. Randomness comes from streams derived from the game seed, one per purpose, so a new
  draw in one system never shifts another's.
- **No hash-order leaks.** Nothing that affects play iterates a `HashMap`/`HashSet`; use
  `BTreeMap`, `Vec` or an index order.
- **State is serde-serializable**, all of it: a saved game reloads to the same future.
- **Exact replay, native = wasm.** The same config, seed and action list give bit-identical state
  natively and in wasm.
- **Fixed-point state.** Every quantity in game state is `Fx(i64)` at 10^-6 (1.0 = 1_000_000).
  Products and quotients go through `i128` intermediates and **one rounding rule**, defined once
  in `Fx`; no ad-hoc `as` casts or rounding at call sites.
- **Floats only for computing factors** (a cost-scaling multiplier, a curve), converted to `Fx`
  at once, and **only through `libm`** (wrapped in `crate::math`): platform float functions
  break native = wasm. Never `#[allow]` the lint that bans them.
- **`RULES_REVISION` and a pinned golden game.** Any change to how games play out bumps
  `RULES_REVISION` (from the constant in `crates/hh-core/src/lib.rs`, not a number in the
  prompt) and updates the golden constants: the steps, and which change moves which constant, are
  in [docs/rules-changes.md](docs/rules-changes.md). Give the new revision in the rules-history
  row and the report. A moved fingerprint means play changed; a rename or refactor leaves it put.
- **Every tunable number lives in a config** under `configs/`, with **no defaults in code**: a
  missing key is a load error, never a silent fallback. A test may build its own config. Sim
  agents' numbers are player strategy, not rules, and exempt (docs/rulings/sim.md).
- **Mechanics are modules, alternatives are variants, content is data.** A new system (shipments,
  boredom, research) is a module; another way of doing one is a variant chosen in the config;
  buildings, commands, research, events and the like are rows in `content/`, not code.
- **One home per rule:** its number in a config or content row, its effect in one place in
  `hh-core`.
- **Before the report**, `git grep` each renamed name and each changed number, and reread the
  `docs/rules/` file a changed mechanic touches: a diff doesn't show the prose it left stale.
  A removed or moved mechanic: grep its prose names too ("Stress Tolerance", "Earth Tech's
  growth cut", "the boredom research"), not only its id, across `docs/`, `content/` text and
  `crates/` comments and param descriptions.

## Docs rules

- **Docs state the current game.** Edit the current text in place: no per-item history
  sections ("NNN's changes"), no archive files. History is git and the item's write-up under
  `experiments/results/<item>/`.
- **Each doc stays under 14,336 B** (15 KB less a 1 KB margin): README, CLAUDE.md, every
  `web/*.md` and every page under `docs/`. `wc -c` a page before adding to it. Trim a full page
  first (cut what the code or a generated table already says), or split a whole topic into a
  sibling page both link, never into an archive. Then fix every link and `file.md, *Section*`
  reference to the moved text, or leave the heading as a one-line stub that links on.
- **Every rules change** updates the `docs/rules/` files it touches and adds its row to
  `docs/rules-history.md` (revision, what changed, why) in the same commit.
- **A change to a clock or a boredom or pacing rule** (run, gap, timeline, boredom growth, cap
  or relief) updates the relations in `docs/scaffold.md` in the same commit; a scout, fleet or
  arrival rule, those in `docs/scaffold-battle.md`; the Cortex's point price, Insight or carry,
  `docs/scaffold-cortex.md`.
- **Facts learned while working go in the page for their area**, never only in a report: build,
  test and this machine in `README.md`; a read's cost and recipe in `docs/experiments-costs.md`.

## Working rules

Commands, their times and a fresh worktree's first steps: README, *Build and test*. Rust
builds run at `-j 6` under `nice`, `-j 3` only while another item runs alongside.

- **Commit to the branch you are on.** Leave nothing uncommitted. Never commit to or push `main`.
- **Testing is light by default** (docs/rulings/engine.md, *Testing*). After every change, run
  the fast lane (`cargo test-fast`) and the checks for what you touched (`npm test` in `web/`).
  Before a commit that touches Rust, `content/` or `configs/`, also run the full run,
  `cargo test-all` (it rebuilds stale debug checkpoints into `web/public/checkpoints/`, even
  for a comment in the generalist's sources: commit them, docs/checkpoints.md). Two kinds of commit skip it: Markdown or `web/` alone; and an edit to only
  story, help or UI text in `content/` (fingerprint and `RULES_REVISION` unmoved), which runs
  `python scripts/set_golden.py` (it moves only the golden content hash) and then the fast lane.
  A test over ~2 s moves to the slow lane, never deleted. Leave
  `cargo clippy --workspace --all-targets` and `cargo fmt --all -- --check` clean.
- **Heavy reads only on request** (a bug hunt, or the prompt asks), never as routine: a full
  `npm run qa`, e2e, balance reads (`hh-sim balance` beyond the warning check's, ladders,
  before/after reads) and other sweeps. A before/after read (against main, another commit, or
  new rules with old agents) builds its other side with `python scripts/baseline.py`
  (docs/experiments.md, *Reads against another revision*).
- **Farm a read of many careers** (`handsfree` batches, `timelines` on several seeds, `--from`
  states) through `farm-seeds`, never as local batches. Put candidate files under
  `experiments/results/<item>/farm/` and commit; then `farm-seeds --at HEAD FIRST COUNT
  out/<item>/r.jsonl handsfree --timelines 8 …` (the last commit: plain `farm-seeds` plays the
  working tree, edits made mid-farm included; the read's own options, no seed or thread flags), and
  `hh-sim farm --table` prints the local run's table less its wall times. Each commit's first
  farm waits for its wasm bundle, so farm a batch of reads after one commit. A paired read's
  other side farms with `farm-seeds --at <commit>`. Recipe: [docs/farming.md](docs/farming.md).
- **Rebuild `hh-sim` before a read after editing `content/`, `scenarios/` or
  `configs/battle.json`:** `hh-core` embeds them (README, *Layout*).
- **Background any step over ~30 seconds** (builds, tests, sims, servers) and wait on the real
  process (the `cargo`, `node` or test binary), never on a launcher that returns before the work
  is done (recipe: README, *Build and test*, *Test lanes*). A running `hh-sim.exe` blocks its
  own rebuild (README, *This machine*).
- **One cargo at a time in a target dir.** A parallel helper gets its own absolute
  `CARGO_TARGET_DIR` (README, *Build and test*).
- **A read that must not be tuned on** takes fresh seeds (`python scripts/seeds.py next N
  --take`) and records them in the ledger, [docs/seeds.md](docs/seeds.md).
- **Browser checks, sweeps and e2e run against `vite preview`** (a static build), never the dev
  server: its watcher rebuilds the wasm and reloads the page when engine sources change.
- **Write-up scripts under `experiments/results/` read `web/src` as text:** before removing or
  moving a name in `web/src`, grep `experiments/results/` for it.
- **Write files with Write/Edit, not a shell heredoc or `sed`.** Scripts that write files:
  README, *This machine*.
- **LF line endings.** `.gitattributes` sets `* text=auto eol=lf`; don't override it.
- **Times are local, 12-hour clock** (2:45pm), in reports, docs and progress lines.
- **American English everywhere:** content, docs, UI, comments and names.
- **Scratch and run output go in `out/`** (git-ignored), never `%TEMP%`.
- **Screenshots stay out of git:** your own checks, taken only when needed, go in
  `C:\Code\gdrive-sync\helium-hustle\screenshots\<item>\`; only those a write-up needs are
  committed to the item's results folder (docs/rulings/ui.md).

## Report

Write the report to the path conductor's preamble gives, starting with the header it specifies,
each value exactly as the preamble lists it: `status:` is the one word `done`, `partial` or
`red`; the commit and revision go in the body.

- Soft target about 60 lines: findings, decisions and surprises only, no process narration.
  Long tables go in the item's results folder, linked.
- Mention tests only for a red you couldn't fix.
- Answer every amendment and message by number.
- A rules item's report ends with a short new-player summary of its rule changes.
- End your final message with `Report written to <path>`.

## Warning checks

Warnings are surfaced and never gate: a balance warning is reported, not chased. Before its
report, every item runs `python scripts/warning_checks.py` and lists each line it prints in
the header's `warnings:` line, led by its kind. The kinds, their flags and what is not checked
yet: the script's docstring.

One more, by hand, also kind **docs:** a rules change without its `docs/rules-history.md` row,
or a `RULES_REVISION` bump without the golden constants moved (or the reverse).
