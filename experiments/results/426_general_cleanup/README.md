# 426: general cleanup

A whole-repo audit (two read-only helpers over the Rust crates and the web client, the docs
checks, and the notes 414, 419 and 422 left), then the clear fixes. No rule changed:
`RULES_REVISION`, the golden fingerprint and the checkpoints are unmoved.

## Matt's extras (Dec 20)

- **Ideologies columns:** a column's line is "×m · score N"; the rank shows only as the
  faction card's large numeral (`web/src/ui/Ideologies.tsx`, docs/rulings/ui.md). The line
  keeps its `ideology-col-rank-<axis>` test id (423's `check.mjs` reads it; its
  `^Rank ` pattern is 423's, dated).
- **`docs/rulings/programs-editor.md` split in three**, every ruling word for word (the split
  script slices the old page by line and asserts each slice's first words):

  | Page | Holds |
  |---|---|
  | `programs-editor.md` | Programs view, Text mode, one gutter, repeat counts, rows keeping their height, the program panel and Commands |
  | `programs-instructions.md` | the All instructions panel, Blocks' dropdowns under headings, pickers listing everything unlocked this career |
  | `programs-tabs.md` | a `load` never over unsaved edits, an unapplied Text draft, a tab's source program |

  The index (`docs/rulings-tools.md`) has a row each; the "no pad ready" phrase moved to the
  programs-panels row, where the ruling is.
- **CLAUDE.md** names the Design doc as the home of the Voice rules.

## Fixes

| What | Where |
|---|---|
| Stale names in comments: `CareerState::talents`, `LEVER_MIN`, `research::cost`, `parse_op` (twice), "probes" | `state.rs`, `view/battle_summary.rs`, `view/help.rs`, `agents/loadout.rs`, `program_text/instructions.rs`, `xtask/src/main.rs` |
| A field nothing read: `handsfree::Read.seeds_given` | `crates/hh-sim/src/handsfree.rs` |
| Three helpers each written twice, now one home each: `norm` (`program_text`), `name(id)` (`view.rs`), `capitalize` (`view/numbers.rs`) | `program_highlight.rs`, `view/projects.rs`, `view/requires.rs`, `view/stock.rs`, `view/swarm.rs` |
| The second sim-only override, `battle::set_override`, unnamed among the core's no-I/O exceptions | `docs/architecture.md` |
| "the takeover strip" (gone in 415) in two comments and a doc | `web/src/style.css`, `web/src/ui/common.tsx`, `web/SCREEN.md` |
| No index of nav id to component file (414) | a comment on `App.tsx`'s `Panel` |
| `?seed=N` named nowhere in the docs | `web/README.md` |

## Tools the earlier notes asked for

- `python scripts/prose.py import FILE --dry-run`: reports what an import would do and
  writes nothing (419 and 422 each copied `content/` and the script to `out/` to try one).
- `python scripts/prose.py export --nonempty FILE`: the export without its empty strings
  (75 bare headings today).
- `hh-sim effect-lines`: each project's, research item's, Earth Tech row's (parts and
  add-ons too), Cortex talent's and wave achievement's description beside the effect lines
  the engine prints on its card (517 lines today), for the "no description repeats a printed
  effect line" check (docs/rulings/ui-cards.md). Buildings are left out: their lines depend
  on the game.
