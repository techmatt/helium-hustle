# CLAUDE.md

The standing contract for every executor in this repo. The game, the layout, build and test
commands and this machine's traps: the [README](README.md).

## What this repo is

- **Clients hold no rules.** The UI renders the engine's view and sends actions; it never
  computes a cost, a rate or an unlock.
- **`reference/` is the old Godot build:** read-only, for porting rules, never edited. Where it
  and `docs/rules/` disagree, `docs/rules/` wins.
- **Read `docs/rules/README.md`**, then only the `docs/rules/` files your task touches.
- **Never describe code as doing more than it does**, in docs or reports.
- **All player-facing text follows [docs/text-rules.md](docs/text-rules.md)** and lives in
  `content/`: a client's sentence is a `panels.json` row, never written in `web/src`.
- **Matt's standing rulings**, executor defaults included, are indexed by area in
  [docs/rulings.md](docs/rulings.md), [docs/rulings-battle.md](docs/rulings-battle.md),
  [docs/rulings-programs.md](docs/rulings-programs.md) and
  [docs/rulings-tools.md](docs/rulings-tools.md). A new or changed ruling updates its line
  there in the same commit.

## Engine rules

Locked by Matt: changing any of these is his decision. `crates/hh-core/clippy.toml` enforces
the clock, hash-map and platform-float bans; never `#[allow]` them.

- **`hh-core` holds every rule, with no I/O, no clock, no global RNG.** Time is a tick count
  passed in. Randomness comes from streams derived from the game seed, one per purpose, so a new
  draw in one system never shifts another's.
- **No hash-order leaks.** Nothing that affects play iterates a `HashMap`/`HashSet`; use
  `BTreeMap`, `Vec` or an index order.
- **All state is serde-serializable:** a saved game reloads to the same future.
- **Exact replay, native = wasm.** The same config, seed and action list give bit-identical state
  natively and in wasm.
- **Fixed-point state.** Every quantity in game state is `Fx(i64)` at 10^-6 (1.0 = 1_000_000).
  Products and quotients go through `i128` intermediates and the **one rounding rule** defined
  in `Fx`; no ad-hoc `as` casts or rounding at call sites.
- **Floats only for computing factors** (a cost-scaling multiplier, a curve), converted to `Fx`
  at once, and **only through `libm`** (wrapped in `crate::math`): platform float functions
  break native = wasm.
- **`RULES_REVISION` and a pinned golden game.** Any change to how games play out bumps
  `RULES_REVISION` (read it from `crates/hh-core/src/lib.rs`, not from the prompt) and updates
  the golden constants ([docs/rules-changes.md](docs/rules-changes.md): the steps, and which
  change moves which constant). Give the new revision in the rules-history row and the report.
  A moved fingerprint means play, or what the state holds, changed; a rename or refactor
  leaves it put.
- **An item that only changes numbers** (values in `content/` or `configs/` rows) follows the
  short steps, skips and report in [docs/rules-changes.md](docs/rules-changes.md), *Numbers
  only*, which outrank the longer rules here.
- **Every tunable number lives in a config** under `configs/`, with **no defaults in code**: a
  missing key is a load error, never a silent fallback. A test may build its own config. Sim
  agents' numbers are player strategy, not rules, and exempt (docs/rulings/sim.md).
- **Mechanics are modules, alternatives are variants, content is data.** A new system (shipments,
  boredom, research) is a module; another way of doing one is a variant chosen in the config;
  buildings, commands, research, events and the like are rows in `content/`, not code.
- **No compatibility code (Matt):** a rename, removal or change of meaning adds no alias, old-name
  reading, version branch or conversion. Edit the repo's own uses once; a player's old line shows
  as invalid and is retyped. Only a trivial fallback that keeps the most recent saves loading is
  allowed; question a prompt that asks for more in the report (docs/rulings/engine.md, *Saves*).
- **No hidden mechanics (Matt):** anything that changes a number the player gets is shown where
  that number is shown; think a balance goal needs a hidden factor, ask ([docs/rulings.md](docs/rulings.md)).
- **One home per rule:** its number in a config or content row, its effect in one place in
  `hh-core`.
- **Before the diff review, and so the report**, `git grep` each renamed name, changed number and
  changed UI string (also in `web/src/ui`, `docs/ui`, `docs/rulings`), and reread the
  `docs/rules/` file a changed mechanic touches: a diff doesn't show the prose it left stale.
  For a removed or moved mechanic, also grep its prose names ("Stress Tolerance", "Earth Tech's
  growth cut"), not only its id, by the word's stem ("fad" finds fade, faded and fading), across
  `docs/`, `content/` text, `crates/` comments and param descriptions, and the comments in
  `configs/sim/` (its program files restate rules).

## Docs rules

- **Docs state the current game.** Edit the text in place: no per-item history sections
  ("NNN's changes"), no archive files. History is git and the item's write-up under
  `experiments/results/<item>/`.
- **Each doc stays under 14,336 B** (15 KB less a 1 KB margin): README, CLAUDE.md, every
  `web/*.md` and every page under `docs/`. `wc -c` a page before adding to it. A full page is
  trimmed first (cut what the code or a generated table already says), or a whole topic splits
  into a sibling page both link, never into an archive; then every link and
  `file.md, *Section*` reference to the moved text is fixed, or the old heading stays as a
  one-line stub that links on.
- **Every rules change** updates the `docs/rules/` files it touches and adds its row to
  `docs/rules-history.md` (revision, what changed, why) in the same commit.
- **Pacing relations change with their rule**, in the same commit: a clock, boredom or pacing
  rule (run, gap, timeline, boredom growth, cap or relief) in `docs/scaffold.md`; a scout, fleet
  or arrival rule in `docs/scaffold-battle.md`; the Cortex's point price, Insight or carry in
  `docs/scaffold-cortex.md`.
- **Facts learned while working go in the page for their area**, never only in a report: build,
  test and this machine in `README.md`; a read's cost and recipe in `docs/experiments-costs.md`.

## Working rules

Commands, their times, a fresh worktree's first steps and the test lanes: README, *Build and
test*.

- **Commit to the branch you are on.** Leave nothing uncommitted. Never commit to or push `main`.
- **Rust builds run at `-j 6` under `nice`**, `-j 3` only while another item runs alongside, and
  through the aliases (`cargo test-fast`, `test-all`, `build-fast`), which use the build cache; a
  bare `cargo test` or `build` rebuilds our crates whole (docs/build-machine.md).
- **Testing is light by default** (docs/rulings/engine.md, *Testing*):
  - After every change: the fast lane, `cargo test-fast`, and the checks for what you touched
    (`npm test` in `web/`).
  - Before a commit that touches Rust, `content/` or `configs/`: also the full run,
    `cargo test-all`. It rebuilds stale debug checkpoints into `web/public/checkpoints/` (a
    comment edit in the generalist's sources counts), and you commit them (docs/checkpoints.md).
  - No full run for a commit of Markdown or `web/` alone, nor for one that edits only story,
    help or UI text in `content/` (fingerprint and `RULES_REVISION` unmoved): that one runs
    `python scripts/set_golden.py` (it moves only the golden content hash),
    `python scripts/prose.py export` (the tracked `content/prose.md` and `prose_act1.md`), then
    the fast lane.
  - An edit to talents, Earth Tech, achievements or ideology (rows, text or params) also runs
    `python scripts/design_tables.py`, which rewrites the lists in [docs/tables/](docs/tables/README.md);
    never edit those by hand or copy a list into another doc.
  - A test over ~2 s moves to the slow lane, never deleted; time a new one before it joins the
    fast lane.
  - Leave `cargo clippy --workspace --all-targets` and `cargo fmt --all -- --check` clean.
- **Heavy reads only on request** (a bug hunt, or the prompt asks): a full `npm run qa`, e2e
  (but a rules change to how programs run or light does run it, docs/rules-changes.md),
  balance reads (`hh-sim balance` beyond the warning check's, ladders, before/after reads) and
  other sweeps. A before/after read builds its other side (main, another commit, or new rules
  with old agents) with `python scripts/baseline.py` (docs/experiments-baseline.md).
- **Farm a read of many careers** (a `handsfree` batch, `timelines` on several seeds) through
  conductor's `farm-seeds --at HEAD`, never as local batches: commit its candidate files
  (programs, plans, `--from` states) under `experiments/results/<item>/farm/` first, and farm a
  batch of reads after one commit ([docs/farming.md](docs/farming.md)).
- **A helper is bound by the prompt's read limits:** its brief quotes the line, with a seed
  range. Point it at the `docs/rules/` page once the rule is written there.
- **A strategy change to a sim player**, made in the same item as a rule, gets its own
  before/after in the report, read apart from the rule's (the rule with the old player, then
  with the new): an item lands as one commit, so git can't show what the rule alone cost.
- **Rebuild `hh-sim` before a read after editing `content/`, `scenarios/`,
  `configs/battle.json` or `configs/sim/`:** all or part of each is compiled in (README, *Build
  and test*).
- **Background any step over ~30 seconds** (builds, tests, sims, servers) and wait on the real
  process (the `cargo`, `node` or test binary), never on a launcher that returns before the work
  is done (recipe: README, *Test lanes*). A running `hh-sim.exe` blocks its own rebuild (README,
  *This machine*).
- **One cargo at a time in a target dir**, and no edit to a Rust file while one compiles: the build
  cache builds from this worktree. A parallel helper gets its own (README, *Build and
  test*, "A second target dir").
- **A read that must not be tuned on** takes fresh seeds (`python scripts/seeds.py next N
  --take`) and records them in the ledger, [docs/seeds.md](docs/seeds.md).
- **Deploy to GitHub Pages only when Matt asks:** `npm run deploy` in `web/` (web/README.md).
- **Browser checks, sweeps and e2e run against `vite preview`** (a static build), never the dev
  server: its watcher rebuilds the wasm and reloads the page when engine sources change.
- **Before removing or moving a name in `web/src` or a field of the engine's view, grep `experiments/results/` for it:** its
  write-up scripts read `web/src` as text.
- **Write files with Write/Edit, not a shell heredoc or `sed`.** Scripts that write files:
  README, *This machine*.
- **LF line endings.** `.gitattributes` sets `* text=auto eol=lf`; don't override it.
- **Times are local, 12-hour clock** (2:45pm), in reports, docs and progress lines.
- **American English everywhere:** content, docs, UI, comments and names.
- **Scratch and run output go in `out/`** (git-ignored), never `%TEMP%`.
- **Screenshots stay out of git** (docs/rulings/ui.md): take them only when needed, keep them in
  `C:\Code\gdrive-sync\helium-hustle\screenshots\<item>\`, and commit only those a write-up
  needs, to the item's results folder.

## Report

Write the report to the path conductor's preamble gives, starting with the header it specifies,
each value exactly as listed there: `status:` is the one word `done`, `partial` or `red`; the
commit and revision go in the body.

- Soft target about 60 lines: findings, decisions and surprises only, no process narration.
  Long tables go in the item's results folder, linked.
- Mention tests only for a red you couldn't fix.
- Answer every amendment and message by number.
- A rules item's report ends with a short new-player summary of its rule changes.
- End your final message with `Report written to <path>`.

## Warning checks

Warnings are surfaced and never gate: a balance warning is reported, not chased. Before its
report, every item runs `python scripts/warning_checks.py` and lists each line it prints in
the header's `warnings:` line, led by its kind (the kinds, flags and what is not checked yet:
the script's docstring). One **docs** check is by hand: a rules change that bumped nothing.
An `effects:` line is fixed or excepted in the item that adds it: [docs/effect-audit.md](docs/effect-audit.md).
