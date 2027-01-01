# Seeds

The **seed ledger**: a read that must not be tuned on (a baseline, a confirming read) takes
fresh seeds: `python scripts/seeds.py next N` prints the next N; `--take` also moves *Next
free* past them (every seed below it counts as spent). The item adds its row here and gives its
range in its write-up. Before freezing a long read, every player and knob changed since its last full
dev career plays one. **Dev seeds** 1-3 are for development, on/off checks and the standing specs
(the standing specs start at 1).

**What played a seed:** `python scripts/seeds.py find SEED` prints every row that covers it, from this page
and [5291-6548](seeds-5291-6548.md); the older pages are prose: [4595-5290](seeds-4595-5290.md),
[0-4594](seeds-0-4594.md).

**A row** is one read: its seeds (`A-B`, or a list), the item, `RULES_REVISION`, its kind (*fresh* reads aren't
tuned on), the command and the sides compared. Newest last; a later item that plays spent seeds again adds
its own row. **T** below is `timelines --timelines 4 --ideology nationalist --json`, and `T3` the same with 3
timelines; a tier is its `--player`, "all tiers" skilled, medium and casual. `find` refuses a row it can't
read. When this page nears the docs cap, the item adding a row moves the oldest rows here to a new page
`seeds-<first>-<last>.md`, links it above and in [README.md](README.md), and adds it to `TABLES` in
`scripts/seeds.py`.

| Seeds | Item | Rev. | Kind | Command | Sides |
|---|---|---|---|---|---|
| 6549-6596 | 406 | 156 | fresh | `handsfree --timelines 8` | main's set against the catch-up's |
| 6597-6644 | 406 | 156 | fresh | T6, strong | main against the generalist's catch-up |
| 6645-6656 | 429 | | check | `hh-sim ab knob:min_gap 1,3 --timelines 2` | the lean watch against `--full-watch`: the same table |
| 6597-6620 | 433 | | tuning | T `--lean`, Nationalist and Humanist | knob arms, a tier each |
| 6657-6704 | 433 | | fresh | the same | all tiers, main 9056125117 against the new tiers |
| 6705-6728 | 436 | | fresh | `handsfree --timelines 8` | main c9d105e382 against one processor on Program A at a run's start |
| 6657-6680 | 447 | 172 | tuning | T, skilled | about 40 knob and Earth Tech number arms |
| 6729-6776 | 447 | 172 | fresh | T | skilled at 2371394c (before 444) and on 444's rules with the old and new player; medium, casual; Humanist and Rationalist on the first 24; arms near the pick |
| 6657-6680 | 448 | 173 | tuning | T, skilled | `grant` and `grant_idle` arms, `swarm_scale` 2 to 2.5 by `--battle-config` |
| 6777-6824 | 448 | 173 | fresh | T | skilled at 2371394c and as shipped, medium and casual as shipped |
| 6657-6680 | 449 | 174 | tuning | T, skilled | five talent orders |
| 6825-6872 | 449 | 174 | fresh | T `--lean` | all tiers, main 2f9f9578 against 449's tree |
| 4031-4042 | 483 | 194 | tuning | `timelines --timelines 4 --json` | the generalist, main 06b7de3f against 483's |
| 6873-6896 | 483 | 194 | fresh | the same | the same, after its last player change |
| 6657-6704 | 484 | 194 | tuning | T, every ideology | about 150 player, knob and number arms |
| 6897-6944 | 484 | 194 | fresh | the same | every tier and ideology, main 6ebb4c4c against 484's players |
| 6945-6968 | 484 | 194 | fresh | `handsfree --timelines 8 --json` | the sets, tuned on 1-24 |
| 6657-6680 | 498 | 206 | tuning | T, every ideology | about 100 player arms, talent pairs |
| 6969-7016 | 498 | 206 | fresh | the same | every tier on the Nationalist, skilled on the others, main 8562f564 against 498's players; every good's base price ×0.8 on them |
| 7017-7040 | 501 | 209 | fresh | T | every tier, and medium and skilled with 501's player changes |
| 193001-193300 | 501 | 209 | checkpoints | `checkpoints make --find` | the debug checkpoints' career |
| 6657-6680 | 519 | 218 | tuning | T, every ideology | about 90 player arms |
| 6681-6704 | 519 | 218 | tuning | the same | its closest calls again |
| 7041-7088 | 519 | 218 | fresh | the same | skilled and medium on every ideology, casual Nationalist, main 2ee19a9c5f against 519's players |
| 7089-7100 | 532 | 228 | fresh | `handsfree --timelines 8 --json` | the shipped set |
| 7101-7108 | 533 | | tuning | careers saved at each timeline's start, `handsfree --from` | medium and casual: achievement goals, tuned and read |
| 6657-6680 | 537 | 232 | tuning | T, every ideology | about 40 player arms on skilled and medium |
| 7109-7156 | 537 | 232 | fresh | the same | skilled and medium on every ideology, casual Nationalist, f00725af against c6ed4cfb; ddd220a6 Nationalist |
| 7109-7120 | 537 | 232 | projects | its `worth.py`, from careers saved at timelines 2 and 3 | each project funded at three times against never |
| 7157-7168 | 538 | 233 | fresh | T2 | all tiers, 53b1cc2f against the branch and `want_project=2` |
| 7157-7168 | 539 | 234 | third side | T2 | all tiers; casual and skilled with one price put back |
| 7157-7168 | 540 | | check | T2 | the Grant first until its goods are paid |
| 7169-7180 | 540 | | fresh | T2 | all tiers, cc81e67c against the branch |
| 7181-7192 | 541 | 235 | fresh | T2 | all tiers, 7a90f781 against 1ed8b12d |
| 7193-7204 | 542 | 236 | fresh | T | all tiers, 76296461 against the branch |
| 7205-7216 | 544 | 237 | fresh | T; `generalist --tiers skilled,medium,casual` | afa464a3 against 2fafae0d, d5a89834 and the branch |
| 6657-6704 | 545 | 237-238 | tuning | T4 to T10 `--stop-won` | about 60 player, `swarm_scale`, heavy and launch bonus arms |
| 7217-7264 | 545 | | fresh | the same | all tiers, 0d743639 against the branch, the old players, deep and broad arms |
| 7271-7278 | 549 | 240 | check | T2; `handsfree --timelines 6`; `handsfree --old-start --timelines 3` | all tiers, 162e835e against the branch |
| 6657-6680 | 550 | 241 | tuning | T4 to T10 `--stop-won` | about 10 `swarm_scale` and player arms; 6657-6659 also `handsfree --timelines 4` on the ship sets |
| 7279-7290 | 550 | 241 | fresh | T | all tiers, be819670 against the branch and the old players |
| 6657-6680 | 551 | 241-242 | tuning | T4 to T10 `--stop-won` | about 40 `swarm_scale`, price and player arms; 6657-6662 also 24 timelines and commands against Loads |
| 6681-6704 | 551 | 241-242 | tuning | the same | its shipped numbers on more careers |
| 7291-7338 | 551 | 242 | fresh | the same, casual T12, the others T6 to T8 | all tiers and both specialists, `swarm_scale` 7.7 |
| 7339-7386 | 551 | 242 | fresh | the same | the same at the shipped 7.5 |
| 7387-7398 | 555 | 243 | fresh | T | all tiers, dce9c3b9 against the branch |
| 6657-6704 | 559 | 245 | tuning | T8 `--stop-won` | all tiers, 9a90bad1 against two sizes of arrival wave 3 |
| 7399-7446 | 559 | 245 | fresh | the same | all tiers, 9a90bad1 against the branch |
| 6657-6680 | 562 | 247 | check | T3, medium | 550's Aerospace order, three arms |
| 6657-6680 | 574 | | tuning | T3, medium and skilled | about 40 engine, Promote and price arms |
| 7447-7494 | 574 | | fresh | T3; T8 (skilled T4) `--stop-won` | all tiers, e6322b17 against the branch |
| 6657-6680 | 576 | 252 | tuning | T3 | medium and skilled, about 30 `--set`, `--content-set` and knob arms, and casual |
| 7495-7542 | 576 | 252 | fresh | T3 | today's Promote against the recommended one and those either side |
| 7447-7470 | 576 | 252 | waves | as 574's waves | the recommended Promote, paired with 574's |
| 1-40 | 596 | 262 | tuning | `fleets_read` (hh-core `tests/scouts.rs`) | scouts alone, fleets 1-16: main fdc51a3e against three fire rates |
| 7543-7742 | 596 | 262 | fresh | the same | main against the shipped 0.0032; `read` too on 7543-7582 |
| 7743-7790 | 598 | 263 | fresh | T3, medium and skilled; T with 6 timelines, casual | base a90f1637 (262), every timeline from 2120, then talent points ×1.5 too, then the players' pace counted from 2120 (not kept) |
| 7791-7814 | 599 | 264 | fresh | T3 | all tiers, 28f92663 (263) against the branch: intel ×1.14 a rank and no added ships |
| 7815-7862 | 600 | 264 | fresh | `--timelines 4`, medium and skilled; T with 6 timelines, casual | base e4c7bc16 (264) against cheaper ships (`ship_price_mult` 2.04), busier yards (`production_base` 750, `production_growth` 30) and both, by `--config` |
| 7815-7838 | 601 | 265 | tuning | T3 | all tiers, about 30 arms of the new players' parts; 7815-7826 with talent points at a fifth of their price |
| 7863-7910 | 601 | 265 | fresh | T with 4 (skilled), 6 (medium) and 8 (casual) timelines | the players of c2545193 against the new ones; 7863-7886 skilled as Humanist and Rationalist, T3 |
| 7863-7886 | 601 | 265 | tuning | `--stop-won` | the new players under three levers, by config: yard output, ship price, the waves |
| 7911-7958 | 602 | 266 | fresh | `timelines --timelines 2 --ideology nationalist --json`, all tiers | main 8385e6d1 (and with last credits worth nothing) against 602's rules with 601's players and with its own |
| 6657-6664 | 602 | 266 | tuning | the same, local | what strength is worth to the players while no ship can open: its old price or none |
| 7959-8006 | 604 | 267 | fresh | `timelines --timelines 2 --ideology nationalist --json`, all tiers; `generalist` (Act 1) | main 17b1af43 (with the short-days counter) against the pay order, and an arm with Fabricators first in row 5 |
| 8007-8054 | 604 | 267 | fresh | T, every ideology; `handsfree --timelines 8 --json` on the first 24 | the same two; the arm hands-free |
| 8007-8150 | 604 | 267 | fresh | `generalist` (Act 1) | the same two |
| 8151-8198 | 606 | 269 | fresh | T3, all tiers | main 9c0ea547 against Earth's share of unspent new science with the old players, then with the new |
| 8199-8246 | 606 | 269 | fresh | `timelines --timelines 3 --json`, Rationalist and Humanist, all tiers | the same three; Humanist without the new players |
| 8247-8294 | 608 | 271 | fresh | T with 4 (skilled), 6 (medium) and 8 (casual) timelines | main 895aa92c against part 1 (the scouts), parts 1 and 2 (A Ship of Your Own's science), then the ship price 1.5 |
| 8295-8494 | 608 | 271 | fresh | `scouts::default_read` (hh-core) | timeline 1's Earth with no help, Earth's fire 0.0016 |
| 1-120 | 608 | 271 | tuning | `scouts::default_read` | the same over nine rates of fire |
| 6657-6704, 7863-7958 | 608 | 271 | tuning | T with 4 timelines, medium | the ship price, 1.1 to 1.8, by config |
| 8639-8686 | 613 | 274 | fresh | T3 | all tiers, main 9c9f3b9b (273; its recorder commit) against 8,000-energy prices, the Treaty selling first and the Uplink's +1 |
| 8687-8734 | 614 | 275 | fresh | T with 2 timelines; `handsfree --timelines 8 --json` on 8687-8710 | all tiers, main 6e59e13f (274) against `energy` read as the Resources panel shows it; the hands-free set also at `ENERGY_FLOOR=0` |
| 8735-8782 | 618 | 277 | fresh | T with 4 timelines (skilled, medium) and 3 (casual), native | the generalist pricing a credit of the Microwave Receiver's saving at 20 credits, then at 1 |
| 8831-8854 | 619 | 277 | tuning | `handsfree --timelines 8 --json` | about 15 arms of the hands-free set, most on `ENERGY_FLOOR=0`: `RICH`, Refineries, Batteries, the energy gates |
| 8783-8830 | 619 | 277-278 | fresh | the same | the hands-free set, main 09986b0b against the retuned set |
| 8783-8794 | 622 | 279 | check | the same, native | main 09986b0b's hands-free set on the later rules: the same careers |
| 8879-8974 | 625 | 280 | fresh | `timelines --timelines 2 --player casual\|medium\|skilled --ideology nationalist --json` | a snapshot of each tier's first two timelines: ships by Earth Tech's classes, wave 1 at 1.3 times |
| 7815-7838 | 657 | 291 | tuning | T3, every ideology | about 60 arms: Dream's processors and start, Gardens, retiring sooner, talent orders, ranks, Earth Tech, the Uplink, a ship's goods; T4 medium and T3 skilled at two ship prices by `--config` |
| 8975-9022 | 657 | 291 | fresh | T4 | all tiers as the Nationalist, 23532220 (main's players) against 18dded45; 8975-8998 T3 every tier as the Humanist and the Rationalist, and the skilled Humanist at one and three Dreams |
| 9023-9046 | 658 | 292 | fresh | `timelines --timelines 2 --player casual\|medium\|skilled --ideology nationalist --json` | a snapshot of each tier's first two timelines against d1b73360 (291): slower alert, flatter yards |
| 7815-7862 | 659 | 292 | tuning | `timelines --timelines 2` to `4 --plan ... --json`, skilled and medium | about 80 arms: each objective's ideology and knobs, 15 orders, Warn Earth's count and margin, early rank 3, evened runs; the record formulas by `--set` |
| 9047-9094 | 659 | 292 | fresh | the same | the best orders against Fleet throughout; on 9047-9070 the arrival in 2194 and 2206, and Warn Earth on each ideology; three ship prices, medium and skilled, by `--content-set` |
| 9095-9142 | 659 | 292 | fresh | `timelines --timelines 4 --json`, all tiers | the final read at 2852c248: each tier's plan against Fleet throughout |

Next free: 9143
