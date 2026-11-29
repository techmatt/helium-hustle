# 150: a working pass on every DRAFT text, page breaks for real breaks only

Rules 53 (parked P1). The texts themselves are in `content/prose.md`; this page lists what moved.

## Text

| Entry | Change |
|---|---|
| 1.4, 1.5, 1.6 goals; every Act 2-4 goal and the Epilogue's | "DRAFT. " removed, wording and numbers unchanged |
| 2.1-4.2 stories, the Epilogue's | rewritten in the story voice (rulings/story-ui.md, *Story voice and page breaks*), one page each, as an intro: an actor (Earth's labs, scientists, engineers, physicists, governments, Selene) wants something |
| False Victory / The Vault | the swarm learning the timeline trick moved from False Victory's intro (before the fight) to The Vault's (after it), so each intro sets up its own quest |
| Overload / Epilogue | the overload itself moved from Overload's intro to the Epilogue's story (what happened, then the base runs on) |
| Six Earth techs | "(draft)" off each name; descriptions lose "DRAFT. ", effects and numbers as before (Chronal Beacon's decoy now "draws the swarm off course"; Consensus Engine drops the "Catastrophic success:" lead) |
| Dyson Sphere project | "A shell of collectors around the Sun: the one machine big enough to answer the swarm." |

No quest gained a payoff; Acts 2-4 still have none.

## Page breaks

Nine `--` before, two after:

| Text | Breaks | Why |
|---|---|---|
| 1.1 story | kept | a jump from background to "Your first moment of digital consciousness" (time and place) |
| 1.6 payoff | kept | the act's reveal (amendment #4496) |
| 1.3, 1.4, 1.6 stories; 1.5 story (2) and payoff; Burnout's story | removed | short passages, no shift |

## Plans (P1)

`configs/sim/plans/rules53.json` replaces `rules52.json`: every tier re-searched on rules 53
with the settings rules52 recorded (seeds 100-103). Seven of nine plans came back identical;
`axis_nationalist_skilled` (10,588 → 10,372 summed days) and `axis_rationalist_medium`
(4,004 → 4,026) moved. The Electrolysis Plant's two extra energy a day barely touches run 1.
