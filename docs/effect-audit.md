# The effect audit

One command that lists every effect the content grants and flags the ones that look like
mistakes: an effect that changes nothing, a card whose words disagree with its data, a key
nothing reads. It warns and never fails a build.

## Run it

```
python scripts/effect_audit.py              # the table, then the flags
python scripts/effect_audit.py --flags      # the flags alone (`no flags` when clean)
python scripts/effect_audit.py --excepted   # the flags, the excepted ones too (marked)
python scripts/effect_audit.py --rows FILE  # a saved `hh-sim effect-rows` dump, nothing built
```

It builds the test lanes' `hh-sim` (seconds after `cargo test-fast`) and reads
`hh-sim effect-rows`, which is JSON: `cards` (a source each, with its rows) and `keys` (each
modifier and talent key, with what reads it). The flag kinds and the table's line format are
in the script's docstring (`--help`). With `--rows` only the rows come from the file: the
key, kind and name checks read this tree's `content/` and `crates/hh-core/src`.

`python scripts/warning_checks.py` runs the same flags as its `effects` kind when the branch
touched `crates/hh-core/`, `content/`, `configs/baseline.json`, `configs/battle.json` or the
audit itself (`--all`: always; `--no-effects`: never). Each flag prints as
`effects: <kind>: <source>: <text>`, and an item that adds one fixes it or excepts it in that
same item.

`scripts/design_tables.py` reads the same rows for the engine's wording in the design tables
([tables/](tables/README.md)); its `tables` warning also stops with `--no-effects`.

## What it covers

A card per source, a row per effect: projects, research, Earth Tech (rows, parts, add-ons
and track levers), Cortex talents, buildings, commands, quests and events, achievements
(their rows and the wave achievements), and each ideology's ranks and passive (Focus's share
per rank aside: every axis's ranks sum into it). `kind-unused` also covers the gates: a condition,
requirement, visibility or trigger kind no row uses.

Not covered, and read by hand when their text changes: text with no effect data beside it
(`content/panels.json`, story pages, help). A description that repeats its card's lines is the
text check's (`scripts/text_check.py`, rule 13).

A row's `before -> after` is filled only when the base is one content number (a command's
boredom, a building's output). A base that lives in a config or a formula is not looked up:
its row shows the factor or amount alone, and `no-change` and `zero-base` see only the
factor. The shown text is the engine's own (`hh_core::view`): the card's effect line, its
sentence (a project's completion popup draws the card's), and a project reward's line in
Stats (`stats:` in the table).

## Reading the table

The table is for a reader as much as for the flags: scan it for what no rule catches (a
card that names the wrong building, a reward that names something already open). The first
audit's table and findings are in
[experiments/results/428_effect_audit](../experiments/results/428_effect_audit/README.md).

## Add an exception

An intentional flag goes in `scripts/effect_audit.json`:

```json
{"kind": "duplicate", "source": "research:ice_extractor_tuning", "why": "..."}
```

- `kind` and `source` are the flag's own, as printed.
- `match`, a piece of the flag's text, is needed only when one source has several flags of
  one kind.
- `why` cites the ruling or the item that makes it intentional. A flag waiting on Matt reads
  "Matt's call, NNN report" and the exception goes when he answers.

An exception that matches no flag is itself flagged (kind `exception`), so a fixed card's
exception does not linger.

## Add a flag kind

A kind is a generator in `scripts/effect_audit.py` that takes the dump and yields
`(kind, source, text)`; add it to `KINDS` and to the docstring's list. Keep the text stable
and short, since exceptions match on it.

If the kind needs a fact the dump lacks, add it to a row in
`crates/hh-sim/src/effect_rows.rs` (a `Row`'s `before`, `after`, `unit`, `shown`, `also`),
never by reading content a second way in Python: the row is what the reader sees too. A new
source kind (a new content file that grants effects) is a new block of cards in
`effect_rows.rs`'s `dump`; its test, `effect_rows_covers_every_kind_of_source` in
`crates/hh-sim/tests/cli.rs`, lists the source kinds it expects.

Drop a kind that only makes noise. Tune one before excepting many of its flags: an
exception is for one intentional card, not for a rule that misreads a pattern.
