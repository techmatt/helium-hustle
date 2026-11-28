# helium-hustle

**Helium Hustle**, a sci-fi browser idle game: you are an AI running helium-3 mining on the Moon,
balancing power, shipments and demand, with a longer arc of rival AIs and prestige resets. It is
being restarted from an earlier Godot build as a pure, deterministic **Rust simulation core** with
a **TypeScript UI** in the browser. A native simulator and a wasm build sit on top of the core,
and neither holds any rules.

- [CLAUDE.md](CLAUDE.md): the working contract for executors (engine rules, docs rules, reports).
- [reference/](reference/README.md): a read-only snapshot of the old Godot build, for the rules
  port. Not ground truth for the new game.

## Layout

How the engine fits together: [docs/architecture.md](docs/architecture.md). The rules as
implemented (the Godot build's Arc 1, ported): [docs/rules/](docs/rules/README.md).

| Path | What it is |
|---|---|
| `crates/hh-core` | The rules engine: every rule, fixed-point state, no I/O, no clock, no global RNG (CLAUDE.md, *Engine rules*). |
| `crates/hh-sim` | Native CLI ([docs/simulator.md](docs/simulator.md)): runs a seed, replays records; agents ([docs/agents.md](docs/agents.md)) play careers in game time against the targets ([docs/principles.md](docs/principles.md)): the ladder, experiments, compare, balance, a human's play log beside them (`vs-human`). |
| `crates/hh-wasm` | wasm-bindgen bindings for `web/`, JSON in and out (with `hh-sim`'s agents, for the debug autopilot). |
| `web/` | The browser UI ([web/README.md](web/README.md)). Renders the engine's view, sends actions, holds no rules. `web/src/engine.ts` mirrors hh-core's `View` by hand, and hh-sim reads view fields the page doesn't: grep both before dropping or renaming one. |
| `configs/` | Game configs: modules, variants and every tunable number. No defaults in code. |
| `configs/sim/` | The simulator's data: human time models, the milestones with their targets, the hands-off player's loadout. |
| `content/` | Game data (resources, buildings, commands, research, events, acts, projects, achievements, earth_tech, rivals, nav, messages), embedded in `hh-core`; `prose.md` is `scripts/prose.py`'s export. |
| `scenarios/` | Named starting states for the sim and the web debug menu, embedded in `hh-core`. |
| `experiments/` | Experiment specs (`ladder.json`, `ceiling.json` the oracle's, `balance.json` the judge's); `results/<item>/` holds an item's write-up and working papers when it left any (bug hunts record into `docs/qa-findings.md`). A read's `games.jsonl`: `hh-sim summarize`. |
| `scripts/` | `wasm-smoke.mjs` (native = wasm), `wasm-speed.mjs` (engine speed in wasm), `warning_checks.py` (CLAUDE.md, *Warning checks*), `set_golden.py` (re-pins the golden game), `set_pins.py` (re-pins the sim players' games, *Rules changes* below), `seeds.py` (fresh seeds from the ledger, [docs/simulator.md](docs/simulator.md) *Seeds*), `baseline.py` (a built copy of another revision for reads against it, [docs/experiments.md](docs/experiments.md)), `prose.py` (every player-facing string out to `content/prose.md` and back by id: `export`, `import FILE`, `check`; re-export after a text change; `--unstamped` imports unfingerprinted entries by id), `format_content.py` (content rows one per line; `--check`). |
| `docs/` | `rules/` (the rules as implemented) and `rules-history.md`; `rulings.md` and `rulings/` (Matt's standing rulings, by area); `architecture.md`; `principles.md` (targets and the judge); `extending.md` (what a new module or program piece touches); `simulator.md`, `experiments.md` (grid reads, measures, costs), `agents.md`, `author.md` and `oracle.md` (hh-sim); `qa-findings.md` (bug hunts). |
| `reference/` | The Godot snapshot ([reference/README.md](reference/README.md)). Never edited. |
| `art/` | Generated art and picker images (the only originals, ~500 MB): a link to the main checkout's `art/`, shared by every worktree and never committed. That `art/` is itself a junction into the project's Drive home, `C:\Code\gdrive-sync\helium-hustle\art\`, where Drive backs it up; reads and writes through either link land there. The scripts that draw it are committed with their item's write-up in `experiments/results/<item>/`. Painted art is drawn by Codex CLI's image tool on Matt's ChatGPT login (no API key), 37–97 s a draw, 3–4 at once: recipe in [018's write-up](experiments/results/018_building_art_round/README.md), against a fixed guide image (`codex exec -i`) in [019's](experiments/results/019_painterly_iso_round/README.md), cut to WebP for a card in [020's](experiments/results/020_building_card_art/README.md). **What ships** is in `web/src/assets/` (which loader reads what, and which write-up made it: [web/README.md](web/README.md), *Theme*); chip glyphs are SVG from [026's `glyphs.mjs`](experiments/results/026_icon_art_r1/), which reads `icons.tsx`'s color maps as text and holds the nav colors. Finished pickers (`art/pickers/`), superseded rounds (`art/buildings/r1/`) and rejected redraws (`*.try<n>.png`) move to the Drive archive, `C:\Code\gdrive-sync\helium-hustle\archive\` at the same relative path; a new picker writes `art/pickers/` afresh. |
| `out/` | Scratch and run output, git-ignored. |

**One wasm build**, `web/src/wasm/` (git-ignored), by `node web/scripts/build-wasm.mjs`
(needs only node and wasm-pack, not `web/node_modules`), which skips the build when a hash of
its inputs is unchanged ([web/README.md](web/README.md)). The page, `scripts/wasm-smoke.mjs`
(the parity check) and `scripts/wasm-speed.mjs` all load it; `warning_checks.py` runs the build
script first.

## Toolchain

Versions this was built with (2026-11-14): Rust 1.100.0 (stable), wasm-pack 0.15.0,
Node 24.19.0, npm 11.17.0.

- Rust stable, target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`).
  Nothing pins a version (no `rust-toolchain` file, no `rustup override`); this machine keeps
  only `stable`.
- wasm-pack (`cargo install wasm-pack --locked`).
- Node (LTS) for `web/`.

## Build and test

Times are on this machine, otherwise idle.

```sh
cargo build --workspace                      # ~30 s cold on 3 jobs; target/debug ~680 MB, safe to delete
cargo test --workspace                       # the fast lane: ~6 s once built, ~11 s after an hh-core edit; first build ~1.5 min
cargo test-all                               # the full run, slow lane too: ~38 s built, ~3 min cold
cargo clippy --workspace --all-targets       # must stay clean; ~7 s
cargo run -q -p hh-sim -- run --seed 1 --ticks 365 --policy script
cargo run -q --release -p hh-sim -- objectives reference/scenarios/run1_fresh.json   # ~0.2 s
cargo run -q --release -p hh-sim -- ladder   # the agent ladder, 15 careers: ~20 s on 6 threads (the oracle's ceiling.json: ~20 min)
node web/scripts/build-wasm.mjs              # -> web/src/wasm (git-ignored); ~80 s cold, <1 s when inputs are unchanged; its cache is target/wasm32-unknown-unknown plus host build scripts in target/release (~190 MB in the main checkout, which conductor's Run game reuses: deleting it only buys one cold build)
node scripts/wasm-smoke.mjs                  # native = wasm on that build; ~1 s
python scripts/warning_checks.py             # warning checks; parity and balance only if the branch touched what they read: ~1 s, else up to 2 min cold
python scripts/warning_checks.py --all       # parity and balance whatever was touched (`--help`: flags only)
python scripts/warning_checks.py --no-parity --no-balance   # static checks only (tunables, floats, docs, qa's last report), no builds; ~1 s
cd web && npm ci && npm run dev              # the browser UI at http://localhost:5173/ (web/README.md)
cd web && npm run wasm && npm run check      # type-check alone: a fresh worktree has no web/src/wasm until `npm run wasm` (~80 s)
cd web && npm test                           # the web fast lane: type-check, unit, contrast and stylesheet checks, ~1.5 s
```

**Test lanes.** `cargo test --workspace` is the fast lane and the default: run it after
every change. `cargo test-all` is the full run, before a commit that touches Rust, content
or configs (when to run what: CLAUDE.md, *Working rules*): a test over ~3 s is marked
`#[ignore = "slow lane: ..."]` (but hh-sim's ladder pin, ~4 s, the guard on every agent
edit), and `cargo test-slow` runs only those. Both aliases (`.cargo/config.toml`) run
`crates/xtask`: it builds as `cargo test` does (cargo's flags before a `--`, `--workspace`
unless a package is named), then runs every test binary at once, each printed whole as it
ends, then their times (a red binary's panics sit in its block above the times, so don't
tail the log short). A bare word filters
tests, as for `cargo test`: `cargo test-all -j 3 -p hh-sim golden -- --test-threads=3`.
The test profile is `opt-level = 2` with overflow checks; test and sim binaries (never
hh-core or wasm) use mimalloc (twice Windows' allocator's speed). To time tests one by one, run the test binary itself (`<exe> --list`,
`<exe> --exact <name>`; per-test times: `RUSTC_BOOTSTRAP=1 <exe> -Z unstable-options
--report-time`): Rust 1.100 puts them under `target/debug/build/<crate>/<hash>/out/`.
`RUSTC_BOOTSTRAP=1` on `cargo` instead rebuilds everything (~90 s), and again unset.
The full run's time is its two longest binaries, side by side: `hh-sim`'s lib (one test,
the autopilot's career, ~37 s) and its `cli` tests (~26 s). No sampler runs here (`samply`
needs elevation): timers, `experiments/results/137_profiling_sim_speed/`. In `web/`, `npm test` is the fast lane;
e2e (~5 min) and qa (~20 min) are the browser lanes, on request only (web/TESTING.md).

**A second target dir** (a parallel helper, a copy under `out/`) is set absolute:
`CARGO_TARGET_DIR="$(git rev-parse --show-toplevel)/out/target-<name>"`. Cargo reads a
relative one from the directory it runs in, and wasm-pack runs it in `crates/hh-wasm`, so
`out/x` lands in `crates/hh-wasm/out/x`. `build-wasm.mjs` and `warning_checks.py` pin a
relative one to the repo root; bare `cargo` can't (the variable outranks `.cargo/config.toml`).
`/crates/**/out/` is git-ignored as a backstop.

**Rules changes.** The `golden_game` test (`crates/hh-core/src/tests/mod.rs`) pins the final
state of one fixed game: baseline config, seed `u64::MAX`, the `golden_start` scenario (`if`
open from tick 0, `driver::golden_start`), 2000 ticks of the scripted policy (`driver.rs`: it
ships, runs a condition program once program logic opens, is retired by boredom and starts
run 2).

- **An intended play change, in order:** bump `RULES_REVISION` (`crates/hh-core/src/lib.rs`,
  and the revision line in `docs/rules/README.md`) and add its `docs/rules-history.md` row;
  `python scripts/set_golden.py` (a release build first: background it) sets the four golden
  constants, `GOLDEN_REVISION`, `GOLDEN_FINGERPRINT`, `GOLDEN_CONTENT_HASH` and
  `GOLDEN_CONFIG_HASH`, in both `crates/hh-core/src/tests/mod.rs` and
  `scripts/wasm-smoke.mjs`, from `hh-sim golden` (never type them;
  `wasm_smoke_expects_the_golden_constants` fails until they match, and checks the smoke
  plays the golden game through `play_golden`, `hh_core::driver` in wasm); then the sim
  players' pins (below).
- **What moves which constant:** the content hash moves with any `content/` byte and the
  config hash with any `configs/baseline.json` value, play or not; the fingerprint
  (`GameState::fingerprint`, the state less its config) only with play the golden game
  reaches (a rule its policy never meets keeps it: only the revision moves). So an edit that
  plays the same (`nav.json`, a description) runs `set_golden.py` alone: no bump, no row.
- **The sim players' pinned games** are separate: `PINNED`, `HANDSOFF_PIN` and the oracle's
  in `crates/hh-sim/tests/cli.rs` (an agent refactor keeps them; a rules change moves those
  whose play it changes). Run `cargo test-all -p hh-sim` (the oracle's pin is a slow-lane
  test; failing pins still write their games to `out/hh-sim-tests/`), then `python
  scripts/set_pins.py` copies them into `cli.rs`. An energy or price change often turns
  `the_handsoff_loadout_ships_and_buys_after_if_opens` red: its fix is a new loadout (a
  search: `experiments/results/113_handsoff_loadout_research/`, variants by `--agents` as in
  docs/experiments.md), not a patch: run `hh-sim trace --agents handsoff --at T` first to
  see the wall, then report it.
- **A param** added, removed or re-ranged regenerates the `docs/rules/` param tables:
  `cargo run -q --release -p hh-sim -- params --write` (a test fails while they are stale).
- **Names outside `content/`:** content ids are named in `configs/sim/milestones.json`, the
  sim agents, tests and `web/scripts/e2e.mjs`: `git grep` an id before removing it. The
  program text form is read from write-ups too
  (`experiments/results/063_program_text_editor/*.txt` by hh-core's tests,
  `060_loadout_exploration/loadouts/` by hh-sim's): a grammar change converts them.

**Adding to the engine** (a module, an event condition, a program reading, line kind or
comparison): the files each one touches are listed in [docs/extending.md](docs/extending.md).

**Scenarios are asserted on**: hh-core's `tests/economy.rs` (`late_unlocks`' one-energy
shortage and programs, `rich`), `tests/replay.rs` (`everything`'s views and quest, `rich`),
hh-sim's `tests/cli.rs` (`rich`) and e2e sections (docs/architecture.md, *Scenarios*). A content change (an upkeep, a
quest's unlocks) re-checks them.

## This machine

- Windows 10, Git Bash and PowerShell. 6 cores, 12 threads. LF line endings (`.gitattributes`);
  Git Bash `grep` can't detect CRLF: use `git ls-files --eol`.
- Python writes cp1252 and CRLF by default: scripts open files with `encoding='utf-8',
  newline='\n'`.
- Write a multi-line edit script with the Write tool and run the file: a Git Bash heredoc
  loses a level of backslash escaping (`'\\n'` arrives as `'\n'`), and conductor's hooks refuse
  heredocs and `sed -i` that write files.
- An agent's Bash `cd` (into `web/` for `npm ci`, say) persists into its later calls and
  into conductor's `start`: use absolute paths or `cd` inside one `&&` chain.
- Windows can't replace a running exe: copy a binary to `out/` to run it while rebuilding.
  `warning_checks.py` rebuilds `target/release/hh-sim.exe`, so its parity and balance checks
  fail ("Access is denied") while that binary runs.
