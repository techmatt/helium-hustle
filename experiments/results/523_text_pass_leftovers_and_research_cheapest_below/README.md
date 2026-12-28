# 523: strings moved out of the TypeScript that break the text rules

314 strings moved from `web/src/ui` to `content/panels.json`, words unchanged but for the two Matt
reworded (why a run ended, the Timeline header). Those below break [text-rules.md](../../../docs/text-rules.md);
their words are as they were, with a suggestion for the next text pass. The rest are labels, headings,
button names, or pieces a longer sentence fills in. `scripts/text_check.py --all` flags none of them.

| Row | Where | Reads now | Rule | Suggested |
| --- | --- | --- | --- | --- |
| `buildings.not_affordable` | Build button, hover | Not affordable. | 15 | You can't afford this. |
| `buildings.short_of` | Build button, hover | Short of {resources}. | 15 | You are short of {resources}. |
| `buildings.running_owned` | a building's count, hover | running / owned | 15 | The first number is how many run, the second how many you own. |
| `cards.scaled_by` | an ideology's chip, hover | Scaled by {axis} (…) | 15 | Your {axis} rank changes this number (…). |
| `nav.something_new` | a panel's dot, hover | Something new | 15 | This panel has something new. |
| `talents.cannot_load` | saved talents, a load refused | Can't load: {why} | 15 | You can't load these talents: {why} |
| `editor.not_applied_why` | Text, after Apply | Not applied: {why} | 15 | The program was not applied: {why} |
| `editor.not_applied` | the same, no reason given | not applied | 15 | the game refused it |
| `line.locked` | a line's result | failed: locked ({why}) | 15 | failed: this line is locked, and it {why} (`passText.ts` turns the opening "failed: " into "Failed this pass: ", so keep it) |
| `line.success_waiting` | a line's result | success: waiting ({why}) | 15 | This line is waiting: {why} |
| `resources.ran_at_needed` | a stall, hover | ran at {share}: {need} | 15 | It ran at {share}: it {need} |
| `resources.needed` | the same | needed {need} {resource}, had {had} | 15 | needed {need} {resource} and had {had} |
| `atlas.spike` | ATLAS's card | {action}, {when}: {size}, gone in {time} | 15 | {action} {when}: {size}. It ends in {time}. |
| `demand.swing` | a price, hover | × {factor} (market swing) | 18 | × {factor} as the market rises and falls |
| `earth_tech.from_earth` | Earth Tech, a source | Earth's own | 11 | Scientists on Earth |

**Rule 22 (one text per purpose):** `line.success_waiting` stands beside the older `line.waiting`
("Waiting this pass: {why}"), which says the same.
