# 224: Earth Tech real

Earth Tech runs in the engine (module `earth_tech`, rules revision 68) behind 220's view,
to Matt's rulings of 2026-12-03 ([docs/rulings/act2.md](../../../docs/rulings/act2.md)).
Rules: [docs/rules/earth_tech.md](../../../docs/rules/earth_tech.md); view:
[docs/ui/earth-tech.md](../../../docs/ui/earth-tech.md). Every number is a placeholder.

## What was built

- **Tracks** (`content/earth_tech_tracks.json`): Industry, Space, Society open from Act 2's
  start; Fringe locked until 2.4 Silenced. Each open track gains `passive_per_day` (0.5) a
  played day.
- **Funnel** (`set_earth_tech_funnel`, steps of `funnel_step` = 10%): that share of every
  science gain through `attention::produce` goes to `earth_tech_points` instead, 1:1.
- **Proving Grounds** (research `proving_grounds_charter`, 250 science): 4 Earth Tech and
  0.5 credits a day, 3 energy upkeep, 8 land, a flat price (land's price is its curve).
  Replaces the Experiment Lab, and 2.2's goal is now "Build a Proving Grounds."
- **Split:** each day's stock (funnel plus Proving Grounds) goes evenly to the ticked open
  tracks, or to every open one when none is ticked; the last share takes the rounding rest.
- **Upgrades** (`content/earth_tech.json`, 19 rows): reached at track thresholds, nothing
  spent; three "Pick one" branches wait for `earth_tech_pick`. Society's first,
  **Introspection** (50, `forever`), sets the `introspect` flag: the Cortex's unlock, which
  replaces the Introspection project (Matt, message 7138). Boredom Dampers is Society 700.
  Fringe has no rows: the Consensus Engine, Meta-Controller and Temporal Vault are deleted
  (Matt, 7138); quests 3.1, 3.2 and 4.1 ask for 400, 1,000 and 2,000 Earth Tech made in a
  timeline, and 3.2 and 4.1 set the `reset_plan` and `vault` flags.
- **Earth Tech made** (`Timeline.science_made`, the repel's measure) counts what was sent
  (funnel, Proving Grounds), not the passive growth, so the draft repel still needs effort.
- **Persistence:** a retirement sends the run's stock first, then the gap passes with no
  growth; a fall wipes points, reached rows and picks; the funnel, ticks, `seen` and
  `forever` rows stay.
- **Cortex switching (parked P1):** additions work at once (or the first day a point
  frees, `cortex::promote`); removals, splits' switches,
  respecs and loaded setups queue on `Career.cortex_plan` and apply at the next retirement
  (`career::new_run`); a re-add cancels a removal; a fall wipes both. Start-of-run grants
  (`grant` on a talent row; placeholder: Bulk Orders, +50 credits, regolith, ice and
  titanium a rank) pay at purchase and at each run's start, at most once a run per rank
  (`Run.cortex_paid`).

## Done-when, as tests (`crates/hh-core/src/tests/earth_tech.rs`)

| Bar | Test |
|---|---|
| a 50% funnel halves science income and grows the ticked tracks | `a_50_percent_funnel_halves_science_income_and_grows_the_ticked_tracks` |
| a Proving Grounds (after its research) adds Earth Tech and credits | `proving_grounds_after_their_research_add_earth_tech_and_credits` |
| a fall wipes Earth Tech, a retirement keeps it | `a_retirement_keeps_earth_tech_and_a_fall_wipes_it_but_not_the_settings` |

The P1 bars: `tests/cortex.rs`,
`removals_wait_for_the_retirement_and_a_queued_build_applies_there` and
`start_of_run_talents_pay_once_a_run_and_a_readd_cancels_a_removal`.

## The view

`check.mjs` drives `vite preview`: from 1.6's checkpoint, the funnel at 50% on Industry,
Industry's 1,300 branch waiting with the nav dot, then picked; the Cortex's pending removal,
queued addition and switch. Shots in `shots/` (also `224_*.png` in the shared folder).

## Sim players

The expert's Act 2 hand (`hh-sim/src/agents/arc.rs`) builds Proving Grounds and sets the
funnel only once Fringe is open (Act 3's quests ask for Earth Tech made); before that it
leaves the funnel at 0% and skips them, as the prompt allows. The generalist lost its
"fund Introspection" row: the Cortex now opens on its own about 100 days into Act 2
(Society's passive 0.5 a day to 50). No balance read was run.
