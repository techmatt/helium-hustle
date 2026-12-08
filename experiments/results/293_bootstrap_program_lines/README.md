# 293: Bootstrap, programs that run whole timelines (browser check)

Rules revision 105. The browser check of the item's Done-when cases, run against a
`vite preview` of a static build (port 60999) with `check.mjs` (headless Edge over CDP,
`web/scripts/cdp.mjs`):

    cd web && HH_URL=http://localhost:<port>/ node ../experiments/results/293_bootstrap_program_lines/check.mjs

Its last run's output: [check.log](check.log), 0 failures. Screenshots: `shots/`.

## A. Cheats on, a fresh Act 2 game (2.1's checkpoint)

- No line of the looping program is amber or red: every programming unlock is owned from
  day 1 (ruling 6).
- The Library offers Startup; "Loop" takes the startup tag.
- The Cortex is opened by cheat (2.2), one talent taken, the setup saved into Loop, then a
  respec, so `load cortex Loop` has a job.
- The program, one processor, one step a day (a pass of six lines takes six days):

      if timeline % 2 = 1
        load Loop into B
        focus industry
        pick Fuel Cell Array
        send science 30%
        load cortex Loop

  Pass 1: each line ran once; the pick, its row not reached, shows gray "skipped: its row
  isn't reached yet" (`shots/293_A-04-loop-pick-skipped.png`). Industry row 1 is then
  reached by cheat. Pass 2: the pick ran (Fuel Cell Array picked), the rest are done. Pass 3:
  every line done ("Done on the last day: nothing to do, so it spent its step only").
  The funnel reads 30%.
- Tab A emptied by hand, then a retirement: tab A holds Loop again. Emptied again, the
  arrival brought on by cheat and lost (the fall: 2125 to a new timeline at 2100): tab A
  holds Loop again.

## B. Cheats off from the first draw (no unlock cheat ever sent)

A fresh game played to Act 2 by `complete_quest`, the calendar jumped to 2141 (Fringe opens
with Quinn's forum, 2140), a Storage Depot and a second Data Center bought for program
logic (2 working processors).

- `focus industry`, `send science 30%`, `pick Heavy Lift`: amber, "needs Bootstrap
  (Fringe row 7's project)" (`shots/293_B-01-amber-lines.png`).
- Fringe row 7 reached (by cheat): it reads Bootstrap and the Bootstrap project is offered.
- Funded and built (its price cut by the `project_costs` cheat: an early run's stores can't
  hold 25,000 credits): the project is no longer offered (shown done), the row reads
  Creative Frenzy (`shots/293_B-05-row7-creative-frenzy.png`), and the lines open.

## Not checked in the browser

- Industry row 2 reached with row 1 unpicked: Earth Tech points can't be granted, and row 2
  is decades away at Act 2's start. The engine test
  `earth_tech::industry_row_2_is_reached_with_row_1_unpicked` covers it. In the browser,
  Industry row 1 waiting leaves row 2's time-to-go a plain ETA ("49.6 years to go"), not
  "waits for the pick".
- A won timeline's run start: the startup program loads through the same
  `career::new_run` → `timeline::run_start` as after a fall, but no test plays a win.
