# Chorus Tech view

The Chorus Tech takeover (664, a draft; `web/src/ui/ChorusView.tsx`), opened by the engine's `chorus` nav tile beside Earth
Tech's. It draws `view.chorus` (`crates/hh-core/src/view/chorus.rs`; the rules:
[../rules/chorus.md](../rules/chorus.md)), which is null until it opens, and sends one action, `chorus_pick`. Every price,
state and sentence is the engine's; the words are `chorus.*` in `content/panels.json`.

- **The top.** Cores free and cores spent, and what each timeline starts with. Beside them, each source of more cores, all once
  a timeline (665): its name (a project's or research's hover: its own card), its price now, or "Done for this timeline", or what it waits for ("Not open yet: …"), and how it is
  got. An Earth Tech row has Act 3's mark before its name and, in the price's place, the points its track still needs.
- **The picks,** a compact card each: its name and cores, what it does with the numbers as they would be now, and its
  state: a Take button, "Needs 1 core more" beside a button that is off, or "Taken" (a leap: on which track), its border
  in the accent color.
- **Taking one** asks in the card: what it costs and that it can't be undone this timeline. Leap Ahead lists the open
  tracks there, each with the rows it would reach by name (a row still "??" on the Earth Tech page by its number), and can't
  be confirmed until one is chosen. One card asks at a time; a new timeline drops the question.
- **The nav tile's green dot:** a free core some pick could take.
- **Icons** are simple SVGs, no painted art: the tile's (`assets/nav/chorus.svg`), Core Reconstruction's
  (`assets/projects/`) and Resonance Theory's glyph.

Elsewhere: Earth's own research lists Open Channel; a "Pick one" row with both sides held
([earth-tech.md](earth-tech.md)); ATLAS's card says what silenced him; the Cortex's points hover names Clear Mind; What
carries over (Retirement) lists the cores and picks; Recent Activity says each pick taken.
