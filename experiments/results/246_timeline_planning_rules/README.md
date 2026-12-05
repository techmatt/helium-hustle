# 246: timeline planning rules

Matt's rulings (design doc, Long arc tab, *Planning timelines*; Storyline tab, Earth Tech
row): each timeline is a plan to push one record. Rules revision 83.

## What changed

- **No run-only projects.** Deep Core Survey (150 science + 40 regolith, extractors ×1.25,
  *Extraction*, shown once the Projects panel is open) and Grid Recalibration (100 science +
  80 energy, Solar Panels ×1.15, after Overclock Protocols) are research. Research rows take
  an optional `also` (at most two other resources, checked at load). Market Cornering and
  Speculator Dossier are global projects with their costs, unlocks and effects kept. The
  content check refuses a project with `run` scope.
- **Rank-opened faction projects.** `ideology_rank {axis, rank}` holds when this timeline's
  best rank reached `rank` (the career best, which a timeline's end already cleared) and the
  run's rank now is at least `rank / 2` rounded down. Test:
  `a_rank_5_project_is_fundable_at_rank_2_in_a_later_run_not_in_a_new_timeline`.
- **Earth Tech control.** Focus's share = `record_focus_max × E / (E + record_focus_half)`
  (0.25, 100,000; `E` the best Earth Tech made in an ended timeline) + 0.0025 per positive
  rank (was 0.01). Shown on the Focus tile, its breakdown, the timeline summary's records
  and the Timeline view's *What passes down*.
- **Pacing: a third.** Thresholds past 912 (a later timeline's passive) stretched so every
  track ends at 2,700; passive kept at 0.025.

| Track | Rows moved |
|---|---|
| Industry | Materials 1,300 → 1,250, Power 1,600 → 1,500, Dreadnought Yards 2,000 → 1,850, Mass Driver 2,200 → 2,000, Orbital Foundry 3,000 → 2,700 |
| Space | Cislunar Relay 1,800 → 1,850, Ion Drives 2,600 → 2,700 |
| Society | Ark Yards 1,400 → 1,450, World Congress 1,700 → 1,800, Open Archives 2,500 → 2,700 |

## Reads (fresh seeds 3975-3982)

- **Passive alone** ([fresh_passive_alone.txt](fresh_passive_alone.txt), 3975-3978): every
  passive-alone timeline 1 ends at 729 a track (27% of 2,700); every passive-alone timeline
  2 at 912 (34%). Control at the arrival: 0% on every seed. Timeline 1 has no record, and the
  sim players hold no positive rank at any tick of Act 2, the committed ones included
  ([control_committed_players.txt](control_committed_players.txt): the most control any tick
  had, seeds 3975-3976, reused). They never Fund in Act 2 (`invested []`).
  - Estimated from the closed form, not read: 1-2% needs 4-8 positive ranks summed at the
    arrival. That is one axis at rank 6, about 800 score with 245's thresholds, or about one
    Fund a day through a run of Act 2's ~1,200 days.
- **Timeline 1's own fleet** ([fresh_timeline1_wave1.txt](fresh_timeline1_wave1.txt),
  calendar only, all eight seeds): 7-14 ships, the same five types open (Picket, Cutter,
  Hornet, Tender, Carrier), wiped out in wave 1 every time. Every played timeline 1 fell in
  wave 1 too.
- **Tripling Earth's science** (`hh-sim timelines --earth-tech P,N`: the player also sends P%
  of its science and keeps N Proving Grounds). Easy, not hard.
  - Seed 1 tuning: one Proving Grounds gives ×5.4 in timeline 1 and a 25% funnel gives ×7.7
    ([tuning_seed1_earth_tech_sends.txt](tuning_seed1_earth_tech_sends.txt); its control
    figures are from a first half-point of 10,000).
  - Fresh seeds 3979-3982 with one Proving Grounds ([fresh_one_proving_grounds.txt](fresh_one_proving_grounds.txt)):
    it was never built in timeline 1, so timeline 1 stayed passive alone. In timeline 2 it
    gave ×2.4 to ×18.8.
  - Driver: Active is not scaled to passive. A Proving Grounds makes 4 a day; passive is
    0.025 a day per track.
- **Candidate only, not shipped: Proving Grounds at 0.5 a day.** Paired against the shipped
  build on the same seeds ([candidate_pg_half.txt](candidate_pg_half.txt),
  [paired_shipped_pg4.txt](paired_shipped_pg4.txt)).
  - One Proving Grounds in timeline 2: ×1.3 to ×2.3 (shipped: ×2.4 to ×18.8).
  - Four on seed 1: ×1.2 in timeline 1 and ×3.4 in timeline 2 (shipped: ×4.2, ×39.7).
  - Matt (message 8039): no Active change in 246. "Three times" is a placeholder, and
    Earth Tech is being redesigned (capstones per track; Fringe grows only from Active), so
    Active's scale is settled with that design.
