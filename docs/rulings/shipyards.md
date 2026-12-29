# Rulings: shipyards, their output and Earth ship tech

Part of Matt's standing rulings ([index](../rulings-battle.md): what **locked** and **default** mean).
Split from [battle.md](battle.md) in 319, since that part was at the size margin. The rules as
built: [rules/production.md](../rules/production.md); the battle they feed:
[battle.md](battle.md).

- **Shipyards (Matt, Dec 4; 250; [rules/production.md](../rules/production.md)).**
  **Build time per type (Matt, Dec 5; 255, replacing 250's one build time):** light ships
  about 2-3 years, heavy ones about 3-4 (placeholders, by size alone, 542); little effect on the overall
  game, it makes the yards more interesting. No shipyard count and no buying a yard: while building, a ship draws its cost ÷ build time
  a year from realized production, and a new keel is laid whenever unspent production can
  fund another, so more production builds more ships at once. What type is laid: [battle.md](battle.md), *Earth's ship production*.
  *(default, 250)* A bank of unspent production; a keel is laid while it covers the next
  ship's day's draw, and keels draw oldest first, so at most the newest is short and nothing
  sits idle; ships under construction keep building between arrival waves; `build_fleet`
  (`hh-sim battle`'s fleets) builds by the same rule.
- **Shipyard output (Matt, Dec 5; 255; [rules/production.md](../rules/production.md)).**
  Its own curve, X + Y × (years since 2100), by the calendar, so a given year's production is
  the same in every timeline; it no longer comes from Earth Tech track points. The alert level
  still sets the warship share. **Two kinds of upgrade:** growth rows multiply Y from the day
  reached (no jump), level multipliers multiply the whole figure at once (Total
  Mobilization ×1.5). Closed form, piecewise: production = (X + Σ Y × growth multiplier in
  force × years in each stretch) × level multipliers; the Space screen's production dropdown
  shows both. X and Y are calibrated (no upgrades) to [battle.md](battle.md), *Arrival-wave difficulty*.
  **The investment lever (Matt, Dec 5; message 8310):** X and Y stay the base (passive never
  wins wave 1); the Industry growth rows sit past passive's third of the track,
  so only what HELIOS sends reaches them (or Focus, itself bought by sends' record
  and ranks), and are strong enough to matter (×1.25
  to ×1.5 each, placeholders); likewise any ship tech row below the third. Bar: a skilled
  player investing in Industry and Space (funnel and Proving Grounds) beats timeline 2's
  wave 1 on roughly half of seeds, passive alone almost never; timeline 1 stays a loss.
  *(defaults, 255)* Two ×1.25 Industry rows and a later ship tech row; 271 removed them
  ([earth-tech-grid.md](earth-tech-grid.md)). 255's fresh read, on those rows (seeds 4013-4024): passive 0 of 12
  in both timelines; the investor 9 of 12 in timeline 2, and 1 of 12 in timeline 1 (open for
  Matt: "stays a loss").
- **Shipments raise shipyard output (Matt, Dec 5; 270; [rules/production.md](../rules/production.md)).**
  Shipyard output × (1 + 1.5 × L / (L + 600)), L this timeline's launches, each weighted by
  how full the pad was (a full pad counts 1). A bonus, never required; Promote and market
  prices don't affect it. Since 299 it is Feed the Yards' reward: nothing, line hidden, until
  then. Shown as its own line in the Space panel's Shipyard output
  breakdown. **Launches raise it more (Matt, Dec 28; 542):** at most 1.5 (was 0.25), half of
  that at 600 launches (was 60), since 270's bonus was full for every player; both were starting
  points for a balance run, which kept them (545: at most 3 gave casual 21 fleet strength where it lacks over 100). This is how a bigger economy helps the fleet, in every timeline.
  Earth Tech's track passives
  (Industry output, Aerospace strength, Society alert level, Fringe intel) are its
  [earth-tech.md](earth-tech.md) entry.
- **Earth ship tech (Matt, Dec 4; 250; [rules/production.md](../rules/production.md)).** A
  combat-strength multiplier for human ships, mirroring Swarm intel's: a few Space-track
  Earth Tech rows each give a placeholder +10%. Space becomes the combat track; the rows sit
  among its placeholders. *(defaults, 250)* Three rows, multiplying (×1.1
  each, as intel's ranks do) and, like intel, raising hull and fire; they went with 271's grid
  ([earth-tech-grid.md](earth-tech-grid.md)), and ship tech is the Aerospace track's lever now.
- **A run's last credits fund the shipyards (Matt, Dec 27; 526; [rules/production.md](../rules/production.md)).**
  Skilled players spend everything before a run ends; newer ones often can't, and lose what is
  left. Leftover credits should still do something, while spending them yourself stays clearly
  better: a retirement, forced or by hand, turns them into ship points. **The rate** (Matt, Dec 27;
  528, was half): about three quarters of what a credit's worth buys as the player's own ships,
  AEGIS aside: "wasted credits should feel properly used". On 542's ship prices 0.21 points a
  credit (Matt, message #19905: the standing rule holds). Credits only, once the Ships
  group is open, never at the arrival or a timeline's end; the player chooses nothing. It is
  not a way round a project's daily limit: the points go to Earth's yards at less than full value, not
  to a project. **The sent points finish the ships being built,
  not start more** (Matt, Dec 27; 528, was the reverse order): ordinary output is drawn first,
  then they fill what the ships under construction are still short of, oldest first, each up to
  its normal daily rate. They lay no keel and free no output to lay one. *(defaults, 526)* Whole credits; the rate rounded to two places.
