# Rulings: program readings

Part of Matt's standing rulings ([index](../rulings-tools.md): what **locked** and **default**
mean). Split from [programs.md](programs.md) in 345, since that part was at the size margin.
The readings as implemented: [rules/programs-readings.md](../rules/programs-readings.md).

- **Readings (2026-11-22).** One reading per thing, only what the player has
  unlocked ([rules/programs.md](../rules/programs.md)). A capped
  reading's number box has a % / amount unit toggle, no new entries; Days since a purchase
  (and Energy per day until 295, below) is research-unlocked (Process Telemetry, 062's pick; Matt, 2026-12-07;
  289: shown once quest 2.2 completes, and its text lists no gauge, as gauges get added over
  time: the program editor's instruction filter names what exists, 334). **A draft set (Matt,
  Dec 7; 290)** joins them under Process Telemetry: every resource's day's rate, building
  counts and run day (Conditional Logic's since 295, below), year, years to the arrival, alert level, ideology ranks, demand (once
  shown) and speculators, plus `research cheapest`
  ([rules/programs-readings.md](../rules/programs-readings.md)). *(defaults, 290)* Years to
  the arrival is fractional calendar years, 0 once arrived, nothing before the calendar
  exists; "on sale" is shown, not bought, prerequisite held; cheapest by science alone, an
  item with other costs counting only when all of them can be paid.
  **Basic gauges (Matt, Dec 8; 295).** A resource's day's rate, run day and a building's
  count owned open with Conditional Logic, not Process Telemetry, without overloading a new
  player: only what the player has met (rates for visible resources, counts for buildings
  owned this career), and in Blocks the rates are one entry and the buildings owned one
  entry, each with a dropdown of the thing (so three new entries, not one per resource and
  building; since 334 the instructions panel has one `if` for every reading); ideology ranks and demand get the same grouping. The rest
  stays Process Telemetry's: days since a purchase, year, years to the arrival, alert level,
  ideology ranks, demand, speculators and `research cheapest`; `%` stays Bootstrap's. The golden game runs a short condition program, pinning the interpreter, from the
  `golden_start` scenario with `if` open (049_1). *Defaults (040):* `free processors` is
  granted by active buildings less assigned (what `assign processors ... all` would add);
  `idle pads` is pads with no cargo (a No-cargo pad counts, 069), not a pad returning from a launch
  (Matt, Dec 18; 403: an empty pad waiting is not a No-cargo pad); `returning pads` counts those (403).
