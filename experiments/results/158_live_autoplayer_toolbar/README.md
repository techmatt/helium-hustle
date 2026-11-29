# 158 live autoplayer toolbar

The browser check (`check.mjs`, against `vite preview`; results in `check.txt`), 2026-11-28,
rules revision 54:

| Done-when | Read |
|---|---|
| On at a new game plays run 1 forward at the chosen speed | skilled, no ideology, 10x for 60 s: 606 days (10 a second, the speed's own rate), 78 actions; quests 1.1, 1.2 and 1.3 done; 18 buildings and 3 research bought |
| Changing the ideology changes what it funds | scenario `everything`, medium, 25 s at 10x each: Nationalist funds Lunar Cartography (this run's scores: nationalist +509, others −252); Humanist funds the Deep Space Telescope (humanist +504, others −252) |
| Off saves a checkpoint that reloads to that spot | "autoplay off · Run 1 day 607"; after playing on by hand, Load reloads to tick 607, day 607, 78 actions, the state byte for byte |

No page errors. Shots: `158_toolbar_on.png` (the bottom bar's toolbar, On),
`158_checkpoints.png` (Options' checkpoint list), `158_humanist.png`.

Run: `HH_URL=http://localhost:<port>/ PLAY_S=60 AXIS_S=25 node experiments/results/158_live_autoplayer_toolbar/check.mjs`.
