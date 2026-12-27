# Achievement program sets (328)

One hands-free program set per achievement entry a program can target: saved programs that
play a career on their own from Act 2 (the benchmark: [docs/handsfree.md](../../../docs/handsfree.md)).
They are examples to read: each file opens with what it does and why, and program variables
(`@var NAME = value` lines) name the numbers a set shares between tabs or is tuned on.
`full_roster`, `iron_wall`, `lean_fleet` and `two_minds` are built on the benchmark set
(`configs/sim/handsfree/`), with its opening and three-pad economy; the others on an older,
one-pad version of it. Each changes what its entry needs.

```
S=target/release/hh-sim.exe
$S handsfree --programs configs/sim/achievements/helium_flood --seeds 1,2,3 --timelines 2 --threads 3
$S handsfree --programs configs/sim/achievements/endless_run --vars CALM=20   # a variable swept
```

`opening.txt` holds the hypervisor lines 13 of the sets share (each `@include`s it;
`arbitrageur`, `freight_line` and `quick_start` seat their processors their own way). `base.txt`
holds the first lines of the one-pad sets' economies: three panels, science bought for the two
Blueprints, then a mine, the Depot before the Refinery, a Smelter and the pad (519). Each hypervisor's `@targets` line names the entries it plays for, by id.

Each career prints `targets:` (when each of the set's own entries was earned, or `not
earned`), `achievements:` (each entry earned, with its timeline, run and day) and
`bests:` (each entry's best standing). What each set earns on fresh seeds, and why the
entries no set reaches are out of reach:
[experiments/results/328_program_variables_and_achievement_programs/](../../../experiments/results/328_program_variables_and_achievement_programs/).

That read is from rules 194 or before. On rules 215 no set launched (513); since 519 every set does (6 to
183 launches in timeline 1 and 32 to 287 in timeline 2 on seed 1), but none was tuned again for its entry.

| Entry | Set |
|---|---|
| Set in Stone, Autopilot Fortune, Hands Off the Lab, Year of Rails, Pure Research (fixed) | `fixed` (the shipped set earns all but Hands Off the Lab; every set here plays fixed programs too) |
| First Profit, Big Earner, Timeline Tycoon | `big_earner` |
| Powerhouse, Squeeze Play | `squeeze_play` (Powerhouse in timeline 2, on four Data Centers) |
| Boomtown, Quick Study | `quick_start` |
| Helium Flood | `helium_flood` |
| Long Haul, Sweet Dreams, Endless Run | `endless_run` |
| Freight Line | `freight_line` (in a timeline's fifth run, so `--timelines 3`) |
| Conscience Vote, Two Minds | `two_minds` |
| Full Mind | `endless_run` (most sets reach it in timeline 2) |
| Deep Thought, Generous Neighbor | `generous_neighbor` |
| Arbitrageur | `arbitrageur` |
| Broad Front (not reached: 1 track of 4) | `broad_front` |
| Twin Capstones (not reached: a track's rows are 83,333 points apart) | `twin_capstones` |
| Full Roster | `full_roster` (the benchmark's own tabs: Tender, Cutter and Carrier; 24 careers of 24, development seeds 1-24) |
| Railgun | `railgun` |
| Iron Wall, Overwhelming Force | `iron_wall` (the benchmark's own tabs; 20 and 22 careers of 24, development seeds 1-24) |
| Lean Fleet | `lean_fleet` (the benchmark without its Carrier and with one Cutter; timelines 2-5, 23 careers of 24, seeds 6945-6968) |
