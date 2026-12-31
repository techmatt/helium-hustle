# 616: text variables

A program variable may hold a text, compared by `=` and used to name what a `load` or `load talents` line loads
(rules 277). The rules: [docs/rules/programs-variables.md](../../../docs/rules/programs-variables.md), *Text*; the
ruling: [docs/rulings/programs-panels.md](../../../docs/rulings/programs-panels.md), *Variables*.

`check.mjs` is the browser check (its header says how to run it, ~20 s): Matt's program in Text with its notes and
colors, the typo warning and its fix by a click, a condition and a `var` line edited in Blocks, and a text added and
edited in the Variables panel. What each line does as it runs is tested in `crates/hh-core/src/tests/text_variables.rs`.

No balance read: no sim player's program uses a text, and the golden game's fingerprint did not move.
