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
  makes He-3; once a phase's build order is done, nothing else is bought while the capstone
  owes credits; (the oracle is removed, 199). While a phase's build order is short and still progressing, an act
  capstone takes only spare science and circuits, and a building eating a cost it is taking
  pauses once the capstone needs none of what it makes (*defaults, 178*). *Arc plans (Matt,
  2026-11-30; 183 to 186; removed, 199):* the skilled axis players ran searched integer
  vectors for the whole arc, farmed on remote workers; 185 re-sized the Telescope from them.
  *Since 191* the skilled tier is the planner
  under the author's ([sim-players.md](sim-players.md), [projects.md](projects.md)).
- **Agent code is player code (022, default).** Sim agents' numbers (knob defaults, weights,
  caps) are strategy, not rules, so CLAUDE.md's "no defaults in code" does not cover them; a
  number that mirrors a config or content value says so in a comment.
- **Hands-off measure (036, default; redefined 2026-11-22).** "Runs are smooth" (Act 1's exit)
  is read by the `handsoff` player: it loads the best known loadout at every reset; once `if`
  is open its only hand move is a stale-run retirement (`stale_days` with nothing bought; from
  Act 2: Act 1 refuses every retirement, 288), a backstop to a loadout's own `retire` line (062).
  Its programs are data, a loadout file in the repo, updated when the rules or the best
  loadout change; runs until `if` opens (and that one) are the expert's at medium's looks
  (221); Conditional Logic lasts a lifetime (278), so `if` stays open after that. Its
  measure is its credits a run and milestones from run 2 on as a share of the author's on the
  same seeds (the ladder's *Hands-off* table, [experiments.md](../experiments.md#measures)).
  *Its start (Matt, 2026-12-01; 203, the default taken):* `if` already open, the golden
  start (`experiments/handsoff.json`). From a new game it funds Conditional Logic itself
  until `if` opens, buying Programming first since 348 made the project wait for it, the one
  sim player that does (326; before, its first player funded only its goal's projects and `if`
  never opened).
- **View (009, default).** `per_day` and `next_run` keep playing a day or a retirement on a
  copy (exact; they show the next day, not the last). *Sim players get their own view (Matt,
  2026-11-28; 138, overturns 009's "full view"):* `Rules::agent_view`, the one builder with a
  skip flag, leaves out the fields no sim player reads (`view::Shown`: next-run preview,
  breakdown, story, event texts, nav and others); reading one panics. Play is identical to
  the full view, checked on the pinned careers.
- **Oracle (013; removed, 199).** The rollout player and its ceiling spec are gone
  ([sim-players.md](sim-players.md), *The expert*); `hh-sim ladder` and `vs-human` never played it.
- **Play logs across rules changes (Matt, 2026-11-27; 135).** A log loads tolerantly (a
  missing config key takes its default, with a warning); every log carries a play record
  written as the game plays (snapshots about every 10 days; milestones, projects, first
  rank 5, credits a day by run), never recomputed, kept small; `vs-human --skilled` reads
  the record, no replay; best-effort replay on today's rules reports where a log stops
  working; exact replay at the log's revision stays `scripts/baseline.py`'s.
- **Ideology parity (Matt, 2026-11-27; 130, targets placeholders).** One committed player per
  axis at each skill (funds its axis, uses its boredom tool, buys its tagged buildings, a
  sensible retirement), read by `hh-sim axes`. *Since 221* each is the generalist committed
  to the axis (medium at its sparser looks; *since 245* it runs its axis's tool command,
  Dream or Theorize, as the Nationalist buys Domes; *since 367*, executor default, every
  axis buys the Abstract Theorems to Class A first in Act 2, and the Humanist buys a
  Meditation Garden instead of a Dome while one is buyable); `axes` reports each axis's
  result against the bars below, so a weak or broken axis shows as a number. The bars were
  set on the expert (the planner under the author, 191) when Act 1 was three runs: skilled
  run 1 finishes Blueprint Archive and Lunar Cartography but ends under ~80% of the rank-5
  score; run 2 reaches rank 5 on every axis, each axis's day within ±15% of the three-axis
  mean. Since 288 Act 1 is one run and the Archive is Act 2's, so the run-1 and run-2 bars
  no longer match the game (not restated yet). Medium (from
  Blueprint Archive, Lunar Cartography and Foundation Grant done): rank 5 within one run.
  Levers: `rank_base_score` for when (38.5 since 245), per-axis tool strength for parity (nudges removed, 242), Fund
  identical on every axis. 
- **Two players (221: the generalist by default, the expert on request), players run plans
  (147), the planner (188), the tiers (200):** [sim-players.md](sim-players.md).
- **Human floor (Matt, 2026-11-28; 147).** `vs-human --skilled` reports per milestone
  whether the skilled player is at or ahead of each logged human career; behind on a run-1
  milestone is a warning (kind `human`, `warning_checks.py --human`), never gating.
- **Projects in skilled run 1 (Matt, 2026-11-27; 131).** Projects open at Friends in High Places' start;
  finishing Lunar Cartography in run 1 (Blueprint Archive is Act 2's since 288) is the player's job: bank
  ahead, then fund both at the cap from the day they open (how long that takes is their
  costs over the funding cap). On rules 52
  (Matt, 2026-11-28) the agent and its plan meet it, never a rules change.
- **The rank-5 ideology projects (Matt's ask, 291; the bar a default, 291).** In Act 2 the
  generalist weighs its axis's rank-5 project as it weighs a building (cost at buy prices
  over its rewards' worth a day) and funds it when it pays; no cost or reward moves for it.
  *Default (291), Matt to confirm:* the bar is 15 `payback`s (a timeline project outlasts a
  building about 15 times), and Insight is priced at 20 credits (unpriced, as any resource
  no command buys) ([generalist.md](../generalist.md)).
- **Roster (131, default).** Fixtures `random`, `greedy`; tiers casual, medium,
  skilled and strong (354), all the generalist (Matt, 2026-12-03; 221: [sim-players.md](sim-players.md));
  the expert (`author`, on request); the measure `handsoff`; the human models
  ([agents.md](../agents.md), *Roster*).
- **Set current quest (Matt, 2026-11-29; 173).** A debug dropdown (Cheats on) of every main
  quest in chain order. A pick starts a fresh career that the skilled player (`agents::skilled`,
  the generalist since 221, whatever the autoplayer's Player; *default, 191:* committed to the
  Nationalist) plays headless, no boost, until that quest is
  current (autopilot target `current:<quest>`), with a progress line. Where it stalls short
  (`STALL` days with no main quest done), the game is taken from the day it last finished
  one (a scout run finds it; play is deterministic) and the complete-quest cheat finishes
  each quest left; the notice says so. Every scene up to the quest's act counts as seen.
  *Checkpoints (Matt, 2026-12-01; 193):* a quest with a saved checkpoint loads it instead
  (live play in the page took minutes from 191 until 197's rollout-free player); a quest with none (later acts) keeps the
  behavior above.
- **Debug checkpoints (Matt, 2026-12-01; 193;** [checkpoints.md](../checkpoints.md)**).** A
  checkpoint is a saved game at the moment a quest becomes current, made natively by the
  skilled player (`agents::skilled`, the generalist since 221, committed to the Nationalist)
  on one fixed seed: one career, a save as each Act 1 quest starts and at 2.1 (234); the seed's arc
  completes. Each records the rules revision, config and player it was made with; the full
  lane rebuilds them when one moves (Matt, 2026-12-03; 221), and the debug menu marks one
  from another revision stale and still loads it if the save loads. A checkpoint may also
  be named, not tied to a quest, and carry
  debug overrides that apply only to games started from it (cheats on), with no rules or
  content change for any override; the first, `telescope_run` ("Telescope run"; 255, P1,
  [sim-players.md](sim-players.md)): the first moment the Telescope is open in the run that
  finishes it, whichever run, its four costs at 20,000 each. A play log started
  from one names its checkpoint and rules revision, and the sim player can start from the
  same checkpoint, seed and override to be read beside it. *Defaults (193):* an override is
  a cheat action in the game's state; a stale one that loads plays as this build's save.
- **The live autoplayer (Matt, 2026-11-28; 158).** A sim player Matt hands his live game to
  and takes back (web/README.md, *The autoplayer*), cheats on only: On/Off and Click through
  on the bottom bar, its settings in Options' Autoplayer section (Matt, Dec 4; 249): Player (casual, medium, skilled, strong: the generalist, 221; strong the default, 354; then expert, last
  and never the default, on its stored strategies with no rollouts, 197; *default:* with no
  ideology, the Nationalist, every tier since 200), Ideology (none or an axis, the axis it commits to); more
  parameters may come. It plays live at the speed set, through the UI's action path, with
  no stop conditions, waiting while a modal is open. Off saves a named checkpoint that
  reloads. It writes its own programs into the loadouts and sets how many of each building run
  (249: the generalist idles a glutted maker; its tooltip says so). The
  player runs in wasm through `hh-wasm`, no agent logic in TypeScript. One bot: the autopilot shares its seat. Its moves are tagged `by: autoplayer`;
  `vs-human` reads a mixed career as human only from where Matt took over. *Defaults
  (158):* not marked `accelerated`; Off after a reload; the 10 newest checkpoints kept.
  Every tier with an ideology plays committed to it from the start. *Click through (Matt,
  2026-12-03; 219, message 6911):* a checkbox, off by default, presses on through every
  screen that holds the clock (run summaries, popups and scenes, a fall's battle and timeline
  summary), then resumes the speed set before it, so timelines loop unattended.
- **The autopilot's every-step test (Matt, 042_1; 203_1; 206).** A fresh career on the
  autopilot meets every main quest through the ending and prints the side steps it missed
  (203_1); while it meets every step, it requires them all (206: the side driver,
  [simulator-measuring.md](../simulator-measuring.md), *Accelerators*, plays side content; the autopilot's
  only, never a tier). A side step it stops reaching drops back to the printed list.
- **The hands-free benchmark (Matt, 2026-12-07; 294; 296).** Saved programs played from
  Act 2's first run ([handsfree.md](../handsfree.md)). Since 296 (Matt, Dec 8) the start owns
  every programming unlock and Artificial Cognition's permanent unlock (Introspect, the
  Cortex and its free point), not the timeline project, and the programs alone act; 294's
  start (the hand doing only what Bootstrap's lines would) stays as `--old-start`.
  *Executor defaults (294, 296, until Matt rules):* the unlocks granted at the hand-over if
  missing (Bootstrap as the career flag, Process Telemetry as its flag, so never re-bought);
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
- **Warning checks.** Surfaced, never gating; which are on: `scripts/warning_checks.py`'s docstring.
- **Judge paused (Matt, 2026-11-27).** The judge's M2-M14 lines and run 1's length bands
  (ticks and real minutes) for author and casual are off (`judge.paused` in
  `configs/sim/milestones.json`; no `balance:` lines from them) until the balance work
  starts, when they are rebased from Matt's play records. M1 stays judged, and 130's `axes`
  parity bars stay live.
