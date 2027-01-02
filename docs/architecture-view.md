# The view

Split from [architecture.md](architecture.md) (how the engine is put together), its *The
view*: what the engine hands a client, and what one costs.

`Rules::view` (`view.rs` `build`, each panel's part in a `view/` file) gives everything a
client shows and can do: resources (amount, cap, the next day's rate (before the cap's cut,
unmet demand counted), the stock's actual change, whether
the cap cuts or demand goes short that day, visible), the
loadout library, buildings (price, what's short, buyable, unlocked,
visible, stall, description, the axis whose boredom tool it is, content rates per copy, the action that buys
one), land (price, per purchase, buyable), commands, programs (with each line's outcome
today and each condition's live value; the readings a condition may use), pads (fuel, whether the shared Propellant covers it, cargo per load, payout, can launch,
ready: full and can launch) and the goods a pad may be set to now (`pad_goods`), the run's totals, markets (demand
and the parts that make it once Market Awareness is researched, its last days with it, else a tier; what one unit pays and the
factors that make it, `PayView`), research, ideology (with the scores of
this rank and the next), projects, the active quest (with countable progress and its story), quest and
event texts (a chain quest's with its story and payoff
for the UI's story modals), achievements, the speculators once a wave has landed in the career (countdown, each market's crowd, what leaves, the forecast), ATLAS and CIPHER once met, whether `if` is open, live overclocks and modifiers, boredom (cap, rate,
phase, and its forecast: [rules/boredom.md](rules/boredom.md), *The forecast*), the nav tiles (`content/nav.json`), the career's bests, the timeline's best run and
totals (`timeline_runs`), the next run's bonuses if
the run retired now (`career::next_run_preview`: the run closed on a copy, without the new run's setup;
what the next run starts with, by source, and the years before it are asked apart, `view::next_start`, only while the
Retirement panel shows them: it plays the whole retirement on a copy), the last finished run's summary, the
run's activity feed, each resource's flow breakdown, display names by id and the cheat
mark. Clients
compute no rule. Sim players read `Rules::agent_view`: the same builder with a skip flag,
leaving out the `view::Shown` fields no sim player reads (the next-run preview, breakdown,
story and event texts, nav, activity, names, the swarm, the saga's copies of timelines and
records, project texts and others); a left-out field panics when read
and fails to serialize, and play on it is the full view's (`hh-sim`'s
`the_full_view_plays_the_ladders_pinned_games`, slow lane, one seed). The change per day comes from playing one
day on a copy. The view is never read by the rules and isn't in the state, fingerprint or
replay.

An act scene's objective travels `content/scenes.json` -> `Content::scenes_view`
(`crates/hh-core/src/content/scenes.rs`, out through `hh-wasm`'s `scenes()`) ->
`web/src/story.ts` `scenePages` -> the story modal (`web/src/ui/StoryModal.tsx`).

`python scripts/unused_web.py` lists the view fields `web/src/engine.ts` carries that no page code
reads (and unused CSS classes): run it after dropping a panel or a field's last reader.

## Its cost

Sim players build a view at every look (about half a ladder's CPU), so it
borrows content text (`&'static` ids, names, descriptions, content rates; `names` built
once) instead of copying it, and answers "can it apply" with blocker functions
(`economy::buy_blocker`, `land_blocker`, `research::blocker`), never the tests' `Rules::is_legal`'s
state copy; the state's config is shared (`Arc`), so a state copy doesn't copy it. What's
left is 130-270 µs natively on mimalloc (it grows with the run; about twice that on the
Windows allocator, four to five times it in wasm): the day on a copy ~25-70 µs, the
largest part, and the next run's numbers from `career::next_run_preview` (a retirement
without the new run's setup) ~5-10 µs, both exact by construction (the gap's ideology
decay stops once a day changes nothing, 094).
`cargo run --release -p hh-sim --example view_bench` prints a view's cost split into those
parts and a digest of every view's JSON over the golden game: a refactor that only reshapes
the view keeps the digest. Where a page wake's time goes:
`--example wake_bench` (~10 s by its header) and [094's write-up](../experiments/results/094_profiling_pass/README.md).
