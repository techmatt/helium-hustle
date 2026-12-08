# CLAUDE.md

The standing contract for every executor working in this repo. What the game is, the layout,
build and test commands and this machine's traps: the [README](README.md).

## What this repo is

- **Clients hold no rules.** The UI renders the engine's view and sends actions; it never
  computes a cost, a rate or an unlock itself.
- **`reference/` is the Godot build, read-only, for porting rules.** Never edit it. It is not
  ground truth: where it and `docs/rules/` disagree, `docs/rules/` wins.
- **Read `docs/rules/README.md`**, then only the `docs/rules/` files your task touches.
- **Never describe code as doing more than it does**, in docs or reports.
- **Matt's standing rulings** (pillars, speed, saves, art, sim players, and executor defaults
  that stand until he overrides them) are indexed by area in [docs/rulings.md](docs/rulings.md).
  A new or changed ruling updates its line there in the same commit; that page says what to do
  when a part fills up.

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
  at once, and **only through `libm`** (wrapped in `crate::math`). Platform float
  transcendentals (`powf`, `exp`, `ln`, `sin`, ...) differ across platforms and break
  native = wasm; never `#[allow]` the lint that bans them.
- **`RULES_REVISION` and a pinned golden game.** Any change to how games play out bumps
  `RULES_REVISION` and updates the golden constants (the steps, and which change moves which
  constant: README, *Rules changes*). Bump from the constant in `crates/hh-core/src/lib.rs`,
  not from a revision number in the prompt; give the new revision in the rules-history row and
  the report. A moved fingerprint means play changed; a rename or refactor leaves it put.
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

## Docs rules

- **Docs state the current game.** An item updates the current text in place: no per-item
  history sections ("NNN's changes"), no archive files. History is git and the item's write-up
  under `experiments/results/<item>/`.
- **Each doc stays under 14,336 B** (15 KB less a 1 KB margin): README, CLAUDE.md, every
  `web/*.md` and every page under `docs/`. `wc -c` a page before adding to it. An item that
  fills a page trims it first, cutting what the code or a generated table already says, or
  splits a whole topic off into a sibling page both link (as `scaffold-battle.md`,
  `simulator-humans.md`; `rules-history.md` by its header's rule), never moving text to an
  archive. Then fix every link and `file.md, *Section*` reference to the moved text (or leave
  the heading behind as a one-line stub that links on, so the old references still land).
- **Every rules change** updates the `docs/rules/` files it touches and adds its row to
  `docs/rules-history.md` (revision, what changed, why) in the same commit.
- **A change to a clock or a boredom or pacing rule** (run, gap, timeline, boredom growth, cap
  or relief) updates the relations in `docs/scaffold.md` in the same commit; a scout, fleet or
  arrival rule, those in `docs/scaffold-battle.md`.
- **Facts learned while working go in the page for their area**, never only in a report: build,
  test and this machine in `README.md`; a read's cost and recipe in `docs/experiments-costs.md`.

## Working rules

- **Commit to the branch you are on.** Leave nothing uncommitted. Never commit to or push `main`.
- **Testing is light by default** (Matt, docs/rulings/engine.md). After every change, run the
  fast lane (`cargo test-fast`; `cargo test --workspace` runs the same tests, one binary after
  another) plus the checks for what you touched (in `web/`, `npm test`). Before a commit that
  touches Rust, `content/` or `configs/`, run the full run, `cargo test-all`; a commit of
  Markdown or `web/` alone skips it. A test over ~2 s goes to the slow lane, never deleted. Leave `cargo clippy --workspace
  --all-targets` clean. Commands, times and a fresh worktree's first steps: README, *Build and
  test*.
- **Heavy reads only on request** (a bug hunt, or the prompt asks), never as routine: a full
  `npm run qa`, e2e, balance reads (`hh-sim balance` beyond the warning check's, ladders,
  before/after reads) and other sweeps. A before/after read (against main, another commit, or new rules with old agents)
  builds its other side with `python scripts/baseline.py` (docs/experiments.md, *Reads against
  another revision*).
- **Background any step over ~30 seconds** (builds, tests, sims, servers) and wait on the real
  process (the `cargo`, `node` or test binary), never on a launcher that returns before the work
  is done. A fresh worktree's first build takes minutes: give it its time. A running
  `hh-sim.exe` blocks its own rebuild (README, *This machine*).
- **A read that must not be tuned on** takes fresh seeds (`python scripts/seeds.py next N
  --take`) and records them in the ledger, [docs/seeds.md](docs/seeds.md).
- **Browser checks, sweeps and e2e run against `vite preview`** (a static build), never the dev
  server: its watcher rebuilds the wasm and reloads the page when engine sources change.
- **One cargo at a time in a target dir.** A parallel helper gets its own absolute
  `CARGO_TARGET_DIR` under the root `out/` (README, *Build and test*).
- **Write-up scripts under `experiments/results/` may read `web/src` source as text.** When
  you remove or move a name from `web/src`, grep `experiments/results/` for it.
- **Write files with Write/Edit, not a shell heredoc or `sed`.** Scripts that write files:
  README, *This machine*.
- **LF line endings.** `.gitattributes` sets `* text=auto eol=lf`; don't override it.
- **Times are local, 12-hour clock** (2:45pm), in reports, docs and progress lines.
- **American English everywhere:** content, docs, UI, comments and names.
- **Scratch and run output go in `out/`** (git-ignored), never `%TEMP%`.
- **Screenshots** are for the executor's own checks (Matt looks at the game directly): take
  them only when needed and keep them in the item's results folder. Never copy them to the
  shared `C:\Code\gdrive-sync\helium-hustle\screenshots\` unless the prompt asks; then put
  them in one well-named subfolder for the item, not loose (docs/rulings/ui.md).

## Report

Write the report to the path conductor's preamble gives, starting with the header it specifies.
Each header value is exactly as the preamble lists it: `status:` is the one word `done`,
`partial` or `red`, nothing after it (271's `status: done; committed ...` was read as red and
stopped the queue for four hours); the commit and revision go in the body.

- Soft target about 60 lines: findings, decisions and surprises only, no process narration.
  Long tables go in the item's results folder, linked.
- Mention tests only for a red you couldn't fix.
- Answer every amendment and message by number.
- A rules item's report ends with a short new-player summary of its rule changes.
- End your final message with `Report written to <path>`.

## Warning checks

Warnings are surfaced and never gate: a balance warning is reported, not chased. Before its
report, every item runs `python scripts/warning_checks.py` and lists each line it prints in
the header's `warnings:` line, led by its kind (`no warnings` when none). The kinds, their
flags and what is not checked yet: the script's docstring.

One more, by hand, also kind **docs:** a rules change without its `docs/rules-history.md` row,
or a `RULES_REVISION` bump without the golden constants moved (or the reverse).
