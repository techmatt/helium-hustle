# 420: `focus` with several tracks, general hovers in All instructions

What changed and why: the report and `docs/rules-history.md` row 162. This page holds the
per-entry hover decisions with their texts (content/panels.json, `programs.<id>_help`) and
the browser check (`check.mjs`, its readings in `check.json`).

## Entries switched to a general card

| Entry | Hover before | Now | Text |
|---|---|---|---|
| `focus <track>` | the first track's card (Focus: Industry) | general (Matt's text) | Choose which Earth Tech tracks the Earth Tech you direct goes to; every other track is unticked. Name several with commas: focus industry, society. |
| `pick <part>` | the first waiting part's card | general (draft for review) | This line picks one part of a "Pick one" row on the Earth Tech view, as your click on that part does. Name the part and the line finds the part's row: pick fuel cell array. The line waits until Earth Tech reaches that row, and the line is done once the row has a pick. A pick lasts until the timeline ends, so a program with this line makes the pick for you in every timeline. |
| `buy <resource>` | the first Buy row's command card | general | This line buys a resource with your credits, as the Buy command for that resource does. Put a count first to buy several times: 10x buy ice. When your storage has no room for one more purchase, the line buys nothing and counts as done. |
| `promote <good>` | the first Promote row's command card | general | This line raises buyers' demand for one of the goods you launch, as the Promote command for that good does: promote helium-3. Put a count first to promote several times. |
| `overclock <mining \| factories>` | Overclock Mining's command card | general | This line boosts one kind of building for a few days, as the Overclock command of that name does: overclock mining raises your extractors' output, overclock factories raises your processing buildings' output. Each time a program runs the line the boost grows, up to the command's limit. |
| `fund <ideology>` | the first Fund command's card | general | This line funds one ideology, as the Fund command for that ideology does: the ideology you name gains, and the other two lose a little. Put a count first to fund several times: 5x fund humanists. |
| `build <building> [up to N]` | the first buyable building's card | general | This line buys one more of a building each time a program runs it. Add up to N and the line buys only while you own fewer than N, then is done: build solar panel up to 6. |
| `run <building> N` | the first owned building's card | general | This line sets how many of a building are switched on: run smelter 2 leaves two running, run smelter 0 stops them all, run smelter all runs every one you own. You can switch off only a building with upkeep. |
| `research <research>` | the first affordable item's card | general | This line buys a research item, as your click on the item's card on the Research panel does: research basic blueprints. The line fails while you can't pay for the item, and the line is done once you have researched the item. |
| `fund <project> [N \| max]` | the first project's card | general | This line sets how much of each cost a project takes a day, as the rate buttons on the project's card do: N a day, or max for the most the project can take. With no number the line funds at max, and the line is done once the project is complete. A rate of 0 stops the funding, and that line is done as soon as it runs. |
| `load talents "<setup>"` | the first saved setup's card | general | This line loads one of your saved talent setups by name, as the Cortex's Load button does: a free respec into that setup. The setup's list becomes your plan, and each new talent point goes to the first entry your build can take. The line is done while that setup is already your plan. |

## Entries left as they were

| Entry | Hover | Why left |
|---|---|---|
| `load pads [good]`, `launch pads [good]` | the command's card (Load Pads, Launch Pads) | one card whatever good is named: it already describes the command, with its live costs |
| `set mass driver <good>` | the Mass Driver's building card | one card whatever good is named; the live card shows whether a driver is owned, which decides whether the line can run |
| `send science N%` | the funnel's text card, with the share now | already general |
| `load {<lines>} into <tab>`, `until done:`, `break` | their help text cards | already general |
| plain commands (`idle`, `sell cloud compute`, …), `research cheapest`, `retire`, `else`, `#` | the command's card, or none | no placeholder |
| `buy land [up to N]`, `set pads <good> [up to N]`, `pay atlas [N%]`, `load "<program>" into <tab>`, `assign processors <tab> <N \| all>`, `set speed <speed \| pause>`, `if …`, `while …` | none | no hover before, none added (staging default); candidates for a general card |

A filter match keeps the card of what it names: `focus industry` shows Focus: Industry,
`build solar panel` the Solar Panel's card.

## Browser check

`check.mjs` against a `vite preview` of this commit, from the Act 2 Timeline 4 checkpoint with
cheats on (every programming unlock owned), 17 checks, all passing:

- Text's `focus industry, society` is one line (target `industry,society`) and, a day on, the
  ticked tracks are exactly Industry and Society (Aerospace, ticked by a `focus aerospace`
  before it, is unticked).
- `focus society + aerospace` reads as the two tracks and is written back `focus aerospace,
  society`.
- Hovering `focus <track>` shows Matt's text under the title Focus; `pick <part>` its general
  text; every `help:` card has a title and text; the filled-in `focus industry` keeps Focus:
  Industry.
- Blocks' Focus row draws one toggle per track, the named ones on; a toggle adds or removes
  its track, the last one stays, and the row keeps its height (33 px at 1280 wide).
