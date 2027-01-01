# Rulings: simulation, measurement and tooling

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).

- **Sim players.** The default sim player is independent of game speed: it acts whenever a
  decision is useful and skips ahead through stretches that need none. Attention and speed are a
  separate, occasional human model that maps ticks to real minutes ([agents.md](../agents.md)).
- **Sim players are proxies (Matt, 2026-11-30; 178).** When a sim player under-plays (a weak
  economy, never funding something, stalling), fix the player. Never size content down to fit
  it. *The skilled players play Act 1 as one run (Matt, 2026-12-07; 288, replacing 180's
  three-run arc and its run-2 retirement at rank 5; [act1.md](act1.md)):* Act 1 has no
  boredom cap and no retirement, and the Telescope's completion ends its run. The expert's
  plan (`configs/sim/plans/econ_arc.json`) is one Act 1 run: Lunar Cartography funded from
  Full Load, the Telescope paid from every surplus from Friends in High Places on; no
  retire phase and no `run:` phases. *Defaults (180):* a phase's
  `sustain` means Dream for a committed player too, who then buys a Refinery when nothing
  makes He-3 (the oracle is removed, 199). A building eating a cost an act capstone is taking
  pauses once the capstone needs none of what it makes (*default, 178*). *Arc plans (Matt,
  2026-11-30; 183 to 186; removed, 199):* the skilled axis players ran searched integer
  vectors for the whole arc, farmed on remote workers; 185 re-sized the Telescope from them.
  *Since 221* the skilled tier is the generalist ([sim-players.md](sim-players.md)); the
  planner is the expert's ([sim-expert.md](sim-expert.md)).
- **Agent code is player code (022, default).** Sim agents' numbers (knob defaults, weights,
  caps) are strategy, not rules, so CLAUDE.md's "no defaults in code" does not cover them; a
  number that mirrors a config or content value says so in a comment.
- **Hands-off measure (036, default; redefined 2026-11-22).** "Runs are smooth" (Act 1's exit)
  is read by the `handsoff` player: it loads the best known loadout at every reset; once `if`
  is open its only hand move is a stale-run retirement (`stale_days` with nothing bought; from
  Act 2: Act 1 refuses every retirement, 288), a backstop to a loadout's own `retire` line (062).
  Its programs are data, a loadout file in the repo, updated when the rules or the best
  loadout change; runs until `if` opens (and that one) are the expert's at medium's looks
  (221); Conditional Logic lasts a lifetime, so `if` stays open after that. Its
  measure is its credits a run and milestones from run 2 on as a share of the author's on the
  same seeds (the ladder's *Hands-off* table, [experiments.md](../experiments.md#measures)).
  *Its start (Matt, 2026-12-01; 203, the default taken):* `if` already open, the golden
  start (`experiments/handsoff.json`). From a new game it researches Programming and
  Conditional Logic itself (452), the one
  sim player that does (326; before, its first player funded only its goal's projects and `if`
  never opened).
- **View (009, default).** `per_day` and `next_run` keep playing a day or a retirement on a
  copy (exact; they show the next day, not the last). *Sim players get their own view (Matt,
  2026-11-28; 138, overturns 009's "full view"):* `Rules::agent_view`, the one builder with a
  skip flag, leaves out the fields no sim player reads (`view::Shown`: next-run preview,
  breakdown, story, event texts, nav and others); reading one panics. Play is identical to
  the full view, checked on the pinned careers. *Speed-ups that change the generalist's play
  (Matt, 2026-12-17; 394):* one may be applied when the player is no weaker on timelines won
  over 48+ fresh seeds (checked with `handsfree --reference` and the ladder too); all of an
  item's go into one checkpoint rebuild and re-pin. Kept so far: `one_view`
  ([sim-knobs.md](sim-knobs.md)); `no_peek` and a larger `max_gap` were not.
- **Oracle (013; removed, 199).** The rollout player and its ceiling spec are gone
  ([sim-expert.md](sim-expert.md), *The expert*); `hh-sim ladder` and `vs-human` never played it.
- **Play logs across rules changes (Matt, 2026-11-27; 135).** A log loads tolerantly (a
  missing config key takes its default, with a warning); every log carries a play record
  written as the game plays (snapshots about every 10 days; milestones, projects, first
  rank 5, credits a day by run), never recomputed, kept small; `vs-human --skilled` reads
  the record, no replay; best-effort replay on today's rules reports where a log stops
  working; exact replay at the log's revision stays `scripts/baseline.py`'s.
- **Ideology parity (Matt, 2026-11-27; 130, targets placeholders).** One committed player per
  axis at each skill (funds its axis, uses its boredom tool, a
  sensible retirement), read by `hh-sim axes`. *Since 221* each is the generalist committed
  to the axis (medium less what it does not know, 433; *since 245* it runs its axis's tool command,
  Dream or Theorize, as the Nationalist buys Domes; *since 498* every axis buys Act 2 research, the Abstract Theorems included, by what it returns for its price, and *since 367* the Humanist buys a Meditation Garden instead of a Dome while one is buyable); `axes` reports each axis's
  result against the bars below, so a weak or broken axis shows as a number. **Skilled
  bars (Matt, Dec 27; 521, Act 1 being one run since 288):** rank 5 in run 1 on every axis, the axes' mean
  days within 15% of each other (the latest at most 15% after the soonest). A bar today's play misses
  is reported, not tuned for. Medium (from
  Blueprint Archive, Lunar Cartography and Foundation Grant done): rank 5 within one run.
  Levers: `rank_base_score` for when (38.5 since 245), per-axis tool strength for parity (nudges removed, 242), Fund
  identical on every axis. 
- **Two players (221: the generalist by default, the expert on request), the tiers (200):**
  [sim-players.md](sim-players.md); **players run plans (147), the planner (188):**
  [sim-expert.md](sim-expert.md).
- **Human floor (Matt, 2026-11-28; 147).** `vs-human --skilled` reports per milestone
  whether the skilled player is at or ahead of each logged human career; behind on a run-1
  milestone is a warning (kind `human`, `warning_checks.py --human`), never gating.
- **Projects in skilled run 1 (Matt, 2026-11-27; 131).** Projects open at Friends in High Places' start;
  finishing Lunar Cartography in run 1 (Blueprint Archive is Act 2's since 288) is the player's job: bank
  ahead, then fund both at the cap from the day they open (how long that takes is their
  costs over the funding cap). On rules 52
  (Matt, 2026-11-28) the agent and its plan meet it, never a rules change.
- **Projects by their return (Matt's ask, 291, for the rank-5 ones; every one of a timeline's own since 537).** The
  generalist weighs what a project returns over the time the timeline has left against what it costs, funds
  it when it pays and can skip any; no cost or reward moves for it. *Defaults (537):* it pays from 150% of the
  price, comes ahead of the run's growth from 400%, and an Insight counts at what its talent points return (601)
  ([generalist-projects.md](../generalist-projects.md)). The Foundation Grant is the exception (Matt, Dec 28; 538): every tier
  pays for it first once it is open, until its goods are paid too (540), as every player is expected to get it.
- **Roster (131, default).** Fixtures `random`, `greedy`; tiers casual, medium,
  skilled and strong (354), all the generalist (Matt, 2026-12-03; 221: [sim-players.md](sim-players.md));
  the expert (`author`, on request); the measure `handsoff`; the human models
  ([agents.md](../agents.md), *Roster*).
- **Set current quest, debug checkpoints, the live autoplayer, the autopilot's every-step
  test:** [sim-debug.md](sim-debug.md) (split out in 372).
- **The hands-free benchmark (Matt, 2026-12-07; 294; 296).** Saved programs played from
  Act 2's first run ([handsfree.md](../handsfree.md)). Since 296 (Matt, Dec 8) the start owns
  every programming unlock and Artificial Cognition's permanent unlock (Introspect, the
  Cortex and its free point), not the timeline project, and the programs alone act; 294's
  start (the hand doing only what Metaprogramming's lines would) stays as `--old-start`.
  *Executor defaults (294, 296, until Matt rules):* the unlocks granted at the hand-over if
  missing (each research as its career flag, so never re-bought);
  Cortex setups written straight into the library; the generalist plays live to Act 2;
  `--reference` is the plain generalist (`--granted` gives it the new start's unlocks).
- **Achievements are earned in a mode (Matt, Dec 14; 366).** A player earns them in a
  dedicated mode: it switches into a setup aimed at one row (or at as many entries as it can
  get), then back to normal play. Their bonuses are strictly positive, so their worth is never
  judged by whether normal play earns them; sim checks use the achievement program sets
  (`configs/sim/achievements/`).
- **Tuning items farm their careers (Matt, 2026-12-09; 308).** A read of independent careers
  runs through `farm-seeds` on the remote workers, not as local batches
  ([farming.md](../farming.md)). *Executor defaults (308, until Matt rules):* farmed files come
  from `configs/` and `experiments/results/*/farm/` only; a record and `--table` leave out each
  career's wall time, so a farmed table equals the local one less that token.
- **A faction's mechanic is judged by its faction's objective (Matt, 2026-12-16; 385).**
  Players switch factions for different objectives (Earth Tech may come easier as a
  Rationalist even where a Nationalist makes more wave progress), so a faction's mechanic is
  measured on what that faction serves, with it against without it, not by Nationalist wave
  wins. A sim player's failure to win on an axis is a finding about that player's play, never
  worded as the axis being weak.
- **A mechanic is viable** when a specialist that uses it wins at least half the generalist's timelines (385;
  its reads predate 513's Earth Tech, prices and loading).
- **Checkpoints go stale** on any edit to their sources and any `hh-core` edit past a comment (495,
  [checkpoints.md](../checkpoints.md)): batch edits to the generalist, and never run two engine items side by side.
- **`ab`'s content arms run on the main box only.** A question about wins goes to the strong player's timelines 3-4
  from a fork; credits or waves are read instead where they settle sooner.
- **The sim baseline** is `experiments/results/551_fleet_balance_two_ways/`, or a later item's that replaces it. It predates
  608, 625 and 635; the newest snapshot, timelines 1 and 2 only, is `experiments/results/625_own_ships_by_earth_tech_and_winnable_wave_one/`.
- **Boredom is calibrated in Matt's own play:** he thinks the sim players are bad at breaking Dream.
- **Warning checks.** Surfaced, never gating; which are on: `scripts/warning_checks.py`'s docstring.
- **The effect audit (Matt, 2026-12-20; 428).** `python scripts/effect_audit.py`
  ([effect-audit.md](../effect-audit.md)) covers everything reasonable to audit: projects, Cortex
  talents, research, Earth Tech, buildings, commands, events, achievements, ideology passives,
  and whatever else grants or shows an effect. A reward reachable before the thing it modifies
  exists (the AI Consciousness Act before Introspect, in Act 1) is fine and is not a finding:
  Act 1 is tutorial. Executor defaults: a flag waiting on Matt is silenced by an exception whose
  why reads "Matt's call, NNN report"; text with no effect data beside it (panels, story) is
  read by hand, not rowed; the `effects` warning runs only when its inputs were touched.
- **Judge paused (Matt, 2026-11-27).** The judge's M2-M14 lines and run 1's length bands
  (ticks and real minutes) for author and casual are off (`judge.paused` in
  `configs/sim/milestones.json`; no `balance:` lines from them) until the balance work
  starts, when they are rebased from Matt's play records. M1 stays judged, and 130's `axes`
  parity bars stay live.
