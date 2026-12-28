# 539: the two starter projects at 6,000 credits

538's table again, with a third side. `timelines --timelines 2 --ideology nationalist --json`, seeds 7157-7168, 12 careers a
cell, paired by seed, played by 538's [when.py](../538_project_costs_round_2/when.py). A project cell: careers that finish it, the
median year (earliest to latest) and the median run. Credits are the timeline's mean, the change against 232 with its SE.

- **232** (main at 53b1cc2f) and **538** (revision 233 as shipped): 538's kept reads, not replayed.
- **539:** revision 234. Only the credits of the Foundation Grant (10,000 → 6,000) and the Blueprint Archive (12,000 → 6,000) differ from 538.

| Player | Timeline | Side | Foundation Grant | Lunar Cartography | Credits |
|---|---|---|---|---|---|
| skilled | 1 | 232 | 12/12, 2168 (2157-2180), run 4 | never | 311k |
| skilled | 1 | 538 | 12/12, 2181 (2168-2205), run 5 | 1/12, 2219, run 8 | 124k, -187k (21) |
| skilled | 1 | 539 | 12/12, 2167 (2156-2180), run 4 | 10/12, 2197 (2194-2208), run 6 | 270k, -41k (25) |
| skilled | 2 | 232 | 12/12, 2104 (2103-2104), run 1 | 12/12, 2150 (2142-2170), run 3 | 1291k |
| skilled | 2 | 538 | 12/12, 2104 (2104-2152), run 1 | 10/12, 2125 (2118-2131), run 2.5 | 940k, -351k (99) |
| skilled | 2 | 539 | 12/12, 2104 (2103-2104), run 1 | 12/12, 2117 (2115-2119), run 2 | 1186k, -105k (26) |
| medium | 1 | 232 | 12/12, 2168 (2157-2180), run 4 | never | 307k |
| medium | 1 | 538 | 12/12, 2181 (2168-2205), run 5 | never | 119k, -188k (22) |
| medium | 1 | 539 | 12/12, 2167 (2156-2180), run 4 | 9/12, 2197 (2194-2207), run 6 | 270k, -36k (29) |
| medium | 2 | 232 | 12/12, 2104 (2103-2105), run 1 | 9/12, 2153 (2153-2178), run 3 | 1201k |
| medium | 2 | 538 | 12/12, 2105 (2104-2152), run 1 | 10/12, 2118 (2118-2128), run 2 | 936k, -265k (106) |
| medium | 2 | 539 | 12/12, 2103 (2103-2104), run 1 | 12/12, 2114 (2105-2117), run 2 | 1140k, -61k (18) |
| casual | 1 | 232 | 12/12, 2156, run 3 | never | 128k |
| casual | 1 | 538 | 12/12, 2156 (2156-2166), run 3 | never | 105k, -24k (4) |
| casual | 1 | 539 | 12/12, 2165 (2156-2214), run 4 | never | 106k, -22k (6) |
| casual | 2 | 232 | 12/12, 2105 (2104-2117), run 1 | never | 555k |
| casual | 2 | 538 | 12/12, 2105 (2104-2115), run 1 | 10/12, 2171 (2137-2196), run 5 | 520k, -34k (16) |
| casual | 2 | 539 | 12/12, 2109 (2104-2199), run 1.5 | 9/12, 2169 (2147-2198), run 5 | 429k, -126k (48) |

539 against 538, paired:

| Player | Timeline 1 | Timeline 2 |
|---|---|---|
| skilled | +146k (22) | +247k (93) |
| medium | +151k (25) | +204k (105) |
| casual | +1k (7) | -91k (52) |

## One price at a time

The same build with the other price put back to 538's by `--content-set`; credits against 538, paired.

| Arm | casual 1 | casual 2 | skilled 1 | skilled 2 |
|---|---|---|---|---|
| Grant at 6,000 only | -12k (4) | -149k (55) | +43k (5) | +180k (103) |
| Archive at 6,000 only | +7k (2) | -64k (42) | +11k (7) | +5k (24) |
| both (539) | +1k (7) | -91k (52) | +146k (22) | +247k (93) |

## Why casual loses in timeline 2

The mean loss is mostly three careers of twelve: seeds 7157, 7160 and 7165 make 209k, 93k and 154k against 496k, 529k and 554k in 538.
They are also the only three that don't finish Artificial Cognition in timeline 1; under 538 all twelve did. They carry that quest into
timeline 2, whose opening runs then last about 12 years, not 14.

It starts with the Grant finishing late in timeline 1 (2201, 2177 and 2214, against 2156 to 2166). Traced on seed 7165 with the
Grant at 10,000 and at 6,000 credits: the player puts the Grant first only until its credits are paid. At 10,000 that lasts through
its third run. At 6,000 the credits are in early in that run, and by day 810 the one project casual funds beside its quest is the Blueprint
Archive, and the Grant's goods are left to come in slowly. This is the sim player's rule (`first_project` in
`generalist/projects.rs`), not the price itself: a person can keep funding the Grant's goods.
