# 219: fall and temporal reset fixes

Three fixes to 216's fall (Matt, 2026-12-03), rules revision 66.

1. **A fall wipes research.** `research::timeline_reset`, called from `timeline::end_timeline`:
   the career's `researched` empties and each career-flag item's flag clears, but for the
   `eternal` ones (Programming, Accelerated Scheduling, a new field on the `career_flag`
   effect). Electrochemistry is bought again (Matt, message 6911); its Kept chip is Legacy ◆
   after the reveal. Test: `tests::timeline::a_fall_wipes_research_but_the_eternal_unlocks`.
2. **The Consensus Engine needs 2.4 Silenced** (Act 3; was 2.3 Drones, the first fall), and the
   Earth Lab lists a tech only once its quest is done or it is held, so Act 2 sees Boredom
   Dampers alone. The other Act 3-5 drafts (Meta-Controller, Temporal Vault, Tachyon
   Condenser, Neodymium Mine, Dyson Foundry, the Meta, Vault and Dyson panels, the repel)
   were already behind later quests or `REPEL_FROM_ACT`.
3. **Click through**, a checkbox on the autoplay toolbar, off by default: while the
   autoplayer is on it presses on through every screen holding the clock (run summary,
   popups and scenes, the fall's battle at 4x, the timeline summary) after 0.7 s each, then
   resumes the speed set before the screen (message 6911).

## Reads

- `browser_click_through.mjs` (`click_through.json`): from 1.6's checkpoint, Click through and
  Autoplay On at 200x, then no clicks: timeline 3 reached in 3.5 minutes through 19 run
  summaries, 15 popups, 4 scene screens and 2 battles, 0 page errors. Research before and
  after each fall is in the json (timeline 1's 10 items, 0 after).
- `hh-sim timelines --seed 11 --timelines 3` is byte-identical to 216's
  `timelines_seed11.txt`: the skilled player already buys no research in timelines 2 and 3
  (19,321 credits a timeline against timeline 1's 214,287), so the wipe changes nothing it
  plays and no re-tune was made. That weak later-timeline play predates 219.

Screenshots: `219_toolbar.png` (the checkbox), `219_battle_auto.png`,
`219_timeline_summary_auto.png` (pressed on by Click through).
