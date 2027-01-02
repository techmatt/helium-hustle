<!-- Generated from content/ and configs/baseline.json: don't edit. `python scripts/design_tables.py` rewrites it. -->

# Earth Tech grid

The 12 rows by the 4 tracks. What each row does: [Industry and Aerospace](earth-tech-rows-1.md), [Society and Fringe](earth-tech-rows-2.md). Rules: [../rules/earth_tech.md](../rules/earth_tech.md), [../rules/earth_tech_rows.md](../rules/earth_tech_rows.md); rulings: [../rulings/earth-tech-grid.md](../rulings/earth-tech-grid.md). Edit: `content/earth_tech.json`, `content/earth_tech_tracks.json`; what a row opens: `content/projects.json`, `content/research.json`, `content/buildings.json`.

## The grid

A dash is an empty slot; "or" is a "Pick one".

| Row | Earth Tech to reach | Industry | Aerospace | Society | Fringe |
|---|---|---|---|---|---|
| 1 | 83,333 | Electrochemistry: Fuel Cell Array (building, research) or Building energy −20% (passive) | Laser Uplink (project) | Artificial Cognition (project) | First Results: Fringe Institute (project) or Fringe Dividends (passive) |
| 2 | 166,666 | Overclocking (commands, research) | Earth Grid Expansion (commands, project) | Meditation Garden (building) or Ideology gain +15% (passive) | Scout Study (passive) |
| 3 | 250,000 | Tender-class (ship) | Hornet-class (ship) | Cutter-class (ship) | — |
| 4 | 333,333 | Regolith Electrolysis (building) | Momentum Tether (research) | — | Theorize gives Insight (passive) |
| 5 | 416,666 | Grid Recalibration (research) | Heavy Lift (passive) or Launch pay +20% (passive) | Broadcast Tower (project) | Retirement gaps −40% (passive) |
| 6 | 500,000 | — | Lava-Tube Vault (building) | Mining Charter (project) | Dream relief +50% (research) |
| 7 | 583,333 | Cryo Data Center (building) | Mass Driver (building) | Philanthropy Foundation (project) | Creative Frenzy (passive) |
| 8 | 666,666 | Dreadnought-class (ship) | Ranger-class (ship) | Carrier-class (ship) | Lasting research (project, passive) |
| 9 | 750,000 | Industry Axiom (Axiom, passive) | Aerospace Axiom (Axiom, passive) | Society Axiom (Axiom, passive) | Fringe Axiom I (Axiom, passive) |
| 10 | 833,333 | — | — | Fusion Accord (project) | Fringe Axiom II (Axiom, passive) |
| 11 | 916,666 | Fusion Plant (building) | Rapid Cycling (research) | — | Fringe Core (core; empty until Chorus Tech opens) |
| 12 | 1,000,000 | Total Mobilization (passive) | AEGIS Program (project) | Unity (passive) | Swarm Jammer (project) |

## Tracks

Every node reached on a track adds its lever once.

| Track | Each node reached | Opens | Grows on its own |
|---|---|---|---|
| Industry | Shipyard output +2% | from the start | yes |
| Aerospace | Warships fight 2% harder | from the start | yes |
| Society | Alert level rises 2% faster | from the start | yes |
| Fringe | The swarm's intel grows 4% slower | timeline 1: with the scene "The Forum" in 2140; later timelines: from the start | no |
