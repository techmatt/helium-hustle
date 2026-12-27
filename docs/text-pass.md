# Running a text pass

A text pass reads the player-facing text that is new or changed since Matt last judged it, drafts
better lines by [text-rules.md](text-rules.md), and imports the ones he accepts. It takes two items: one
drafts, one imports after his verdict. Each script's `--help` has its forms and flags.

## 1. Draft

One session, no subagent, about 10 minutes for 1,200 strings (508).

1. `python scripts/text_batches.py experiments/results/<item>/batches` writes only what is unreviewed: up to
   six files of `content/` strings by screen, and a seventh with the engine's own sentences and an example
   of each (not its one- and two-word labels, nor the program editor's messages: `engine_text.py --help`). It builds `hh-sim`, and batch 7 plays careers for its examples (about a minute).
   After a rule changed, also `prose.py export --unreviewed --rules N --compact FILE` and
   `engine_text.py FILE --unreviewed --old-sheet`.
2. **Read** text-rules.md, `text_drafts.py --help` and the batches. **Skip** `content/prose.md`, the older
   drafts and reports, and `docs/rulings/`: 508 spent about a third of its reading there. The batch says
   where a string shows, what its card already prints (rule 13) and which words are Matt's own (`FIXED`).
   Look up a rules page only to check a fact you doubt.
3. Write the changed words, and only those, to `experiments/results/<item>/edits/*.md`. One pattern over
   several strings is one number.
4. `python scripts/text_drafts.py <edits> --read <batches> --out experiments/results/<item>`, then
   `python scripts/text_check.py --draft <new_texts.md>` and
   `python scripts/prose.py import --unstamped --dry-run <new_texts.md>`.
5. Read `drafts.md` once, cold, and fix what reads badly. Matt gets `drafts.md`: numbered changes, and
   the lines left for his call. Import nothing.

Item prompts should say to skip the diff review: that second read does its work.

## 2. Import

1. Compare `git log` since the draft for items that touched the same strings. `text_drafts.py` refuses a
   batch whose strings read otherwise now, but `import --unstamped` does not: it would put the old text back.
   For a string that moved, start from today's text and make the accepted change to it.
2. `python scripts/text_drafts.py ... --refuse <numbers>` writes the files without the refused lines. Put
   Matt's own wordings in, and add those strings to `scripts/text_fixed.json`.
3. `python scripts/prose.py import --unstamped <new_texts.md>`.
4. `by_hand.md` by hand: engine sentences in `crates/hh-core/src/view/`, a `panels.json` row that loses a
   placeholder (its `vars`, and the call in `web/src`). Grep `crates/`, `web/` and `docs/` for the old words:
   tests quote them.
5. `python scripts/design_tables.py`, `python scripts/set_golden.py`, `python scripts/prose.py export`, then the
   test lanes (CLAUDE.md, *Working rules*: engine sentences are Rust, so they need the full run).
6. Mark everything Matt judged, kept lines too:
   - `prose.py reviewed <new_texts.md>`, without the strings he hasn't seen in their present wording;
   - `prose.py reviewed --only <ids>` for by_hand.md's `panels` rows;
   - `prose.py reviewed <batch>` for each batch of `content/` strings: it marks the kept and refused ones;
   - `engine_text.py reviewed <batch 7>` for the kept engine sentences. A reworded one isn't in that file: mark it
     with `engine_text.py reviewed --all` if nothing else in the source is new, else from a fresh
     `engine_text.py FILE --unreviewed --no-examples` cut to the judged lines.
7. `prose.py check` passes, `prose.py export --unreviewed --compact FILE` holds only what no one has judged, and
   `text_check.py --all` is clean but for `scripts/text_check.json`'s exceptions.
   `scripts/warning_checks.py` names an exception in `scripts/effect_audit.json` that a cut description left behind:
   remove it.

## What it cost

Dollars are conductor's figures; tokens are the two reports' own, their splits approximate.

| | 505: story | 508: everything else |
| --- | ---: | ---: |
| Strings read | 117 | 1,239 |
| Changed | 21 | 136 |
| Rules, tool docs, older reports | ~8,500 tokens | ~70,000 |
| Batches | ~6,300 | ~43,000 |
| Lookups | ~13,000 | ~48,000 |
| Drafting | ~4,700 | ~40,000, thinking included |
| Second read | ~4,700 | ~20,000, fixes included |
| Review subagent | ~96,800 | none |
| Whole item | $2.71, of it $1.69 the review | $4.22 |
| Per changed string | $0.13 | ~$0.03 |

**One session without a review subagent was about four times cheaper per changed string.** 505's review did
catch a lost fact and a wrong claim; 508's cold second read did that job. 505 also staged first, reading
everything in a session that could write nothing.
