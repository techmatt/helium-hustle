# Seeds

The **seed ledger**: a read that must not be tuned on (a baseline, a confirming read) takes
fresh seeds: `python scripts/seeds.py next N` prints the next N; `--take` also moves *Next
free* past them (every seed below it counts as spent). The item records its range here and in
its write-up. Before freezing a long read, every player and knob changed since its last full
dev career plays one. **Dev seeds** 1-3 are for development, on/off checks and the standing specs
(the standing specs start at 1).

Spent (superseded reads marked *sup.*; an item's write-up has its own ranges): 0-4594 in
[seeds-0-4594.md](seeds-0-4594.md) (moved in 362 for room); then, newest last. When this page
nears the docs cap, the item adding a range moves the oldest ranges here to a new part
`seeds-<first>-<last>.md` and links it on this line, as rules-history.md does.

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
5455-5470 (363's Feed the Yards trace, revision 136: `timelines --timelines 2 --json --player
strong`, main ba3f0ec4e5 against targets 8, 10 and 12; a tuning read, 12 picked on it).
5471-5494 (365's tuning reads, revision 136: `timelines --timelines 8 --json`, skilled, medium
and strong at main b28ab1e8ad and some 20 generalist arms by `--knobs`; `cap_at=20` picked on
them). 5495-5542 (365's fresh final read, the same command: skilled, medium and strong at the
branch, skilled and medium at main b28ab1e8ad).
5471-5494 again (366's tuning reads, revision 136: `timelines --timelines 8 --json --player
strong` and some 15 knob arms, and `handsfree --timelines 8 --json`; `rush_day` picked on
them). 5474, 5475, 5477, 5478 and 5482 (366's boredom-tools checkpoints: the hands-free
careers that won, saved at the next timeline's start). 5543-5590 (366's fresh final read, 8
timelines: strong, skilled and medium at the branch, the hands-free set, strong at main
e53f0aec6f). 5591-5638 (366's part 3 read, 8 timelines: skilled and medium, both with
`--knobs table_hold=1`, at f3bd2066). 5639-5686 (369's fresh read, revision 138:
`timelines --timelines 8 --json`, skilled and medium with `table_hold=1` their default, at
f6fcd031). 5471-5494 again (369's diagnosis: skilled and medium, `--knobs table_hold=0` and
`=1`, the same command, at 1340caee).
5687-5710 (370's checkpoints, revision 138: `timelines --timelines 4 --save` 5687-5698, `handsfree
--timelines 8 --save` 5699-5710). 5711-5758 (370's tuning reads: `timelines --timelines 8 --json
--player strong`, each ideology, some 20 knob arms and 4 back-off arms; the hands-free set and 6
tool variants on 5711-5734). 5759-5806 (370's fresh read, the same command, Nationalist: shipped,
Dream alone, and relief 2 with the Theorems at ×0.85 at a reverted commit; a no-tool arm begun and
canceled). 5807-5854 (370's confirming read: shipped and Dream alone, the same command).
5855-5902 (371's fresh read, revision 139: `timelines --timelines 8 --json --player strong
--ideology nationalist`, and the same at main 352f5a4c, revision 138, paired). 5711-5758 again
(371's re-tune check: the same command, 5 knob arms, revision 139). 5711-5758 again (378's
tuning reads, revision 144: the same command, Nationalist, `--player strong` and `medium`, 9
knob arms). 5903-5950 (378's fresh read, revision 144: the same command, strong at main dedc330c
and at 375202bc, and medium at 375202bc). 5951-5966 (381's bug hunt, revision 144:
taken for a farmed `timelines --timelines 8 --json` read; no farm on that item's PATH, so only
5951 played, natively, `--player strong` and `--player casual`, for crashes and stalls).
5711-5758 again (385's viability tuning reads, revision 144: the same command, Nationalist, about
20 knob and cost arms; Humanist and Rationalist, 3 arms each, two on 5711-5734 alone). 5967-6014
(385's fresh read, revision 144: the same command, Nationalist: the generalist and 5 specialists,
two on cost-arm commits). 6015-6062 (394's trial question, revision 150, the strong
Nationalist: `timelines --timelines 8 --json` at main 84faa68a and on a Fusion Plant energy 40
commit, and `hh-sim ab content:buildings.fusion_plant.produces.energy 60,40` from forks).
6063-6110 (394's speed-knob checks, revision 150: `hh-sim ab knobs ... --farm --timelines 8`,
the strong Nationalist with `one_view`, `no_peek` and `max_gap` arms; `handsfree --reference`).
6111-6206 (394: the same read's `one_view` and `no_peek` arms on 96 more). 6207-6212 (394:
the ladder, each tier with and without `one_view`). 6213-6452 (394: the trial question again
with `one_view` on, `hh-sim ab ... --from-timeline 3 --timelines 2`). 6453-6500 (394: `hh-sim
ab content:buildings.solar_panel.produces.energy 6,5,7`, timeline 2's credits). 6501-6548
(394: the strong Humanist and Rationalist with and without `one_view`, 8 timelines).
5711-5758 and 5759-5806 again (406's tuning reads, revision 156: `handsfree --timelines 8`
trial arms, `timelines --timelines 6 --player strong --ideology nationalist` knob arms).
6549-6596 (406's fresh confirm: `handsfree --timelines 8`, main's set against the catch-up's).
6597-6644 (406: `timelines --timelines 6 --player strong --ideology nationalist`, main against
the generalist's catch-up). 6645-6656 (429: `hh-sim ab knob:min_gap 1,3 --timelines 2`, farmed
under the lean watch and under `--full-watch`: the same table). 6597-6620 again (433's tuning
reads: `timelines --timelines 4 --player <tier> --ideology nationalist|humanist --json --lean`,
knob arms). 6657-6704 (433's fresh read: the same command, skilled, medium and casual at main
9056125117 and on the new tiers). 6705-6728 (436's fresh paired read: `handsfree --timelines
8`, main c9d105e382 against one processor on Program A at a run's start).
6657-6680 again (447's tuning reads, revision 172: `timelines --timelines 4 --player skilled
--ideology nationalist --json`, about 40 knob and Earth Tech number arms). 6729-6776 (447's
fresh read: the same command at 2371394c, before 444, and on 444's rules with the old and the
new player; medium and casual; Humanist and Rationalist on the first 24; the arms near its
pick). 6657-6680 a third time (448's tuning reads, revision 173: the same command, `grant` and
`grant_idle` knob arms and `swarm_scale` 2 to 2.5 through `--battle-config`). 6777-6824 (448's
fresh read: the same command at 2371394c and as shipped; medium and casual as shipped).
6657-6680 a fourth time (449's tuning read, revision 174: five talent orders of skilled's).
6825-6872 (449's fresh tier read: the same command with `--lean`, skilled, medium and casual, at
main 2f9f9578 and on 449's tree).
4031-4042 again (483's development read of the generalist, revision 194: `timelines --timelines 4
--json`, main 06b7de3f and 483's tree). 6873-6896 (483's fresh paired read: the same command and
sides, after its last change to a player).
6657-6680 a fifth time and 6681-6704 again (484's tuning reads, revision 194: `timelines --timelines 4 --player <tier>
--ideology <axis> --json`, about 150 player, knob and number arms). 6897-6944 (484's fresh tier
read: the same command, every tier and axis, main 6ebb4c4c and 484's players). 6945-6968 (484's
fresh hands-free read: `handsfree --timelines 8 --json`; the sets were tuned on seeds 1-24).
6657-6680 a sixth time (498's tuning reads and talent pairs, revision 206: the same `timelines` command, about
100 player arms). 6969-7016 (498's fresh tier read: the same command, every tier on the Nationalist and
skilled on the other two axes, main 8562f564 and 498's players; and every good's base price ×0.8 on them).
7017-7040 (501's fresh paired read, revision 209: the same command, every tier on the Nationalist, and
medium and skilled again with 501's player changes). 193001-193300 (501: `checkpoints make --find`, the debug checkpoints' career).

Next free: 7041
