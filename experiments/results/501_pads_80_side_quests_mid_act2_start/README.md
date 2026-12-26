# 501: pads hold 80, three side quests, a mid-Act 2 start (revision 209)

## The players' one pad stalled on an 80-cargo pad

The tiers' guard went red on seed 1 (casual two projects, medium and skilled one). Over seeds 1-16
the guard was red on 0 under the old pads (100 cargo, 25 days) and 7 under the new. In those games
an early Act 2 base's only pad had started loading circuits it made at about 0.1 a day net, and
the player only ever picked a good for an *empty* pad, so nothing shipped for hundreds of days
while titanium stood at its cap.

Two changes to the generalist: a loading pad more than 100 days from full picks its good again
(`resteer`), and its days a launch takes a pad read the config's return time (27 now; 32 was
baked in). With `resteer` the guard was red on 0 of 16.

**Paired read** (`timelines --timelines 4 --player T --ideology nationalist --json --lean`, fresh
seeds 7017-7040, revision 209; mean fleet at the arrival, timelines 2-4):

| Player | Before | `resteer` | Both changes (shipped) | Shipped less before (SE) |
|---|---|---|---|---|
| Casual | 313.7 | - | - | unchanged player |
| Medium | 475.1 | 464.3 | 482.3 | +7.1 (11.8) |
| Skilled | 1003.3 | 1019.3 | 1056.5 | +53.3 (21.6) |

The tiers' order holds either way: medium over casual +168.6 (8.6), skilled over medium +574.3
(14.6), as shipped. No read compares revision 208 with 209.

The autopilot's side layer also held a base's only pad for Big Launch's price, which on seed 2
never came; it now holds a pad only with another to sell from.

## The start's seed

`checkpoints make --find` on seeds 193001-193300 with the checkpoint player (skilled, `grow=0`):
73 fit. Of the others, 91 were still on Earth's Armada, 51 on First Encounter and 85 had destroyed
the mothership. Every fit fell twice at wave 1, then beat waves 1 and 2 and lost to wave 3; none
beat wave 1 alone. All 73 had done 2.c and 2.d, 33 also 1.a, none 2.a. Picked: 193007, the first
with 1.a.
