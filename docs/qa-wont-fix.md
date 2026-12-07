# QA findings: won't fix

Split from [qa-findings.md](qa-findings.md): what bug hunts found and left as it is, each with
the reason. qa prints its known slow frames tagged `[known: won't fix]`. Read it with the
findings list before a hunt, and never re-report an item on it.

| Finding | Why |
|---|---|
| Sell All's native `confirm()` lets game time run while it is open, then plays it before the sells | The clock catches up on wall time by design (as for a background tab); the sells land between the right ticks and a run that ended is refused with a notice |
| Opening the Cortex takes one 300-400 ms frame (the whole wheel), closing it 570-630 ms under qa's load (122, the mock; 223's real view not re-measured) | Once an open; qa's `cortexProbe` reads it uncounted |
| Starting a debug scenario takes a 0.3-1.3 s frame | Debug menu only: a new game built and its first view drawn |
| The autopilot's Everything from scenario story_acts never reaches the ending | Debug only: a display scenario whose quests are marked done with no game behind them |
| The first panel opened after Story takes a 100-160 ms frame (likely the act bands' decoding) | Once a visit, under the 250 ms bar on a quiet box; `<img decoding="async">` bands if it grows |
| The debug autopilot's *Everything* ends on a 1.3-1.4 s frame (~28,000 days in ~12 s) | Debug only: its last chunk and the ending drawn at once |
| Silicon Valley wants 1,000 circuits on hand; the cap is 10 + 20 per Storage Depot (about 50 depots) | Placeholder content, Matt's call in 068 |
| Boredom phases 3 to 5's Dream text ([rules/dream.md](rules/dream.md), *Port notes*) | Placeholder content, Matt's call in 068 |
| A first note ("needs …") on a program line grows that line once | Matt's call in 068: the row is kept on purpose, so a note coming and going day to day moves no line below it |
| A held project −/+ keeps stepping when the pointer drifts off it (122) | Captured on purpose, so a reflow can't end the hold; release ends it, and it stops at 0 or the cap |
| A tagged building's price is `cost × scaling^n × floor(1/m)`, then rounded: rarely a unit off the exact `÷m` (2 of ~1,300 rank and count pairs; 134) | The one floor rule in `Fx` (docs/rules/README.md, *Numbers*); shown is what's charged |
| A Nationalist rank lost to Fund's cross penalty shrinks the Dome's cap, which can retire the run (134) | The rule: the cap is ×m and a cap below boredom retires |
| A debug scenario's start notice, cleared by the first action, moves the panel up ~150 px under the pointer | Debug only; a real refusal notice is the deferred row above |
| With the cheats toolbar at 1280 the retire hover still ends "retire now: back online 2…" (280) | Debug only, the bar's wording a 243 default; a player's bar shows it whole (row 216) |
