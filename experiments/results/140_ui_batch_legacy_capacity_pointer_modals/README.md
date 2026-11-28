# 140: UI batch (kept research, Capacity, pointer, pads, popup order)

`check.mjs` is the browser check, run against a `vite preview` of web/. Its header says how to run it.
Its read on revision 50, Nov 28 2026:

| Check | Result |
|---|---|
| late_unlocks (Projects open, 6 Solar Panels) | Electrochemistry hidden; header "Research resets each run; ∞ Kept research lasts the whole career." |
| everything (Projects open, 30 Solar Panels) | Electrochemistry shown, gold edge and ∞ chip, hover "Kept across retirements: bought once for the whole career.", the new description; no ◆ on research |
| Buildings sections | CORE, CAPACITY (Battery, Storage Depot, Recreation Dome), EXTRACTION, PROCESSING, TRADE, SCIENCE |
| Idle x6 mid-pass, raised to x7 at a pause | the pointer stays on the Idle row (row 2 before and after), its runs-done bar kept (`140_pointer_kept.png`) |
| pad_loading, a pad loaded full at 19.4 propellant | pad `blocked`; Launch Pad card yellow, status and nav dot "1 pad full, need propellant to launch"; 5 propellant granted: both back to normal |

Programming's card leaves the Research view once it is bought (an older rule), so its chip shows only
before then. The everything scenario starts with Programming already bought, so the check sees only
Electrochemistry's chip.

The engine tests cover the rest:
- the pointer: `tests/logic.rs`, `editing_a_program_keeps_its_pointer_on_its_instruction`;
- 8 Solar Panels without Projects: `tests/story.rs`, `electrochemistry_waits_for_projects_and_8_solar_panels`.

The web unit checks cover:
- popup order (`web/scripts/unit.mjs`, "triggers first, then the completion and the intro together");
- each line's origin;
- the pad state.

Screenshots: `140_research_kept.png`, `140_buildings_capacity.png`, `140_pads_need_propellant.png`.
