# 405: fund lines finish with their project; a pad launch costs 50 energy

Rules revision 155 → 156. Two rule changes (Matt, Dec 18), no balance reads.

## `fund <project>` is done when the project is

A `fund <project>` line still sets the project's rate on every pass, but it counts as done only
once the project is completed (`projects::finished`: completed and not repeatable). Completed:
done, no rate. Not open yet: a skip (not done, no trouble on the tab's light), never a locked
free line, so a program written ahead of the unlock waits. `fund P 0`: done once it runs.
`all` is written `max`; `all` in old text and in saved JSON (`"all"`) reads as it.

The brief's example is a test (`until_done.rs`,
`fund_lines_hold_the_block_until_every_project_completes`): three `fund ... max` lines under
`until done:` are funded at their most every pass, and the pointer leaves the block only after
the last of the three completes.

Default taken: a repeatable project (the ships) is never completed, so its `fund` line is never
done; `until done:` around one loops until the player changes it.

What it changes for programs that already existed: a `fund` line on a project not open yet, or
already completed, used to be a free locked line; now it takes a step (a skip, or done). The
sim's achievement programs (`configs/sim/achievements/*/earn.txt`, `fund ... all`) read
unchanged; their pinned games moved with the rest.

## A pad launch draws 50 energy

`energy_per_pad` (50, `configs/baseline.json`): a pad can launch only with that much energy on
hand (counted up to the energy cap, as the Mass Driver's pulse), and every launch draws the full
amount, a part-loaded manual launch too. Launch Pads checks pad by pad, so energy can run out
partway; the pad left keeps its cargo. The Launch Pads panel shows "needs 50 energy" under the
fuel line and "Full: needs 50 energy" on a full pad short of it; the Launch Pad card and its nav
tile count it as a pad that can't launch ("need propellant or energy to launch").

### Does a fresh career reach 50 energy before First Shipment?

Yes: energy sits at its cap (100) from about day 60 to day 150 of Act 1 for the skilled player,
well before 1.3 First Shipment opens. But the skilled player (the generalist) then built its
Launch Pad onto two Solar Panels whose output just covers its upkeep: by the time the pad held
1.3's 20 titanium its energy had run below 50 and stayed there until it bought a third panel.

First Shipment's day, skilled player, Act 1, `trace --economy` (seeds 1-8 play the same opening):

| | launch energy 0 (before) | 50, agents unchanged | 50, agents adapted |
|---|---|---|---|
| First Shipment launched, day | 192 | 256 (+64) | 202 (+10) |

### Sim agents adapted

The generalist (all three tiers): before Launch Pads opens, while a pad holding its launch (full,
or the `launch_cargo` quest's ask) and its fuel waits on a launch's energy
(`agents::launch_waits_on_energy`), it pauses the energy-eating lines as `energy_hold` does in
Act 2 (loads, Promote, Introspect, Fund, an energy credit command) and idles every maker with
energy upkeep (`idle_makers`). A first version applied it on every full pad, any act: the tier
test went red (skilled reached one project, medium two), so it is limited to the hand-launch
phase. No other agent, program or loadout needed a change: the hands-off loadout test still
ships and buys, the tier, autopilot, live-player and checkpoint tests pass; every sim pin moved
(the rules changed) and was re-pinned.
