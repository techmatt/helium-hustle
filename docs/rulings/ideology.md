# Rulings: ideology

Part of Matt's standing rulings ([index](../rulings-growth.md): what **locked** and **default** mean).
Split from [boredom.md](boredom.md) (567), which holds each axis's boredom tool. The rules as built:
[rules/ideology.md](../rules/ideology.md). Each axis's outputs, boredom tool, passive and milestones as
built, generated from content: [tables/ideology.md](../tables/ideology.md). The gap's fade and the
least score carried: [retirement.md](retirement.md), *A softer fade*.

- **What a rank does (Matt, Dec 26; 515).** Each axis moves two outputs, its boredom tool
  and one passive of its own, linear in the rank, nothing compounding; similar in size across the
  three, and each its own line with its number on the page. Numbers:
  [tables/ideology.md](../tables/ideology.md).
  - *Outputs, not energy:* energy varying with rank would make the game hard to calibrate. What is
    made, never what is bought (499's scope); Energy, Credits, Regolith and Ice belong to no axis.
  - *Theorize's Science, not its relief* (Matt, Dec 27; 522): the tool
    line scales it, with the output line on top; the relief is flat. Dream is the main direct cut; the
    Rationalist fights boredom by making science for the Theorems.
  - *Each tool its own gain a rank* (Matt, Dec 31; 652; one number served all three): Dream gains 5%, the
    Recreation Dome and Theorize 10%. Why: Dream's rank multiplies what the Gardens add, and together they let one
    Dream a day last a 14-year run ([boredom.md](boredom.md), *Dream*).
  - *Losses at half rate*, a tool's at half its own gain: funding one axis lowers two, and rank 10 puts the others near −8. A tool
    never works under a fifth of its base.
  - *Land for Humanist:* everything needs it, and it works only while the rank holds (read at each
    purchase, at most −80%; land owned never changes). Rationalist adds to Earth's own research, the
    gap included at the fading rank; Nationalist keeps the alert level (489).
  - No rank moves a building's or research's price. *Defaults (515):* the Cortex's daily Insight a rank
    stays flat (455); through the gap Focus stays as the run ended.
  - *The rank-10 passives follow the fading rank through the gap* (Matt, Dec 27; 521), day by day: a
    rank-10 passive holds only while the rank does. The gap fades scores by the days that pass, fewer
    near the arrival.
- **Rank thresholds (Matt, 2026-12-04; 245; 30% lower, a placeholder in his 25-40%).** Rank 5
  should be somewhat easier, since unskilled players would find higher thresholds too hard
  now that only Fund moves ideology: `rank_base_score` 38.5, so ranks 1 to 5 start at 39 / 96 / 180 /
  310 / 510. Thresholds round to two significant figures after the geometric formula (Matt, 131).
  Rank-5 quests (Friends in High Places, 2.b) keep their wording.
- **Only Fund moves ideology (Matt, 2026-12-04; 242).** Using an
  axis's boredom tool (a Dome purchase, a Dream or Theorize run) doesn't nudge its score;
  only Fund commands move ideology (another axis's Fund still takes from it). A nudge back
  would be a talent.
- **No score below 0 outlives a retirement (Matt, Dec 27; 532).** A retirement sets any axis below 0
  to 0; those above fade. Why: Friends Everywhere and the slower-decay talent would keep negative
  scores too, so earning them would partly hurt. Fund within a run is unchanged.
- **Milestones (Matt, Dec 7; 283).** Milestones at 5 / 10 / 15 / 20 per axis, each giving exactly one
  thing, beside the per-rank effects. Rank 10 is an Act 2 goal, 15 possible but not required, 20+
  end-game. As built: [tables/ideology.md](../tables/ideology.md).
  - *Rank 5:* a timeline project (opens at best rank 5 this timeline, funds at floor(5/2) = 2; Matt,
    288: the three open together from Act 2's first run, none in Act 1): the three below.
  - *Rank 10:* a strong passive while the current rank is at least 10.
  - *Rank 15* opens a project for the Humanist and the Rationalist once Chorus Tech is open (Matt, Jan 1; 666: [chorus.md](chorus.md)).
  - *Ranks 15 and 20* have nothing in Act 2 (Matt, 2026-12-08): their slots read "Requires Act 3" and
    "Requires Act 4" (Matt, Dec 30; 609), reached or not (display only; the ranks stay reachable).
  - *Nationalist's per-rank alert level* is kept low enough that it matters to the fleet without
    deciding it alone.
- **The rank-5 projects.**
  - *Nationalist, the Power Export Treaty* (283; its price Matt's, Dec 24; 486): energy past the cap at
    the day's end sells at a modest rate, 0.25 credits, no boredom, well below Sell Cloud Compute's per
    energy.
  - *Humanist, the AI Consciousness Act* (Matt, Dec 7; 283): once completed, Introspect gives more
    Insight, relieves a little boredom, and each Introspect also costs a few circuits (introspection
    wears hardware). *Default (283):* Insight ×1.25 and −0.1 boredom an Introspect; its circuit
    cost is Matt's (Dec 8; 295): 0.2 an Introspect.
  - *Rationalist, the Universal Research Archive* (Matt, Dec 24; 486): research bought in an earlier run
    of the timeline costs 50% less, any category, and it makes 2 science a day. Runs buy their research
    again, and research known only from past timelines gets nothing. The discount shows where research
    prices do.
- **Milestones on screen.** The Ideologies card shows each axis's milestones, 5 and 10 "??" until reached;
  once reached a milestone stays revealed in every later timeline (its own career-wide record; 283). That holds from Act 2 on:
  Act 1 sets no records (288), so its end clears this one too, since a best rank on the page that opens nothing would mislead
  (Matt, Dec 31; 635, message #22834).
  - *The milestone track (Matt, Dec 13; 349):* a track in Earth
    Tech's row look, under the score bar (kept: it shows within-rank and negative progress):
    circles at 5 / 10 / 15 / 20 on a row from 0 that fills by rank (empty at 0 or below, every
    circle still shown), a short label under each and the full text on hover (cheats marker
    included); a project's circle fills once reached (this timeline's best), the passive's
    only while it holds, "Requires Act …" ones dimmed as Earth Tech's not-open row.
  - *Hover (Matt, Dec 20; 423):* a rank-5 project milestone's hover is that project's
    full Projects card (cost, effects, description; read-only, its text the card's note);
    rank-10 passives and the empty slots keep their short text.
  - *Funding lock (Matt, Dec 21; 437):*
    a faction project opened this timeline says both ranks wherever it shows (the milestone
    hover's top line, its Projects card, a program's `fund` row), with the player's own while
    under the funding rank ("Opened at rank 5 this timeline. Funding it needs Humanist rank 2;
    yours is 0."), and its filled circle carries a small lock until it is fundable; one not
    yet opened says the funding rank too. *Default:* the lock also shows on a circle filled
    in Act 1, where no faction project opens.
