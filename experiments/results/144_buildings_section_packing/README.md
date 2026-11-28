# 144: Buildings sections packed into rows by fit

`check.mjs` is the browser check, run against a `vite preview` of web/. Its header says how to run it.
`results.json` is its output. This is what it read on revision 51, Nov 28 2026, 10:51am, starting at 1920x1080:

| Step | Rows (header: cards) |
|---|---|
| Run 1 with Basic Blueprints bought, 1920 px | CORE · CAPACITY: Data Center, Solar Panel, Storage Depot; EXTRACTION · PROCESSING · TRADE: Excavator, Smelter, Launch Pad |
| The same at 1440 px (2 columns) | CORE; CAPACITY · EXTRACTION; PROCESSING · TRADE |
| The same at 1000 px (1 column) | one row per section |
| Back to 1920 px | CORE · CAPACITY; EXTRACTION · PROCESSING · TRADE |
| Every research done (the cheat) | CORE (2); CAPACITY (3, split off, fading in); EXTRACTION (2); PROCESSING (4); TRADE · SCIENCE (3) |
| A Battery built, then sold (1 → 0) | rows unchanged |
| Fold TRADE · SCIENCE | "▶ TRADE · SCIENCE", no cards under it |
| Then 1000 px, then back to 1920 px | TRADE and SCIENCE both folded; back to one folded TRADE · SCIENCE row |

The sell step is weak evidence. No building in today's content leaves the view when it is sold, because
visibility comes from research and projects. So the rows would hold even without the high-water memory.
That memory guards a building shown only while it is owned, or one whose building-count requirement stops
holding after a sale. Only the unit check covers it.

Any row that wasn't in the previous layout fades in, whether an unlock or a narrower window split it off.

Header bars measure 15 px. Before this change they used 4 px padding and 13 px type.
Cards in a row keep their own height: Storage Depot is 208 px tall and its neighbors are 172 px.

The Launch Pad comes with Basic Blueprints, so a real early run never has just the prompt's five buildings.
At 3 columns the rule packs Trade into the second row.

The packing itself (fit, a narrower width, an overflow split, an oversized section, sizes that only grow) is
covered by `web/scripts/unit.mjs`, "The Buildings view's rows".

Screenshots: `144_early_1920.png`, `144_early_1440.png`, `144_advanced_1920.png`.
