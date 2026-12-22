# Rulings: program readings

Part of Matt's standing rulings ([index](../rulings-programs.md): what **locked** and **default**
mean). Split from [programs.md](programs.md) in 345, since that part was at the size margin.
The readings as implemented: [rules/programs-readings.md](../rules/programs-readings.md).

- **Readings (2026-11-22).** One reading per thing, only what the player has
  unlocked ([rules/programs.md](../rules/programs.md)). A capped
  reading's number box has a % / amount unit toggle, no new entries; some readings
  are research-unlocked (Process Telemetry, 062's pick; Matt, 2026-12-07;
  289: shown once quest 2.2 completes, and its text lists no gauge, as gauges get added over
  time: the program editor's instruction filter names what exists, 334). **A draft set (Matt,
  Dec 7; 290)** joins them under Process Telemetry: every resource's day's rate, building
  counts and run day (Conditional Logic's since 295, below), year, years to the arrival, alert level, ideology ranks (their panel's since 431, below), demand (once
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
  stays Process Telemetry's: year, years to the arrival, alert level,
  demand, speculators and `research cheapest`; `%` stays Bootstrap's. The golden game runs a short condition program, pinning the interpreter, from the
  `golden_start` scenario with `if` open (049_1). *Defaults (040):* `free processors` is
  granted by active buildings less assigned (what `assign processors ... all` would add);
  `idle pads` is pads with no cargo (a No-cargo pad counts, 069), not a pad returning from a launch
  (Matt, Dec 18; 403: an empty pad waiting is not a No-cargo pad); `returning pads` counts those (403).
- **Panel readings (Matt, Dec 20; 431).** Ideology rank and Tech level open with their panels
  (Ideologies, Earth Tech) once `if` is open; neither needs Process Telemetry, and ideology
  rank leaves its set. Tech level is one grouped entry like Daily rate, "Tech level: Industry
  / Aerospace / Society / Fringe". *(defaults, 431)* It lists only the tracks the Earth Tech
  screen shows; its text form is `<track> tech level`; before its panel a line using one is
  locked, its reason naming the panel.
- **Days since a purchase is removed (Matt, Dec 20; 431).** No conversion: a saved line that
  uses it is kept as a line that doesn't read, as any unknown line is.
- **`fund <axis> up to rank K` (Matt, Dec 20; 431).** A Fund line may carry `up to rank K`: it
  funds as now while that axis's rank is below K and is done at K or above (the step, nothing
  else), as `build <building> up to N` is; a day's repeats stop at K. Text, Blocks, the
  instructions panel and programs-verbs.md all show it. *(default, 431)* `fund humanist`
  reads as `fund humanists` does.
- **Group titles in the reading list (Matt, Dec 20; 431).** Every surface that lists readings
  shows the same group titles: Blocks' `if` and `while` dropdowns, the instructions panel's
  choices and any Text-mode completion (there is none). A placeholder set for Matt to
  adjust: Resources; Capacity (free processors, free land); Pads; Run (run day, run number);
  Daily rate; Buildings owned; Ideology rank; Tech level; Markets (demand, speculators, burst
  target); Adversaries (countdowns, ATLAS's readings); Calendar (year, years to the arrival,
  alert level, timeline). *(defaults, 431)* Variables get a title of their own, last; a
  title whose one entry bears its name (Daily rate) stands as that entry alone.
