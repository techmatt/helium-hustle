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
| A capped resource whose surplus a project takes shows "+12/day" with no cap mark while it sits at 500/500 (322) | A view `to_projects` per resource and a capped-style rate mark: "N a day to projects" |
| The fall's backdrop is dated the day before the arrival ("2199, day 365" under "2200: the swarm arrives") (322) | Date it by the timeline's end day (`last_end`) while the fall shows |
| ATLAS's card shows the last run's Attention and strength on a new run's first day (set only at his day) (322) | Recompute Attention and ask at a run's start (no countdown or fade) |
| A building owned but locked (Foundation Grant's copies) says "Locked" with no why (322) | The view names the requirement; the card shows it |
| Projects' intro restates each section's carry-over line (322) | (Matt's call) a pointer: "each section says what it keeps" |
| Bootstrap's reward ends "…the run number and timeline readings with %" (322) | (Matt's call) "…and the remainder operator % (`if run day % 7 = 0`)" |
| ATLAS's first slide writes "the moon" (Matt's verbatim, 314) (322) | (Matt's call) "the Moon" |
| The `cortex` debug scenario starts at land 200, past ATLAS's mark (120): his scene opens over it (322) | (Matt's call) land under 120 |
| `hh-sim timelines`' achievement reader stamps entries earned on a timeline's last wave in the next timeline, day 0 (321) | Stamp with the ended timeline's record |
| Other icon glyphs Plex lacks (✓ ∞ ★ ⠿ ▲ ⚙ …) may each cost a first-draw font search like ◆ did (~1 s) (322) | Time each first draw; draw the costly ones or bundle a symbol subset |
| Switching a program to Blocks mode takes ~550 ms on an Act 2 game (a 7-line nested program; not a fallback glyph: drawing ⠿ and the other symbols first changes nothing) (322) | Profile the switch; likely whole-state calls across the wasm boundary per row |
| A ~300 ms frame as the arrival battle opens (322; qa *new* tags it known) | Pre-build the battle's sprites before its first frame |
| The arrival battle (30 warships) takes ~146 s at 4x before Continue: qa's *input* finding each pass (322) | (Matt's call) a faster top speed, or Continue (skip to the result) from the start |
| Achievement text against its check (321's set, 322): Lean Fleet "under 200,000" (327; `cost_at_most`, ≤); Arbitrageur's "a run whose launches pay 20,000" (per run-year); Broad Front has no verb | (Matt's call) "at most 200,000"; "In one year of a run, have launches pay 20,000 credits while…"; "Reach 5 upgrades on every…" |
| Content against play (322): Earth's Armada lists the Ships group as its reward (it opens as the quest starts); A Ship of Your Own's payoff says "same class" (after an AEGIS the bonus ship differs); AEGIS "Every nation's yards build one ship" (it is built on the Moon); Tender "mends big ships" (any damaged ship, big ones fastest) | (Matt's call) drop the reward line; "a second warship"; "built here on the Moon"; "Mends the ships near it, big ones fastest" |
