# Rulings: the Adversaries view and tracker

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [ui.md](ui.md) in 362 for room; the adversaries' rules are
[adversaries.md](adversaries.md), [rules/speculators.md](../rules/speculators.md) and
[rules/atlas.md](../rules/atlas.md).

- **Adversaries view and tracker (Matt, 2026-11-28; 155).** One card per adversary seen in the
  career, kept once seen: art, name, a one-line description in the story voice,
  status, what draws them, what they do, and only the counters unlocked, never hints. Every
  adversary's countdown is always shown (Matt, Dec 9; 306): on its card and in the left
  column's Adversaries block under Ideology (icon, name, countdown; no count: Matt, Dec 23; 483), a
  row for each seen adversary (377: ATLAS's card has
  no Next action line while he isn't counting down, the block a dash); with Threat
  Forecasting the card shows the next action beside it. The two cards are below. A click on a row opens the view. The speculators' portrait: Matt's pick 4,
  the huddle (`adversary_art_r2`; 160); an adversary without art shows the Adversaries nav
  painting. *ATLAS's portrait (Matt, Dec 31; 649):* based on his machine in story slide `atlas_2`, in its
  style and colors (white-blue light, iron, rust, a little orange), his violet only in the UI; he picked none
  of `atlas_portrait_r1` (647), then `slide` of `atlas_portrait_r2` (650: [art.md](art.md)). *Speculators'
  mood (Matt, 2026-11-28; 159):* not evil, day traders on Earth messing with your work (a busy,
  energetic trading floor, never sinister), leaning yellow/gold. *Adversary colors (Matt,
  2026-11-28):* never an ideology's (red, green, cobalt blue); 159's palette (160):
  speculators gold, ATLAS violet (the rivals' before him, 306), swarm cyan, a chip and a text token per theme
  (`--adv-<id>`) on the card's name, Active status, ATLAS's Strength fill and the tracker.
  *Near colors (Matt, 2026-11-28):* 10+ adversaries will come, so close to another use
  (speculators' gold, kept research's ∞ gold) is fine, never identical: where two match
  exactly, nudge one slightly (none did at 160).
- **Adversaries view copy (Matt, Dec 15; 377; shortened Dec 31; 655: no line repeats another on its card).** The swarm's
  scouts card: *Comes* gives the real first year, the year alone ("New flights come from 2160 until the swarm
  arrives.": HELIOS knows every date); *What they do* says that each scout raises the swarm's intel every day until it
  is destroyed, and the most there can be at once; *Counters* reads
  "Build warships earlier in the timeline. Earth's warships hunt the scouts on their own (see
  Space).", Space a link opening the Space view. ATLAS's card: no *Next action* line while
  he isn't counting down. *(default, 655)* A new line untrue in some state keeps its old words there: *Drawn by* on
  ATLAS's card before he notices you (his strength is 0 at any land), the intel rank's line once the swarm has arrived. A wave with no launch since the last one splits evenly, which neither
  the old line nor the new says: the new one shows there too.
- **The speculators' card and markets (Matt, Dec 23; 483).** The card says when the next wave comes
  ("Next wave in 41 days") and, with Threat Forecasting, its size and why ("215 speculators, from
  the 43,000 credits you earned in the past 2 years") and its split by good. It lists each market's
  crowd and what it does to that price. Launch Pads' markets show demand, and on hover the parts
  that make it: level, then swing. What the speculators leave has its own column
  (489, [ui-cards.md](ui-cards.md)). A player should see that
  launching lowers the level and Promote raises it. Wording:
  [text-rules.md](../text-rules.md), rules 15 and 23.
- **Adversaries in Recent Activity (Matt, Dec 23; 483).** One line a wave: how many speculators
  came, and how many went to the good hit most. No arrived or drifted-away lines. "ATLAS has taken
  notice of you" is red, as his actions are. Every line about the swarm (Matt, Dec 31; 619) is of this kind
  too, so its checkbox shows and hides it: a scout's arrival, the swarm's arrival, a lost wave and the fall it brings red;
  a scout destroyed, a flight closed and a wave beaten green. Earth's own warships stay under Other.
- **ATLAS's card (Matt, Dec 23; 477).** His countdown always shows, with no speed-up. A bar shows his
  **Strength** (Matt, Dec 23; 483; Attention before). *Appeasement*
  reads "ATLAS wants 1,290 fresh Insight before his next action. Paid in full, that action is 90%
  less effective.", then "Paid so far: 640 of 1,290 (45% less effective). About 7 a day would
  cover it.", then the slider, labeled as the share of new Insight. Paid off, it says so plainly;
  with no price, "His next action will do nothing: you had too little land when he chose it." (655), and while he
  isn't counting down, "ATLAS asks nothing for now." No Match button. Until the Cortex is open the
  requirement stands in the slider's place (amendment #10402, [adversaries.md](adversaries.md)).
  *What he does* lists his three actions. *Happening now*, right above his next action, with or without Threat
  Forecasting (Matt, Dec 30; 609): a line for each effect under way, with its size today as a percent, what it took over
  the last full day (left out before a run's first day is played), and when it ends; with none, "Nothing right now." The
  next action's name and the graph still need Threat Forecasting. *Drawn by* names the land his strength grows over: "Each land you own from 90 to 300." (655).
- **ATLAS's timeline (Matt, Dec 23; 477).** Threat Forecasting adds his next action's name and a
  small graph on his card: now at the left, about two and a half years ahead, one line with three
  colors and a legend. Each action is a spike on its landing day falling straight to 0 over its
  duration; effects under way show what is left. Height is the size as a share of that type's
  largest, labeled with the real effect ("energy −34%"). A dashed outline is the spike with
  nothing paid, the fill what it will be: the next spike by what has actually been paid, never
  the slider; the later ones at today's land and the share of the last price paid, or this one's
  once higher. Overlapping spikes stay readable in both themes. *Default (477):* three colors of
  his own (`--atlas-land`, `--atlas-grid`, `--atlas-frack`), told apart by the color-blind too.
- **CIPHER's card (Matt, Jan 1; 666, a draft).** It shows how many processors he holds and his share, what the share grows with, the
  price now and the next one, the days left of a ransom, a Pay button, and the Autopay switch, whose text says plainly that every
  payment raises the next price. Held processors show greyed with his mark wherever processors are counted, and "free" never
  includes one. No painted art: a plain emblem for now, in rose (`--adv-cipher`). Before he is met nothing hints at him.
  *Defaults (666):* the tracker's row shows the days left of a ransom, else how many he holds; his three projects are listed on the card.
- **Active adversaries first (Matt, Dec 20; 418).** The view lists the cards whose status
  reads Active first (scouts here; ATLAS has noticed you this timeline;
  speculators are on some market), then the rest (Gathering, Away); each group keeps the standing
  order: the swarm, ATLAS, then the others. The left column's tracker keeps its own order
  (amendment #15873). While the pointer is over the view the cards keep their places (Matt,
  Dec 20; 429): a card turning Active or Away moves none under the pointer, and the order
  catches up when the pointer leaves.
- **No placeholder labels in Acts 1-2 (Matt, Dec 15; 374).** The swarm's card carries no
  PLACEHOLDER badge (nor do Earth Tech's node cards, [ui-views.md](ui-views.md)).
