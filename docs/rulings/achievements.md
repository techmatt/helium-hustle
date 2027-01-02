# Rulings: achievements

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) (375), since that part was near the size margin. The rules as
built: [rules/achievements.md](../rules/achievements.md); the entries, rows and rewards as built,
generated from content: [tables/achievements.md](../tables/achievements.md).

- **Achievements and real time (Matt, Dec 6; 273).** An achievement may use real (wall-clock)
  time only as a rare exception, to check automation.
- **The achievements grid (Matt, Dec 7; 282; his Dec 9-10 set, 321; six rows, Dec 27, 532).**
  Rows of 6; a row pays its reward with at most one entry missing, a single entry gives nothing.
  Entries are earned only from Act 2 on (321), then whenever earned, kept across every reset,
  never gating the main quest; entries count with cheats on. **No tile in Act 1** (Matt, Dec
  11; 337: with no boredom yet too much is trivial): the Achievements tile appears at Act 2's
  start, when entries can first be earned, and stays. A shown row shows every entry.
  Every entry a bit of a challenge: master or overdo one mechanic, never "never do X" (321);
  never what the main quest delivers on its own, attemptable almost any time (day, run or
  timeline scope), no luck, counting what is gained in the scope. No ideology rank cap.
- **Two hands-free rows and four ordinary ones (Matt, Dec 27; 532).** Until then each row's first
  entry was a fixed program challenge, so nobody saw them as a theme; they have rows of their own.
  In order: Hands-free runs (from Act 2's start), rows 1 to 3, Hands-free timelines (at
  Busy Skies' start: Matt, Dec 29; 564, when Letting Go came right before it; kept there in 582 and 602, so from timeline 2, or once a wave 1 beaten in timeline 1 skips that quest: 625), row 4. Ordinary rows show at a main quest Matt chose (321; the
  table), once any entry of the row is earned, or once 4 of the **ordinary** row before are; a
  hands-free row neither reveals another nor is revealed by one.
  Hands-free runs each teach one thing a program can do and are reasonably straightforward (one
  short, plain program without Metaprogramming per entry in `configs/sim/achievements/`; since 537's costs
  Platform Vote's is a set, which earns it from timeline 3). Hands-free
  timelines ask for a timeline that plays itself. The names of the new entries are placeholders.
  *Default (532):* Set in Stone is 5 years: a run that does nothing lasts more than 4 before
  boredom ends it, so 4 would not ask for Dream.
- **Each row aims at a timeline (Matt, Dec 27; 533).** Row `n` is the timeline where an **average**
  player, trying for the entry, finds it reasonably straightforward; "timeline" stands for the
  bonuses a player holds by then.

  | Hands-free runs | Ordinary 1 | Ordinary 2 | Ordinary 3 | Hands-free timelines | Ordinary 4 |
  |---|---|---|---|---|---|
  | 2 | 2 | 3 | 4 | 5 | 6 |

  The number comes from the average player (the sims' medium) at `n`, with a little to spare; a
  mediocre one (casual) gets it around `n + 2` without too much trouble. Getting it well before `n`
  should take some skill; it is fine if optimal play earns everything in timeline 2. Matt's reasons:
  - Rows are bonuses, never critical, so don't over-optimize: one read, then judgment.
  - Entries are earned in runs set up for them, so ordinary play is the wrong test. Where a program
    aimed at an entry reaches little, suspect the program before making the goal tiny.
  - Skill goals (Boomtown, Quick Study, Squeeze Play, Endless Run, Long Haul and the like) are
    medium, leaning high: bonuses barely help and players focus on them and get them some day. No
    player should have to over-optimize.
  - Credit goals separate late timelines weakly, since the credit record grows slowly: in the last
    row a clear step up beats a fine one.
  - Fleet and wave entries wait for the battles to be final.

  *Default (533):* read on Act 2's calendar (to 2200). How each goal was read: [533's results](../../experiments/results/533_achievement_numbers_pass/README.md).
- **What hands-free means (Matt, Dec 27; 532).** One rule for both rows, with no exceptions either
  way: **an action by hand breaks it only if a program line can do it.** So pausing a pad
  doesn't, and setting it to No cargo does since `set pads <good> 0` (Matt, Dec 29; 569); only the pad and Mass Driver settings a line can set do, the loading priority among them since
  `prioritize` (Matt, Dec 29; 560), and launching by hand does. One that changes nothing (a rate set to what it is) never breaks it (Matt, Jan 1; 665). What programs can't do is rare and niche, and new
  program lines for it would only pollute the instruction set, so none are added for this alone. *Defaults:* selling a
  building and the switch that sends excess production don't break it either.
  A **run** is hands-free from the end of its first day, a **timeline** from the end of the first
  day of its first run (in timeline 1, Act 2's first): later runs get no setup day, and retiring by
  hand ends it. What a program does never breaks it, its `retire` and loads included; nor do
  speed, pauses and breaks (416), a `breakpoint`, a Restart (377) or saving to the Library. No locked mode (321) and no
  dialog before an action that breaks it: the marker's hover says what did, and when.
  One name everywhere a player reads: hands-free (it was "fixed programs" and "hands off").
- **How the hands-free rows look (Matt, Dec 27; 532).** Each has a color of its own, on the row's
  frame and heading, never on the earned state, which must read at a glance; the marker on the
  Achievements and Programs pages (only those) uses the same two. The timeline's marker shows
  exactly when the Hands-free timelines row does (Matt, Dec 29; 566), reading the row's own shown
  state; the run's shows from Act 2 on. The two rows are named, not
  numbered; ordinary rows stay neutral. On the Programs view the marker, in its short form, is at the
  right end of the title line, not on the tab row (Matt, Dec 30; 593); in a narrow window the
  title's description is cut before the marker is.
- **Single entries.** Platform Vote is a rank-5 project started and finished in one hands-free run,
  none an earlier run paid toward (Matt, Dec 27; 536: one is doable when it is all a run does; he
  tests it himself). Railgun is in the last row (Matt, Dec 27; 536; Generous Neighbor took its
  place in row 3): the Mass Driver stays a late Aerospace upgrade, so most players skip it. Conscience Vote (row 2) is all three rank-5 ideology projects completed by
  a set year in one timeline (Matt, Dec 10; 324; a year Dec 27, 532, so that it stays apart from Three
  Platforms). Broad Front is breadth, some upgrades
  on every Earth Tech track by a year (Matt, Dec 11); Twin Tracks (Twin Capstones until 533, when it
  meant the last upgrade) is depth in two and Long Research in one, each a number of upgrades (Matt,
  Dec 27; 533). Generous Neighbor is Insight to ATLAS in
  one timeline, counted across its runs (Matt, Dec 15; 377). Boomtown is 15
  buildings owned by day 100, each counted once, granted ones included (Matt, Dec 22; 453: as hard
  as before with the Foundation Grant; kept Dec 27, 533). Two Minds says that only ranks gained this
  run count (Matt, Dec 27; 533).
  *Defaults (321):* Powerhouse counts program commands' energy only; Arbitrageur reads
  run-years with a launch-pay floor; "field every class" is a Ships-group ship of each class
  Earth builds (AEGIS no class; 327: any 3 classes, at its ship prices); the battle entries
  Iron Wall (wave 2 won, no ship lost; 327: 95% of its ships kept, 330: 94%, 331: 92%; 339, Matt
  Dec 12: no ship lost again, the fleet a third as many ships; the battle entries low priority
  while the battle is redone: err toward too easy, re-set with a quick check only) and
  Overwhelming Force (a wave won at a shown strength ratio; no odds entry: no luck); kept ids keep
  a save's earned status.
- **Row rewards (Matt, Dec 26 and 27; 502, 532),** all for good: Hands-free runs +1 talent point in
  every timeline, row 1 boredom cap +100 (Matt, Dec 29; 564: +200 until Electric Sheep gave the other 100), row 2 retirement gaps −10%, row 3 ideology gains +10%,
  Hands-free timelines the share of Insight carried into the next timeline ×1.25 (a placeholder size; the
  text names both shares, Matt's wording, 534), row 4 shipyard
  output +10%. Auto-research is gone (no rewards that need more UI). *Default (282):* the talent
  point is flat.
- **Earned in a mode,** judged by their bonus alone (Dec 14; 366): [sim.md](sim.md).
