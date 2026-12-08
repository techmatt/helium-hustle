# 291: sim players fund the rank-5 ideology projects

The generalist now weighs its axis's rank-5 project (the Lunar Power Exchange, the AI
Consciousness Act, the Universal Research Archive) as it weighs others: what is left to pay,
priced, over what the reward gains a day. It funds the project when that payback is under
15 times its building payback (100 days, so 1,500 days), or once it has started funding it.
The mechanics are in docs/generalist.md, *Projects*, and the ruling in docs/rulings/sim.md.
No project's cost or reward moved.

## The read

Fresh seeds 4137-4140 (ledger: docs/seeds.md). `hh-sim timelines --timelines 3 --player
skilled --ideology AXIS --json`, with main's hh-sim (before) against this branch's (after).
Completions come from each fall's chronicle pins. The text output's `done:` line listed only
Act 2's quests and Artificial Cognition until 291; it now lists the rank-5 projects too.
A first read on 4133-4136 shaped the bar and the credits share, so it is not counted here.

| axis | timeline | seeds | completed before | completed after | credits earned, after / before |
|---|---|---|---|---|---|
| nationalist | 1 | 4 | 0 | 0 | 0.987 |
| nationalist | 2 | 4 | 0 | 4 (2138-2139) | 1.269 |
| nationalist | 3 | 4 | 0 | 1 (2140) | 1.079 |
| humanist | 1-3 | 4 | 0 | 0 | 1.000 (the same play) |
| rationalist | 1-3 | 4 | 0 | 0 | 1.000 (the same play) |

Per seed and timeline: [table.md](table.md).

- **The Lunar Power Exchange (Nationalist)** is completed in timeline 2 on every seed, about
  2138-2139, after the reset at the first fall. Its energy sales then lift that timeline's
  credits earned by 27% (190k-221k against 160k-163k). Timeline 3 completes it once in four
  (2140), and credits earned rise 8%. In timeline 1 it is never completed: funding starts
  there, but titanium (1,000 needed; about 0.5 a day spare on seed 4133, the one debugged on) runs short before the fall. Runs,
  ticks and the arrival results barely move.
- **The AI Consciousness Act (Humanist)** is never funded. Its reward is worth less than nothing
  to a sensible player: Introspect's new upkeep of 0.5 circuits a step (7.5 credits at
  circuits' price of 15) is more than the 25% more Insight it brings (0.25 Insight a step at the
  fixed 20 credits an Insight: 5 credits). The 0.1 boredom a step that Introspect now relieves
  does not close the gap.
- **The Universal Research Archive (Rationalist)** is never funded. It costs 30,000 credits,
  1,500 science and 1,500 circuits. Keeping a timeline's research is worth the science it cost
  spread over the run (at least 600 days), which pays the Archive back in about 2,400-4,200 days
  on the first read's seeds, against the bar of 1,500.

Both of those are left as they are, as the item asked. If Matt wants them funded, that is a
change to their cost or reward (a rules item), not to the player.

## Open defaults (staging)

- Insight is valued at a fixed 20 credits an Insight (`INSIGHT_VALUE`, the player's price for
  what has no market).
- The bar is 15 times the building payback; once funding starts, the player keeps funding.
