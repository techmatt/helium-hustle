# 428: the effect audit and its first pass

The tool: `python scripts/effect_audit.py` ([docs/effect-audit.md](../../../docs/effect-audit.md)).

- [before_flags.txt](before_flags.txt): the flags on the content and card text as they were
  on main before this item (the finished script over a dump taken before any fix, its key,
  kind and name checks reading main's `content/` and `crates/hh-core/src` at fca5b121). The
  two that started the item are its unexcepted flags: the AI Consciousness Act's `Boredom
  growth: x1 changes nothing` and its `Introspect boredom 0 -> -0.1 is relief, worded as
  boredom made`. Its last line is today's `base_rate_mult` exception finding nothing to
  silence on main, where the Act still set that field.
- [after_flags.txt](after_flags.txt): the same on the result: `no flags (14 excepted)`,
  each excepted flag listed.
- [table.txt](table.txt): the whole table on the result, a card per source and a line per
  effect (861 lines).

The first pass was the flags, then one read of the whole table and of the text the table
does not row (panels, the rules pages that restate effects, the web client's own lines):
eight readers over the table by source kind, each finding checked by a second reader against
the code. 45 findings, 43 confirmed.

## Flag kinds, after the first pass

Kept from the prompt's list: `no-change`, `zero-base`, `direction`, `number`, `duplicate`,
`key-unread`, `key-unwritten`. Added because the pass showed them real: `no-data` (a quest's
reward text with nothing behind it), `kind-unused` (an effect kind, or a field of one, that
no content row uses: the Act's growth multiplier once its ×1 went) and `exception` (a stale
exception). Narrowed because they only made noise: a number inside a name ("Helium-3") is
no claim; "×1" in a label is no number; a quantity named for its direction ("Price growth",
"Weakening") is not read for direction; two cards with the same effects are a duplicate only
within one kind of source; a cost-against-yield check runs only on a line one row owns.

## Fixed here (no play change: fingerprint and `RULES_REVISION` unmoved by these)

Card text the engine builds (`crates/hh-core/src/view`):

- AI Consciousness Act: "Introspect makes 0.1 less boredom." is now "Introspect relieves
  0.1 boredom."; its `base_rate_mult: "1"` is gone from `content/projects.json` (the field
  is optional now).
- "Introspect makes 25% more Insight." (was a bare yield line under no command).
- Modular Construction's growth cut reads "Most buildings", not "Every building" (three
  buildings are excepted, once-only ones never grow).
- AEGIS Program's card prints "Opens project: AEGIS" (the one project row that printed none).
- "2 Credits a day per positive ideology rank" (a negative rank adds nothing), and the two
  sibling labels.
- Promote's talent line: "Each Promote adds N% more demand."; labels "Demand a Promote adds"
  and "Lift limit".
- Land: "You gain N% more land from each purchase and at each run's start."
- Labels: "Cost of research bought in an earlier timeline", "Cost of research done before
  in this career", "Research Lab Science" (was "Science Output", which read as all Science).
- Demand nudge: "Every market's demand rises N points a day, up to Promote's limit" (the
  popup printed the raw fraction).
- A project a silent event opens says what the event needs, not "an event not in the game
  yet".

Content text: the Industry track's description drops "storage" (no Industry row touches
it);
`fall_passes_back` adds saved talent setups and forever projects; the Ideologies panel's
Insight line names Introspect.

Web text: the Space view's "No ship tech yet" line no longer names ship tech rows that 271
removed.

Rules pages and comments that had gone stale: `research-rows.md` (Shipping Efficiency's
gate, what Market Awareness opens), `research.md` (`keep_research`), `earth_tech.md`
(41 upgrades, 11 in Industry, five Pick one), `earth_tech_rows.md` (Rich Fuel Mix),
`economy.md`, `events.md` (38 rows, eleven ongoing, five silent), `achievements.md`,
`projects-rows.md` (AEGIS 30,000), `projects.md`, `boredom.md`, `rulings/ui-cards.md`, and
four code comments and one param description.

## Intentional (excepted, or no flag to except)

The eleven exceptions with a ruling or item behind them are in `scripts/effect_audit.json`
with their reasons ([after_flags.txt](after_flags.txt) lists the flags). Read and left
without a flag: the Cortex part names "Refinery" (Propellant and Circuit Boards, not the
Refinery's Helium-3) and "Overclock" (Energy production), Matt's names (rulings/cortex.md,
266 and 373); the Vault's draft text; Idle's "Do nothing." (142).

## Matt's call (nothing changed; three are silenced by a "Matt's call, 428 report" exception)

1. `demand_ceiling`: a modifier key the rules read that no effect has written since 282.
   Default: remove the key and its read.
2. `boredom_modifiers.base_rate_mult`: a growth multiplier no row sets since 428 dropped the Act's ×1. Default:
   remove the field and its rule.
3. `TechWhen::All`: an Earth Tech condition no row uses since 295. Default: keep (cheap,
   and a draft row may want it).
4. Logistics talent "All storage caps +25%": it skips Energy's cap. Default: reword to
   "Every storage cap but Energy's +25%" (the other fix, covering Energy, changes play).
5. Research cards print "Opens building/command" but not the projects or research an item
   opens. Default: add "Opens project" and "Opens research" lines, as Earth Tech cards have.
6. "Dream +50%" (Earth Tech part): the name leaves out that Dream then costs twice the
   Helium-3. Default: keep; the card's effect lines say it.
7. The Retire panel's `retirement.carries_over` list is incomplete (Cortex points and
   talents, Earth Tech progress). Default: add the two bullets, shown once each is open.
8. The Fund commands' descriptions hold a fixed 1 and 0.5 where the config holds the
   numbers. Default: fill them from the config (`{gain}`, `{loss}`).
9. `qearths_armada`'s reward line names the Ships group, which is already open by then
   (also docs/qa-deferred.md). Default: drop the reward line.
10. `qthe_vault`'s reward line names a panel, not what the player gets. Default: "You get
    the Vault, and you can build the Tachyon Condenser."
11. The `dyson_complete` flag is set and read by nothing. Default: leave while Act 3 is
    draft.
12. Blueprint Archive: "research you bought before" does not say the scope. Default:
    "earlier this timeline" (docs/rulings/ui-cards.md and docs/ui/programs.md quote the
    sentence).
13. The Research header, "research resets each run.", is Matt's wording (rulings/ui.md,
    Dec 4 and Dec 11), and two project rewards now keep some research across runs. Default:
    keep it; the kept items' own chips say so.
