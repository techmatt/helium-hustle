# Rulings: ship colors, fleet strength and scale

Part of Matt's standing rulings ([index](../rulings-battle.md): what **locked** and **default** mean).
Split from [battle.md](battle.md) (375): what Earth's ships are, how a fleet's strength combines, what
Earth and the player build, and how many ships a battle fields. The rules as built:
[rules/arrival-fleets.md](../rules/arrival-fleets.md), [rules/arrival.md](../rules/arrival.md),
[rules/production.md](../rules/production.md).

- **Three colors, light and heavy (Matt, Dec 28; 542; replaces 238's counters, roles and
  signature pairs, 337's leans, 342's Ranger rule and 319's fitted worth).** Fleets are simple to
  understand and diversity is clearly good. Simpler is better: what the rules don't need goes.
  - **Ships.** A rough rock-paper-scissors: each colored ship is an Earth Tech track's (Industry,
    Aerospace, Society), light (row 3) or heavy (row 8, Matt, 550; was 9). Ships of a size are identical in price, build time, hull
    and strength, so no ship is best by itself; color and size are the only differences, with no
    special abilities. A color deals double damage to one swarm type and half to another. The Picket and
    AEGIS have no color and deal normal damage. Seven ships and AEGIS: the Ark is gone.
  - **The swarm** is always diverse: every wave, intel's extra units included, is about a third
    Drones, Lancers and heavies by strength. The mothership and the scouts are neutral. The heavy's
    name, look and size are a placeholder (the Monolith).
  - **Strength by color (Matt, Dec 29; 555; replaces 542's mix rule, "every 2% short costs 1%").** A
    fleet has a strength in each color and one combined, `((I^p + A^p + C^p)/3)^(1/p)`, `p` about 2/3: an
    even fleet reads what its ships sum to, two even colors about 82%, one about 58%. A colorless ship counts a
    bit under two thirds, spread over the three. No color special-cased; room kept to weigh the colors by
    a wave's shares. The shown strength, Armada's measure, the battle summary and the sim players' picks all
    read it; the battle never does. Don't over-tune the fit: the battle will keep changing.
  - **Earth** builds every type its tracks opened, equal amounts by ship points, always the one it
    has spent least on; a newly opened type joins level, with no catching up; no Picket once any
    colored type is open. **The player** fills the gap: from Armada on, any light of any color, whether
    or not Earth builds it; a heavy only once its track opened it; no Picket project.
  - **Prices:** equal credits within a size, each color its own good, equal in trade value. A light
    is 40,500 credits before the ship price multiplier (3.4 since 551, so 137,700), with goods worth what the old Tender's were; a
    heavy is three times that and 3.6 as strong (Matt's answer #19889, a start; kept by 545: one open from timeline 2's first day adds nothing to
    the arrival's fleet strength and takes nothing, so Focus on one track and on two come out about even). The Picket is noticeably worse value.
  - **The screen:** a mix strip, each ship card and each wave in the colors, always with a name or
    an emblem beside a color, never color alone.
  - *(defaults, 542)* Every attack reaches as far (600; AEGIS's
    three too, from 280, 560 and 140) and a ship's one weapon is a beam, so a
    color's bonus isn't lost to overkill or range. With every color level the strip names none as short.
    *(defaults, 555)* A color shows at the scale where each color of an even fleet reads the whole fleet's
    strength; `neutral_strength` 0.62, what Pickets were worth in play.
- **Scale (Matt, 2026-12-04; 239; design doc, Storyline tab;
  [rules/arrival.md](../rules/arrival.md)).** Swarms can be big, while Earth's ships are
  fewer, with more power per unit; the goal is a battle that looks beautiful and feels epic.
  **Placeholder budget:** Earth fields at most about 40 ships in any battle, a swarm wave at
  most about 150 units: a budget for counts, not a target. The budget binds played arrivals
  and the winning mixes, not offline calibration grids (message 7750). **Fewer, stronger
  ships (Matt, Dec 11; 337):** about 10-20 Earth ships when the mothership first falls (the
  strongest player's median), most types drawn as flocks so the screen stays full;
  Earth's yards build 70% or more of them. **At the first fall (Matt, Dec 28; 550):** about 20 Earth ships and 5 of the player's.
