# Architecture

How the engine is put together. The rules are in [rules/](rules/README.md); the CLI in
[simulator.md](simulator.md); the browser client in [web/README.md](../web/README.md).

## Crates

- **`hh-core`**: every rule; nothing else holds one.
- **`hh-sim`**: the native CLI: agents, careers, experiments ([simulator.md](simulator.md),
  [agents.md](agents.md)).
- **`hh-wasm`**: wasm-bindgen adapter, JSON strings in and out, no rules. It keeps two
  caches that change no result: the rules of the last config seen, and the last state
  it handed out with its JSON, so a call on that same string skips the parse (a page
  wake's `view` after its `advance_run`). That state also holds the marks of its day no JSON does
  (`Today`'s `serde(skip)`, a broken `load` line among them), so a call on any other state must
  not take its place: the page tries an action with `takes`, never `apply`. It also links
  `hh-sim`'s library for the debug sim players (the autopilot and the live
  autoplayer, one seat: [simulator-measuring.md](simulator-measuring.md#accelerators)) and for the play record
  every career keeps (`playrecord`, `milestones`; `web/src/record.ts`); `hh-sim` code it reaches must not read the
  clock (`Instant` panics in wasm) or the disk.
- **`hh-farm`**: the farm's wasm bundle, `hh-sim farm`'s code ([farming.md](farming.md)).
- **`xtask`**: the runner behind the test lanes ([README](../README.md), *Build and test*).
- **`web/`**: Vite + TypeScript + Preact. Renders the engine's view, sends actions, owns
  the wall clock ([web/README.md](../web/README.md)).

## Core invariants

- **No I/O**: no files, network, env vars, stdout or logging. Content (`content/`) and
  scenarios (`scenarios/`) are embedded with `include_str!`; configs are handed in. Two
  exceptions, for sim reads only: `content::set_variant` (set by `hh-sim strategy
  --content DIR` or any command's `--content-set`, 394, before content first loads) swaps in
  other content files for that process, and `battle::set_override` (any command's
  `--battle-config F`, 337) another battle config.
- **No clock**: time is a tick count passed in (`Rules::advance`). `std::time::Instant`
  and `SystemTime` are banned.
- **No global RNG, and no draw that depends on play** (634; [rulings/engine.md](rulings/engine.md)): a rule
  opens a fresh `Stream` for each thing it draws, keyed by the game's seed and the FNV-1a hash of a
  purpose that names the thing (`scouts:<timeline>:<row>:<place>:<dart>`,
  `demand_noise:<timeline>:<run>:<good>`; `rng.rs`), so a draw never follows another's and a new one shifts none. `GameState` holds no
  stream. A battle plays on one stream, seeded by timeline and wave (`arrival::wave_seed`). Draws go through
  `Stream`'s own methods, all on `u32` words: rand samples `usize` differently on
  native and wasm32.
- **No hash-order leaks**: `BTreeMap`/`Vec` only; `HashMap`/`HashSet` are banned.
- **Serializable state**: `GameState` round-trips through JSON and reloads to the same
  future. The seed is a decimal string (too big for JavaScript numbers);
  every `Fx` is a decimal string.
- **Exact replay**: config + seed (+ scenario) + tick-stamped actions rebuild the
  identical state (`Record::replay`); `hh-sim run` checks every game it plays.
- **Native = wasm**: `scripts/wasm-smoke.mjs` plays the golden game in wasm and must reach
  the fingerprint `golden_game` pins natively.

`crates/hh-core/clippy.toml` bans platform float functions, the clock and hash maps, and
`crates/hh-core/Cargo.toml` makes those lints `deny`: never `#[allow]` them.
`scripts/warning_checks.py` (CLAUDE.md, *Warning checks*) also looks past clippy.

## Numbers: `Fx`

Every quantity in game state is `Fx` (`fx.rs`): a private `i64` count of millionths.

- **One rounding rule: floor** (toward negative infinity), for `*`, `/`, `mul_ratio` and
  `from_f64`. Products and quotients are computed in `i128` and rounded once.
  Addition and subtraction are exact. Beside it, a rule may ask by name for a
  display-grade rounding, halves away from zero: `round_to`, `round_whole`, `round_sig`
  (a price to whole credits, a threshold to two figures). Overflow panics in every build, so rule code that
  can meet huge values uses `checked_mul` (a price past range) or `saturating_add` (an
  uncapped running total) and decides what that means.
- **Floats** only compute factors, through `math.rs` (the `libm` crate), and become `Fx`
  at once via `Fx::try_from_f64`/`from_f64`, the one boundary (floor of the float's value,
  so a float a hair under an exact decimal lands one step low). Add a `math` function instead of calling
  an `f64` method.
- Whole powers (`Fx::pow_int`) need no float: exact to one final floor
  ([rules/numbers.md](rules/numbers.md)).
- Counts (buildings owned, the tick, days, ranks) are integers.
- The representation is private: changing its width or scale touches `fx.rs` only (and
  moves every golden constant).

## Time and actions

1 tick = 1 in-game day. The core exposes `Rules::advance(&mut g, n)` and
`Rules::apply(&mut g, &action)` between ticks; an illegal action returns `Err` and leaves
the state untouched. The UI owns the wall clock and speed ([web/README.md](../web/README.md)):
no offline progress.

## Config

A config is JSON (`configs/baseline.json`):
`{"name", "modules": {"<module>": {"variant", "params": {...}}}}`.

- **Every** parameter must be given: no defaults in code. Unknown, missing, wrong-kind
  and out-of-range keys are errors naming each one.
- `Fx` params are decimal strings (`"1.15"`, at most six places), integer params JSON
  integers; list params are JSON arrays of either, map params objects keyed by content id, and id lists objects of lists of ids keyed by a whole
  number, the scouts' `flights` by year
  (a range bounds each element, or an id list's number; ids are checked when `Rules::new` builds the params).
- **Config hash**: `Config::hash`, FNV-1a over the canonical resolved JSON, `name`
  excluded: `"100"` and `"100.000"` hash the same.
- Every module in `modules::REGISTRY` must be in the config (`Rules::new` names the
  missing ones). The tick plays them in the hand-written order of `Rules::tick`
  (`rules.rs`), not config or `REGISTRY` order; `REGISTRY`'s order only orders config
  checks and their errors.

## Modules and content

| Change | Kind |
|---|---|
| A number inside a mechanic | **parameter**: config only |
| Another way of doing it | **variant**: code, selected by config |
| A new mechanic | **module**: code, added to the config |
| A building, resource, command... | **content**: a row in `content/` |
| A new kind of player action | `Action` |

A module is `modules/<id>.rs` with `pub static DEF: ModuleDef` (variants, each with its
`ParamDef`s) listed in `REGISTRY`, a typed `Params` built from its
config entry (a field of `modules::Params`), and the functions that play its rules. Arc
1's systems read each other every tick, so modules aren't isolated objects: `Rules`
holds every module's params and `Rules::tick` calls their functions in one order
([rules/README.md](rules/README.md#the-day)); `Rules::apply` dispatches each `Action` to
its module, on a copy of the state that replaces it only on success. Content is serde
structs in `content.rs` and `content/` (unknown fields refused); `Content::check` (`content/check.rs`) validates ids (unique
across all content) and references. `content_hash()` is FNV-1a over the content files in use (a variant's, when one is set; `panels.json` isn't among them) and the built-in `configs/battle.json`.
Shared derived values: `modifiers.rs` (the modifier framework, and each modifier key's
display name), `visibility.rs` (a content `Visibility` condition on a state). Every milestone (quest,
research, project, Earth Tech part, scout wave) goes through `GameState::note`: the one
place to observe them (the chronicle's pins hook there).
**Adversaries:** their ids and whether each has shown itself in `modules/adversaries.rs`; the
speculators' waves and crowds in `modules/speculators.rs`, what a crowd takes off demand in
`modules/demand.rs` ([rules/speculators.md](rules/speculators.md),
[rules/demand.md](rules/demand.md)); ATLAS in `modules/atlas.rs`
([rules/atlas.md](rules/atlas.md)); CIPHER in `modules/cipher.rs` ([rules/cipher.md](rules/cipher.md)); scouts, intel, the
alert level and warship output in `modules/scouts.rs`, `scouts/flights.rs` (who flies where) and `scouts/production.rs`
([rules/scouts.md](rules/scouts.md)); the arrival's waves in `modules/arrival.rs`, their
threats and costs in `configs/battle.json` read by `battle/config.rs`
([rules/arrival.md](rules/arrival.md)).
**Income:** everything the rules produce goes through `income::produce` (`modules/income.rs`: no
module of its own, no params): the credit multipliers, ATLAS's share and the
credits counted toward the speculators' waves. A project's fixed credits go beside it (`income::fixed_credits`).
**Reserves:** `modules/reserves.rs` (no module of its own): `kept` is the one place that says what is held
back ([rules/reserves.md](rules/reserves.md)). **Chorus Tech:** `modules/chorus.rs` ([rules/chorus.md](rules/chorus.md)).
**Who plays the tick battle** (`battle/`): the game, one battle per arrival wave
(`modules::arrival`); the page replays it (hh-wasm `BattleSession`);
`hh-sim battle arrival` (the game's rules). From
64 units a tick's targets and nearest foes come from a grid of nearby cells
(`battle/grid.rs`, 262), not a scan of every unit; the test `the_grid_plays_as_the_scan`
holds the two tick for tick.

## Scenarios

Named starting states laid over a new game (`scenarios/*.json`, `scenario.rs`): the format,
what each is for and the tests and e2e sections that assert on them,
[scenarios.md](scenarios.md).

## Records and saves

- **Record** (`record.rs`, format `hh-record/1`): config, seed, scenario, actions
  `[{tick, action}]`, the final tick, fingerprint and rules revision. `Session` plays a
  game and keeps its record; `Session::fork` copies the game with an empty record (the
  live autoplayer's handover, `axes --reference`'s side run).
- **Fingerprint**: FNV-1a of the state's JSON less its config, 16 hex digits: it pins play;
  the config is pinned beside it by its hash (`Config::hash`).
- **Web saves**: the state, tagged with `RULES_REVISION` and the config hash; one from
  another revision or config is tried as it is, and one the engine can't read is set aside,
  never deleted. Loading converts nothing
  ([rulings/engine.md](rulings/engine.md#saves)): `GameState::from_json` is a plain parse, and a
  program line that doesn't read is kept as text ([rules/programs-text.md](rules/programs-text.md),
  *Saved lines*). Nearly every state struct (`GameState`, `Run`, `Career`, `Saga`) refuses unknown
  fields (`deny_unknown_fields`), so removing a state field breaks every save that holds it
  unless its key is read and dropped.

## The view

What `Rules::view` hands a client (and `Rules::agent_view` the sim players), an act
scene's path from content to the story modal, and what a view costs:
[architecture-view.md](architecture-view.md).

## State

`GameState` (`state.rs`; a program's line types in `state/program.rs`, its tab in `state/tab.rs`, the saga's in `state/saga.rs`): the seed, the config, the career-wide `tick`,
the `career` (what persists across retirements) and the `run` (replaced at a
retirement, but for the program tabs and lasting variables; the run's own `day` is in it). Everything that affects play is in it; derived values
(caps, modifiers, the active quest, processors' assignment limits) are recomputed from it.
Granted resources (processors) are held in `run.resources` but are rewritten from the working (active, upkeep-paid)
buildings by `economy::refresh` whenever buildings change, so set the buildings, not the
amount.
