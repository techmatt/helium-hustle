# Seeds

The **seed ledger**: a read that must not be tuned on (a baseline, a confirming read) takes
fresh seeds: `python scripts/seeds.py next N` prints the next N; `--take` also moves *Next
free* past them (every seed below it counts as spent). The item records its range here and in
its write-up. Before freezing a long read, every player and knob changed since its last full
dev career plays one. **Dev seeds** 1-3 are for development, on/off checks and the standing specs
(the standing specs start at 1).

Spent (superseded reads marked *sup.*; an item's write-up has its own ranges): 1-3 and
100-139 (development), 0, 200-205, 1000-1004, 1100-1115 and 2000-2003 (005 to 171:
baselines, compares, casual, `--write`'s fresh check), 3000-3197 (008 to 171: loadout,
hands-off, verb, opening, plan and casual reads), 3198-3205 (178), 3206-3241 (180),
3242-3243 (183), 3244-3275 (185, 186), 3276-3283 (188), 3284-3507 (189; its final reads
3404-3411, 3428-3435 and 3452-3507), 3508-3510 (190, read-only facts), 3511-3518 (191:
the Telescope's sizing read, tools-off), 3519-3526 (191: its final reads, tools-off and
tools-on paired), 201-208 and 301-308 (197: its held-out reads; its development reads
101-108), 3527-3542 (199: its held-out reads, 3535-3542 the confirm), 3543-3558 (200: its
held-out reads), 3559-3582 (203: careers 3559-3574, `run3_telescope` 3575-3582; 3559-3574
are also the held-out guard's fixed seeds since 206, docs/strategies-search.md), 3583-3606 (206:
careers 3583-3598, `run3_telescope` 3599-3606), 3607-3622 (207: the three careers' final
reads on the Telescope at 10,000 and 500), 3623-3662 (209: the space battle's bars on fresh
seeds), 3663-3678 (221: the generalist's Telescope-by-run-5 read, three tiers), 3679-3710 (222: the
generalist's rules from the expert, the Telescope-by-run-5 read, three tiers), 3711-3718 (223:
the Cortex's two-timeline read), 3719-3758 (225: the scouts' fresh read, timeline 1's waves),
3759-3798 (226: the scouts' calibration re-check with Earth concern, timeline 1's waves),
3799-3806 (232: the arrival waves' fresh read, cheat fleets and timeline 1's own),
3807-3822 (233: the ship costs' fresh read, single types and mixes at intel rank 5),
3823-3838 (235: the screen and common pace's fresh read, singles and mixes before and after),
3839-3854 (236: the cost refit's fresh read, singles and the drawn mixes at intel rank 5, and
timeline 1's own fleet at the arrival), 3855-3870 (236: the draw weights' confirm, drawn
mixes on a finer budget grid), 3871-3886 (237: timeline 1's own fleet at the arrival on
the slower Earth Tech), 3887-3890 (237: Earth Tech reached at the arrival in played
timelines 1 and 2, `hh-sim timelines`), 3891-3906 (238: counters and pairs, the cost
refit's fresh singles and drawn mixes at intel rank 5, and timeline 1's own fleet at the arrival; *sup.*),
3907-3922 (238: the same on the four-role counter table, Matt's message 7719),
3923-3938 (239: fewer, stronger units: singles, drawn mixes at rank 5, played timelines 1-3),
3939-3950 (242: `axes` and its three-run follow, before and after only Fund moves ideology),
3951-3974 (245: `axes` skilled and medium per axis, old and new rank thresholds),
3975-3982 (246: `timelines` passive alone 3975-3978 and one Proving Grounds 3979-3982; the
calendar-only timeline 1 fleet on all eight), 3983-3988 (248: `timelines --timelines 2`,
passive alone and `--earth-tech 20,2`, and timeline 1's fleet at the arrival; then the
generalist's Fuel Cell A/B), 3989-3994 (248: the same read on the generalist that never buys
Fuel Cells), 3995-4006 (249: timeline 1's Act 2 runs, skilled and medium, each ideology, the
fixed generalist and main's), 4007-4012 (250: passive alone and 20,2, timelines 1-2, after the
shipyards and ship tech), 4013-4024 (255: passive alone, 20,2 and 20,2 ticking Industry and
Space, timelines 1-2, the arrival-wave bar after Earth production's curve), 4025-4030 (258: 20,2
ticking Industry and Space, timelines 1-2, after the tracks' scale doubled), 4031-4050 (262: timing reads, before and after; a
`timelines` career, a skilled career, battle arrivals), 4051-4058 (268: `timelines --timelines 2`,
the default skilled player and `--earth-tech 20,2`, main and the 12-row grid side by side),
4059-4066 (269: `timelines --timelines 2`, skilled, main and the building rulings side by side),
4067-4074 (272: `timelines --timelines 3`, skilled, medium, skilled humanist and rationalist,
before and after the generalist's update), 4075-4082 (277: `timelines --timelines 3`, skilled,
main, the player fixes alone and the final prices side by side), 4083-4094 (278: `odds collect
--timelines 4`, the skilled generalist, its arrival waves replayed at target ratios for the
win-rate table; 4083-4090 also with `ships=4`, the mothership read), 4095-4106 (281: `odds
collect --timelines 4 --knobs ships=4`, no fortune, the win-rate table at `ratio_for_90`),
4107-4118 (281: the same read after the diff review's fixes and the strength rescale, the final
one), 4119-4124 (282: `timelines --timelines 3`, the skilled generalist and `--spec handsoff`,
when the achievements grid's entries are earned), 4125-4132 (283: `timelines --timelines 2
--player medium --ideology nationalist|humanist`, main vs revision 100, timeline 2's fleet),
4133-4136 (291: `timelines --timelines 3 --player skilled --ideology AXIS`, main's generalist
vs the one that funds its axis's rank-5 project; 4133 then debugged on), 4137-4140 (291's
final read: the same, on the finished generalist), 4141-4146 (294: `handsfree`, the v5
programs and `--reference`, 20 timelines), 4147-4152 (294: the same, v6 on the fixed hand),
4153-4158 (294's final read: the shipped programs and `--reference`, 20 timelines),
4159-4162 (295: `timelines --timelines 3` on main, the played days), 4163-4166 (295:
`--knobs fringe=1` with a passive track ticked too; superseded), 4167-4170 (295's final read:
`--knobs fringe=1`, Fringe alone), 4171-4176 (296: the 58-line checkpoint set and
`--reference`, paired, 20 timelines), 4177-4182 (296: the 34-line set W and `--reference`,
paired, 20 timelines), 4183-4188 (296's final read: the shipped 30-line set and
`--reference`, paired, 20 timelines), 4189-4194 (297: the generalist before and
after its first four rows and the shipped set, `--reference`, paired, 8 timelines;
superseded), 4195-4200 (297's final read: the same with the Fringe stop), 4201-4206 (299:
the shipped hands-free set and `--reference`, paired, 20 timelines, nothing retuned; the
reference again after the generalist's ship fix), 4207-4210 (299: the generalist's
Ships-group buys, `timelines --timelines 3`; superseded: its rule stopped after one ship),
4211-4214 (299's final read of the same, the fixed rule), 4215-4218 (300: energy prices and
ship prices ×3, `timelines --timelines 6`: ships a run, the first win, Act 1, Proving Grounds),
4219-4290 (307's final read, in three batches of 24: the generalist's careers, `timelines --timelines 8`, ATLAS
ignored (`appease=0`), paid (its default) and inert, paired; tuned on spent seeds 4031-4042),
4291-4338 (310's final read, two batches of 24: the Act 2 generalist's four speculator arms, `timelines
--timelines 8`, paired; tuned on spent seeds 4031-4042),
4339-4350 (311's first final read: the hands-free set with the `while` earner, with 296's
earner, and main's set at 1edce00, `handsfree --timelines 8`, paired; tuned on spent seeds
1-6; voided by the diff review's fix to `while` bodies of free lines).

4351-4362 (311's final read after that fix: the `while` earner and 296's, `handsfree
--timelines 8`, paired).

4363-4410 (317's old-vs-new sim players: the generalist 4363-4386, the expert 4387-4410,
`timelines --timelines 8`, paired); 4411-4426 (317's hands-off loadout, old vs new);
4427-4450 (317's hands-free set Z against 311's, `handsfree --timelines 8`, paired);
4451-4498 (317's re-read after amendment #10990: the generalist 4451-4474, the expert
4475-4498); 4499-4522 (317's generalist, a third read: the second read 1.3 SE under the
first).

4523-4594 (319's final battle-overhaul read: the generalist 4523-4570, the expert 4571-4594,
`timelines --timelines 8 --json`; the odds read on their fights' starts; tuned on spent
seeds 4475-4522; voided by pass 4's larger wave 3, which it prompted).

4595-4666 (319's final read after pass 4: the generalist 4595-4642, the expert 4643-4666,
`timelines --timelines 8 --json`; the odds read on their fights' starts, the threats refit
after it on spent seeds 4499-4522).

4667-4738 (319's last read, on the refit threats (Earth's Armada reads them): the generalist
4667-4714, the expert 4715-4738, `timelines --timelines 8 --json`).

4739-4794 (321's achievement calibration, tuning: the generalist 4739-4762 `timelines
--timelines 6 --json`, the hands-off spec 4763-4774 and the expert 4775-4786 `--timelines
4`, `handsfree --timelines 3 --trace` 4787-4794).

4795-4818 (321's fresh confirming read on the frozen numbers: the generalist, `timelines
--timelines 6 --json`).

4819-4842 (325's fresh read on revision 120: the generalist as shipped and with `--knobs
telescope=1`, the same seeds, `timelines --timelines 8 --json`; its tuning reused spent
4739-4762 and 4795-4802).

4843-4866 (326's fresh read on revision 121: every player, `timelines --timelines 8 --json`
with `--player medium|casual|expert` and `--spec handsoff`, and `handsfree --timelines 8`, on
this branch and on main at c7317fa0ed; its tuning reused spent 4819-4842).

4867-4890 (327's fresh read at its shipped settings, revision 122: skilled at `act2_rank` 3
(shipped), 5 and 0 and the other players, `timelines --timelines 8 --json` (`--player`,
`--spec handsoff`) and `handsfree --timelines 8`, on this branch and skilled on main at
25df4a736f; its tuning reused spent 4819-4842).

4891-4906 (328's fresh read on revision 124: every achievement program set under
`configs/sim/achievements/` and the shipped hands-free set, `handsfree --timelines 3`, then
the third wave's new and rewritten sets on the same seeds, fresh to them; its tuning reused
spent 4787-4800).

4907-4930 (328's hands-free read, amendment 11731: the shipped set playing Nationalist rank 3
in Act 2 against main at 25df4a736f and 327's set, `handsfree --timelines 8`, 24 careers;
its tuning reused spent 4787-4800; then the battle-entry sets `iron_wall`, `overwhelming_force`
and `lean_fleet` on the same seeds, fresh to them).

4931-4954 (330's fresh read, revision 125: skilled, medium (`timelines --timelines 8 --json`,
`--player medium`) and the shipped hands-free set (`handsfree --timelines 8`) on main at
ef820980ac, on this branch before the re-scale (1.9) and at its shipped `swarm_scale` 2.2;
a first pass on `idle_ships` played as main and was dropped; its tuning reused spent 4907-4930).

4955-4978 (331's fresh read, revision 126: skilled, medium (`timelines --timelines 8 --json`,
`--player medium`) and the shipped hands-free set (`handsfree --timelines 8`) on main at
186c50a759 and on this branch at `swarm_scale` 3.0 with the retuned set; its tuning reused
spent 4907-4954).

4979-5002 (332's fresh read, revision 126: skilled, medium (`timelines --timelines 8 --json`,
`--player medium`), the shipped hands-free set and the `iron_wall` and `lean_fleet` sets
(`handsfree --timelines 8`, `--programs`) on this branch and on main at 51580f9f72; its
tuning reused spent 4907-4930).

5003-5026 (335's fresh read, revision 126: skilled, medium (`timelines --timelines 8 --json`,
`--player medium`) and the shipped hands-free set (`handsfree --timelines 8`) on this branch
at d1486d2 and on main at 7fab0b0; its tuning reused spent 4907-4930).

5027-5050 (337's first fresh read, revision 127: the shipped hands-free set (`handsfree
--timelines 8`) and skilled (`timelines --timelines 8 --json`) on this branch at ec61103 and
on main's rules at a22bd2b (revision 126 with the own-ship counts); its tuning reused spent
5003-5026; it moved the fast-role counters, and 238's bar read on battle seeds 5027-5042).

5051-5074 (337's final fresh read, of the shipped rules: the same reads at 9a00812 and
a22bd2b).

5075-5098 (337: the same reads of an arm with the yards' output and `swarm_scale` × 0.8 at
2289988, reverted, and 238's bar on battle seeds 5075-5090).

5099-5122 (338's one paired read, revision 127: the hands-free set (`handsfree --timelines
8`), the fleet's pace until first contact against main's rules at f5ec200).

5123-5146 and 5147-5170 (339's two fresh reads, revision 128: the hands-free set
(`handsfree --timelines 8`) and skilled (`timelines --timelines 8 --json`) on this branch at
adc7bfa and on main at 5e8225d; its tuning reused spent 5003-5026, the achievement sets too;
then `swarm_scale` 3.3 read on the 48 spent). 5171-5194 (339's final read of the shipped
rules, `swarm_scale` 3.3: the same reads on the branch and on main at 5e8225d).

5195-5218 and 5219-5242 (340's two fresh reads, revision 128: skilled, medium and casual
(`timelines --timelines 8 --json`; the second skilled and medium) on this branch and on main at
159f824; its tuning reused spent 5171-5194).

5243-5266 and 5267-5290 (342's two fresh reads, revision 129: the hands-free set (`handsfree
--timelines 8`) and skilled (`timelines --timelines 8 --json`) on this branch and on main at
18db68f; 238's bar on battle seeds 5243-5258; its tuning reused spent 5171-5194).

5291-5306 and 5307-5322 (354's reads, revision 131: `timelines --timelines 2 --json`, skilled,
expert at 37dbd46 and skilled with `table_hold=1` at da65764, the pick; then the fresh before/after, skilled at 37dbd46
against strong on this branch).

5323-5370 and 5371-5394 (358's reads, revision 133: `timelines --timelines 2 --json --player
strong`; 5323-5370 tuning (main d294a59 against knob and config arms), 5371-5394 the fresh
before/after).
5395-5418 and 5419-5442 (361's reads, revision 135: `timelines --timelines 2 --json --player
strong`, each main 82100734be against the branch; 5395-5418 a first look, 5419-5442 the fresh
final read); 5443-5454 the same with `--ideology humanist` and `--ideology rationalist`.

Next free: 5455
