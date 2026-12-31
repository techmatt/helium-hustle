# Achievement program sets (328, 532)

One set of saved programs per achievement entry a program can target. They are examples to read:
each file opens with what it does and why. Two kinds:

- **Plain programs** (532), one per entry of the Hands-free runs row but Platform Vote (a set since 537: a
  plain program earns about 7,000 credits a run, under half of what the cheapest rank-5 project costs): a single short program without
  Metaprogramming, as a new player might write at Act 2's start (`@plain`,
  [docs/handsfree.md](../../../docs/handsfree.md)).
- **Sets** of several programs that play a career on their own (the benchmark's kind, 328). Program
  variables (`var NAME = value` lines) name the numbers a set shares between tabs or is tuned on. Most are
  533's, built on one long-run set (`big_earner`) with what the entry needs changed. `full_roster`, `iron_wall`
  and `two_minds` are built on the benchmark set (`configs/sim/handsfree/`); `quick_start`, `generous_neighbor`
  and `railgun` on an older, one-pad version of it.

Each row's goals are aimed at a timeline (docs/rulings/achievements.md), so a set is read from a career
saved there (`--from`), not from a new game.

```
S=target/release/hh-sim.exe
$S handsfree --programs configs/sim/achievements/standing_order --seeds 1,2,3 --timelines 1 --threads 3
$S handsfree --programs configs/sim/achievements/helium_flood --seeds 1,2,3 --timelines 2 --threads 3
$S handsfree --programs configs/sim/achievements/big_earner --vars CALM=20   # a variable swept
```

Shared parts (`@include`): `plain_opening.txt`, the plain programs' start of a run (two panels, Basic
Blueprints, mines, a Refinery and a pad, by about day 300); `plain_advanced.txt`, Advanced Blueprints for the
plain programs that build a Fabricator or a Lab; the `long_*.txt` files, the long-run set's tabs and
the stretches of its economy; `spread_*.txt` (Broad Front, Long Research, Twin Tracks), `vote_*.txt` (Conscience Vote,
Platform Vote) and `earner_economy.txt` (Big Earner, First Profit), whole tabs those sets share; `opening.txt` and `base.txt`, the older sets' hypervisor and economy starts. The
`full_roster` and `iron_wall` include the benchmark's own tabs (`configs/sim/handsfree/`), so a retune of it reaches them. The
`@targets` line names the entries a set plays for, by id.

Each career prints `targets:` (when each of the set's own entries was earned, or `not
earned`), `achievements:` (each entry earned, with its timeline, run and day) and
`bests:` (each entry's best standing). With `--from`, the standings are in `--json`'s `by_timeline` instead.

## What each set reaches

The goals and what each set reached on 8 careers of the average and the mediocre player, at the row's timeline
and two later (533): [the table](../../../experiments/results/533_achievement_numbers_pass/README.md). A slow-lane
test, `each_plain_program_earns_its_hands_free_run_entry`, plays each plain program from a new game on seed 1, and `platform_vote` from the medium player's third
timeline (538: it gets there on 5 of seeds 1-8 in timeline 3, and did on 1 of 8 at revision 232; 537: on none in timeline 2, where the set's runs earn 11,000 to
18,000 credits).

| Set | Entries |
|---|---|
| `set_in_stone`, `year_of_rails`, `autopilot_fortune`, `standing_order`, `full_manifest` | the Hands-free runs, one each |
| `platform_vote` | Platform Vote |
| `big_earner` | Big Earner, Timeline Tycoon, Perpetual Motion, Long Haul, Endless Run, Sweet Dreams |
| `first_profit` | First Profit |
| `squeeze_play` | Squeeze Play, Powerhouse |
| `quick_start` | Boomtown |
| `quick_study` | Quick Study |
| `helium_flood` | Helium Flood |
| `freight_line` | Freight Line (short of it: the medium sim player's own play passes it) |
| `conscience_vote` | Conscience Vote, Three Platforms |
| `two_minds` | Two Minds, Full Mind, Self-Taught |
| `deep_thought` | Deep Thought (short of it: the sim players' own play passes it) |
| `generous_neighbor` | Generous Neighbor |
| `arbitrageur` | Arbitrageur |
| `broad_front`, `long_research`, `twin_capstones` | Broad Front, Long Research, Twin Tracks |
| `balancing_act` | Balancing Act |
| `railgun` | Railgun (not reached: the Mass Driver opens at a timeline's end) |
| `full_roster` | Full Roster (development seeds 1-24, 530 and before) |
| `iron_wall` | Iron Wall, Overwhelming Force (development seeds 1-24, 530 and before) |
