# 549: program tabs stay as they are across runs

Revision 240, against main 162e835e (239). The rule: [programs.md](../../../docs/rules/programs.md), *Across runs*, and
[programs-startup.md](../../../docs/rules/programs-startup.md).

## In the page

`check.mjs` (its header says how to run it; about 25 s): an edited Program A, a saved one, and an unapplied Text
draft, through a retirement by hand, a forced one and a fall.

## Quick paired check

Seeds 7271-7278, the same on both sides, one read: enough to see a break, not a balance read.

Hands-free (`handsfree --timelines 6`, and `--old-start --timelines 3`, which never opens Metaprogramming):

| | main | 549 |
|---|---|---|
| credits a run, timeline 2 on | 55,314 | 55,520 |
| fleet strength, timeline 2 on | 53.4 | 54.0 |
| mean wave 1 strength ratio | 0.443 | 0.448 |
| waves won | 0 | 0 |
| `--old-start` | | the same careers |

The sim players (`timelines --timelines 2 --ideology nationalist --json`), timeline 2, the difference paired by seed:

| player | credits, main | credits, 549 | difference (SE) | wave 1 ships | timelines won |
|---|---|---|---|---|---|
| skilled | 1,336K | 1,365K | +30K (15K) | 42.3 to 42.8 | 7 to 6 of 8 |
| medium | 1,339K | 1,320K | -19K (14K) | 36.4 to 36.3 | 0 to 0 |
| casual | 943K | 987K | +43K (43K) | 27.6 to 28.5 | 0 to 0 |

The players' own code is unchanged: they play otherwise because their tabs now hold lines from day 0. The
hands-free set changed with the rule (its shipper is seated after its earner loads), so its row is both together.
