# CLAUDE.md

The standing contract for every executor in this repo. The game, the layout, build and test
commands and this machine's traps: the [README](README.md).

## What this repo is

- **Clients hold no rules.** The UI renders the engine's view and sends actions; it never
  computes a cost, a rate or an unlock.
- **`reference/` is the old Godot build:** read-only, for porting rules, never edited. Where it
  and `docs/rules/` disagree, `docs/rules/` wins.
- **Read `docs/rules/README.md`**, then only the `docs/rules/` files your task touches. Which page
  covers anything else: [docs/README.md](docs/README.md).
- **Never describe code as doing more than it does**, in docs or reports.
- **All player-facing text follows [docs/text-rules.md](docs/text-rules.md)** and lives in
  `content/`: a client's sentence is a `panels.json` row, never written in `web/src`.
- **Matt's standing rulings**, executor defaults included, are indexed by area:
  [the game](docs/rulings.md), [boredom, the Cortex and Earth Tech](docs/rulings-growth.md),
  [the battle](docs/rulings-battle.md), [programs](docs/rulings-programs.md), and
  [the engine, sim players, art and UI](docs/rulings-tools.md). A new or changed ruling updates
  its line there in the same commit.

## Engine rules

Locked by Matt: changing any of these is his decision. `crates/hh-core/clippy.toml` enforces
the clock, hash-map and platform-float bans; never `#[allow]` them.

- **`hh-core` holds every rule, with no I/O, no clock, no global RNG.** Time is a tick count
  passed in. Randomness comes from streams derived from the game seed, one for each thing drawn
  and never kept in the state, so no draw shifts another's or depends on what the player did before
  (docs/rulings/engine.md, *The world doesn't depend on play*).
- **No hash-order leaks.** `HashMap` and `HashSet` are banned in `hh-core`: use `BTreeMap`,
  `BTreeSet`, `Vec` or an index order.
- **All state is serde-serializable:** a saved game reloads to the same future.
- **Exact replay, native = wasm.** The same config, seed and action list give bit-identical state
  in both.
- **Fixed-point state.** Every quantity in game state is `Fx(i64)` at 10^-6, counts excepted
  (integers). Products and quotients go through `Fx`'s methods (`i128` intermediates, **one
  rounding rule**); no ad-hoc `as` casts or rounding at call sites.
- **Floats only for computing factors** (a cost-scaling multiplier, a curve), converted to `Fx`
  at once, and **only through `libm`** (wrapped in `crate::math`): platform float functions
  break native = wasm.
- **`RULES_REVISION` and a pinned golden game.** Any change to how games play out bumps
  `RULES_REVISION` (read it from `crates/hh-core/src/lib.rs`, not from the prompt) and updates
  the golden constants, by the steps in [docs/rules-changes.md](docs/rules-changes.md). Give the
  new revision in the rules-history row and the report. A moved fingerprint means play, or what
  the state holds, changed; a rename or refactor leaves it put.
- **An item that only changes numbers** (values in `content/` or `configs/` rows) follows the
  short steps, skips and report in docs/rules-changes.md, *Numbers only*, which outrank the
  longer rules here.
- **Every tunable number lives in a config** (`configs/`) **or a `content/` row**, with **no
  defaults in code**: a missing key is a load error, never a silent fallback. A test may build
  its own config. Sim agents' numbers are player strategy, not rules, and exempt
  (docs/rulings/sim.md).
- **Mechanics are modules, alternatives are variants, content is data.** A new system (shipments,
  boredom, research) is a module; another way of doing one is a variant chosen in the config;
  buildings, commands, research, events and the like are rows in `content/`, not code.
- **One home per rule:** its number in one config or content row, its effect in one place in
  `hh-core`.
- **No compatibility code (Matt):** a rename, removal or change of meaning adds no alias, old-name
  reading, version branch or conversion. Edit the repo's own uses once; a player's old line shows
  as invalid and is retyped. Only a trivial fallback that keeps the most recent saves loading is
  allowed; if a prompt asks for more, question it in the report (docs/rulings/engine.md, *Saves*).
- **No hidden mechanics (Matt):** anything that changes a number the player gets is shown where
  that number is shown. If a balance goal seems to need a hidden factor, ask (docs/rulings.md).

## Docs rules

- **Docs state the current game.** Edit the text in place: no per-item history sections, no
  archive files. History is git and the item's write-up under `experiments/results/<item>/`. Exempt, as
  ledgers looked up by number: the older parts of the rules history (`docs/rules-history-*.md`), the
  seeds (`docs/seeds-*.md`) and the QA findings (`docs/qa-findings-older.md`).
- **Each doc stays under 14,336 B** (`wc -c` it before adding): README, CLAUDE.md, every
  `web/*.md` and every page under `docs/`. If it is full,
  first cut what the code or a generated table already says, or split a whole topic into a
  sibling page, each linking the other. Then fix every link and `file.md, *Section*` reference to
  the moved text, or leave the old heading as a one-line stub that links on.
- **Every rules change**, in the same commit, updates the `docs/rules/` files it touches, adds
  its row to `docs/rules-history.md` (revision, what changed, why), and updates any pacing
  relation it moves:
  - `docs/scaffold.md`: a clock, boredom or pacing rule (run, gap, timeline, boredom growth, cap
    or relief);
  - `docs/scaffold-battle.md`: a scout, fleet or arrival rule;
  - `docs/scaffold-cortex.md`: the Cortex's point price, Insight or carry.
- **Facts learned while working go in the page for their area**, never only in a report: build,
  test and this machine in `README.md`; a read's cost and recipe in `docs/experiments-costs.md`.

## Working rules

Commands, their times, a fresh worktree's first steps and the test lanes: README, *Build and
test*.

### Building, testing and committing

- **Commit to the branch you are on.** Leave nothing uncommitted. Never commit to or push `main`.
- **Rust builds run at `-j 6` under `nice`**, `-j 3` only while another item runs alongside, and
  through the aliases (`cargo test-fast`, `test-all`, `build-fast`), never a bare `cargo test` or
  `build`, which rebuilds our crates whole (docs/build-machine.md).
- **Testing is light by default** (docs/rulings/engine.md, *Testing*):
  - After every change: the fast lane, `cargo test-fast`, and the checks for what you touched
    (`npm test` in `web/`).
  - Before a commit that touches Rust, `content/` or `configs/`: also the full run,
    `cargo test-all`. Commit the debug checkpoints it rebuilds in `web/public/checkpoints/`
    (docs/checkpoints.md). For a rules change, `python scripts/rules_change.py` runs this and the
    steps before it in order (docs/rules-changes.md).
  - No full run for a commit of Markdown or `web/` alone.
  - Nor for one that edits only story, help or UI text in `content/` (fingerprint and
    `RULES_REVISION` unmoved): run `python scripts/set_golden.py` (at most the golden content
    hash moves) and `python scripts/prose.py export`, commit what they write, then the fast lane.
  - An edit to talents, Earth Tech, achievements or ideology (rows, text or params) also runs
    `python scripts/design_tables.py`. Never edit the [docs/tables/](docs/tables/README.md) it
    writes by hand, or copy a list from them into another doc.
  - Time a new test before it joins the fast lane; one over ~2 s moves to the slow lane, never
    deleted (docs/build-machine.md, *How the test lanes run*).
  - Leave `cargo clippy --workspace --all-targets` and `cargo fmt --all -- --check` clean.
- **Background any step over ~30 seconds** (builds, tests, sims, servers) and wait on the real
  process (the `cargo`, `node` or test binary), never on a launcher that returns before the work
  is done. The pid alone can outlast a test lane by minutes; what to watch beside it: README,
  *Test lanes*.
- **One cargo at a time in a target dir**, and no edit to a Rust file while one compiles: the
  build cache builds from this worktree. A parallel helper gets its own target dir (README,
  *A second target dir*).
- **Browser checks, sweeps and e2e run against `vite preview`** (a static build), never the dev
  server, which reloads the page when engine sources change.
- **Deploy to GitHub Pages only when Matt asks:** `npm run deploy` in `web/` (web/README.md).
- **Before removing or moving a name in `web/src` or a field of the engine's view**, grep
  `experiments/results/` for it: write-up scripts there use them (`python scripts/gone.py` lists the
  test ids, exports and `panels.json` rows the branch removed and who still names them; grep a view
  field yourself).
- **Before the diff review, and so the report**, `git grep` what the change may have left stale,
  which a diff doesn't show:
  - each renamed name, changed number and changed UI string (also in `web/src/ui`, `docs/ui`,
    `docs/rulings`); a name of two words also where a line wraps inside it, which `git grep`
    misses (Grep with `multiline`, `Buy\s+Power`);
  - for a removed or moved mechanic, its id and its prose names ("Stress Tolerance", "Earth
    Tech's growth cut"), by the word's stem ("fad" finds fade, faded and fading), across `docs/`,
    `content/` text, `crates/` comments and param descriptions, and the comments in
    `configs/sim/` (its program files restate rules).

  Also reread the `docs/rules/` file a changed mechanic touches.

### Reads

- **Heavy reads only on request** (a bug hunt, or the prompt asks): a full `npm run qa`, e2e,
  balance reads (`hh-sim balance` beyond the warning check's, ladders, before/after reads) and
  other sweeps. One exception: a rules change that touches how programs run or light, or what
  Act 1's first run is played by, does run e2e (docs/rules-changes.md).
- **A before/after read** builds its other side (main, another commit, or new rules with old
  agents) with `python scripts/baseline.py` (docs/experiments-baseline.md).
- **A write-up that gives a cause for a difference** names the arm that changed only that.
- **Rebuild `hh-sim` before a read after editing `content/`, `scenarios/`,
  `configs/battle.json` or `configs/sim/`:** all or part of each is compiled in (which files:
  README, *Build and test*).
- **Farm a read of many careers** (a `handsfree` batch, `timelines` on several seeds) through
  conductor's `farm-seeds --at HEAD`, never as local batches. Commit its candidate files first,
  and farm a batch of reads after one commit ([docs/farming.md](docs/farming.md)).
- **A read that must not be tuned on** takes fresh seeds (`python scripts/seeds.py next N
  --take`) and records them in the ledger, [docs/seeds.md](docs/seeds.md).
- **A helper is bound by the prompt's read limits:** its brief quotes the line, with a seed
  range. Point it at the `docs/rules/` page once the rule is written there.
- **A strategy change to a sim player**, made in the same item as a rule, gets its own
  before/after in the report: the rule with the old player, then with the new. An item lands as
  one commit, so git can't show what the rule alone cost.

### Files and wording

- **Write files with Write/Edit, not a shell heredoc or `sed`.** Scripts that write files:
  README, *This machine*.
- **Read by grep and line range**, not whole pages or several files in one `cat`: a shell result
  past ~30 KB comes back as a 2 KB preview and has to be read again. Leave a later part's files
  until that part starts.
- **Name a chain quest by its title** (Feed the Shipyards), never its number, in docs and comments: the
  engine numbers the chain, so an inserted quest moves them (docs/arc.md).
- **LF line endings.** `.gitattributes` sets `* text=auto eol=lf`; don't override it.
- **Times are local, 12-hour clock** (2:45pm), in reports, docs and progress lines.
- **American English everywhere:** content, docs, UI, comments and names.
- **Scratch and run output go in `out/<item>/`** (git-ignored), never `%TEMP%`. So do your own
  screenshots, taken only when needed. **Git holds no screenshot or result image**: a test fails on
  one outside the shipped art and `docs/art/` (docs/rulings/ui.md, *Screenshots stay out of git*).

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

Warnings are surfaced and never gate: a balance warning is reported, not chased.

- Before its report, every item runs `python scripts/warning_checks.py` and lists each line it
  prints in the header's `warnings:` line, led by its kind. The kinds and flags: the script's
  docstring.
- One **docs** check is by hand: a rules change that bumped nothing.
- An `effects:` line is fixed or excepted in the item that adds it
  ([docs/effect-audit.md](docs/effect-audit.md)).
