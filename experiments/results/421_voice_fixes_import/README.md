# 421: Voice fixes and fragment fixes, imported

The three files here are what `python scripts/prose.py import` read, in order: 419's Voice
fixes, 422's fragment fixes, then 422's two entries stamped against 419's text. Each is the
kept survey file with Matt's Dec 20 rulings applied. Import read 41, 72 and 2 entries and
skipped none.

## Changed from 419's file (no duplicate effect sentences)

A description drops an effect sentence that repeats an effect line its card prints
(docs/rulings/ui-cards.md). What each card's effect data renders to is in brackets, in the
line form; a project card prints the same effects as sentences ("Buy Power costs 50% less.").

| Entry | 419's text | Imported |
| --- | --- | --- |
| `projects:earth_grid_expansion` | "… A Microwave Receiver can draw on the grid, and power you buy from it costs half as much." | first sentence only [Buy Power upgrade: −50% Cost; Opens building: Microwave Receiver] |
| `projects:ai_consciousness` | "… Once the act passes, Introspect earns more Insight and bores you less, but each use costs circuit boards." | first sentence only [Insight: 25% Insight made; Introspect upgrade: −0.1 Boredom, 0.2 Circuit Boards cost] |
| `projects:fringe_institute` | "… The Fringe track then gains Earth Tech every day, about as fast as the other tracks grow on their own." | "… The Fringe track then grows about as fast as the other tracks grow on their own." [Fringe track: 1 Earth Tech a day; the comparison is unprinted] |
| `earth_tech:fringe_first.parts.fringe_institute_charter` | "… The Fringe Institute project opens." | first sentence only [Opens project: Fringe Institute] |
| `earth_tech:swarm_jammer_design` | "… The Swarm Jammer project opens." | first sentence only [Opens project: Swarm Jammer] |
| the five Axiom nodes | "This node adds one Logic Axiom to your Cortex until the timeline ends." | "The Axiom lasts until the timeline ends." [Cortex: 1 Logic Axiom; the duration is unprinted] |

Kept as 419 or 422 wrote them, though they touch an effect: Artificial Cognition's node
(Matt's example), Speculator Analysis and Threat Forecasting (one sentence, story and effect
together, saying more than the line), Geopolitical Intelligence's "This research opens the
Ideologies panel." (its card prints only the Fund commands), and five in-fiction lines that
name no number but lean on a printed effect: Lunar Laser Uplink's and the Philanthropy
Foundation's second sentences, the Lunar Power Exchange's "sell your spare power to Earth's
grid", Bootstrap's "Your programs load themselves when you wake" and The Fusion Accord's
"which will take far more Helium-3". These are Matt's to cut if he reads them as repeats.

## Changed from 422's file (amendment #15874)

- Left out: `panels:retirement.carries_over.text` (the noun list stays) and the six
  `panels:menu.key_*` shortcut lines (verb first, as they were).
- `panels:programs.until_done_help.text`: 417 had changed the line since 422's export, so its
  entry is restamped and carries 422's "This line runs…" opening on 417's text.
