# QA findings: deferred

Findings bug hunts left for Matt's decision, each with a recommendation. Split from
[qa-findings.md](qa-findings.md) (322), which holds the fixed rows and links here; read both
before a hunt and never re-report an item on either. A row Matt settles leaves this table:
fixed, to qa-findings.md's; declined, to [qa-wont-fix.md](qa-wont-fix.md).

| Finding | Recommendation |
|---|---|
| (552) A `fund orbital drydock 10` line that ran once, its rate cut to the most a day, follows the next copies' most past 10 until it runs again | Keep the N with the rate (new saved state, a revision); rare, since a line in a loop resets it daily |
| (552) Text open across a run's end: Clear, other lines applied, then two undos in the next run bring the first program back without its name | Reset the editor's undo marks only when the startup program loaded into the tab; rare |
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
| A planner `fit=N` knob is ignored wherever stored strategies play (the run's strategy overwrites it) (204) | Refuse `fit` beside `strat`, or let the knob win |
| The `cortex` debug scenario starts at land 200, past ATLAS's mark (120): his scene opens over it (322) | (Matt's call) land under 120 |
| qa: from a hand-played run 1 the debug autopilot's quest step at the Telescope didn't finish in 90 s on 2 of 3 passes (seeds 12, 13: Programs A and C held all 5 processors, credits −15/day); a rerun of seed 12 finished at once (381) | qa's note now carries the pilot's line: read it when it recurs before touching the generalist |
| (584) A main quest finished by a run's last day pays its credits or science into the run that ends: the popup, read in the next run, says "You get 5,000 credits" and the stock shows none of it. Letting Go and The Base Runs Itself (Parallel Processing's Insight is kept) | (Matt's call) pay it into the next run's opening stock |
| (617) A note inside an `if` that names a variable not declared yet loses its indent; once the variable is declared, the lines under the note stay red until the note is indented again | Keep such a note with its indent, as a red line is kept; rare and visible, but it changes what a saved program holds (the light, a `var` line below it) |
| (617) The first time Space opens after the page loads, one frame takes 0.25-0.45 s (headless Chrome): the turning Earth's WebGL being set up (596; without it, 33 ms) | Leave unless it shows on your own machine; then set it up earlier, behind First Contact's slides or a load |
| A break on the day a run retires: the summary's Continue starts the new run at Settings' Speed after retirement and drops the break (435) | Leave: the new run's rule wins |
