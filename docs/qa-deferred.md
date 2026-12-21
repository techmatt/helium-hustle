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
| Achievement text against its check (321's set, 322): Lean Fleet "under 320,000" (327; `cost_at_most`, ≤); Arbitrageur's "a run whose launches pay 20,000" (per run-year) | (Matt's call) "at most 320,000"; "In one year of a run, have launches pay 20,000 credits while…" |
| Content against play (322): Earth's Armada lists the Ships group as its reward (it opens as the quest starts); A Ship of Your Own's payoff says "same class" (after an AEGIS the bonus ship differs); AEGIS "Every nation's yards build one ship" (it is built on the Moon); Tender "mends big ships" (any damaged ship, big ones fastest) | (Matt's call) drop the reward line; "a second warship"; "built here on the Moon"; "Mends the ships near it, big ones fastest" |
| qa: from a hand-played run 1 the debug autopilot's quest step at the Telescope didn't finish in 90 s on 2 of 3 passes (seeds 12, 13: Programs A and C held all 5 processors, credits −15/day); a rerun of seed 12 finished at once (381) | qa's note now carries the pilot's line: read it when it recurs before touching the generalist |
| A paged save set aside (its actions unreadable in IndexedDB) exports as stored, without its stored actions; the chunks kept for that export are never read (399) | The aside's Export reads its chunks and writes what they hold inline, naming any gap |
| Import everything whose final `hh.save` write fails (storage full, rare since 398): the page resumes the old game, whose next save writes the old libraries back over the backup's (399) | Reload to the old game on that failure, as the unreadable-backup branch does |
| qa's Everything (the debug autopilot, played on from the last scenario, `fumes_jump`) stalls at Artificial Cognition on every pass: 40,000 days with only credits funded, 180k credits unspent, one processor; so the sweep never audits the later-act panels (`ending`). From the `cortex` scenario it reaches Earth's Armada in 2 s. Cause not pinned (425) | Play qa's end on from `cortex` when `fumes_jump` stalls, and fix the drivers' Artificial Cognition funding in a sim item |
| Line results (413) with two or more processors: a later step of the same day starts the next pass and clears the finished one, so the last lines' tints (a red one too) show only on some days; a `break` as a program's last line pauses on a pass already cleared (425) | (Matt's call) Keep a finished pass until the next day's first step |
| `break` is accepted inside `load {…}` braces, though its card and programs-verbs.md say "commands and verbs only" (425) | (Matt's call) Allow it and name it in both texts |
| The `break` card says it pauses "every time it is reached"; the page pauses once, at the end of a day a program passed it (416's default), however many times (425) | (Matt's call) "Pauses the game at the end of any day a program passes this line" |
| The Fund commands' text states a flat "rises by 1 … fall by 0.5" (commands.json), shown in a `fund` line's hover beside Ideologies' real per-fund figures (records, Unity, achievement rows change both) (425) | (Matt's call) Drop the figures, as `programs.fund_ideology_help` does |
| Space's intel line "grows {per_day} a day" is the scouts' gross gain: with the Swarm Jammer the parts above it net less, to 0 (425) | (Matt's call) "Scouts here add {per_day} a day…" |
| `programs.fund_help` and `until_done_help` say a fund line is done once its project completes; a ship's (repeatable) never is (405's default) (425) | (Matt's call) Add "a ship's line never is" |
| `programs.focus_help` leaves out that ticks also steer Earth's own Focus share; Ice Extractor Tuning says Earth shares it "once they reach" its upgrade, a Pick-one part the player must pick (425) | (Matt's call) Name the Focus share; "once you pick" |
| Adversaries' Active-first order (418) moves every card below one that turns Active or Away, under the pointer (ATLAS's buttons at 10x) (425) | Hold the order while the pointer is over the panel |
| A break on the day a run retires: the summary's Continue plays the new run at 1x (117), the break dropped (425) | Leave: the new run's rule wins |
| Ctrl+S is matched by key code as well as letter (402), so Dvorak's Ctrl+O saves; the tab row's "Hands off since day 1 (1 day)" marker wraps to two lines at 1280 and pushes Program E to a second row (425) | Match the code only when the key is no Latin letter; `nowrap` on the marker |
