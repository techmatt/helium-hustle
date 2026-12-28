# 540: the Foundation Grant stays first until its goods are paid

Every tier used to pay for the Foundation Grant first only until its credits were paid. Now it stays first until its goods are in
too (`first_project` in `generalist/projects.rs`). Rules are revision 234 on both sides; only the player differs.

`timelines --timelines 2 --ideology nationalist --json`, 12 careers a cell, paired by seed, read by 538's
[when.py](../538_project_costs_round_2/when.py). A project cell: careers that finish it, the median year (earliest to latest) and the
median run. Credits are the timeline's mean, the change against 539 with its SE. **538** and **539** on the first seeds are their kept reads.

## Seeds 7157-7168 (the stall was found on these)

| Player | Timeline | Side | Foundation Grant | Lunar Cartography | Credits |
|---|---|---|---|---|---|
| skilled | 1 | 539 | 12/12, 2167 (2156-2180), run 4 | 10/12, 2197 (2194-2208), run 6 | 270k |
| skilled | 1 | 540 | the same careers, to the byte | | 270k, 0 |
| skilled | 2 | 539 | 12/12, 2104 (2103-2104), run 1 | 12/12, 2117 (2115-2119), run 2 | 1186k |
| skilled | 2 | 540 | the same careers, to the byte | | 1186k, 0 |
| medium | 1 | 539 | 12/12, 2167 (2156-2180), run 4 | 9/12, 2197 (2194-2207), run 6 | 270k |
| medium | 1 | 540 | 12/12, 2167 (2156-2180), run 4 | 9/12, 2197 (2194-2207), run 6 | 270k, 0 |
| medium | 2 | 539 | 12/12, 2103 (2103-2104), run 1 | 12/12, 2114 (2105-2117), run 2 | 1140k |
| medium | 2 | 540 | 12/12, 2103 (2103-2104), run 1 | 12/12, 2114 (2105-2117), run 2 | 1138k, -2k (2) |
| casual | 1 | 538 | 12/12, 2156 (2156-2166), run 3 | never | 105k |
| casual | 1 | 539 | 12/12, 2165 (2156-2214), run 4 | never | 106k |
| casual | 1 | 540 | 12/12, 2156 (2156-2156), run 3 | 1/12, 2217, run 8 | 118k, +12k (6) |
| casual | 2 | 538 | 12/12, 2105 (2104-2115), run 1 | 10/12, 2171 (2137-2196), run 5 | 520k |
| casual | 2 | 539 | 12/12, 2109 (2104-2199), run 1.5 | 9/12, 2169 (2147-2198), run 5 | 429k |
| casual | 2 | 540 | 12/12, 2105 (2104-2112), run 1 | 11/12, 2152 (2139-2183), run 4 | 531k, +102k (47) |

Against 538, casual's timeline 2 reads +10k (SE 15).

## Seeds 7169-7180 (fresh)

| Player | Timeline | Side | Foundation Grant | Lunar Cartography | Credits |
|---|---|---|---|---|---|
| casual | 1 | 539 | 11/12, 2156 (2156-2216), run 3 | never | 104k |
| casual | 1 | 540 | 12/12, 2156 (2155-2156), run 3 | 1/12, 2216, run 8 | 111k, +7k (8) |
| casual | 2 | 539 | 12/12, 2111 (2104-2199), run 1.5 | 5/12, 2154 (2137-2166), run 4 | 340k |
| casual | 2 | 540 | 12/12, 2104 (2104-2113), run 1 | 9/12, 2163 (2146-2199), run 5 | 516k, +176k (62) |

Skilled (290k and 1175k) and medium (289k and 1160k) play the same careers on both sides, to the byte.

## The careers that stalled

Casual, timeline 2: the year the Grant is finished and the timeline's credits. The stall was commoner than 539's twelve seeds showed:
six of the fresh twelve. No career on either set stalls now: the lowest makes 463k.

| Seed | 539 | 540 |
|---|---|---|
| 7157 | 2116, 209k | 2104, 486k |
| 7160 | 2199, 93k | 2104, 551k |
| 7165 | 2116, 154k | 2104, 463k |
| 7169 | 2199, 91k | 2104, 487k |
| 7170 | 2176, 100k | 2104, 498k |
| 7172 | 2139, 124k | 2104, 482k |
| 7174 | 2116, 155k | 2104, 532k |
| 7177 | 2149, 149k | 2104, 498k |
| 7179 | 2149, 137k | 2104, 500k |

All nine missed Artificial Cognition in timeline 1 under 539; all 24 careers finish it there now. The Blueprint Archive is finished after the
Grant in every 540 career.
