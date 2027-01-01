# 658: Warn Earth, slower alert, flatter yards, ship prices in their rows

Rules revision 292. The rules: [production.md](../../../docs/rules/production.md),
[commands.md](../../../docs/rules/commands.md), *Warn Earth*. The browser check: [check.mjs](check.mjs).

## Snapshot

A readout, not tuned on. Farmed `timelines --timelines 2 --player P --ideology nationalist --json`, seeds 9023-9046,
main at d1b73360 (291) against this item (292). No player uses Warn Earth yet, and the change is everything in the item
together, so no cause is named for one part of it. Each cell: main's mean, then the paired difference and its SE.

| Measure | Casual t1 | Casual t2 | Medium t1 | Medium t2 | Skilled t1 | Skilled t2 |
|---|---|---|---|---|---|---|
| alert, a timeline's mean % | 77.3 -12.8 (0.05) | 85.9 -4.95 (0.13) | 79.7 -12.4 (0.05) | 89.5 -3.83 (0.14) | 79.3 -12.6 (0.06) | 88.9 -4.49 (0.19) |
| fleet strength at the arrival | 102 -13.7 (1.28) | 134 -12.4 (1.78) | 143 -15.3 (1.71) | 202 -8.14 (2.01) | 150 -19.7 (1.69) | 237 -13.0 (2.27) |
| Earth's ships | 10.8 -2.00 (0.00) | 14.2 -1.21 (0.12) | 12.9 -2.67 (0.10) | 18.0 -1.00 (0.06) | 12.7 -2.83 (0.08) | 17.7 -1.33 (0.14) |
| own ships | 1.17 -0.04 (0.13) | 2.17 -0.08 (0.15) | 3.67 +0.08 (0.15) | 6.58 +0.38 (0.22) | 4.54 -0.17 (0.18) | 10.2 -0.17 (0.27) |
| intel rank | 6.75 +3.25 (0.09) | 4.12 +0.25 (0.11) | 5.88 +1.62 (0.13) | 3.00 +0.00 (0.00) | 6.00 +1.79 (0.13) | 2.83 +0.08 (0.10) |
| wave 1 ratio | 0.57 -0.15 (0.01) | 0.84 -0.09 (0.01) | 0.83 -0.14 (0.01) | 1.34 -0.05 (0.01) | 0.86 -0.18 (0.01) | 1.59 -0.09 (0.02) |
| waves won | 0 | 0 | 0 | 1.67 -0.62 (0.10) | 0 | 2.50 -0.42 (0.12) |
| timeline won | 0 | 0 | 0 | 0 | 0 | 0.50 -0.42 (0.12) |
