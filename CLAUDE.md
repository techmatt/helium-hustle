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
  [docs/rulings.md](docs/rulings.md), [docs/rulings-growth.md](docs/rulings-growth.md) (boredom, the
  Cortex, Earth Tech), [docs/rulings-battle.md](docs/rulings-battle.md),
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
  in both.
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
  short steps, skips and report in docs/rules-changes.md, *Numbers only*, which outrank the
  longer rules here.
- **Every tunable number lives in a config** under `configs/`, with **no defaults in code**: a
  missing key is a load error, never a silent fallback. A test may build its own config. Sim
  agents' numbers are player strategy, not rules, and exempt (docs/rulings/sim.md).
- **Mechanics are modules, alternatives are variants, content is data.** A new system (shipments,
  boredom, research) is a module; another way of doing one is a variant chosen in the config;
  buildings, commands, research, events and the like are rows in `content/`, not code.
- **No compatibility code (Matt):** a rename, removal or change of meaning adds no alias, old-name
  reading, version branch or conversion. Edit the repo's own uses once; a player's old line shows
  as invalid and is retyped. Only a trivial fallback that keeps the most recent saves loading is
  allowed; if a prompt asks for more, question it in the report (docs/rulings/engine.md, *Saves*).
- **No hidden mechanics (Matt):** anything that changes a number the player gets is shown where
  that number is shown. If a balance goal seems to need a hidden factor, ask (docs/rulings.md).
- **One home per rule:** its number in a config or content row, its effect in one place in
  `hh-core`.

## Docs rules

- **Docs state the current game.** Edit the text in place: no per-item history sections
  ("NNN's changes"), no archive files. History is git and the item's write-up under
  `experiments/results/<item>/`.
- **Each doc stays under 14,336 B** (15 KB less a 1 KB margin): README, CLAUDE.md, every
  `web/*.md` and every page under `docs/`. `wc -c` a page before adding to it. Trim a full page
  first (cut what the code or a generated table already says), or split a whole topic into a
  sibling page, each linking the other. Then fix every link and `file.md, *Section*` reference to
  the moved text, or leave the old heading as a one-line stub that links on.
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

### Building, testing and committing

- **Commit to the branch you are on.** Leave nothing uncommitted. Never commit to or push `main`.
- **Rust builds run at `-j 6` under `nice`**, `-j 3` only while another item runs alongside, and
  through the aliases (`cargo test-fast`, `test-all`, `build-fast`): a bare `cargo test` or
  `build` rebuilds our crates whole (docs/build-machine.md).
- **Testing is light by default** (docs/rulings/engine.md, *Testing*):
  - After every change: the fast lane, `cargo test-fast` (~7 s; the default `cargo test`'s tests),
    and the checks for what you touched (`npm test` in `web/`, ~3 s).
  - Before a commit that touches Rust, `content/` or `configs/`: also the full run,
    `cargo test-all` (~22-35 s). Commit the debug checkpoints it rebuilds in `web/public/checkpoints/`
    (docs/checkpoints.md).
  - No full run for a commit of Markdown or `web/` alone.
  - Nor for one that edits only story, help or UI text in `content/` (fingerprint and
    `RULES_REVISION` unmoved): run `python scripts/set_golden.py` (at most the golden content
    hash moves), `python scripts/prose.py export` (rewrites `content/prose.md` and
    `prose_act1.md`; commit them), then the fast lane.
  - An edit to talents, Earth Tech, achievements or ideology (rows, text or params) also runs
    `python scripts/design_tables.py`; never edit its [docs/tables/](docs/tables/README.md) by hand
    or copy a list from them into another doc.
  - Time a new test before it joins the fast lane; one over ~2 s moves to the slow lane, never
    deleted.
  - Leave `cargo clippy --workspace --all-targets` and `cargo fmt --all -- --check` clean.
- **Background any step over ~30 seconds** (builds, tests, sims, servers) and wait on the real
  process (the `cargo`, `node` or test binary), never on a launcher that returns before the work
  is done (README, *Test lanes*).
- **One cargo at a time in a target dir**, and no edit to a Rust file while one compiles: the
  build cache builds from this worktree. A parallel helper gets its own target dir (README,
  *A second target dir*).
- **Browser checks, sweeps and e2e run against `vite preview`** (a static build), never the dev
  server, which reloads the page when engine sources change.
- **Deploy to GitHub Pages only when Matt asks:** `npm run deploy` in `web/` (web/README.md).
- **Before removing or moving a name in `web/src` or a field of the engine's view**, grep
  `experiments/results/` for it: write-up scripts there use them.
- **Before the diff review, and so the report**, `git grep` what the change may have left stale,
  which a diff doesn't show:
  - each renamed name, changed number and changed UI string (also in `web/src/ui`, `docs/ui`,
    `docs/rulings`);
  - for a removed or moved mechanic, its prose names ("Stress Tolerance", "Earth Tech's growth
    cut") as well as its id, by the word's stem ("fad" finds fade, faded and fading), across
    `docs/`, `content/` text, `crates/` comments and param descriptions, and the comments in
    `configs/sim/` (its program files restate rules).

  Also reread the `docs/rules/` file a changed mechanic touches.

### Reads

- **Heavy reads only on request** (a bug hunt, or the prompt asks): a full `npm run qa`, e2e,
  balance reads (`hh-sim balance` beyond the warning check's, ladders, before/after reads) and
  other sweeps. The exception is e2e, which a rules change does run when it touches how programs
  run or light, or what Act 1's first run is played by (docs/rules-changes.md).
- **A before/after read** builds its other side (main, another commit, or new rules with old
  agents) with `python scripts/baseline.py` (docs/experiments-baseline.md).
- **Rebuild `hh-sim` before a read after editing `content/`, `scenarios/`,
  `configs/battle.json` or `configs/sim/`:** they are compiled in, all or part (README, *Layout*
  and *Build and test*).
- **Farm a read of many careers** (a `handsfree` batch, `timelines` on several seeds) through
  conductor's `farm-seeds --at HEAD`, never as local batches. Commit its candidate files first,
  and farm a batch of reads after one commit ([docs/farming.md](docs/farming.md)).
- **A read that must not be tuned on** takes fresh seeds (`python scripts/seeds.py next N
  --take`) and records them in the ledger, [docs/seeds.md](docs/seeds.md).
- **A helper is bound by the prompt's read limits:** its brief quotes the line, with a seed
  range. Point it at the `docs/rules/` page once the rule is written there.
- **A strategy change to a sim player**, made in the same item as a rule, gets its own
  before/after in the report, apart from the rule's: the rule with the old player, then with the
  new. An item lands as one commit, so git can't show what the rule alone cost.

### Files and wording

- **Write files with Write/Edit, not a shell heredoc or `sed`.** Scripts that write files:
  README, *This machine*.
- **Read by grep and line range**, not whole pages or several files in one `cat`: a shell result past
  ~30 KB comes back as a 2 KB preview and is read again (522, 526, 527, 529). Leave a later part's
  files until that part starts.
- **LF line endings.** `.gitattributes` sets `* text=auto eol=lf`; don't override it.
- **Times are local, 12-hour clock** (2:45pm), in reports, docs and progress lines.
- **American English everywhere:** content, docs, UI, comments and names.
- **Scratch and run output go in `out/<item>/`** (git-ignored), never `%TEMP%`. So do your own
  screenshots, taken only when needed; commit only those a write-up needs, to the item's
  results folder (docs/rulings/ui.md).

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
