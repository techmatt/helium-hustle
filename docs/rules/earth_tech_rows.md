# Earth Tech's rows (module `earth_tech`)

What Earth Tech's named rows do (split from [earth_tech.md](earth_tech.md) in 270, which
holds the tracks, growth, the row grid, track levers and what carries). The rows are
`content/earth_tech.json`; **every number is a placeholder**. Matt's rulings:
[../rulings/earth-tech.md](../rulings/earth-tech.md).

## Rows

**Axiom nodes** (Matt, Dec 5; 268, typed in 270): five, one each in Industry, Aerospace and
Society and two in Fringe, all in rows 7-11. Each held gives the Cortex one Axiom of the branch
its `axiom` effect names (`earth_tech::axioms`, added to the tree's: [cortex.md](cortex.md)):
each track's is the branch whose capstone boosts that track, Industry's **Logic**, Aerospace's
**Vigilance**, Society's **Serenity**; Fringe's first **Rhetoric**, its second **Logistics**
(no track of its own). It goes with the timeline (a fall wipes it with the Cortex setup), and
carries a placeholder bonus as its add-on: Industry's `earth_production_mult` ×1.1, Aerospace's
`warship_strength_mult` ×1.1, Society's `credit_income_mult` ×1.1, Fringe's
`energy_output_mult` and `titanium_output_mult` ×1.1.

**Building rows** (Matt, Dec 5; 269). Industry's row 2, **Modular Construction**: a growth cut
of 0.05 (×1.5 becomes ×1.45; not Proving Grounds, once-only buildings or the three placeholder
buildings), with Assembly Lines' extractor bonus (`extractor_output_mult` ×1.05) its add-on.
Aerospace's row 2, **Lava-Tube Vaults**: the flag `lava_tube_vaults`, opening the Lava-Tube Vault
([buildings.md](buildings.md)); Mass Driver is Aerospace's row 1.

**Placeholder nodes** (268): the rows Matt has not filled yet are named "Placeholder" (ids
`placeholder_<track>_<row>`), each `<track>_gain_mult` ×1.01 on its own track, nothing else.

**Capstones** (248): each track's last row (row 12), hard to reach and strong. Industry's
**Total Mobilization**: `earth_production_mult` ×1.5 on Earth production's ship points a year,
at once (a level multiplier; [production.md](production.md)). Industry's two **growth
rows** (255, placeholders), Industrial Policy and Robotic Shipwrights, each give
`earth_production_growth_mult` ×1.25: Earth production's yearly growth from the day reached, no
jump. They sit in row 8 or later, past passive's third (Matt, message 8310; Dec 5), as does
Fire Control, so passive alone doesn't reach them: what the player sends (or Focus redirects to a ticked track) does,
the investment lever on the arrival's waves. Aerospace's **AEGIS Program** and Fringe's **Swarm
Jammer** hold no effect of their own: each opens a global project whose unlock is the row
held (`earth_tech {tech}`). **AEGIS** (a `ship` reward) puts one AEGIS, a battle config
ship never drawn (weight 0), into the timeline's fleet at completion, once; a lost one isn't
rebuilt. The **Swarm Jammer** (a `flag` reward, `swarm_jammer`) takes `jammer_intel_per_day`
off swarm intel every day while completed, never below 0 ([scouts.md](scouts.md), *Intel*).
Society's **Unity**: `ideology_cross_mult` ×0, so Fund lowers no other axis while held
([ideology.md](ideology.md)).

**Ship tech** (250): Aerospace is the combat track. Besides its two ship rows (Hornet-class, Ranger-class)
and AEGIS, three rows (Fire Control, Ablative Armor, Targeting Grid) each give
`warship_strength_mult` ×1.1, human ships' hull and fire ([production.md](production.md), *Earth ship
tech*); its cargo and launch rows stay.

**Fringe's first branch** (248): First Results, "Pick one" at Fringe's first row (row 1). **Fringe
Institute** opens the Fringe Institute global project (its grant above); **Fringe Dividends**
gives `credit_income_mult` ×1.2 on every credit the rules pay (`attention::produce`, with the
credit record's multiplier). Fringe's other rows below its capstone are its two Axiom nodes and
Placeholders; rows 5 and 7 are empty.
