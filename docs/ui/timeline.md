# Timeline view

The design Matt settled (the design doc's UI and art tab, *Timeline view*), built in 243 from
the old Timeline panel and 179's mock. A takeover the engine's `timeline` nav tile opens
(`web/src/ui/TimelineView.tsx`; data shaping in `timelineData.ts`). It draws the engine's
view only: the calendar, the timeline records and each timeline's **chronicle**
([rules/timeline.md](../rules/timeline.md), *The chronicle*); no rule lives in the client.

Calendar time is Act 2's scarce resource, because every retirement costs years. At a glance the
view answers how much time is left and what retiring now costs. Dates show the year only; a run's length adds its days. The
view's help line on its title row, `timeline.intro`, says what a retirement costs and that
the swarm's year holds (moved there from The Countdown, a quest dropped in 258; to the title row in 415);
the bottom bar no longer shows years until arrival.

## Layout, top to bottom

- **Header:** the year, "66 years until the swarm arrives" (Matt, Dec 27; 523), retirements so far, "retire now: back online <year>" (the engine's
  `back_online_year`), and a **Retire** button with the Retirement panel's two-step confirm.
- **Retire preview:** hovering (or focusing) any Retire button in the game, the view's or the
  Retirement panel's, draws a ghost hatched gap from now to the year it comes back online and
  switches the header to the figures after retiring ("2134 → 2142 · … · back online 2142").
  The bottom bar's calendar shows "retire now: back online <year>" meanwhile, so
  the preview shows with the view closed too (243's default). Closing the view or the panel
  under the pointer (Esc) clears it (252).
- **The run bar,** full width, from the timeline's first year (2120; 2100 in timeline 1 for Act 1's band,
  and in one begun before 598) to the arrival: runs solid (the current one in the
  accent), retirement gaps hatched and labeled with their years, Now and arrival markers (near
  the arrival, the Now label sits to the arrival label's left, 252). In
  timeline 1, Act 1 is a shaded band, 2100–2120, marked "before the calendar", its runs and
  gaps placed in proportion to their days (a gap's width is the gap's days: 243's default).
- **One chart** under the bar: Earth Tech (default; every track summed, one line), Fleet
  strength (Matt, Dec 6; 281: the same estimate as the quest Busy Skies, the Space view and the
  battle summary, [rules/arrival.md](../rules/arrival.md), *Fleet strength*; 243's chart
  summed the warships' costs), Ideology (one line per axis in its
  color; through a gap the line runs from the scores a run ended with to the carried scores
  the next starts with, so the fade shows), or Credits (earned this timeline). Samples: one a
  calendar year and one at each run's start and end, plus the point now.
- **One milestone row:** Earth Tech upgrades reached, quests and scout waves, each with its
  kind icon. Pins closer than a pin's width merge into a "+N" cluster that lists its pins on
  hover. Research and project pins show only with **Details**, off by default.
- **Compare,** off by default and shown once a timeline has ended: overlays the best past
  timeline's bar (under the current one) and its chart curve, dashed. Best: the most credits
  earned (243's default; the credits record counts them before its own bonus, 550).
- **Run table:** run, years, length (years and days, 445), credits, He-3 shipped, bests (best launch, launches),
  why it ended. Clicking a row lights that run's years down the bar and chart.
- **What passes down:** the timeline records in full sentences, each naming its source
  timeline and wave bonus (324), e.g. "Your credits record is Timeline 3's 800K credits,
  boosted ×1.2 by its 2 waves won: every new timeline gets ×N credits", after a line on
  how waves boost records, an ideology's record as "N% less" (528, as the timeline summary says
  it), and the Earth Tech record's base control (246); each record's hover says how its bonus grows or levels
  off (489). Hidden before the
  first end. Under it, what passes back at a timeline's end (357: moved here from the
  timeline summary, which lists only the bonuses that changed and points here;
  [../rules/timeline-records.md](../rules/timeline-records.md)).
- **Past timelines:** a faded bar each, with its outcome ("fell to wave 1, 2200").

**Hover cards, no permanent details pane:** a run (years, length, credits, bests, why it
ended), a gap (its years, and Earth Tech and each axis's score at its two ends: what held
through it), a pin (name, year, what it opened), a chart point (the value that year, and the
compared timeline's then).

**Panel text** follows 242's rule ([rulings/ui.md](../rulings/ui.md)): no intro paragraph,
nothing the player can see for themselves; hovers are `panels.json` rows too (502).

## States

Hidden in Act 1 (the tile shows from the reveal). Retire disabled from the arrival on (no
retirement then) and before the Retirement panel opens; the header then says "no retirement
now". A retirement plays at once: the run summary shows, and the open view has the new gap.

## Not built

181's played-out retirement (the gap growing over about 1.5 s, then Continue) is not in the
settled design (243). Act 4's rows (vault deposits) and paging between timelines wait for
Act 4.
