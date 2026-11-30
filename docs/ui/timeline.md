# Timeline view (candidate spec)

A **candidate spec**, copied from the design doc (UI and art tab). The engine has no
calendar of this kind yet. What exists is the view itself, built as UI only on placeholder data
behind cheats (`web/src/ui/TimelineView.tsx`, data interface `timelineData.ts`; ruling:
[rulings/ui-views.md](../rulings/ui-views.md)). Placeholder numbers are marked as such.

## Timeline view (opens in Act 2)

Calendar time is Act 2's scarce resource, because every retirement costs years. At a glance the
view answers how much time is left and what retiring now costs.

- **Calendar:** years only on screen. The first timeline's Act 1 always fills 2100–2120, and
  the Telescope completes in 2120. Later timelines begin in 2100 with nothing built. The
  arrival is one absolute date, the same in every timeline (placeholder 2220). A retirement
  costs exact years (placeholder 5).
- **Header line:** "2134 · 86 years to arrival (extrapolated) · 3 retirements · retire now:
  back online 2139".
- **Axis, 2100 to the arrival:**
  - Runs are solid segments, retirement gaps are hatched and labeled with their years
    ("5 yrs"), and a Now marker shows the current year.
  - The arrival marker shows HELIOS's estimate from the start and equals the true date:
    "extrapolated" in the first timeline, "observed" in later ones.
  - First timeline only: Act 1 is a shaded band, 2100–2120, marked "before the calendar",
    with its runs, gaps and milestones placed in proportion to their real days.
- **Two lanes under the axis:** Earth Tech over time as a stacked area by category; milestone
  pins with kind icons (quest, unlock, act boundary, Telescope). Crowded pins merge into a
  "+N" cluster that expands on hover.
- **Detail pane** at the right, where hover previews and click pins:
  - a run: length, credits, best stats, why it ended;
  - a gap: years and what held through it;
  - a pin: name, year, what it opened;
  - an Earth Tech point: each category's value that year.
- **Retire preview:** hovering Retire draws a ghost gap and updates the header.
- **Act 4 and later:** one row per timeline on the same axis, with the current one highlighted
  and vault deposits as markers. Build the row structure now; the placeholder data has one
  timeline plus a debug toggle showing three.
- **States:** hidden in Act 1, first timeline, later timeline, mid-retirement (the gap grows
  live).
