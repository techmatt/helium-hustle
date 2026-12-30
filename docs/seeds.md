# Seeds

The **seed ledger**: a read that must not be tuned on (a baseline, a confirming read) takes
fresh seeds: `python scripts/seeds.py next N` prints the next N; `--take` also moves *Next
free* past them (every seed below it counts as spent). The item records its range here and in
its write-up. Before freezing a long read, every player and knob changed since its last full
dev career plays one. **Dev seeds** 1-3 are for development, on/off checks and the standing specs
(the standing specs start at 1).

Spent (superseded reads marked *sup.*; an item's write-up has its own ranges): 0-4594 in
[seeds-0-4594.md](seeds-0-4594.md) (moved in 362 for room), 4595-5290 in
[seeds-4595-5290.md](seeds-4595-5290.md) (517); then, newest last. When this page
nears the docs cap, the item adding a range moves the oldest ranges here to a new part
`seeds-<first>-<last>.md` and links it on this line, as rules-history.md does.

5291-5306 and 5307-5322 (354's reads, revision 131: `timelines --timelines 2 --json`, skilled,
expert at 37dbd46 and skilled with `table_hold=1` at da65764, the pick; then the fresh before/after, skilled at 37dbd46
against strong on this branch).

5323-5370 and 5371-5394 (358's reads, revision 133: `timelines --timelines 2 --json --player
strong`; 5323-5370 tuning (main d294a59 against knob and config arms), 5371-5394 the fresh
before/after).
5395-5418 and 5419-5442 (361's reads, revision 135: `timelines --timelines 2 --json --player
strong`, each main 82100734be against the branch; 5395-5418 a first look, 5419-5442 the fresh
final read); 5443-5454 the same with `--ideology humanist` and `--ideology rationalist`.
5455-5470 (363's Feed the Shipyards trace, revision 136: `timelines --timelines 2 --json --player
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
6657-6680 a seventh time (519's tuning reads, revision 218: the same command, about 90 player arms on every tier and
axis). 6681-6704 again (519's second look at its closest calls: the same command). 7041-7088 (519's fresh tier read: the same command, skilled and medium on every axis, casual on the
Nationalist, main 2ee19a9c5f and 519's players). 7089-7100 (532's fresh read of the shipped
hands-free set, revision 228: `handsfree --timelines 8 --json`). 7101-7108 (533's achievement goals, tuned on and
read: medium and casual careers saved at each timeline's start, then `handsfree --from`).
6657-6680 an eighth time (537's tuning reads, revision 232: the same command as 519's, about 40 player arms on skilled and
medium). 7109-7156 (537's fresh tier read: the same command, skilled and medium on every axis, casual on the Nationalist,
f00725af against c6ed4cfb, and ddd220a6 on the Nationalist), and 7109-7120 of them again (537's project reads: careers saved at timelines 2 and
3, each project funded at three times against never: its `worth.py`). 7157-7168 (538's before/after read,
revision 233: `timelines --timelines 2 --ideology nationalist --json`, skilled, medium and casual, 53b1cc2f against the branch, and
its `want_project=2` arms), and again (539's third side, revision 234: the same command, and casual and skilled with one
price put back), and a third time (540: the Grant first until its goods are paid). 7169-7180 (540's fresh read: the same
command, all three tiers, cc81e67c against the branch). 7181-7192 (541's before/after read, revision 235: the same command,
all three tiers, 7a90f781 against 1ed8b12d). 7193-7204 (542's before/after read, revision 236: `timelines --timelines 4
--ideology nationalist --json`, all three tiers, 76296461 against the branch). 7205-7216 (544's before/after read, revision 237: the same command and
`generalist --tiers skilled,medium,casual`, afa464a3 against 2fafae0d, d5a89834 and the branch).
6657-6680 a ninth time and 6681-6704 again (545's tuning reads, revision 237 and 238: `timelines --timelines 4 to 10
--ideology nationalist --json --stop-won`, about 60 player, `swarm_scale`, heavy and launch bonus arms). 7217-7264 (545's
fresh read: the same command, all three tiers, 0d743639 against the branch, with the old players and the deep and broad arms). 7271-7278 (549's quick paired check, revision 240: `timelines --timelines 2
--ideology nationalist --json`, all three tiers, `handsfree --timelines 6` and `handsfree --old-start --timelines 3`, 162e835e against the branch).
6657-6680 a tenth time (550's tuning reads, revision 241: the same command as 545's, about 10 `swarm_scale` and player arms;
6657-6659 also `handsfree --timelines 4` on the ship sets).
7279-7290 (550's before/after read: `timelines --timelines 4 --ideology nationalist --json`, all three tiers, be819670 against the
branch, with the old players' arm).
6657-6680 an eleventh time (551's tuning reads, revision 241 and 242: the same command, about 40 `swarm_scale`, price and player arms, 6657-6662 also 24 timelines and its
commands-against-Loads arms), 6681-6704 again (551's shipped numbers on more careers). 7291-7338 (551's fresh read, revision 242: the
same command, all three tiers and both specialists, casual 12 timelines, the others 6 to 8, `swarm_scale` 7.7).
7339-7386 (551's second fresh read: the same at the shipped 7.5).
7387-7398 (555's before/after read, revision 243: `timelines --timelines 4 --ideology nationalist --json`, all three tiers, dce9c3b9
against the branch).
6657-6704 again (559's tuning read, revision 245: the same command to 8 timelines with `--stop-won`, all three tiers, 9a90bad1
against two sizes of arrival wave 3). 7399-7446 (559's fresh before/after read: the same command, 9a90bad1 against the branch).
6657-6680 a twelfth time (562's check of 550's Aerospace order, revision 247: `timelines --timelines 3 --player medium
--ideology nationalist --json`, three arms), and a thirteenth (574's tuning reads: the same command, medium and skilled, about 40
engine, Promote and price arms). 7447-7494 (574's fresh before/after read: the same command, all three tiers, and to 8 timelines
(skilled 4) with `--stop-won`, e6322b17 against the branch).
6657-6680 a fourteenth time (576's Promote screen, revision 252: the same command, medium and skilled, about 30 `--set`,
`--content-set` and knob arms, and casual). 7495-7542 (576's fresh read: the same command, today's Promote against the
recommended one and those either side). 7447-7470 again (576's arrival waves at the recommended Promote, paired with 574's).

Next free: 7543
