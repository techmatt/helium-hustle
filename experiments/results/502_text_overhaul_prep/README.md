# 502: prep for the Act 1-2 text overhaul

What the drafting items read, and what the text measured on Dec 26 (revision 210). The rules are
[docs/text-rules.md](../../../docs/text-rules.md); the tools' commands are in
`python scripts/prose.py` (no arguments) and `scripts/text_check.py`'s docstring.

- `unreviewed_act1_2.md`: every unreviewed string of Acts 1 and 2, compact form, names left out.
- `batches/`: the same strings cut into the six batches below.
- `measure.py`: writes the batches and prints both tables.

These are snapshots: `prose.py export --unreviewed --compact --only <ids> FILE` gives today's text.

## By screen

Acts 1 and 2, names left out, reviewed strings included (three quest payoffs). Tokens are an
estimate (`text_sheet.tokens`: about 3.7 characters a token here; no tokenizer is installed), "Full"
the strings with the full export's heading and fingerprint each. The whole `content/prose.md`,
names and Acts 3-5 in, is about 57,000.

| Screen | Batch | Strings | Words | Full, tokens | Compact, tokens | Flags |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Story, Act 1 | 1 | 39 | 1,358 | 2,561 | 2,110 | 8 |
| Story, Act 2 | 1 | 49 | 1,106 | 2,409 | 1,839 | 0 |
| Scenes and big beats | 1 | 32 | 1,643 | 2,951 | 2,519 | 0 |
| Buildings and Resources | 2 | 81 | 738 | 2,704 | 1,621 | 1 |
| Commands | 2 | 38 | 408 | 1,378 | 820 | 0 |
| Research | 2 | 24 | 248 | 838 | 508 | 2 |
| Projects | 2 | 46 | 636 | 1,830 | 1,243 | 0 |
| Launch Pads | 2 | 23 | 162 | 767 | 452 | 0 |
| Programs, Variables, Library | 3 | 134 | 2,891 | 6,558 | 4,730 | 3 |
| Adversaries and ATLAS | 4 | 58 | 540 | 2,004 | 1,212 | 0 |
| Ideologies | 4 | 25 | 256 | 979 | 647 | 0 |
| Earth Tech | 4 | 83 | 731 | 2,992 | 1,774 | 2 |
| Space and the battle | 4 | 84 | 880 | 3,152 | 2,005 | 1 |
| Cortex | 5 | 167 | 1,529 | 5,776 | 3,333 | 2 |
| Timeline and Retirement | 6 | 68 | 609 | 2,404 | 1,494 | 0 |
| Achievements | 6 | 52 | 502 | 1,824 | 1,042 | 0 |
| Story and Stats panels, Recent Activity | 6 | 37 | 243 | 1,169 | 652 | 0 |
| Menu, saves and notices | 6 | 75 | 924 | 2,833 | 1,814 | 3 |
| Term help cards | 4 | 8 | 251 | 480 | 378 | 0 |
| **All** | | **1,123** | **15,655** | **45,609** | **30,193** | **22** |

## Batches

| Batch | File | Strings | Read: strings | Read: card lines | Read, with the sheet | Written, a third to all changed |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1. Story and scenes | `batches/1_story.md` | 117 | 6,333 | 0 | 8,885 | 2,111-6,333 |
| 2. Economy panels and cards | `batches/2_economy.md` | 212 | 4,620 | 583 | 7,755 | 1,540-4,620 |
| 3. Programs | `batches/3_programs.md` | 134 | 4,730 | 0 | 7,282 | 1,576-4,730 |
| 4. Earth, adversaries, Space | `batches/4_world.md` | 258 | 5,992 | 176 | 8,720 | 1,997-5,992 |
| 5. Cortex | `batches/5_cortex.md` | 167 | 3,333 | 0 | 5,885 | 1,111-3,333 |
| 6. Career screens, Menu and saves | `batches/6_career.md` | 232 | 4,984 | 27 | 7,563 | 1,661-4,984 |

"Card lines" are the effect lines `hh-sim effect-lines` prints for the batch's cards, which rule 13 needs.

**A batch, one session:** read the rule sheet and the batch's file, write only the changed lines (the
compact form, so `import --unstamped` takes them), run `text_check.py --draft`, and hand Matt old
beside new. **Budget: about 20,000 tokens a batch** (6,000-9,000 read, 2,000-6,000 written, the rest
thinking and the old-and-new table), so about 120,000 for all six. That is a guess to correct after the first
batch, and it leaves out what a session costs before it starts (its instructions) and re-reading its
own context each turn, which is why a batch is one session and few turns.

**Order:** 1 first and alone, since its voice is the hardest to judge and sets the model; then 2 and 4 (cards and
the panels beside them), 3, 6, and 5 last: 70 of the Cortex's 166 strings are terse effect texts that
few rules touch. 5 can join 2 if fewer sessions matter more than small ones.

After Matt's verdict: `import --unstamped` the lines he takes, then `prose.py reviewed` on the batch's
file exported again, so the strings he left as they were are marked too.
