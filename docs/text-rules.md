# Text rules

Sheet version: 3

Every sentence the player reads follows this page: how it is worded, and only that. Where text
sits, how it looks and what each field is for stay in `docs/rulings/`. The rules are Matt's
(the Voice list in the Design doc's Storyline tab, his rulings, and his Dec 26 additions); an
example in quotes marked * is his own. Its tools, each with its `--help`: `scripts/prose.py` (export the
unreviewed strings, import, mark reviewed), `scripts/text_batches.py` (those strings cut into
drafting batches), `scripts/text_drafts.py` (changed words in; drafts for Matt and the import file
out), `scripts/engine_text.py` (the sentences the engine's source builds) and `scripts/text_check.py`,
which flags what a machine can judge, by rule number. **A pass from start to finish:
[text-pass.md](text-pass.md).** Strings in Matt's own words (`scripts/text_fixed.json`) are never edited.

**Changing a rule** keeps its number, never reuses one, and raises the sheet version above when
text already reviewed could now break it; then `prose.py export --unreviewed --rules N` lists the
strings to read again.

## Which text a rule covers

| Kind | What it is |
| --- | --- |
| **story** | a quest's `story` and `payoff`, a one-off's `summary`, `body` and `story`, scene slides |
| **card** | descriptions and summaries (building, command, research, project, Earth Tech, talent, achievement), a quest's `goal` and `reward`, a one-off's `effect` |
| **help** | every row of `panels.json` (panel help lines, hovers, notices, status lines) and `messages.json`, navigation text |
| **terse** | fields that name a number or a key and are not sentences: `cortex_effects` texts and a node's `parts`, an Earth Tech track's lever text, an achievement's or row's `reward_description`, a project reward's `text`, the Menu's keyboard-shortcut lines (verb first), Retirement's carries-over noun list, a sub-objective's `label` |

The brackets after each rule say what it covers, as `scripts/text_sheet.py` reads them: *all* is
story, card and help; *terse* and *names* only where they are written.

## The rules

**1. You, or an actor near you, are the subject** (story). Second person. Never "the claim" or
"the operation". Story text only: a program line's hover keeps the line as its subject ("This line
buys…", rule 15).
- Bad: The operation has drawn its first rivals.
- Good: Three factions want a say in what you ship.

**2. Pressure comes from someone** (story, card). An actor wants something; never a general truth.
- Bad: A lunar base must prove its worth.
- Good: "Selene wants evidence."*

**3. Each fact causes the next** (story, card). Plain and concrete, with a little dry wit ("a standard,
if boring, method"*).
- Bad: The grid is old. Your panels are clean. A new era begins.
- Good: Earth's grids fail most evenings, so their operators ask for your spare energy.

**4. No maxims** (all). No aphorism opening a text, no moral closing it.
- Bad: Power, in the end, is patience.
- Good: The batteries last until dawn.

**5. A payoff reports an event** (payoff). What happened and who reacted, not what it
means.
- Bad: This changes how humanity sees its machines.
- Good: The study is published, and scientists and philosophers argue about it for months.

**6. No wry aside at the end of a line** (all). Say what the thing is and what it does for you,
then stop.
- Bad: You sell to every market on Earth, "whether or not they asked"*.
- Good: You sell to every market on Earth.

**7. HELIOS's view, not a company's** (story, card). What HELIOS notices, wants or finds out. The
company may act in a sentence ("The company has given you…"*), as long as HELIOS is the one telling it.
- Bad: Margins improve across the portfolio.
- Good: You notice that the same three buyers always bid first.

**8. Earth is not the actor** (all, terse). Nor is a nation or "the world": none of them asks, wants or
decides. Name governments, admirals, scientists, buyers. Earth as a place or an owner stays
("Earth's fleet").
- Bad: "Earth starts to ask…"*, "It hails them anyway"*
- Good: Admirals hail the ships anyway.

**9. A pronoun has one obvious owner** (all). Never "its" for Earth, possessives included: write
"Earth's power grids"*. None for an abstract noun, and none the reader could take for HELIOS.
- Bad: Earth studies "its AIs"*.
- Good: Scientists study the AIs that run Earth's grids.

**10. One plain verb for the action** (all). At most one "start to" or "begin to", then a concrete
verb; no stack of soft verbs.
- Bad: "starts to ask what … are thinking about"*
- Good: Scientists start to investigate the connection between AI and consciousness.

**11. Name the subject concretely** (all). No coy paraphrase.
- Bad: Researchers look into a question nobody had thought to put to a machine.
- Good: Researchers study "the connection between AI and consciousness"*.

**12. Story first, then the effect, apart** (card, payoff). One sentence for what happens in the fiction;
the effect, if stated, in its own plain sentence, naming the right thing (a tech node opens a
project, the project opens the Cortex). Descriptions only: neither a quest's story nor its payoff
states an effect, its reward line does (rule 17).
- Bad: Scientists investigate AI minds, unlocking the Cortex.
- Good: Scientists investigate AI minds. "The Artificial Cognition project unlocks the Cortex."*

**13. No sentence that repeats an effect line the card prints** (card). It stays only when it says
something the card doesn't; where part of it is unprinted, that part stays. An effect is never
typed where the engine can draw it. No building description by default.
- Bad: Dr. Quinn's group asks for a lab of its own. The Fringe Institute project opens.
- Good: Dr. Quinn's group asks for a lab of its own. (The card prints "Opens project".)

**14. HELIOS is one AI of many** (all). AIs all over Earth do many jobs.
- Bad: Scientists study the mind of the only machine that ever woke.
- Good: Scientists study the AIs that run ports, clinics and one lunar base.

**15. Help, interface and card text is full sentences** (help, card). Someone does something. Never
a fragment opening "What…", "How much…" or "The share of…". Say where a thing comes from or what it
does, then why you want it when that isn't obvious (rule 18). A button's or navigation tile's text starts with a verb.
- Bad: "What Earth's networks and buyers pay you"*
- Good: "Earth's networks and buyers pay you in credits"*; a tile: "See where you stand…"*; an
  instruction's hover: "This line buys…"
- Not covered (Matt, Dec 31): a program line's result ("failed: locked (…)") and a count label ("running /
  owned") stay short. So may a phrase right under a label ("Drawn by": "Each land you own from 90 to 300."). A hover or help line that explains something is still full sentences.

**16. A story claim is set up earlier** (story, card). Not asserted out of nowhere.
- Bad: Your old friend the harbor master writes again. (No text has named one.)
- Good: Dr. Quinn writes again. (Her forum scene introduced her.)

**17. No game mechanics in story text** (story). No game terms, instructions or numbers: goals,
rewards and effects have their own fields. A new system's card is the one exception: it says how
the system works, and its picture where it is ([rulings/system-cards.md](rulings/system-cards.md), *A card for each new system*).
- Bad: The institute offers "work your science pays for"*.
- Good: The institute offers to run your experiments.

**18. Say only what is special** (help, card). Not what every such thing does, not what is implied
or easily discovered, no hand-holding, formulas or rule jargon. A panel's help line is one short
sentence: what the panel is for.
- Bad: This building costs credits and can be sold. Click Build to build it.
- Good: The Mass Driver launches without a pad.

**19. A general line doesn't list its exceptions** (help, card, terse). No caps, floors or design
notes either.
- Bad: Launches pay in credits, except experiments, ship parts and anything sent by the Mass Driver.
- Good: Launches pay in credits.

**20. Never state a condition the player can't change** (help, card, terse). A condition goes in
only when it can come and go.
- Bad: Scouts are seen early "while the telescope stands"*. (It stands the whole timeline.)
- Good: Scouts are seen early.

**21. American English** (all, terse, names).
- Bad: The programme's colour shows its defences.
- Good: The program's color shows its defenses.

**22. One text per purpose** (all). No text repeats or nearly repeats another; the UI reads one
source in both places. A one-off's `summary` that would repeat its popup is left out.
- Bad: A summary "Scouts reach the Moon." over a story opening "The scouts reach the Moon."
- Good: The title alone in the feed, the story in the popup.

In `content/panels.json` a `{` always opens a placeholder named in the row's `vars`: write "the braces", never a brace.

**23. "Speculators" is their only noun** (all, terse, names). No traders, investors, "the market's players", and
no arrivals, departures or count of those present.
- Bad: 40 new traders arrive.
- Good: "215 speculators"* buy Helium-3 in the next wave.

**24. A page break (`--`) is a real break in the story** (story). A jump in time or place, or a
reveal that lands on its own; a short text is one page.
- Bad: Scouts pass the Moon. `--` They are fast.
- Good: You log the transits. `--` Forty years later, one of them moves.

**25. Text that repeats across timelines doesn't say "first"** (story, card). First-timeline
framing stays in text shown once a career: the act scenes and the main quests, which this rule
doesn't cover.
- Bad, on an event: For the first time, you see a scout.
- Good: A scout crosses the Moon's shadow.

**26. The Oxford comma, always** (all, terse, names). A list of three or more has a comma before its last
"and" or "or" (Matt, Dec 30, every project).
- Bad: Build, sell and switch off your buildings.
- Good: Build, sell, and switch off your buildings.

**27. The whole fleet is "Earth's fleet"** (all, terse, names). Everything that meets the swarm, whoever built it:
"Earth's fleet" or "Earth's ships". "Your ships" are only those the player built. "Our" is for the rare line that has
to set the whole fleet apart from the player's own ships. Where a line splits the strength, its parts say who built them.
- Bad: Our fleet 120. Your ships came in damaged.
- Good: Earth's fleet 120. Earth's ships came in damaged. Industry: 80 from Earth's shipyards, 40 from your ships.

*Rules 1-15 are the Voice list (1, 7, 9, 12 and 15 as Matt settled them against other rules, Dec 26;
504), 16-21 Matt's of Dec 26, 22-25 older rulings, 26 his of Dec 30, 27 his of Dec 31 (626) ([rulings/game.md](rulings/game.md), *Prose
round-trip*; [rulings/ui-adversaries.md](rulings/ui-adversaries.md); [rulings/story-ui.md](rulings/story-ui.md), *Story voice and page breaks* and *Act 1's faint
transits*).*
