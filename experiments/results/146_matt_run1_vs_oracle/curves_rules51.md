Matt: his play record as played (matt.jsonl); oracle: oracle_rules51_trace.txt.

## First purchase (run day) and count bought in run 1

| Building | Matt first | Matt bought | Oracle first | Oracle bought |
|---|---|---|---|---|
| solar_panel | 71 | 8 | 60 | 7 |
| excavator | 156 | 7 | 110 | 6 |
| smelter | 166 | 4 | 120 | 4 |
| launch_pad | 281 | 2 | 184 | 2 |
| storage_depot | 210 | 6 | 264 | 5 |
| refinery | 339 | 2 | 473 | 4 |
| fabricator | 524 | 1 | 857 | 2 |
| research_lab | 571 | 2 | 1207 | 3 |
| data_center | 773 | 1 | 956 | 3 |
| ice_extractor | 888 | 3 | - | 0 |
| electrolysis | 906 | 1 | - | 0 |

## Matt's record by run day (credits held, credits earned this run, buildings owned)

| Day | Credits | Earned | Science | Regolith | Titanium | He-3 | Buildings |
|---|---|---|---|---|---|---|---|
| 191 | 142 | 760 | 8 | 20 | 15 | 0 | 7 |
| 391 | 144 | 1565 | 0 | 0 | 69 | 1 | 15 |
| 591 | 72 | 2235 | 20 | 0 | 70 | 0 | 18 |
| 791 | 200 | 3609 | 202 | 164 | 69 | 17 | 23 |
| 991 | 480 | 6074 | 312 | 354 | 73 | 33 | 32 |
| 1191 | 92 | 8655 | 12 | 0 | 119 | 197 | 34 |
| 1391 | 1512 | 11595 | 212 | 373 | 170 | 178 | 37 |
| 1491 | 572 | 13425 | 0 | 500 | 0 | 167 | 37 |
| 1571 | 20 | 14698 | 19 | 500 | 0 | 158 | 39 |

## Oracle credits held at its looks, by run day

| Day | 200 | 400 | 600 | 800 | 1000 | 1200 | 1400 | 1500 |
|---|---|---|---|---|---|---|---|---|
| Oracle credits | 90 | 53 | 143 | 23 | 163 | 244 | 620 | 633 |
| Matt credits | 142 | 144 | 72 | 200 | 480 | 92 | 1512 | 572 |

## Oracle state at a tick (`trace --at`)

| Tick | Credits | Science | Regolith | Titanium | He-3 | Buildings |
|---|---|---|---|---|---|---|
| 400 | 78 | 3 | 80 | 45 | 0 | 15 |
| 800 | 58 | 0 | 36 | 45 | 7 | 16 |
| 1200 | 294 | 0 | 90 | 18 | 0 | 28 |
| 1492 | 479 | 0 | 145 | 145 | 103 | 38 |
