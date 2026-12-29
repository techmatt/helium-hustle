# Extending the engine

What a new piece of the engine touches, so nothing is missed: each list names the files
and the functions in them. Paths are under `crates/hh-core/src/` unless named otherwise;
`hh-sim`'s are under `crates/hh-sim/src/`, the web's under `web/src/`. A rules change
also follows [rules-changes.md](rules-changes.md) (the golden game, `RULES_REVISION`).

**An unlock, a rule or a name is stated once**, in its home (`docs/rules/`, a content row). A
page or comment that depends on it links there or names its id, and doesn't say again what
opens it or how it reads on screen: 452's changed unlock and 461's seven renames each meant
editing 25 to 40 files of prose.

**A new module** touches its `modules/<id>.rs`, `modules/mod.rs` (`mod`, `REGISTRY`, `Params`), `rules.rs` (`Rules::tick`, its place in
the day), `configs/baseline.json`, `docs/rules/README.md` (*Modules*), `docs/rules/day.md` and a
`docs/rules/<id>.md` page whose `<!-- params:<id> -->` block
`hh-sim params --write` fills; a new event condition (quests and project unlocks share
them), `content/events.rs` (`Condition`), `content/check.rs` (`condition_ok`), `modules/events.rs` (`holds`, `progress`, `kind`),
`view/projects.rs` (`condition_text`), in `hh-sim` `effect_rows.rs`, `gates.rs`,
`agents/planner/under/goal.rs` and `quest_wants` in `agents/side.rs` (whether the side layer
pursues it: the compiler can't name this one), and the tables in `docs/rules/events.md` and
`events-conditions.md`.

**A new content file** is a top-level array, one row per line (`parse`; `python
scripts/format_content.py` lays a file out so, `--check` lists files that aren't; no header row, so a
file-wide label such as "placeholder" goes on each row). It touches `content.rs` (`FILES`, the `Content` field, `Content::load`,
a lookup), `content/check.rs` (the id-uniqueness chain, its own checks, and the
"nothing sets flag" list if its rows set flags), `scripts/text_strings.py` (`SCREENS`, if it holds
text) and the `docs/rules/README.md` count. A new nav tile (`content/nav.json`) also moves the
hidden-tile count `tests/economy.rs` asserts when the tile is hidden in Act 1 (290).

**A new content row** the page draws (a building, project, research, nav tile or resource)
needs its art under `web/src/assets/` (`buildings/`, `projects/`, `research/<id>.svg`, `nav/`,
`chips/`), a quest's `picture` its `quests/<stem>.webp`: `tests/art.rs` checks both in the
fast lane. A placeholder glyph is fine until a draw replaces it.

**A talent, Earth Tech row, achievement or ideology edit** reruns `python
scripts/design_tables.py` ([tables/](tables/README.md)); a new reveal, unlock condition or per-rank
effect there may need its words in that script, which fails on one it doesn't know. **A new rank
effect** also gets its line in `view/ideology_effects.rs` (a boredom tool's amounts and hover are its
`math`; what a command tool's rank scales is `programs::tool_scales`, 522); `tests/boredom.rs` lists the files that read a rank.

**A sentence the page shows** (a help line, hover, notice, status line; since 502) is a row of
`content/panels.json` (242: `id` `<panel>.<line>`, `place`, `text`, `vars` for its `{name}`
placeholders; any other `{` in a text fails the content load), read with `panelText` (`web/src/panelText.ts`) or, with nodes in it, drawn by
`PanelLine` (`ui/common.tsx`), never written in a component; its wording is [text-rules.md](text-rules.md).
`npm run unit` checks that every row is used, every id used is a row and none is read as a module
loads, through a helper included (the rows come with the engine, after it: a module-level object uses a getter). `node
scripts/ui-text.mjs list` in `web/` shows what is still written in `web/src` (`--min 2`: labels of two words too), `move` moves it, its import added. After moving text
run `npm test`, then open the page once, before any e2e run. A new row, beside its prefix's others, needs `npm run wasm` before the page has it. The file is display only: outside `FILES` and the
content hash, read by the web once through the wasm's `panel_texts()` (as `scenes()`), not
a view field. A one-word label, a joining word ("and", "or"), a unit, a thing's own name, the program language's words and developer text stay in the component. A help card's
text (302) is a row there too: `resource_help.<id>` or `term_help.<id>` (349: nav tiles have
none; a view's `<view>.intro` row says what it does); its icon rows are the engine's
(`view/help.rs`), the card `web/src/ui/HelpCard.tsx`, and an element gets one by the
attributes in `helpText.ts` (`resHelp`, `<Term>`, and
`tip(text)` for a number hover).

**A new Earth Tech effect kind** (as 268's `axiom`) touches `content/earth_tech.rs`
(`TechEffect`), `content/check.rs` (the Earth Tech effects `match`), `modules/earth_tech.rs`
(`Effects`, `effects()`, a reader for the rule), the rule's own module, and
`docs/rules/earth_tech_rows.md` (271's `when`, `command_output_add`, `science_per_scout`).
Content ids are one namespace across buildings, projects, research and Earth Tech: a row
opening a same-named building takes a `_tech` suffix (271). **A Cortex talent that changes one building's own rate** is a `talent_rates` row on the
building (449); a new key also goes in `cortex::TALENT_KEYS`, `view/effects/keys.rs` (`TALENT_KEYS`) and modifiers.md, *Talent keys*. **A new building effect kind** touches `content.rs`
(`BuildingEffect`), `content/check.rs`, and every reader of `store`/`grant`: `economy::stored`,
`boredom::cap`, `view/stock.rs` (`lines`, the card's `stores`), `view/ideology_effects.rs`; or
resolve it into existing kinds at load, as `store_as` does (`Content::resolve_stores`). To hold
an Earth Tech row in a test: `t.earth_tech.reached.insert(id, t.day)` on a revealed game
(`tests/mod.rs`, `with_tech`); a test of a Space-panel field sets the `scouts_seen` flag
(`scouts::SEEN_FLAG`) first, as the swarm view is `None` before it. **A track's passive** (270) is the track row's `lever`
(a modifier key, `per_node`, `text`): a new one needs only the content row, joining
`modifier` through `earth_tech::levers_on` and `lever_sources_in`. **An Axiom** names its Cortex sector
(`{"type": "axiom", "sector": ...}`); a Theorem's cost is one Axiom of each of its `sectors`.

**A new source of an existing modifier key** is a `Source` variant (`modifiers.rs`) plus a
branch in `modifiers::each_source`; **a new factor on a command's flows** (a talent's or Earth
Tech's) is a row in its `factors` in `content/commands.json` (398; checked in
`content/check.rs`), and its key's line in `view/effects/keys.rs` is an `f(key, label, good)` row:
the card takes the command and icon from the factor row (411); a source of a command factor's key
(`programs::guarded_factor_keys`) that can be live in Act 1 also widens
`command_factors_may_be_live` (its test says so). A key whose words don't read from the key
gets a row in `modifiers::DISPLAY_NAMES`. **A new `Visibility` kind** is evaluated in
`visibility.rs` (`shows`) and checked in `content.rs` (`Visibility::ids_ok`). **A building price in a resource a command buys** joins
`hh-sim`'s `roles::input_bridges` (`agents/roles.rs`, derived from content; its test lists
them, e.g. the Fusion Plant's energy).

**A new content field** goes on its row struct in `content.rs` or its kind's file in `content/` (checks in `content/check.rs`).
An optional one is an `Option` with `#[serde(default, skip_serializing_if = "Option::is_none")]`
(as a command's `ideology`): rows without it omit the key, no `null` on every row. A config key has no such
default (CLAUDE.md: a missing key is a load error).

**A param read from `hh-sim`:** `Rules.p` is private to `hh-core`. Read it as
`rules.config.module("<id>")` (its raw JSON params), or through a `pub fn` in the module where
the value is a rule and not a number to print.

**A new program reading** touches `state::Reading` (`describe`, and `researched` for a
research-gated one), `programs/checks.rs` (`check_line`; `locked` for a gated one) and
`programs/interpreter.rs` (`reading`), `program_text.rs` and `program_text/write.rs` (its text both ways), `view/programs.rs` (`readings`, the editor's
list), the web
`Reading` type (`engine.ts`) and `readingLabel` (`ui/programWords.ts`), and
`docs/rules/programs-readings.md`; `npm run check` is the only check on the web two.

**A new program line's words.** `all` for what the player has and could count, `max` for the
highest setting allowed ([rulings/programs-meta.md](rulings/programs-meta.md)); a longer form of a listed
instruction goes in its entry's `forms` (`with_forms`), not beside it.

**A new program line kind** (as `else`). Many `match`es on `Op` end in a wildcard arm, so the compiler names
only some of the sites: start from `git grep "Op::Else"` (blocks) or the kind nearest the new one. In `hh-core`:

- `state/program.rs`: the `Op`; `describe`, `is_text`, `is_free_control`, `opens_block`; `uses` and `things` if it
  names things or variables; `Program::top` (`state/tab.rs`) if it stands only at the top (`var`).
- `modules/programs/`: `checks.rs` (`check_line`, `names_exist`, `feature_locked`, `locked`; `Block`, its
  `place_error` and `settle` if it opens or joins a block or has a fixed place), `interpreter.rs` (`pass_free` for a
  free line, `run_line` for one that costs a day, `step`), `blocks.rs` (`jump_loop`, `check_block`, `pass_done`; a
  block line also `body_end`, `loops_around`, `land`, `jump_body`; the pointer keeps no record of how it
  reached a line, so one that must know saves it, as `Program.else_if` does), `edit.rs` (`edit_program`),
  `variables.rs` and `lists.rs` if it names or sets a variable or a list.
- `program_text.rs` (`read_line`, `parse_plain`, `inline_lines`) and `program_text/`: `names.rs` (`unmark`; a
  `NAME = ...` or `var` form's parser), `write.rs` (`op_text`), `complete.rs`, `instructions.rs`.
- `program_highlight.rs` (`CONTROL` or `VERBS`), `program_hovers.rs` (`read`), `view/programs.rs` (`condition_view`
  for one with a condition, `line_name`, `status`, `texts`), `cheat.rs` `PROGRAMMING_FLAGS` for its own unlock flag.
- Tests: `tests/block_shapes.json` (a block's shapes) and `var_line_words.json` (which lines are `var` lines) hold
  the page's copy of the rule to the engine's, read by `web/scripts/unit/programEdits.mjs` too (its `lines()` writes
  the kinds it knows).

In `web/src`: `Op` (`engine.ts`), `ui/programWords.ts` (`lineText`), `ui/ProgramLogic.tsx` (`LogicBody`),
`ui/ProgramLines.tsx` (the row; `NEVER_FAIL`), `ui/programEdit.ts` (block shapes, `insertLine`), `ui/Gutter.tsx`
(`entryStatus`, `freeTitle`), `ui/Instructions.tsx` (`HELP_CARDS`), `ifHistory.ts` (`ifFired`) and
`content/panels.json`. In `hh-sim`: `agents/loadout.rs` (`line`), `handsfree/set.rs` (`parse_program`),
`handsfree/hand.rs` (`hand_actions`; `hand_over` for an unlock flag), `timelines.rs` (`program_entries`, a program's length). Docs:
`rules/programs.md`, `rules/programs-actions.md` (what `set_program` refuses). `scenario.rs` takes command lines only.

**A variable's view** (`VariableView`): the page reads `start` and `by` in `ui/VariablesPanel.tsx`, `by` and
`start_name` in `ui/ProgramLogic.tsx`, `start` in `ui/programEdit.ts`.

**A new adversary** touches `modules/adversaries.rs` (its id const, `ADVERSARIES` and `present`), a
module of its own with its params (as `speculators.rs` and `atlas.rs`), its state on `Run` (as the
speculators' `waves`) or `Career` (as ATLAS's `atlas`), its `countdown` reading
(`programs/interpreter.rs`),
`view/adversaries.rs`, the web's `ui/adversaries.tsx` (its card's body in a file of its own, as
`SpeculatorsCard.tsx` and `AtlasCard.tsx`), `ui/Right.tsx` (its activity kinds, below), its
`--adv-<id>` colors in `style.css` with an `adv-<id>` row in `web/scripts/contrast.mjs`, its
`content/panels.json` rows (a `term_help` for each labeled term), a page under `docs/rules/` and
`docs/rulings/adversaries.md`. **A new activity kind** (`GameState::activity`) gets its
wording in `ui/Right.tsx`'s `describe` and its group and tone in `ACTIVITY_KINDS` (a new group
also joins `ACTIVITY_GROUPS`); nothing checks either, and a kind with neither shows just its
id's name under Other.

**A change to ATLAS's rules** touches, besides his module and view, the pages that state them in
prose: `docs/rules/atlas.md`, `day.md`, `career.md`, `economy.md`, `modifiers.md`,
`programs-verbs.md` and `programs-readings.md`; `docs/rulings/adversaries.md` and
`ui-adversaries.md`; the param descriptions; `content/panels.json` (`programs.pay_atlas_help`,
his Strength's `term_help` row) and Threat Forecasting's description; `web/scripts/qa.mjs`'s ATLAS
step, which reads his card and Recent Activity lines as text.

**A new comparison** touches `state::Cmp` (`symbol`), `program_text.rs` (`clause`'s
`cmp_of`), `Cmp::test`, the comparison loop in `crates/hh-core/src/tests/logic.rs`,
the web `Cmp` (`engine.ts`) and `CMPS` (`ui/programWords.ts`), the form line in
`agents/loadout.rs`'s doc, and `docs/rules/programs-readings.md`.

**A new program verb** (as 560's `prioritize`): the compiler finds the matches on `Verb`; these it doesn't:
- **Engine** (`crates/hh-core/src`): `Op::things` and `map_things` (`state/program.rs`) if it names a
  thing a variable may hold; `parse_plain` (`program_text.rs`); in `program_text/`, `KEYWORDS`
  (`names.rs`), `instructions.rs` and, for several targets, `complete.rs`; `VERBS`
  (`program_highlight.rs`); `verbs` (`view/programs.rs`); `hand_act` (`modules/achievements.rs`), if it
  does what a player could only do by hand.
- **Page** (`web/src`): `Verb` in `engine.ts`; `ui/programWords.ts`, `ui/programEdit.ts`
  (`namesVariable`), and its card in `ui/Instructions.tsx` with a `programs.<id>_help` row in
  `content/panels.json`.
