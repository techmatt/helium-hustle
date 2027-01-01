# Rulings: the arrival battle and Earth's fleet

Part of Matt's standing rulings ([index](../rulings-battle.md): what **locked** and **default** mean).
Split from [act2.md](act2.md) in 238, since that part was at the size margin. The rules as
built: [rules/arrival.md](../rules/arrival.md), [rules/scouts.md](../rules/scouts.md); the
battle model: [ui/battle.md](../ui/battle.md). Shipyards, their output and ship tech:
[shipyards.md](shipyards.md) (split in 319).

- **Battle at the arrival (Matt, 2026-12-03; 232, replacing 216's unwinnable battle;
  [rules/arrival.md](../rules/arrival.md)).** Three waves from 2200, each clearly stronger
  than the last (Matt, Dec 29; 559, replacing "each about twice the last"; the sizes and the fleet each takes: [scaffold-battle.md](../scaffold-battle.md), *The three waves*); the mothership comes in wave 3, and destroying it is
  `battle_won`. Earth falls only when its fleet is wiped out; no forced loss. Waves 2
  and 3 come after a gap (a year); between waves the calendar runs production and a little
  repair. Patterns: one point, spread evenly round the field, or 2 to 3 vectors. Intel
  scales the swarm's hull and damage by one multiplier a rank and never adds ships: a wave has the same ones at any
  rank (Matt, Dec 30; 599: two parts, one stopping at rank 4, were too much for something this simple).
  Ship types open on Earth Tech tracks, a light and a heavy each on Industry, Aerospace and
  Society, Fringe none (542: [battle-fleets.md](battle-fleets.md)). No ship type is mandatory.
  Scouts and the arrival share one set of rules and rows. No retirement from 2200 (a retired AI is brought back online).
  **Costs** go by size, the same in every color (542). **The win** (message 7409): after wave 3 is won the Act 2
  ending forces a temporal reset (outcome `won`), and play goes on. **Repair** (message 7411): one calendar rate for
  every ship, no separate layer. **Every wave costs something that carries forward** (Matt,
  Dec 12; 339, amendment #12531): damage is kept and healing is hard, so a fleet that
  overwhelms wave 1 doesn't meet wave 2 fresh (319's sizing assumes attrition carries); the
  gap mends only a small share of hull, roughly 10-20% (*(default, 339)* 10%, the gap still
  a year: at 15% a wave 1 won at twice its strength was mended almost whole), and the strongest player enters wave 2
  measurably weaker than wave 1 in most careers. *(defaults, 232)* wave sizes sized so timeline 1's own fleet falls in wave 1; a
  forced retirement after the arrival has no gap (overriding the one-gap ruling of
  2026-11-24 for this case, [retirement.md](retirement.md)); the unlock thresholds. **No battle is decided by a clock (Matt, Dec 30; 612;
  replaces 232's default that a wave unfinished at the tick limit is lost):** a wave ends when a side is gone.
  *Why:* a strong timeline 1 fleet could last to the limit, and "still undecided" is no ending. A very high cap stays so a
  sim can't hang; reaching it is a bug and an error, never a result a player sees (the engine stops).
- **Earth's ship production (Matt, 2026-12-04; 236;
  [rules/production.md](../rules/production.md)).** The player doesn't choose what Earth builds; the
  goals: unlocking a ship type is rewarded, and battles look diverse on both sides. **What it
  builds (Matt, Dec 28; 542):** every type its tracks have opened, in equal amounts by ship
  points, always the one it has spent least on; a new type joins level, with no catching up; no
  Picket once a colored type is open (replacing 236's weighted random draw).
- **Earth never gets stronger from losing (Matt, Dec 28; 542):** nothing a lost wave or
  timeline leaves behind raises the next fleet by itself, or idling would become the best plan.
  A bigger economy is what helps, in every timeline, through launches
  ([shipyards.md](shipyards.md)).
- **The three colors, strength by color and scale** (542, 239, 337): [battle-fleets.md](battle-fleets.md) (split in 375).
- **Timeline 1's first wave can be won, by an exceptional player (Matt, Dec 31; 625; replaces "timeline 1's wave 1 is
  never won", 299).** **In timeline 1 wave 1 should fall only to an extremely skilled player; the bar for now is under 1
  in 20 skilled sim careers; Matt's play decides the number.** It never happens by accident (248). *Why:* a first wave that can never be won
  is a poor answer to a player who built a fleet. Wave 1 is 1.3 times as strong for it, in every timeline: 1.3 is Matt's "just
  pick one", a placeholder. Waves 2 and 3 stay, wave 2 not trimmed to make up for it, and the display scale isn't refit, so every
  fleet's number reads as it did. Won there, it counts like any won wave (the wave bonus, First Wave Broken); no new reward.
  **Timeline 1 still always falls, now to wave 2:** there, in timeline 1 only, each time the field is cleared the wave comes again stronger (below), until
  the fleet is gone. So the Resonator is never met before timeline 2.
- **Wave strength for strong play (Matt, Dec 10; 327).** The waves were too easy for strong
  play: better to err toward going a bit slower and getting benefits first. Every wave's
  strength scales together with one general knob (`waves.swarm_scale`), the knob for overall difficulty. **One exception (Matt, Dec 29; 559):**
  beating wave 1 shouldn't make wave 2 easy, so wave 2's own units were raised and wave 3's escorts cut to keep the Resonator's
  first fall where it was; wave 1's own came in 625 (above). **When the Resonator falls (Matt, Dec 28; 542,
  replacing 331's and 448's sizing):** by about timeline 2 with optimal play, 4 for an average
  player, 8 for a casual one. Guidance, not hard numbers. The average player's 4 comes first,
  then the optimal one's 2; a scale that suits them isn't bent for casual, whose fleet needs a way to grow instead
  (Matt, Dec 28; 545). Timeline 1 still always falls. **Earth builds most ships** (amendment #11590; the numbers Matt, Dec 28, 550):
  filling Alert is critical; at the Resonator's first fall about 20 Earth ships and about 5 of the
  player's, by the player's price per strength (`projects.ship_price_mult`, every class together) and shipyard output together, both closed-form
  params (Matt, Dec 30; 600: once every timeline was eighty years, ships 40% cheaper and shipyard output +25% give the fleets
  back, with the waves unchanged; 608: the price alone set again, 26% cheaper, so that about half of medium careers have first won by timeline 4,
  after scouts stopped escaping; no target for skilled or casual); then Nationalist Alert per rank so the rank-5 play's first fall is
  at least as good as rank 0's; then the scale against the best play.
- **Two ways to win Act 2 (Matt, Dec 28; 550).** In Act 2 it should be possible to win either by helping Earth build or by
  building one's own ships; needing both is for Act 3 on. *(default, 551)* read by two specialists of skilled, each to win within about a
  timeline of it ([generalist-ships.md](../generalist-ships.md), *The two specialists*).
- **Growth without ceilings (Matt, Dec 28; 550).** What makes the player and Earth stronger keeps
  growing through Act 5, more slowly but without leveling off, and no formula switches from act to act: the credits record
  ([act2.md](act2.md)), launches and the Orbital Drydock ([shipyards.md](shipyards.md)).
- **Nothing wins at random (Matt, Dec 6; 273).** Fleet strength predicts the battle. Wave 1
  falls only to a strong economy, usually a ship-focused timeline, though an economically
  overpowered player may win without ship focus.
- **The battle summary in points (Matt, Dec 27; 528; [ui/battle-summary.md](../ui/battle-summary.md)).**
  A new player must be able to read it: every row is points and each column adds up to its
  total; no fixed calibration number shows; one sentence says why a wave was lost; what would
  help is in the same points, and nothing that would not have been enough is presented as the
  answer; ways to lower intel are named only once met. Replaces 273's likely cause and 278's what
  to build. *(defaults, 528)* About even is within 5%; a lever under 5% of the fleet's points is
  left out; the credits line counts only credits still held as the wave began, and never shows on timeline 1's wave 2 (625).
  **Timeline 1's fall (Matt, Dec 30; 605; wave 2's since 625; replaces "No fleet could have won this one"):** the summary never
  says or implies that no fleet could have won. *Why:* the numbers explain the loss, and the Earth Falls scene
  right after carries the meaning. Lost to the first group, it gives the usual reason; after the wave came
  again, a "Reinforcements" row counts every further group and the reason is "More of the swarm arrived than
  your fleet could stop." While the next group is on its way the swarm's card counts down to it: "More of the swarm
  arrives in 3 s" (Matt; 609). Story and this summary say "the swarm" or "ships", never a ship type (609). The row is an honest count, never adjusted, even if the total reads below the fleet's.
  "What would help" and how the wave looked stay out: nothing would have been enough.
  **Timeline 1's reinforcements grow (Matt, Dec 30; 612):** each group is 25% stronger than the one before it, hull and
  fire, with the same ships; timeline 1's wave 2 only (625). *Why:* at one strength a strong fleet could hold them off for good; growing,
  they always end the fight. The Reinforcements row adds up the groups' real strengths. The swarm's strength beside the
  fight is the group's now there (replaces 605's first wave and its intel only), so the growth is seen; it never shows
  a total still to come, nor says that more will. *(default, 612)* A later group reads "(155 × 1.25 stronger)",
  then "(155 × 1.56 stronger)", against the first group's strength; the fleet's number stays as the battle began.
- **Strength left, not odds (Matt, Dec 29; 555; replaces 278's and 281's shown odds;
  [rules/arrival-fleets.md](../rules/arrival-fleets.md), *Strength left after a wave*).** No screen shows a
  percent chance: 552 found it badly wrong for uneven fleets. In its place the strength the fleet would have left
  after a wave, from the square law or one fitted exponent, with a plain word whose bands are params.
  The words hold for lopsided fleets: one that loses most of its fights never reads as a clear win. **Kept:**
  an even fight (ratio 1.0) is about a coin flip (278), and nothing wins by hidden luck (281). *(defaults,
  278)* full fire in the estimate and a calibrated `threat` per wave (the even point at 1.0). *(defaults,
  555)* exponent 2.4; a clear win from 1.25 times the wave, likely lost under 0.95, else too close to call;
  repair between waves adds half the hull share it mends.
- **The battle ahead (Matt, Dec 29; 555; [ui/space.md](../ui/space.md), *The battle ahead*).** A second
  view inside Space, not a left-nav entry, from timeline 1's fall: the fleet "if the swarm came today" by color
  and combined; each wave fought in any timeline at today's intel, how intel raised it beside it (below), with the strength left after it carried
  through the repairs into the next; a wave never fought is "???", with nothing estimated past it. Timeline 1's endless wave (2) is never shown as winnable. Plain and small: numbers and simple bars. *(defaults, 555)* Ships under
  construction aren't counted, and it says so; during the arrival, beaten waves read "Beaten" and the rest
  are estimated from the fleet as it stands; Space's matchup card gives a never-fought wave
  no strength either.
- **Wave 1's strength is unknown until met (Matt, Dec 30; 602; was shown from the first scout).** Until the swarm has first
  arrived in the career it is "???" everywhere, like any wave never fought; from that arrival on it shows, in every later
  timeline too. *Why hiding a number is right here:* nobody has met the swarm yet, so not knowing is a perfectly valid reading.
  The intel rank and its multiplier stay shown.
- **A wave's strength says what intel did (Matt, Dec 30; 599).** Wherever a wave's strength at today's intel shows: "Wave 1 ≈
  136 (130 × 1.05 from intel)", each wave with its own base, just the number at rank 0; the brackets go on the line below
  where there is no room, never into a hover alone. Every other place that shows intel's effect gives the same one
  multiplier. Pinning wave 1's number was considered and dropped: the fleet's number would fall with no ship lost.
  *(default, 599)* The waves' fixed `swarm_scale` shows nowhere: it is inside each wave's base.
- **The battle overhaul (Matt, Dec 9; 319; [rules/arrival.md](../rules/arrival.md)).**
  **Clear progression:** timeline 1's wave 1 almost never won (625, above); the first wave-1 win in timeline 2 or 3; the mothership's fall as above; the expert (author+planner) progresses visibly slower than the
  generalist; within a timeline more ships or more Earth Tech raise the shown strength; the battle looks
  cool and is fun to watch. **Kept:** Dec 2's structure ([ui/battle.md](../ui/battle.md)),
  fleet strength the one number the game reads. **Free:** movement, targeting, abilities
  and budgets, wave composition, the visuals, the strength scale, wave strength, ship costs,
  the Ships projects' and Earth Tech ship rows' prices; the generalist
  improved before the battle is softened. *(defaults, 319)* The battle line (ships form up
  short of the enemy by a share of their reach, abreast; near it they close at their own
  speed); Shards circle what they attack; waves 2 and 3 cut for Lanchester's attrition (a won wave 2 left too little for
  wave 3; 559 raised wave 2 again).
- **The Space screen (Matt, Dec 4; 250):** in [ui-views.md](ui-views.md), *The Space screen*
  (moved in 338).
- **The Resonator (Matt, Dec 5; 256, parked P1).** The swarm's mothership is named the
  Resonator everywhere the game names it (its ship name, the quest, the scenes, the Space and
  battle screens); The First Kill scene names it, played once a career at the first scout
  destroyed in play in any timeline (Matt, Dec 5; 261). Code
  ids stay `mothership`.
