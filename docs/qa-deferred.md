# QA findings: deferred

Findings bug hunts left for Matt's decision, each with a recommendation. Split from
[qa-findings.md](qa-findings.md) (322), which holds the fixed rows and links here; read both
before a hunt and never re-report an item on either. A row Matt settles leaves this table:
fixed, to qa-findings.md's; declined, to [qa-wont-fix.md](qa-wont-fix.md).

| Finding | Recommendation |
|---|---|
| Adversaries' dumps counted from the 50 kept lines | A per-run counter (a state change) |
| At 10x a late wake runs two days per redraw and the frame skips a line (an e2e flake under load) | Frame from the days actually run |
| "Output at cap" beside its resource at 0: the stall is judged before production | A rules item for the balance work (Matt) |
| After a timeline ends, Blueprint Archive (and the Telescope) is offered again; funding it gives nothing new | Hide a project whose effects are all spent, or say so on its card |
| A Blocks number box being typed in keeps its draft on its row index: an instruction inserted above it (keyboard focus only) moves the draft to another line | Key the rows by a stable id |
| A refusal notice stays up until the next accepted action or its ×, across days and a retirement (seen 160 days on, under 089's since-removed Run) | Clear it at a run's end, or fade it after ~5 s |
| A program's tab light is red on a run's first day (and a scenario's start) before any day has run: "no runs today", nothing wrong yet | No light (or a gray one) until the run's first day has played |
| A Buildings section keeps its header after its last card is sold (bonus copies of a building not yet unlocked) | Size sections by unlocked buildings only, as the ruling says |
| `playlog --human-models` is parsed and loaded but changes nothing | Remove it from `playlog` |
| The autoplayer's On/Off mashed saves one identical checkpoint per Off, pushing older ones out of the 10 kept | Skip a checkpoint at the newest one's tick |
| `playlog`/`vs-human` say the autoplayer "played to tick N+1" on a checkpoint's log | Print the logged handover tick |
| None of Matt's play logs (rules 45 and older) replays on this build, and `vs-human --skilled` (131) runs on none of them: a 130 build (`baseline.py`) has no `--skilled` (134) | Fine for `playlog`; for `--skilled`, play a fresh career on the current build |
| A planner `fit=N` knob is ignored wherever stored strategies play (the run's strategy overwrites it) (204) | Refuse `fit` beside `strat`, or let the knob win |
| The super timeline has no AEGIS (draft, 252) | Matt's design |
| The `cortex` debug scenario starts at land 200, past ATLAS's mark (120): his scene opens over it (322) | (Matt's call) land under 120 |
| qa: from a hand-played run 1 the debug autopilot's quest step at the Telescope didn't finish in 90 s on 2 of 3 passes (seeds 12, 13: Programs A and C held all 5 processors, credits −15/day); a rerun of seed 12 finished at once (381) | qa's note now carries the pilot's line: read it when it recurs before touching the generalist |
| A break on the day a run retires: the summary's Continue starts the new run at Settings' Speed after retirement and drops the break (435) | Leave: the new run's rule wins |
| Retirement's "Earth's scientists keep working on the tracks you chose" says more than the gap does: only Focus's share goes to the ticked tracks, the rest of Earth's research is split as in play (446) | (Matt's call, 444's wording) "While you are gone, Focus keeps its share on the tracks you chose: Industry." |
| Fringe Institute's own Earth Tech shows under *Other income*, beside the Proving Grounds, though it goes only to Fringe; its hover says so now (446) | (Matt's call, 368's layout) Leave it, or show it on Fringe's row |
| Projects' header says "each section says what it keeps across retirements", but Global's section says nothing (429's header against 353's no-note ruling) (446) | (Matt's call) Header: "Fund big projects a little each day; progress carries across retirements, and funding rates reset each run." |
