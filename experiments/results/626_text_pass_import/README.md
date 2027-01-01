# 626: 623's text changes, the talent names and "Earth's fleet"

`check.mjs` is the browser check (`node check.mjs cortex` or `fleet`, with `HH_URL` set to a `vite preview`).
The talent names old and new are in [623's list](../623_text_pass_draft_and_talent_names/talent_names.md).

## The whole fleet is "Earth's fleet": every line changed

| String | Old | New |
|---|---|---|
| `panels:arrival.strength.text` | Our fleet's combined strength against the wave's, as it began: an estimate. | The combined strength of Earth's fleet against the wave's, as it began: an estimate. |
| `panels:arrival.strength_group.text` | Our fleet's combined strength as the battle began against this group's: an estimate. | The combined strength of Earth's fleet against this group's, as the battle began: an estimate. |
| `panels:arrival.fleet_gone.text` | The {wave} wave destroyed your fleet | The {wave} wave destroyed Earth's fleet |
| `panels:arrival.our_ships.text` | Our ships | Earth's fleet |
| `panels:fleet.split.text` | {color}: Earth's {earth}, yours {yours} | {color}: {earth} from Earth's shipyards, {yours} from your ships |
| `panels:space.strength_estimate.text` | Strength is an estimate from each ship's hull and fire, combined over the fleet's three colors. Our ships count at the hull they have now; the next wave's strength grows with the swarm's intel. | Strength is an estimate from each ship's hull and fire, combined over the fleet's three colors. Earth's ships count at the hull they have now; the next wave's strength grows with the swarm's intel. |
| `panels:space.our_strength.text` | Our ships: combat strength {strength}, Earth's base times ship tech (Aerospace track) {tech} | Earth's fleet: combat strength {strength}, its base times ship tech (Aerospace track) {tech} |
| `panels:space.intel_more.text` | {intel} Each intel rank makes every ship of the arrival {each} as strong against ours. It adds no ships. | {intel} Each intel rank makes every ship of the arrival {each} as strong against Earth's. It adds no ships. |
| `panels:space.our_fleet.text` | Our fleet {strength} | Earth's fleet {strength} |
| `panels:space.our_fleet_building.text` | Our fleet {strength}, {total} with ships being built | Earth's fleet {strength}, {total} with ships being built |
| `panels:ahead.fleet.text` | Your fleet, if the swarm came today | Earth's fleet, if the swarm came today |
| `panels:ahead.fleet_now.text` | Your fleet as it stands | Earth's fleet as it stands |
| `panels:ahead.left.text` | If you win, about {left} of your {fleet} strength would be left. | If Earth's fleet wins, about {left} of its {fleet} strength would be left. |
| `panels:ahead.none_left.text` | Your fleet meets it at {fleet}, with nothing expected to be left. | Even if Earth's fleet wins, almost none of its {fleet} strength would be left. |
| `panels:ahead.mended.text` | This counts the repairs your ships make before the wave comes. | This counts the repairs Earth's ships make before the wave comes. |
| `panels:ahead.not_reached.text` | Your fleet isn't expected to get this far. | Earth's fleet isn't expected to get this far. |
| `panels:battle.your_fleet.text` | Your fleet | Earth's fleet |
| `panels:battle.row_hull_help.text` | Your ships began this wave at {hull} of their full strength, after the last one. | Earth's ships began this wave at {hull} of their full strength, after the last one. |
| `panels:battle.looked_close.text` | This looked too close to call, with about {left} strength left if you won. | This looked too close to call, with about {left} strength left if Earth's fleet won. |
| `panels:battle.why_intel_even.text` | Without its intel, the swarm would have been an even match for your fleet. | Without its intel, the swarm would have been an even match for Earth's fleet. |
| `panels:battle.why_intel_weaker.text` | Without its intel, the swarm would have been weaker than your fleet. | Without its intel, the swarm would have been weaker than Earth's fleet. |
| `panels:battle.why_hull.text` | Your ships came in damaged. At full hull they would have matched the swarm. | Earth's ships came in damaged. At full hull they would have matched the swarm. |
| `panels:battle.row_mix_help.text` | Your fleet was short of {colors}, so its colors combined to {percent} of what an even fleet's would. | Earth's fleet was short of {colors}, so its colors combined to {percent} of what an even fleet's would. |
| `panels:battle.row_mix_help_none.text` | Too few of your ships had a color, so your fleet was worth {percent} of an even one. | Too few of Earth's ships had a color, so the fleet was worth {percent} of an even one. |
| `panels:battle.why_mix.text` | Your fleet was short of {colors}. The same strength in even colors would have matched the swarm. | Earth's fleet was short of {colors}. The same strength in even colors would have matched the swarm. |
| `panels:battle.why_mix_none.text` | Too few of your ships had a color. The same strength in even colors would have matched the swarm. | Too few of Earth's ships had a color. The same strength in even colors would have matched the swarm. |
| `panels:battle.why_few.text` | You had too few ships for this wave. | Earth had too few ships for this wave. |
| `panels:battle.why_few_intel.text` | You had too few ships: the swarm would have been stronger even without its intel. | Earth had too few ships: the swarm would have been stronger even without its intel. |
| `panels:battle.why_none.text` | You had no ships to meet this wave. | Earth had no ships to meet this wave. |
| `panels:battle.why_chance.text` | Your fleet was stronger and still lost, because strength is only an estimate. | Earth's fleet was stronger and still lost, because strength is only an estimate. |
| `panels:battle.short.text` | You were {points} {word} short of an even fight. | Earth's fleet was {points} {word} short of an even fight. |
| `panels:battle.help_ships.text` | More ships: about {count} more like yours | More ships: about {count} more of the fleet's average strength |
| `panels:battle.help_ships_each.text` | More ships: each one like yours adds about {points} | More ships: each one of the fleet's average strength adds about {points} |
| `panels:battle.help_ships_none.text` | More ships: you had none | More ships: Earth had none |
| `panels:battle.built_by.text` | What built your fleet | What built Earth's fleet |

Kept, in Matt's own words, though it says "your fleet": `panels:battle.why_reinforcements.text`,
"More of the swarm arrived than your fleet could stop."

## The other lines changed in `content/`

50 lines, old and new: [other_lines.md](other_lines.md).
