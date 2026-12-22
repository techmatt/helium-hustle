# Achievement program sets (328)

One hands-free program set per achievement entry a program can target: saved programs that
play a career on their own from Act 2 (the benchmark: [docs/handsfree.md](../../../docs/handsfree.md)).
They are examples to read: each file opens with what it does and why, and program variables
(`NAME = value` header lines) name the numbers a set shares between tabs or is tuned on.
Most start from the shipped set as 328 left it (`configs/sim/handsfree/` before 331's
retune), `iron_wall` and `lean_fleet` from 331's (332), and change what their entry needs.
Since 406 their Excavators wait for the Smelter, as the shipped set's do (`broad_front`,
`twin_capstones` and `quick_start` open with panels or their own order and keep theirs).

```
S=target/release/hh-sim.exe
$S handsfree --programs configs/sim/achievements/helium_flood --seeds 1,2,3 --timelines 2 --threads 3
$S handsfree --programs configs/sim/achievements/endless_run --vars CALM=20   # a variable swept
```

`opening.txt` holds the hypervisor lines 13 of the sets share (each `@include`s it;
`arbitrageur`, `freight_line` and `quick_start` seat their processors their own way). Each
hypervisor's `@targets` line names the entries it plays for, by id.

Each career prints `targets:` (when each of the set's own entries was earned, or `not
earned`), `achievements:` (each entry earned, with its timeline, run and day) and
`bests:` (each entry's best standing). What each set earns on fresh seeds, and why the
entries no set reaches are out of reach:
[experiments/results/328_program_variables_and_achievement_programs/](../../../experiments/results/328_program_variables_and_achievement_programs/).

| Entry | Set |
|---|---|
| Set in Stone, Autopilot Fortune, Hands Off the Lab, Year of Rails, Pure Research (fixed) | `fixed` (the shipped set earns all but Hands Off the Lab; every set here plays fixed programs too) |
| First Profit, Big Earner, Timeline Tycoon | `big_earner` |
| Powerhouse, Squeeze Play | `squeeze_play` |
| Boomtown, Quick Study | `quick_start` |
| Helium Flood | `helium_flood` |
| Long Haul, Sweet Dreams, Endless Run | `endless_run` |
| Freight Line | `freight_line` (in a timeline's fifth run, so `--timelines 3`) |
| Conscience Vote, Two Minds | `two_minds` |
| Full Mind | `endless_run` (most sets reach it in timeline 2) |
| Deep Thought, Generous Neighbor | `generous_neighbor` |
| Arbitrageur | `arbitrageur` |
| Broad Front (not reached at its old 5 rows: 3 of 5; not read at 4, 330) | `broad_front` |
| Twin Capstones | `twin_capstones` (`broad_front` too, steering after 2150) |
| Full Roster | `full_roster` (339, tuning seeds 5003-5026: 24 careers of 24) |
| Railgun | `railgun` |
| Iron Wall, Overwhelming Force | `iron_wall` (332: the shipped set with vigilance-intel (and, until 449's tree, vigilance-profile); at scale 3.0, fresh seeds 4979-5002: Iron Wall in 10 careers of 24, Overwhelming Force in 7, where the shipped set earns 7 and 5; 339, wave 2 won losing no ship, tuning seeds 5003-5026: Iron Wall in 12 of 24, the shipped set 9) |
| Lean Fleet | `lean_fleet` (332: the shipped set without Cutters, the Vigilance line to vigilance-x; before 449's tree, 8 careers of 24 on the same seeds, the shipped set 1) |
