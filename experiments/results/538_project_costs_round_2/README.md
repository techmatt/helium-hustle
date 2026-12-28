# 538: when the players finish the Foundation Grant and Lunar Cartography

`timelines --timelines 2 --ideology nationalist --json`, seeds 7157-7168, 12 careers a cell, paired by seed. Played locally by
[when.py](when.py). Each project cell: careers that finish it, the median year (earliest to latest) and the median run.
Timeline 1 joins the calendar at 2120, after Act 1's one run (run 1); timeline 2 starts at 2100. Credits are the timeline's mean,
the change against **before** with its SE.

- **before:** main at 53b1cc2f (revision 232).
- **rules:** revision 233 as shipped (the Grant at 500 titanium) with 232's players.
- **after:** revision 233 as shipped: every tier pays for the Grant first, and the judge counts Cartography's Regolith.

| Player | Timeline | Side | Foundation Grant | Lunar Cartography | Credits |
|---|---|---|---|---|---|
| skilled | 1 | before | 12/12, 2168 (2157-2180), run 4 | never | 311k |
| skilled | 1 | rules | 8/12, 2181 (2168-2193), run 5 | never | 109k, -202k (19) |
| skilled | 1 | after | 12/12, 2181 (2168-2205), run 5 | 1/12, 2219, run 8 | 124k, -187k (21) |
| skilled | 2 | before | 12/12, 2104 (2103-2104), run 1 | 12/12, 2150 (2142-2170), run 3 | 1291k |
| skilled | 2 | rules | 12/12, 2110 (2104-2150), run 1.5 | 8/12, 2135 (2130-2143), run 3 | 776k, -515k (121) |
| skilled | 2 | after | 12/12, 2104 (2104-2152), run 1 | 10/12, 2125 (2118-2131), run 2.5 | 940k, -351k (99) |
| medium | 1 | before | 12/12, 2168 (2157-2180), run 4 | never | 307k |
| medium | 1 | rules | 8/12, 2181 (2168-2193), run 5 | never | 107k, -200k (22) |
| medium | 1 | after | 12/12, 2181 (2168-2205), run 5 | never | 119k, -188k (22) |
| medium | 2 | before | 12/12, 2104 (2103-2105), run 1 | 9/12, 2153 (2153-2178), run 3 | 1201k |
| medium | 2 | rules | 12/12, 2116 (2104-2150), run 2 | 8/12, 2139 (2136-2150), run 3 | 805k, -396k (127) |
| medium | 2 | after | 12/12, 2105 (2104-2152), run 1 | 10/12, 2118 (2118-2128), run 2 | 936k, -265k (106) |
| casual | 1 | before | 12/12, 2156, run 3 | never | 128k |
| casual | 1 | rules | 12/12, 2166 (2156-2214), run 4 | never | 96k, -32k (4) |
| casual | 1 | after | 12/12, 2156 (2156-2166), run 3 | never | 105k, -24k (4) |
| casual | 2 | before | 12/12, 2105 (2104-2117), run 1 | never | 555k |
| casual | 2 | rules | 12/12, 2113 (2104-2187), run 2 | never | 410k, -144k (56) |
| casual | 2 | after | 12/12, 2105 (2104-2115), run 1 | 10/12, 2171 (2137-2196), run 5 | 520k, -34k (16) |

The judge's Regolith line alone (after, against the same build without it, paired): under 1k in timeline 1 for every tier; timeline 2
skilled +4k (11), medium +10k (11), casual -13k (14). It brings Cartography forward by about ten to twenty years in timeline 2.

## The Grant at 1,000 titanium: why it went back to 500

The first form had the Grant at 1,000 titanium, the prompt's number. Casual never finished it in either timeline, even paying for it
first (3 of 12 in timeline 2, run 9): of the four changes put back one at a time, only the titanium freed it (12 of 12 in both).

## What still costs skilled and medium their timeline 1

The arms below were played at 1,000 titanium with `--knobs want_project=2` (the Grant first) and one change put back at a time by
`--content-set`. For skilled 500 against 1,000 titanium read level (+0k, SE 3, and -10k, SE 19), so they stand for the shipped price.

| Arm, skilled | Grant, timeline 1 | Credits, timeline 1 | Credits, timeline 2 |
|---|---|---|---|
| base | 2181, run 5 | 124k | 950k |
| 3 panels | 2181, run 5 | +7k (4) | +197k (78) |
| Grant at 6,000 credits | 2166, run 4 | +45k (5) | +132k (89) |
| Grant with no Regolith | 2181, run 5 | +6k (4) | +66k (77) |
| Blueprint Archive at 6,000 | 2181, run 5 | +19k (12) | +17k (31) |
| the Grant's old costs and that Archive | 2167, run 4 | +131k (23) | +196k (94) |
| those and 3 panels | 2167, run 4 | +179k (21) | +332k (87) |

Before, most skilled careers ended timeline 1 with one or two runs of 130k to 230k after runs of 10k to 25k. The Grant's and the
Archive's dearer credits together put that take-off a run or more later, past the arrival.
