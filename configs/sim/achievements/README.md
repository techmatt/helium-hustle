# Achievement program sets (328, 532)

One set of saved programs per achievement entry a program can target. They are examples to read:
each file opens with what it does and why. Two kinds:

- **Plain programs** (532), one per entry of the Hands-free runs row: a single short program without
  Metaprogramming, as a new player might write at Act 2's start (`@plain`,
  [docs/handsfree.md](../../../docs/handsfree.md)). They set those entries' numbers.
- **Hands-free sets** (328): several programs that play a career on their own from Act 2 (the
  benchmark's kind). Program variables (`var NAME = value` lines) name the numbers a set shares
  between tabs or is tuned on. `full_roster`, `iron_wall` and `two_minds` are built on the benchmark
  set (`configs/sim/handsfree/`), with its opening and three-pad economy; the others on an older,
  one-pad version of it. Each changes what its entry needs.

```
S=target/release/hh-sim.exe
$S handsfree --programs configs/sim/achievements/standing_order --seeds 1,2,3 --timelines 1 --threads 3
$S handsfree --programs configs/sim/achievements/helium_flood --seeds 1,2,3 --timelines 2 --threads 3
$S handsfree --programs configs/sim/achievements/endless_run --vars CALM=20   # a variable swept
```

Shared parts (`@include`): `plain_opening.txt`, the plain programs' start of a run (two panels, the
Blueprints, mines, a Refinery and a pad, by about day 300); `opening.txt`, the hypervisor lines 13 of
the sets share (`arbitrageur`, `freight_line` and `quick_start` seat their processors their own way);
`base.txt`, the first lines of the one-pad sets' economies: three panels, science bought for the two
Blueprints, then a mine, the Depot before the Refinery, a Smelter and the pad (519). The
`@targets` line names the entries a set plays for, by id.

Each career prints `targets:` (when each of the set's own entries was earned, or `not
earned`), `achievements:` (each entry earned, with its timeline, run and day) and
`bests:` (each entry's best standing).

## The plain programs

Seeds 1-6, revision 228, one timeline (a slow-lane test, `each_plain_program_earns_its_hands_free_run_entry`,
plays seed 1). Timeline 1's Act 2 starts in run 2. The goal is about three quarters of what the
program reaches; Set in Stone's is a little more, as a run that does nothing lasts over 4 years.

| Entry and set | Reaches | Goal | Earned in |
|---|---|---|---|
| Set in Stone, `set_in_stone` | 2,205 to 2,249 days | 5 years (1,825) | run 2 |
| Year of Rails, `year_of_rails` | 1,812 to 2,020 credits by day 365 | 1,350 | run 3, day 260 |
| Autopilot Fortune, `autopilot_fortune` | 14,869 to 16,005 credits | 10,500 | run 2 |
| Standing Order, `standing_order` | 11 research | 8 | run 2 |
| Full Manifest, `full_manifest` | 1 full pad of each good, by day 1,082 to 1,223 | 1 | run 2 |
| Platform Vote, `platform_vote` | the Power Export Treaty | 1 project | run 3 |

## The hands-free sets

What each set earns on fresh seeds, and why the entries no set reaches are out of reach:
[experiments/results/328_program_variables_and_achievement_programs/](../../../experiments/results/328_program_variables_and_achievement_programs/).
That read is from rules 194 or before. On rules 215 no set launched (513); since 519 every set does (6 to
183 launches in timeline 1 and 32 to 287 in timeline 2 on seed 1), but none was tuned again for its entry.

| Entry | Set |
|---|---|
| Perpetual Motion, Self-Taught (and four of the Hands-free runs) | the shipped set, `configs/sim/handsfree/` |
| First Profit, Big Earner, Timeline Tycoon | `big_earner` |
| Powerhouse, Squeeze Play | `squeeze_play` (Powerhouse in timeline 2, on four Data Centers) |
| Boomtown, Quick Study | `quick_start` |
| Helium Flood | `helium_flood` |
| Long Haul, Sweet Dreams, Endless Run | `endless_run` |
| Freight Line | `freight_line` (in a timeline's fifth run, so `--timelines 3`) |
| Conscience Vote, Two Minds | `two_minds` (before Conscience Vote's 2150, 532) |
| Full Mind | `endless_run` (most sets reach it in timeline 2) |
| Deep Thought, Generous Neighbor | `generous_neighbor` |
| Arbitrageur | `arbitrageur` |
| Broad Front (not reached: 1 track of 4) | `broad_front` |
| Twin Capstones (not reached: a track's rows are 83,333 points apart) | `twin_capstones` |
| Full Roster | `full_roster` (the benchmark's own tabs: Tender, Cutter and Carrier; 24 careers of 24, development seeds 1-24) |
| Railgun | `railgun` |
| Iron Wall, Overwhelming Force | `iron_wall` (the benchmark's own tabs; 20 and 22 careers of 24, development seeds 1-24) |
