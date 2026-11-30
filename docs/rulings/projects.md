# Rulings: projects, bonuses, retirement

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) (133) when that part reached the docs size margin.

- **Project scopes (2026-11-21).** A project's `scope` is `run`, `timeline` or `forever`
  (replacing `tier`; the player calls `timeline` ones **global projects**, `run` ones
  Strategic). A `forever` project's progress survives a timeline's end as well as its
  completions. A building gated on a project's reward follows that project's scope: it
  requires the project's completion, not a career flag that outlives it. Every repeatable
  project carries `max_completions`, and its rewards stack per completion
  (2026-11-21, by *Bonus stacking*; replaces 046's apply-once default). A global project's
  effects live on its completion, never on a career flag or quest reward (2026-11-24): a
  timeline's end takes them, the project is offered again and re-funding brings them back.
  The Deep Space Telescope is rebuilt each timeline for a passive while completed
  (placeholder science and Nationalist ideology growth bonuses); what it revealed (the swarm,
  the calendar, what 1.6 opened) stays for the career, and completing it again replays no
  story. *Default (084):* the science bonus multiplies Research Lab output, not Buy Science. *Defaults (046):* a
  repeatable row keeps its rates across completions. **Funding cap (Matt, 2026-11-26):** a
  project takes at most a set amount of credits a day and of each other resource (global
  params, `projects` in `configs/baseline.json`, raisable by later unlocks), so a run's
  stockpile can't be dumped in on the last day; a row may still carry a deliberate minimum
  (`min_days`; none does since 177, when the Telescope's was dropped).
- **Resources per project (Matt, 2026-11-30; 177).** At most three resources per project,
  except act-ending capstones such as the Deep Space Telescope, which may take four or five.
- **The Deep Space Telescope, Act 1's capstone (Matt, 2026-11-30; 177).** Its costs are
  credits, titanium, circuits and science (structure, detectors, observing programs and
  analysis). A skilled player who starts funding it can finish it within that run if their
  economy is strong. The balance ruling still holds for Act 1 as a whole: from a fresh start,
  even a skilled player can't easily get through all of Act 1 in one run; that ruling is
  about Act 1 from the beginning, not the Telescope's own build. *Sizing (Matt, 2026-11-30;
  177-1):* each cost about 70% of what a strong skilled run produces of that resource from
  1.6's start to retirement, not sized to the funding caps; it needn't be hard: players
  reach Act 2 fairly easily, and a typical skilled seed finishes it within the run. No
  `min_days` (*default, 177*).
- **Bonus stacking (2026-11-21).** Bonuses from one source add; separate
  sources multiply. Exponential stacking only for a few named exceptions (Paradigms, late
  techs, the catastrophic-success tech); repeatable projects are rare exceptions.
- **Starting buildings are free extras (Matt, 130).** A project's `starting_buildings`
  reward is owned and running (every building count includes it) but outside the price
  curve and the average price paid, and sells for no refund
  ([rules/projects.md](../rules/projects.md), *Rewards*).
- **Retirement gap (2026-11-21).** Retirement opens a gap (placeholder length) simulated
  day by day, unseen in Act 1, in which only slow systems run: ideology decays
  proportionally toward zero (one half-life for all three axes, placeholder
  `ideology.half_life_days`),
  adversary pressure by its daily fraction, each count falling to what the pressure holds. Retirement wipes buildings, resources, research, talent points (not
  built) and active programs; it keeps loadouts (which exist from the start and are always kept), bests
  and firsts, achievements, storyline progress, global projects, ideology and adversaries.
  Every retirement, in any act, simulates this same gap (2026-11-24): one parameter
  (`career.gap_days`), which in Acts 2 and up also moves the swarm's countdown; no year
  counter or calendar in Act 1.
- **The swarm's clock (2026-11-24).** The countdown starts when 1.6's Deep Space Telescope
  completes; before that nothing counts toward the swarm, so a player who hasn't finished it
  never reaches a timeline's end. The discovery is career-long (2026-11-24, 086): from then on
  every timeline's countdown, super timelines too, runs from that timeline's first day and
  arrives on schedule whether or not the Telescope has been rebuilt (same cost, no cheaper
  rebuild); the rebuild gives only its passive. Arrival: a placeholder span after discovery
  (`timeline.arrival_days`), the same every timeline; carried Earth science and research only push it later. No
  per-timeline shortening or arrival floor (escalation is an Act 4 idea); the false victory's
  entanglement still shortens later timelines (Matt, question 085_1: the draft's intended
  escalation), and the other draft swarm mechanics stand. *Default (085):* a super
  timeline's `super_arrival_days` equals `arrival_days`.
