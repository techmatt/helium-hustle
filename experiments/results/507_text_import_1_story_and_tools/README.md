# 507: batch 1 imported, and the text tools

- `imported.md`: the 24 lines of batch 1 that changed, as imported (Matt's verdict on
  [505's drafts](../505_text_draft_1_story/drafts.md)).
- `batches/`: batches 2-7, cut by `python scripts/text_batches.py` with a context line over the strings.
  Batch 7 is the engine's own sentences (`scripts/engine_text.py`), read only: a change to one is made in
  `crates/hh-core/src/view/`.

A drafter reads [the rule sheet](../../../docs/text-rules.md) and a batch, writes the changed words in the
form `python scripts/text_drafts.py --help` shows, and that script writes the drafts and the import file.

| Batch | Strings | Tokens | Of them context |
| --- | ---: | ---: | ---: |
| 2. economy | 213 | 5,300 | 656 |
| 3. programs | 134 | 4,980 | 226 |
| 4. world | 258 | 7,011 | 1,019 |
| 5. cortex | 167 | 3,533 | 200 |
| 6. career | 232 | 6,189 | 1,205 |
| 7. engine | 235 | 4,529 | |

Token counts are `text_sheet.tokens`' estimate.
