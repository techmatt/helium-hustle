# 145: building cards show effective values

Building cards' effect lines now show what one copy gives this run, with every lasting
modifier in, a small ▲ on a modified line and its math on hover; the price hovers its math
too. The engine's view computes it (`BuildingView::lines`, `cost_math`; `view/stock.rs`)
from the sim's own functions (`modifier`, `economy::price_parts`, `boredom::building_relief`),
so the card can't drift from the rules. No rules change: `RULES_REVISION` and the golden game
stand.

## Browser check (`check.mjs`, `results.json`)

A fresh run 1 at 1440x900, `vite preview`:

| State | Excavator's regolith line | ▲ | Hover |
|---|---|---|---|
| Basic Blueprints only | +2 Regolith/day | no | none |
| Every research done (Regolith Processing in it) | +3 Regolith/day | yes | `+2 base` / `× 1.5 (Regolith Processing)` / `= +3` |

The Smelter's −2 Regolith/day upkeep and the Ice Extractor's +1 Ice/day are unchanged by
it. With two Excavators bought, the credits price (79) hovers `35 base` / `× 2.25 (×1.5 per
copy, 2 bought)` / `= 79 (rounded to whole units)`.

![before](145_excavator_before.png) ![after](145_excavator_after.png)

## Modifier audit

Every modifier key is read in exactly one place in `hh-core`
(`git grep 'modifier(r, g'`), and each does what its source's text says:
`excavator_output_mult` (Regolith Processing, Strip Mining) only the Excavator's output;
`extractor_output_mult` (Deep Core Survey) the Excavator's and Ice Extractor's;
`storage_cap_mult` (Silicon Valley, "+10% storage cap for all physical resources") every
cap but energy's and boredom's, all of them physical resources. None does more than its text.
