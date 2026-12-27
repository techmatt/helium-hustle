# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row is written
short once, under about 400 bytes (a numbers-only change's is one line), and never trimmed or
edited again (Matt, 2026-12-23; 469). The detail is in git and each item's write-up.

Older rows sit in parts, unchanged: [revisions 176-203](rules-history-176-203.md),
[revisions 130-175](rules-history-130-175.md),
[revisions 101-129](rules-history-101-129.md), [revisions 61-100](rules-history-61-100.md),
[revisions 1-60](rules-history-1-60.md). Only when a new row would put this page past the docs
cap does its item move every row but the newest ten, as they are, to a new part
`rules-history-<first>-<last>.md` and link it here.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 216 | 514_retirement_page_pass_and_two_numbers | Fringe R9's project gives +2 a day to Earth's own research for good (was 1 science a day); it and its row are named Lasting research. The Deep Space Telescope costs 20,000 credits (was 10,000). | Matt (Dec 26). |
| 215 | 513_earth_tech_rebalance_and_loading | A Load is 3 cargo (5 with Shipping Efficiency), on one pad at a time; base prices ×0.8. Buy Power opens at Aerospace R2, 60 credits for 40 energy, and fills to the cap; the Microwave Receiver is a project making it 80 for 80. A pad holds 100 from the start; Big Launch is Act 2's 2.h: a full launch at 90% demand, then each run's first full launch sells at 100%. Mass Driver reworked; Earth Tech rows changed and moved; Axiom nodes give a talent point. | Matt (Dec 26): credits came too easily. |
| 214 | 509_assign_many_tabs_all_max_show_all_forms | One `assign processors` line may list several tabs, `assign processors E 1, C all`: it pools their processors with the free ones, serves the numbers first and gives `all` the rest. `all` and `max` each read for the other. The golden game is unmoved. 213 → 214. | Matt (Dec 26): one line, one day, the same result every pass. |
| 213 | 506_excess_to_funded_projects_first | Excess production goes to the projects with a rate set first, and only what they can't take that day to the other open ones; each group shares it by the same percentage (212 shared it among all open projects alike). | Matt (Dec 26): 299's order stands. |
| 212 | 504_even_project_funding | When a resource can't cover what the funded projects ask for in a day, each gets the same percentage of what it asked for (they drained in the content file's order, each taking all it could). Excess production is shared the same way among all open projects (funded ones came first). | Matt (Dec 26): the file's order was a hidden mechanic. |
| 211 | 503_launch_pads_page_layout | A line in a `load {…}` line's braces may name or set a variable: the loaded line keeps the name, read each time it runs, and the `load` line counts as naming it. Lists stay out. The golden game is unmoved. 210 → 211. | Matt (Dec 26): inline lines do what the same lines do in a program. |
| 210 | 502_text_overhaul_prep | Achievement rows: row 3 pays +1 talent point (was auto-research), row 4 boredom cap +200 (was the talent point), row 5 shipyard output +10% (was 1 credit a day). Auto-research is gone: its flags, action and day step. | Matt (Dec 26): no rewards that need more UI. |
| 209 | 501_pads_80_side_quests_mid_act2_start | A launch pad holds 80 (was 100) and returns in 20 days (was 25). 1.a Big Launch: 2,800 credits (was 3,500), +20 cargo (was ×1.2). Three side quests: Known on Earth and Early Warning keep Geopolitical Intelligence and Threat Forecasting for good, Charged Start starts runs with 100 Energy. | Matt (Dec 26): pads mostly hold 100 in Act 2, not 120; small conveniences for good. |
| 208 | 500_buy_science_and_full_cluster_numbers | Buy Science costs 15 credits (was 20), 10 with its Logic pick (was 15; now a flat 5 off, not ×0.75). | Matt (Dec 26). |
| 207 | 499_theorize_labs_and_war_footing | Theorize makes 0.5 science (was 1) and removes 0.2 boredom (was 0.1), both × Rationalist. Science bonuses apply to all science made, never bought. Research Lab 250 credits (was 120); the three boredom tools' research 1,500 (was 800). Projects take 40 credits, 40 / 3 of another good a day (was 30, 10); War Footing +50% (was +100%). | Matt (Dec 26): Theorize is the Rationalist's tool; bonuses reward making. |
| 206 | 497_science_costs_and_cortex_changes | Buy Science costs 20 credits (was 10); 16 research prices up. Cortex talents changed in Logic, Rhetoric, Serenity and Vigilance, among them two new picks: Buy Science at 15 credits, and each full pad launch removing 5 boredom. All research −20% replaces the discount on research from an earlier timeline. 205 → 206. | Matt (Dec 25): research is potent but costly; weak talents get stronger. |
| 205 | 496_program_lists | Programs write lists, `NAME = [a, b, c]` (free, the program's own), and read them with `X = NAME[key]`, counted from 1; no such entry fails and leaves X. Metaprogramming opens both. The golden game is unmoved. 204 → 205. | Matt (Dec 25): two lines in place of an `else if` chain with two lines a run. |
| 204 | 495_parked_edits_titanium_and_pickers | Buy Titanium costs 20 credits (was 15). A `focus` line naming a track not open yet is passed over free until it opens, as any locked line (it cost its day and failed). 203 → 204. | Matt (Dec 24): buying titanium to ship isn't an efficient trade; a line written ahead waits. |
