# QA findings: deferred

Findings bug hunts left for Matt's decision, each with a recommendation. Split from
[qa-findings.md](qa-findings.md) (322), which holds the fixed rows and links here; read both
before a hunt and never re-report an item on either. A row Matt settles leaves this table:
fixed, to qa-findings.md's; declined, to [qa-wont-fix.md](qa-wont-fix.md).

| Finding | Recommendation |
|---|---|
| Adversaries' dumps counted from the 50 kept lines | A per-run counter (a state change) |
| A save holds every action: ~40,000 actions outgrow localStorage | Record in the play log, or compress |
| At 10x a late wake runs two days per redraw and the frame skips a line (an e2e flake under load) | Frame from the days actually run |
| "Output at cap" beside its resource at 0: the stall is judged before production | A rules item for the balance work (Matt) |
| After a timeline ends, Blueprint Archive (and the Telescope) is offered again; funding it gives nothing new | Hide a project whose effects are all spent, or say so on its card |
| A Blocks number box being typed in keeps its draft on its row index: an instruction inserted above it (keyboard focus only) moves the draft to another line | Key the rows by a stable id |
| A refusal notice stays up until the next accepted action or its ×, across days and a retirement (seen 160 days on, under 089's since-removed Run) | Clear it at a run's end, or fade it after ~5 s |
| A program's tab light is red on a run's first day (and a scenario's start) before any day has run: "no steps ran", nothing wrong yet | No light (or a gray one) until the run's first day has played |
| A Buildings section keeps its header after its last card is sold (bonus copies of a building not yet unlocked) | Size sections by unlocked buildings only, as the ruling says |
| `playlog --human-models` is parsed and loaded but changes nothing | Remove it from `playlog` |
| The autoplayer's On/Off mashed saves one identical checkpoint per Off, pushing older ones out of the 10 kept | Skip a checkpoint at the newest one's tick |
| `playlog`/`vs-human` say the autoplayer "played to tick N+1" on a checkpoint's log | Print the logged handover tick |
| None of Matt's play logs (rules 45 and older) replays on this build, and `vs-human --skilled` (131) runs on none of them: a 130 build (`baseline.py`) has no `--skilled` (134) | Fine for `playlog`; for `--skilled`, play a fresh career on the current build |
| `run3_telescope`'s seeds all played one game (its run 3 drew no randomness: no pads), so its 6-seed search and held-out reads were one sample (204; now `telescope_run`, run 1 on its seed since 288: unchecked) | Search it on one seed, or perturb the start per seed |
| A planner `fit=N` knob is ignored wherever stored strategies play (the run's strategy overwrites it) (204) | Refuse `fit` beside `strat`, or let the knob win |
| The super timeline has no AEGIS (draft, 252) | Matt's design |
| Projects' intro restates each section's carry-over line (322) | (Matt's call) a pointer: "each section says what it keeps" |
| Bootstrap's reward ends "…the run number and timeline readings with %" (322) | (Matt's call) "…and the remainder operator % (`if run day % 7 = 0`)" |
| ATLAS's first slide writes "the moon" (Matt's verbatim, 314) (322) | (Matt's call) "the Moon" |
| The `cortex` debug scenario starts at land 200, past ATLAS's mark (120): his scene opens over it (322) | (Matt's call) land under 120 |
| The arrival battle (30 warships) takes ~146 s at 4x before Continue: qa's *input* finding each pass (322) | (Matt's call) a faster top speed, or Continue (skip to the result) from the start |
| Achievement text against its check (321's set, 322): Lean Fleet "under 200,000" (327; `cost_at_most`, ≤); Arbitrageur's "a run whose launches pay 20,000" (per run-year) | (Matt's call) "at most 200,000"; "In one year of a run, have launches pay 20,000 credits while…" |
| Content against play (322): Earth's Armada lists the Ships group as its reward (it opens as the quest starts); A Ship of Your Own's payoff says "same class" (after an AEGIS the bonus ship differs); AEGIS "Every nation's yards build one ship" (it is built on the Moon); Tender "mends big ships" (any damaged ship, big ones fastest) | (Matt's call) drop the reward line; "a second warship"; "built here on the Moon"; "Mends the ships near it, big ones fastest" |
| At 1280 a nav tile's name beside a dot is cut with nothing to read it by ("Achievem…"): 349 took the tile hovers that held it (381) | (Matt's call, 349's ruling) a plain title on the name only while it is cut; or the dots over the tile's top-right corner so the name keeps its room |
| At 1280 Earth Tech's node names break mid-word ("Overclocki / ng", "Supercon / ductive…", "Dreadnou / ght-class"): 368's two-line wrap with `break-word` (`hyphens: auto` does nothing in headless Edge) (381) | (Matt's call) break only at spaces, a word too long ending in an ellipsis; or names a size smaller in the 1280 layout |
| At 1280 in Act 2, once boredom's cap has four digits ("1,202 / 2,000"), every resource name in the left column ends in an ellipsis ("Regoli…", "Heliu…", "Bored…") (381) | (Matt's call) boredom's row compact ("1.2K / 2K"), only in the left column; or a narrower rate column |
| Act 1's right column cuts the first command a player meets: "Buy Prope… · needs 10" beside an empty bar, at 1280 (the row's card has it whole) (381) | The bar gives way before the name; or the status slot under the name when the row is that narrow |
| Stats in Act 2's first runs: "Longest run 0 days", "Best run shipments 0", "Peak energy 0/day" after a ten-year Act 1 run (288: Act 1's run sets no record) (381) | (Matt's call) "(Act 2 runs)" in the section's heading, or Act 1's run counted |
| qa: from a hand-played run 1 the debug autopilot's quest step at the Telescope didn't finish in 90 s on 2 of 3 passes (seeds 12, 13: Programs A and C held all 5 processors, credits −15/day); a rerun of seed 12 finished at once (381) | qa's note now carries the pilot's line: read it when it recurs before touching the generalist |
| A building unlocked by research bought while paused, then Retire at once, is not in the career's lists (Programs pickers) until unlocked again: the set is noted each tick, not at a retirement (376; code read, 381) | Note the set in `close_run` too (state: moves the fingerprint, a rules bump) |
