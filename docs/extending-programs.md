# Extending the program language

What a new reading, line, comparison, field or verb of the program language touches, split from
[extending.md](extending.md) (567; everything else a change to the engine touches, and how paths are written here). The rules:
[rules/programs.md](rules/programs.md).

**A new program reading** touches `state::Reading` (`describe`; `thing` and `thing_mut` if it names one; `panel`,
`meta`, `yes_no` or `takes_modulo` where they apply), `programs/checks.rs` (`check_reading`, `names_exist`; `locked` for a
gated one), `programs/interpreter.rs` (`reading`), `program_text.rs` and `program_text/write.rs` (its text both ways),
`view/programs.rs` (`readings`, the editor's list; `reading_label`, `reading_section`, `reading_group`, `unread`),
`program_hovers.rs` (`said`, its unit; `unread`, `reading_card`), `view/line_reason.rs` (`clause_read`, its unit; `many`), the web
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
  free line, `run_line` for one that costs a day, `step_line`), `blocks.rs` (`jump_loop`, `check_block`, `pass_done`; a
  block line also `body_end`, `loops_around`, `land`, `jump_body`; the pointer keeps no record of how it
  reached a line, so one that must know saves it, as `Program.else_if` does), `retry.rs` (645: a broken load run again), `edit.rs` (`edit_program`),
  `variables.rs` and `lists.rs` if it names or sets a variable or a list.
- `program_text.rs` (`read_line`, `parse_plain`, `inline_lines`) and `program_text/`: `names.rs` (`unmark`; a
  `NAME = ...` or `var` form's parser), `write.rs` (`op_text`), `complete.rs`, `instructions.rs`.
- `program_highlight.rs` (`CONTROL` or `VERBS`), `program_hovers.rs` (`read`), `view/programs.rs` (`condition_view`
  for one with a condition, `line_name`, `status`, `texts`).
- Tests: `tests/block_shapes.json` (a block's shapes) and `var_line_words.json` (which lines are `var` lines) hold
  the page's copy of the rule to the engine's, read by `web/scripts/unit/programEdits.mjs` too (its `lines()` writes
  the kinds it knows).

In `web/src`: `Op` (`engine.ts`), `ui/programWords.ts` (`lineText`), `ui/ProgramLogic.tsx` (`LogicBody`),
`ui/ProgramLines.tsx` (the row; `NEVER_FAIL`), `ui/programEdit.ts` (block shapes, `insertLine`), `ui/Gutter.tsx`
(`entryStatus`, `freeTitle`), `ui/Instructions.tsx` (`HELP_CARDS`), `ifHistory.ts` (`ifFired`) and
`content/panels.json`. In `hh-sim`: `agents/loadout.rs` (`line`), `handsfree/set.rs` (`parse_program`),
`handsfree/hand.rs` (`hand_actions`; `grant_without` for its own unlock flag), `timelines.rs` (`program_entries`, a program's length);
a kind opened by its own research also gets a `kept_research` override in `configs/sim/checkpoints.json`. Docs:
`rules/programs.md`, `rules/programs-locked.md` (what opens it), `rules/programs-actions.md` (what `set_program` refuses). `scenario.rs` takes command lines only.

**A variable's view** (`VariableView`): the page reads `start` and `by` in `ui/VariablesPanel.tsx`, `by` and
`start_name` in `ui/ProgramText.tsx`, `start` in `ui/programEdit.ts`.

**A new variable type** (as 616's text) is a `state::VarType` and a `VarValue`; the compiler finds the `match`es on both.
These it doesn't:
- **Engine** (`crates/hh-core/src`): how a line reads and writes a value of it (`var_line`, `list_line`, `assign_line` in
  `program_text/names.rs`; `clause` in `program_text.rs`; `write.rs`), its field on `Clause` and `SetValue`
  (`check_line`, `names_exist` in `checks.rs`), its errors (`compare_error`, `assign_error`, `type_error` in `variables.rs`, and
  the ones naming every type: `git grep "ideology, resource, or project"`), `Slot` and `uses` (`state/program.rs`) where a line takes one,
  `complete.rs`, `fix.rs` (`start`), `program_hovers.rs`, a color in `program_highlight.rs`.
- **Page:** `VariableKind`, `VariableValue`, `Clause` and `SetValue` (`engine.ts`), `ui/variableFields.tsx`, the add row of
  `ui/VariablesPanel.tsx`, `ClauseEdit` (`ui/ProgramLogic.tsx`), `comparesNames` and `withReading` (`ui/programEdit.ts`),
  `conditionText` (`ui/programWords.ts`); a color also in `style.css`, `contrast.mjs`.
- **Cards** (`content/panels.json`) that say what a value can be: `programs.var_help`, `var_act1_help`, `assign_help`,
  `list_help`, `term_help.variables`.

**A new comparison** touches `state::Cmp` (`symbol`), `program_text.rs` (`clause`'s
`cmp_of`), `Cmp::test`, the comparison loop in `crates/hh-core/src/tests/logic.rs`,
the web `Cmp` (`engine.ts`) and `CMPS` (`ui/programWords.ts`), the form line in
`agents/loadout.rs`'s doc, and `docs/rules/programs-readings.md`.

**A new form of an `X = ...` line** (as 607's `X = X * N`) is a `state::SetValue` (its `describe`), then in `hh-core`:
`check_line` and `takes_var` (`checks.rs`), `with_var` and `set_line` (`interpreter.rs`), `assign_error` (`variables.rs`),
`assign_line` (`names.rs`), `entry_text` and `set_text` (`write.rs`), `program_hovers.rs`; a new sign also in `last_word`
(`complete.rs`) and `lex` (`program_highlight.rs`). On the page, only the `SetValue` type (`engine.ts`): Blocks shows and edits
the line as text.

**A new optional field on a line** (as 431's `up_to_rank` on `Op::Command`): build lines with `Op::command`, or
`Op::fund_to` for an `up to rank`, never a literal, so a field is added in one place. Then `program_text.rs` and `write.rs`, `complete.rs`,
`checks.rs`, `edit.rs`, `variables.rs`, `program_hovers.rs`, and the page files a line kind touches (above). A new box in a Blocks row: look at it at 1280 px, indented under a
block, as well as at e2e's 1600.

**A new program verb** (as 560's `prioritize`): the compiler finds the matches on `Verb`; these it doesn't.
A verb of several targets keeps them in one string through `target_names`, `join_target` and `repeated_name` (`state/program.rs`):
- **Engine** (`crates/hh-core/src`): `Op::things` and `map_things` (`state/program.rs`) if it names a
  thing a variable may hold; `parse_plain` (`program_text.rs`); in `program_text/`, `KEYWORDS`
  (`names.rs`), `instructions.rs` and, for several targets, `complete.rs`; `VERBS`
  (`program_highlight.rs`); `verbs` (`view/programs.rs`); `hand_act` (`modules/achievements.rs`), if it
  does what a player could only do by hand.
- **A reason it didn't act** (581): a `line.<id>` row in `content/panels.json`, listed with its placeholders in
  `ROWS` (`view/line_reason.rs`), given as the run's `why`; no page words one.
- **Page** (`web/src`): `Verb` in `engine.ts`; `ui/programWords.ts`, `ui/programEdit.ts`
  (`namesVariable`), and its card in `ui/Instructions.tsx` with a `programs.<id>_help` row in
  `content/panels.json`.
- **Numbers:** read and written only by `program_text/numerals.rs` (the page: `engine.readCount`, `readNumber`, `writtenNumber`).
- **Order:** completion takes the first match in the instructions' order, so a new group can take a word from an older one.

**A changed form of a verb** (as 569's exact `set pads`), which no compiler error points to:
- **Engine:** the amounts it takes and its reasons (`programs/checks.rs`), `held`, `goal_met` and `act`
  (`programs/interpreter.rs`), `parse_plain`, `write.rs`, `instructions.rs`, its hover
  (`program_hovers.rs`) and the amount kind Blocks draws (`verbs` in `view/programs.rs`).
- **Page:** the amount field in `ui/ProgramLogic.tsx`, `lineText` (`ui/programWords.ts`), and the lines in
  `web/scripts/qa.mjs`, `web/scripts/unit/programText.mjs` and `scripts/wasm-smoke.mjs`.
- **Programs that use it:** `configs/sim/`, the author's (`crates/hh-sim/src/agents/author/templates.rs`)
  and the tests' own.
