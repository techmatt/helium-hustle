# Rulings: program readings

Part of Matt's standing rulings ([index](../rulings-programs.md): what **locked** and **default**
mean). Split from [programs.md](programs.md) in 345, since that part was at the size margin.
The readings as implemented: [rules/programs-readings.md](../rules/programs-readings.md).

- **Readings (2026-11-22).** One reading per thing, only what the player has
  unlocked ([rules/programs-locked.md](../rules/programs-locked.md)). A capped
  reading's number box has a % / amount unit toggle, no new entries. **Every reading opens
  with Conditional Logic but the run and timeline numbers (Matt, Dec 22; 452;
  [programs.md](programs.md), *Three researches*; before, a second research held most of
  them).** The set (Matt, Dec 7 and 8; 290; 295): every resource's day's rate, building
  counts, run day, year, years to the arrival, alert level, demand (once shown) and
  each market's speculators (Matt, Dec 23; 483: no count of them all), plus `research cheapest`
  and its `below N` (Matt, Dec 27; 523: only what costs less than N Science)
  ([rules/programs-readings.md](../rules/programs-readings.md)). Only what the player has met:
  rates for resources shown this career, counts for buildings owned this career; in Blocks the rates are
  one entry and the buildings owned one entry, each with a dropdown of the thing, ideology
  ranks and demand grouped the same. *(defaults, 290)* Years to
  the arrival is fractional calendar years, 0 once arrived, nothing before the calendar
  exists; "on sale" is shown, not bought, prerequisite held; cheapest by science alone, an
  item with other costs counting only when all of them can be paid. The golden game runs a short condition program, pinning the interpreter, from the
  `golden_start` scenario with `if` open (049_1). *Defaults (040):* `free processors` is
  granted by active buildings less assigned (what `assign processors ... all` would add);
  `idle pads` is pads with no cargo (a No-cargo pad counts, 069), not a pad returning from a launch
  (Matt, Dec 18; 403: an empty pad waiting is not a No-cargo pad); `returning pads` counts those (403).
- **`energy` reads what the player sees (Matt, Dec 30; 614).** A program's `energy` and `energy %` leave
  out what the upkeep-free buildings made that morning: the day's first program reads what the Resources panel
  showed at the end of the day before, and it moves as programs spend and buy, never below 0. What a program can
  spend and `energy per day` are unchanged. Why: `if energy < 80:` was skipped with about 26 energy on
  the panel, because the reading counted a whole day of 11 Solar Panels. *Default (614):* boredom, which
  programs read after the day's growth, stays as it is; so do demand and ATLAS's readings.
- **`total processors` (Matt, Dec 30; 615).** Reads the total the sidebar's Processors row shows, at any moment, counted
  just as the row counts it (Cryo Data Centers, buildings switched off or unpowered). A count, so `%` is red; it
  works everywhere `free processors` does, opens with it and sits beside it in Capacity. **Bare
  `processors` stays red** (requiring "total" or "free" is fine), its message naming both, with no click-to-fix, since either
  could be meant. Why: a program could read free processors but not how many there are.
- **Panel readings (Matt, Dec 20; 431).** Ideology rank and Tech level open with their panels
  (Ideologies, Earth Tech) once `if` is open. Tech level is one grouped entry like Daily rate, "Tech level: Industry
  / Aerospace / Society / Fringe". *(defaults, 431)* It lists only the tracks the Earth Tech
  screen shows; its text form is `<track> tech level`; before its panel a line using one is
  locked, its reason naming the panel.
- **Days since a purchase is removed (Matt, Dec 20; 431).** No conversion: a saved line that
  uses it is kept as a line that doesn't read, as any unknown line is.
- **`fund <axis> up to rank K` (Matt, Dec 20; 431).** A Fund line may carry `up to rank K`: it
  funds as now while that axis's rank is below K and is done at K or above (the step, nothing
  else), as `build <building> up to N` is; a day's repeats stop at K. Text, Blocks, the
  instructions panel and programs-fund.md all show it.
- **Conditions on research and projects (Matt, Dec 23; 472).** `if <research> [not] researched`
  (held this run or kept for good), `if <project> [not] complete` (this timeline; a `forever`
  project ever; a repeatable one at least once) and `if <repeatable project> completed <cmp> N`
  (the count `fund ... up to N` reads, by the project's scope). The first two are plain words, no
  comparison and no `= 1`, anywhere a condition stands. `completed` on a project built once is an
  error naming `complete`; N may be a variable. They open with Conditional Logic; an item or project
  not shown yet reads as not researched or not complete and doesn't lock the line. Names are the
  shown names. Skipped goals get no new rule, and there is no `if not done` (Matt decided against
  it). `X = <project> completed` works; the yes-or-no two are refused on an `X = value` line (amendment
  #17491). *(defaults, 472)* The lists offer what the research and fund pickers do, and what is done;
  Research and Projects are the last titles before Variables; an inserted `while` takes the `not` form.
- **`speculators countdown` has no value until the career has met the speculators (Matt, Dec 31; 651),** exactly as
  `atlas countdown` has none before ATLAS notices the player: the same result for an `if` or a `while`, the same words.
- **Group titles in the reading list (Matt, Dec 20; 431).** Every surface that lists readings
  shows the same group titles: Blocks' `if` and `while` dropdowns, the instructions panel's
  choices and any Text-mode completion that lists them (461's inline completion shows no list). A placeholder set for Matt to
  adjust: Resources; Capacity (free processors, total processors, free land); Pads; Run (run day, run number);
  Daily rate; Buildings owned; Ideology rank; Tech level; Markets (demand, speculators, wave
  target); Adversaries (countdowns, ATLAS's and CIPHER's readings); Calendar (year, years to the arrival,
  alert level, timeline); Research; Projects (472). *(defaults, 431)* Variables get a title of their own, last; a
  title whose one entry bears its name (Daily rate) stands as that entry alone.
