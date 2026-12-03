# Timeline view (candidate spec)

A **candidate spec**, copied from the design doc (UI and art tab) and revised by Matt after
the first build (181). What exists is the view itself, built as UI only on placeholder data
behind cheats (`web/src/ui/TimelineView.tsx`, data interface `timelineData.ts`; ruling:
[rulings/ui-views.md](../rulings/ui-views.md)). Placeholder numbers are marked as such.

**The engine's calendar (216).** The calendar below now exists in the engine
([rules/timeline.md](../rules/timeline.md)): the view's `saga.year`, `arrival_year`,
`start_year`, `act2_year`, `days_per_year` and `retire_years`, this timeline's
`credits_earned` and `invested`, the timeline `records` and `last_end` (the timeline
summary). The mock's source doesn't read them yet; the engine's own Timeline panel
(`Saga.tsx`) shows the calendar strip and the **timeline records** as their own strip
(Matt, 2026-12-02: named apart from run bests, [rulings/act2.md](../rulings/act2.md)).

## Timeline view (opens in Act 2)

Calendar time is Act 2's scarce resource, because every retirement costs years. At a glance the
view answers how much time is left and what retiring now costs.

- **Calendar:** years only on screen. The first timeline's Act 1 always fills 2100–2120, and
  the Telescope completes in 2120. Later timelines begin in 2100 with nothing built. The
  arrival is one absolute date, the same in every timeline (about 2200, Matt). A retirement
  costs exact years (placeholder 5).
- **Takeover head:** the title, the MOCK tag, Pause and Close only; no date, boredom or
  resources strip, since the bottom bar shows them (the Earth Tech takeover likewise).
- **Header line:** "2134 · 86 years to arrival (extrapolated) · 3 retirements · retire now:
  back online 2139".
- **Axis, 2100 to the arrival:**
  - Runs are solid segments, retirement gaps are hatched and labeled with their years
    ("5 yrs"), and a Now marker shows the current year.
  - The arrival marker shows HELIOS's estimate from the start and equals the true date:
    "extrapolated" in the first timeline, "observed" in later ones.
  - First timeline only: Act 1 is a shaded band, 2100–2120, marked "before the calendar",
    with its runs, gaps and milestones placed in proportion to their real days.
- **Lanes under the axis**, top to bottom:
  - **Earth Tech:** a stacked area by category.
  - **Resources:** a small chart of one series at a time, picked by a selector on the lane.
    Credits earned and Helium-3 shipped are cumulative over the timeline (flat through
    gaps); energy production capacity is a step line (0 in a gap).
  - **Three thin milestone lanes,** one each for Earth Tech unlocks, Research and Projects
    (the cross-timeline and legacy things). No quest or act pins: retirements show on the
    axis. Crowded pins in a lane merge into a "+N" cluster that expands on hover.
- **Detail pane** at the right, where hover previews and click pins:
  - a run: years, length, credits, Helium-3 shipped, best stats, why it ended;
  - a gap: years and what held through it;
  - a pin: name, year, what it opened;
  - an Earth Tech point: each category's value that year;
  - a resources point: that year's credits earned and Helium-3 shipped so far, and the
    energy capacity then.
- **Runs table** under the chart: one row per run in this timeline (number, years, length,
  credits, Helium-3 shipped, best stats, why it ended). Clicking a row lights that run on
  the axis (its years shaded down every lane) and pins it in the detail pane.
- **Retire preview:** hovering Retire draws a ghost gap and updates the header.
- **Retirement plays out here:** clicking Retire, anywhere, opens the Timeline, grows the gap
  over about 1.5 s while the header's year ticks on ("retiring: back online 2139"), then the
  header reads "back online 2139". The view stays open with the finished run's summary
  pinned in the detail pane (lit on the axis) and a **Continue** button, which starts the
  next run. In the mock, the Retire button and the MOCK state strip's Mid-retirement drive
  it; Continue restores the state retired from and closes the view.
- **Act 4 and later:** one row per timeline on the same axis, with the current one highlighted
  and vault deposits as markers. Build the row structure now; the placeholder data has one
  timeline plus a debug toggle showing three. Comparing timelines is paged: not built.
- **States:** hidden in Act 1, first timeline, later timeline, mid-retirement (the gap grows,
  then the finished run's summary waits on Continue).
