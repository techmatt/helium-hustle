# The Reserve panel

The bar at the top of the Projects page (663; `web/src/ui/Reserves.tsx`), there whenever the page is. The rule:
[../rules/reserves.md](../rules/reserves.md). Every row, stop, amount and handle place is the view's (`reserves`);
the page works nothing out.

- **Closed**, one line: the switch ("On" or "Off") and every reserve that isn't 0 ("Credits 1,000", "Titanium 20%"), or
  "None set". The arrow opens it; open or closed is remembered (`hh.reservesOpen`).
- **Open**, one row for each resource the player has met that can have a reserve, and any other that has one: a
  slider and its number.
  - Credits and Science: fixed stops (the param `reserve_stops`).
  - Every other resource: 0 to 100% of storage, in steps of `reserve_step`, with the amount that is now beside it.
  - A number between two stops, set by a program or typed, shows as it is, the handle at its place between them.
  - **The number is a box:** type an exact one, `1500`, `1.5k` or `20%` (Enter or leaving the box sets it, Escape doesn't;
    empty is 0). What doesn't read puts the old one back, and what the engine refuses does too, with its reason in the notice.
- **Switched off**, the numbers stay, greyed, and can still be set.

On the other pages: a project card's "Stalled: at your reserve of Credits", a rate's hover ("Credits got down to your
reserve, so this project got 50% of its rate"), "At your reserve" on a pad or the Mass Driver, and a line in the
resource's hover card (`HelpCard.tsx`).
