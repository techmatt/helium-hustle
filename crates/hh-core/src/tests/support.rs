//! Helpers the topical play tests share: owning buildings, setting a program and reading where
//! it stands, a program's lines, a buy, a cheat, a retirement and a project paid all but its
//! last step. The setup helpers
//! (`baseline`, `rules`, `revealed`, `logic_open`, ...) live in `tests/mod.rs`.
//!
//! Counting days: a program runs one line a day, once per processor on it, and an `if`, `while` or
//! `until done` takes a day of its own, false ones too (docs/rules/programs.md, *Instructions*, names the
//! free lines).
//!
//! What a new game holds shut, and what opens it in a test ([`play_ready`] opens all of it): the
//! Excavator by `g.career.completed_quests` `qpower_boot_sequence`; the Smelter, Launch Pad and more by
//! `g.run.research` `basic_blueprints` (the Refinery by it and `qfirst_shipment`); the first research rows by `g.run.events`
//! `research_lab_built`; a pad's good other than titanium by `g.career.completed_quests`
//! `qsmelting` and `qfirst_shipment`; a cost over its cap by a few `storage_depot`.

use crate::action::Cheat;
use crate::content::{content, Scope};
use crate::modules::{economy, projects};
use crate::state::{Amount, Condition, Entry, Holding, LineOutcome, Loadout, Op, Swarm, Tab, VarValue, Verb};
use crate::{Action, Fx, GameState, Rules};

/// A read's seeds: `SEEDS` (`1,2` or `1-200`), or `default`.
pub(crate) fn seeds(default: std::ops::RangeInclusive<u64>) -> Vec<u64> {
    let Ok(given) = std::env::var("SEEDS") else { return default.collect() };
    match given.split_once('-') {
        Some((a, b)) => (a.trim().parse().unwrap()..=b.trim().parse().unwrap()).collect(),
        None => given.split(',').map(|x| x.trim().parse().unwrap()).collect(),
    }
}

/// Quest `id` is completed.
pub(crate) fn done(g: &GameState, id: &str) -> bool {
    g.career.completed_quests.contains(id)
}

/// Why line `line` (from 0) of program 0 last went as it did.
pub(crate) fn why(g: &GameState, line: usize) -> Option<String> {
    g.run.programs[0].results.get(line).and_then(|x| x.why.as_ref().map(|w| w.plain()))
}

/// The timeline's calendar day.
pub(crate) fn date(g: &GameState) -> u64 {
    g.saga.timeline.as_ref().unwrap().day
}

/// The baseline with four Data Centers at every run's start: four processors that a fall and
/// a won timeline keep (they wipe the talents).
pub(crate) fn four_data_centers() -> Rules {
    let cfg = super::baseline_with(&[(
        "economy",
        "starting_buildings",
        serde_json::json!({"solar_panel": 1, "data_center": 4}),
    )]);
    Rules::new(&cfg).unwrap()
}

/// `n` copies of `b`, owned and running, none free (a new game's starting copies are free:
/// `verbs.rs`'s `own_free`). For a day with no energy, own 0 `solar_panel` too: a new game's makes
/// some before the programs run. That day leaves the Data Centers' and Launch Pads' upkeep unpaid,
/// so they sit out the next; calling this again for each marks it paid.
pub(crate) fn own(g: &mut GameState, b: &str, n: u32) {
    g.run.buildings.insert(b.into(), Holding { owned: n, active: n, bonus: 0, free: 0, unpaid: 0 });
    economy::refresh(g);
}

/// Owns each research kept for good in `ids`, free (`Cheat::KeptResearch`).
pub(crate) fn own_kept(r: &Rules, g: &mut GameState, ids: &[&str]) {
    for id in ids {
        cheat(r, g, Cheat::KeptResearch { research: id.to_string() });
    }
}

/// The three researches that open the program language, in the order they build on each other.
pub(crate) const LANGUAGE: &[&str] = &["programming", "conditional_logic", "metaprogramming"];

/// Opens what a new game holds shut that a test of `build`, `set pads` or `research` lines
/// needs: Basic Blueprints' buildings, the first research rows, a pad's other goods (past First
/// Shipment), and four Storage Depots, so a common price fits its cap.
pub(crate) fn play_ready(g: &mut GameState) {
    g.run.events.insert("research_lab_built".into(), g.run.day);
    g.run.research.insert("basic_blueprints".into());
    for q in ["qsmelting", "qfirst_shipment"] {
        g.career.completed_quests.insert(q.into());
    }
    own(g, "storage_depot", 4);
}

/// Puts `n` processors on program `program`, which must take them.
pub(crate) fn assign(r: &Rules, g: &mut GameState, program: u32, n: u32) {
    r.apply(g, &Action::SetProcessors { program, processors: n }).unwrap();
}

/// Each program's processors.
pub(crate) fn processors_laid(g: &GameState) -> Vec<u32> {
    g.run.programs.iter().map(|p| p.processors).collect()
}

/// What each pad holds.
pub(crate) fn cargo(g: &GameState) -> Vec<Fx> {
    g.run.pads.iter().map(|p| p.cargo).collect()
}

/// The running timeline's swarm.
pub(crate) fn swarm(g: &GameState) -> &Swarm {
    &g.saga.timeline.as_ref().unwrap().swarm
}

/// One day of `text` in program 0, by one processor: its first line's outcome.
pub(crate) fn day_of(r: &Rules, g: &mut GameState, text: &str) -> LineOutcome {
    write(r, g, text);
    assign(r, g, 0, 1);
    r.advance(g, 1);
    super::outcomes(g)[0].expect("ran")
}

/// A day of `text` in program 0 with `n` processors: its first line's outcome, why, and the tab's light.
pub(crate) fn line_day(
    r: &Rules,
    g: &mut GameState,
    text: &str,
    n: u32,
) -> (Option<LineOutcome>, Option<String>, crate::view::Light) {
    write(r, g, text);
    assign(r, g, 0, n);
    r.advance(g, 1);
    let light = r.view(g).programs[0].status.as_ref().unwrap().light;
    (super::outcomes(g)[0], why(g, 0), light)
}

/// Whether `until done:` over `text`, one line, ends within eight days.
pub(crate) fn block_ends(r: &Rules, g: &GameState, text: &str) -> bool {
    let mut g = g.clone();
    write(r, &mut g, &format!("until done:\n  {text}\nidle"));
    assign(r, &mut g, 0, 1);
    (0..8).any(|_| {
        r.advance(&mut g, 1);
        super::outcomes(&g)[2].is_some()
    })
}

/// Every text in `v`, a view as JSON, after the path it stands at. Left out: `names` (the page's lookup of
/// every content id, met or not) and `category` (the Buildings panel's groups, one of them "Core").
pub(crate) fn strings(v: serde_json::Value) -> Vec<String> {
    use serde_json::Value;
    let mut out = Vec::new();
    let mut walk = vec![("view".to_string(), v)];
    while let Some((at, x)) = walk.pop() {
        match x {
            Value::String(s) => out.push(format!("{at}: {s}")),
            Value::Array(xs) => walk.extend(xs.into_iter().map(|x| (at.clone(), x))),
            Value::Object(m) => walk.extend(
                m.into_iter().filter(|(k, _)| k != "names" && k != "category").map(|(k, x)| (format!("{at}.{k}"), x)),
            ),
            _ => {}
        }
    }
    out
}

/// `a` and `b` read the same, but for the `Shown` fields `a` leaves out (`Skipped`) and `b` builds. A failure
/// names the first field that differs, by the lines it stands under.
pub(crate) fn same_but_skipped(a: &impl std::fmt::Debug, b: &impl std::fmt::Debug) {
    let (a, b) = (format!("{a:#?}"), format!("{b:#?}"));
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let indent = |l: &str| l.len() - l.trim_start().len();
    // The line after the value opened at `i`, which closes at its own indent.
    let past = |x: &[&str], i: usize| (i + 1..x.len()).find(|&k| indent(x[k]) == indent(x[i])).unwrap() + 1;
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].strip_suffix("Skipped(").is_some_and(|field| b[j].strip_suffix("Built(") == Some(field)) {
            (i, j) = (past(&a, i), past(&b, j));
            continue;
        }
        if a[i] != b[j] {
            let (mut path, mut at) = (Vec::new(), indent(a[i]));
            for l in a[..i].iter().rev().filter(|l| !l.trim().is_empty()) {
                if indent(l) < at {
                    at = indent(l);
                    path.push(l.trim());
                }
            }
            path.reverse();
            panic!("{}\n  left:  {}\n  right: {}", path.join(" > "), a[i].trim(), b[j].trim());
        }
        (i, j) = (i + 1, j + 1);
    }
    assert_eq!((i, j), (a.len(), b.len()), "one goes on past the other");
}

/// Runs command `id` once, now, as a line of program 0: no day passes.
pub(crate) fn execute(r: &Rules, g: &mut GameState, id: &str) -> LineOutcome {
    let c = content().command(id).unwrap();
    crate::modules::programs::execute(r, g, c, "program:0", "program:0:0", Default::default())
}

/// The number content gives talent `id` (`node#0` for a split's first part) under modifier or talent
/// key `key`: a test that reads it here stands through a numbers-only edit to content/cortex_effects.json.
pub(crate) fn talent(id: &str, key: &str) -> Fx {
    let t = content().cortex.effect(id).unwrap_or_else(|| panic!("no talent {id}"));
    t.effects.iter().find(|x| x.key == key).unwrap_or_else(|| panic!("{id} has no {key}")).per_rank
}

/// The factor talent `id` puts on modifier key `key`.
pub(crate) fn talent_mult(id: &str, key: &str) -> Fx {
    Fx::ONE + talent(id, key)
}

/// The credits Head Start gives a run.
pub(crate) fn head_start() -> Fx {
    content().cortex.effect("logistics-head").unwrap().grant[economy::CREDITS]
}

/// The rules with nothing built by Earth's yards.
pub(crate) fn idle_yards() -> Rules {
    let none = || serde_json::json!("0");
    let config =
        super::baseline_with(&[("scouts", "production_base", none()), ("scouts", "production_growth", none())]);
    Rules::new(&config).unwrap()
}

/// Saves `text` in the Library, a line that only reads beside another program's kept as its words.
pub(crate) fn save(r: &Rules, g: &mut GameState, name: &str, text: &str) {
    let entries = crate::program_text::parse_draft(r, g, text, 0).entries;
    g.career.library.push(Loadout::new(name, entries));
}

/// Everything open and `research` done, one processor on Program A, and these saved programs.
pub(crate) fn with_saved(r: &Rules, research: &[&str], saved: &[(&str, &str)]) -> GameState {
    let mut g = everything_open(r, research);
    for (name, text) in saved {
        save(r, &mut g, name, text);
    }
    g.run.programs[0].processors = 1;
    g
}

pub(crate) fn program(r: &Rules, g: &mut GameState, cmds: &[(&str, u32)]) {
    let entries = cmds.iter().map(|(c, n)| Entry::command(c, *n)).collect();
    r.apply(g, &Action::SetProgram { program: 0, entries }).unwrap();
}

/// Sets program 0 to `entries`: the apply's result, for tests that check a refusal.
pub(crate) fn put(r: &Rules, g: &mut GameState, entries: Vec<Entry>) -> Result<(), String> {
    r.apply(g, &Action::SetProgram { program: 0, entries })
}

/// [`put`] where the program must be taken.
pub(crate) fn put_ok(r: &Rules, g: &mut GameState, entries: Vec<Entry>) {
    put(r, g, entries).unwrap();
}

/// `text`'s lines on the run as it stands, every one of which must read.
pub(crate) fn lines(r: &Rules, g: &GameState, text: &str) -> Vec<Entry> {
    let p = crate::program_text::parse(r, g, text);
    assert!(p.lines.iter().all(|l| l.status != "red"), "{text}: {:?}", p.lines);
    p.entries
}

/// Sets program 0 to `text`, every line of which must read.
pub(crate) fn write(r: &Rules, g: &mut GameState, text: &str) {
    let entries = lines(r, g, text);
    put_ok(r, g, entries);
}

/// Declares the program variable `name` in the last tab, out of the tests' way, or sets it; one of
/// another type is replaced.
pub(crate) fn var(r: &Rules, g: &mut GameState, name: &str, value: impl Into<VarValue>) {
    use crate::modules::programs::variables;
    let (name, value) = (name.to_string(), value.into());
    let kind = variables::kind(g, &name);
    if kind.is_some_and(|k| k != value.kind()) {
        r.apply(g, &Action::RemoveVariable { name: name.clone() }).unwrap();
    } else if kind.is_some() {
        return r.apply(g, &Action::SetVariable { name, value }).unwrap();
    }
    let program = g.run.programs.len() as u32 - 1;
    r.apply(g, &Action::AddVariable { program, name, value, life: Default::default() }).unwrap();
}

/// A program's red lines, each with its reason.
pub(crate) fn reds(r: &Rules, g: &GameState, program: usize) -> Vec<(usize, String)> {
    let errors = r.view(g).programs[program].errors.clone();
    errors.into_iter().enumerate().filter_map(|(i, why)| Some((i, why?))).collect()
}

/// Why `text`, one line, is red; `None` when it reads.
pub(crate) fn red(r: &Rules, g: &GameState, text: &str) -> Option<String> {
    let l = crate::program_text::parse(r, g, text).lines.remove(0);
    (l.status == "red").then(|| l.reason.unwrap_or_default())
}

/// The scenario with everything open, every program line open and `research` held, a day in,
/// program A empty.
pub(crate) fn everything_open(r: &Rules, research: &[&str]) -> GameState {
    let mut g = r.start(9, Some(crate::scenario::scenario("everything").unwrap()));
    super::open_if(&mut g);
    super::open_meta(&mut g);
    for x in research {
        g.run.research.insert((*x).into());
    }
    r.advance(&mut g, 1);
    put_ok(r, &mut g, vec![]);
    g
}

/// Stats' Project rewards (`live_rewards`), a "Name: sentence" (or "Name: label", for a line with
/// no sentence) for each.
pub(crate) fn rewards_told(v: &crate::view::View) -> Vec<String> {
    let line = |x: &crate::view::effects::EffectGroup| match &x.sentence {
        Some(s) => s.clone(),
        None => x.items.iter().map(|i| format!("{} {}", i.value, i.label)).collect::<Vec<_>>().join(", "),
    };
    v.live_rewards.iter().flat_map(|p| p.effects.iter().map(move |x| format!("{}: {}", p.name, line(x)))).collect()
}

/// Research `id`'s cost in its row.
pub(crate) fn research_cost(id: &str) -> Fx {
    content().research_item(id).unwrap().cost
}

/// `a` and `b` are no more than `within` apart.
pub(crate) fn near(a: Fx, b: Fx, within: Fx) -> bool {
    (a - b).max(b - a) <= within
}

/// Talent `node` held and working, with a split's `part`.
pub(crate) fn hold(g: &mut GameState, node: &str, part: Option<u32>) {
    g.career.cortex.ranks.insert(node.into(), 1);
    if let Some(k) = part {
        g.career.cortex.picks.insert(node.into(), k);
    }
}

/// The fuzz tests' small generator (no game stream).
pub(crate) struct Rand(pub(crate) u64);

impl Rand {
    pub(crate) fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// The line program 0 stands on.
pub(crate) fn at(g: &GameState) -> u32 {
    g.run.programs[0].entry
}

/// The line program 0 stands on, and its step in it.
pub(crate) fn at_step(g: &GameState) -> (u32, u32) {
    (g.run.programs[0].entry, g.run.programs[0].step)
}

/// A `build` line.
pub(crate) fn build(b: &str, up_to: Option<u32>) -> Entry {
    Entry::new(Op::Build { building: b.into(), up_to })
}

/// An `if` line.
pub(crate) fn when(c: Condition) -> Entry {
    Entry::new(Op::If { when: c })
}

/// (492) `text` as the game writes it: a colon at the end of every line that opens a block.
pub(crate) fn coloned(text: &str) -> String {
    let opens = |l: &str| ["if ", "else", "while "].iter().any(|w| l.trim_start().starts_with(w)) && !l.ends_with(':');
    text.split('\n').map(|l| if opens(l) { format!("{l}:") } else { l.to_string() }).collect::<Vec<_>>().join("\n")
}

/// An `until done:` line.
pub(crate) fn until() -> Entry {
    Entry::new(Op::UntilDone {})
}

pub(crate) fn buy(b: &str) -> Action {
    Action::Buy { building: b.into() }
}

pub(crate) fn cheat(r: &Rules, g: &mut GameState, c: Cheat) {
    r.apply(g, &Action::Cheat { cheat: c }).unwrap();
}

/// An `act` line: `verb target [tab] [amount]`.
pub(crate) fn act(verb: Verb, target: Option<&str>, tab: Option<u32>, amount: Option<Amount>) -> Entry {
    Entry::new(Op::act(verb, target, tab.map(Tab::At), amount))
}

/// (442) An `act` line naming `this` as its tab.
pub(crate) fn act_this(verb: Verb, target: Option<&str>, amount: Option<Amount>) -> Entry {
    Entry::new(Op::act(verb, target, Some(Tab::This), amount))
}

/// Retires the run the way play does: the Retirement panel open, then `Retire`.
/// Act 1 refuses it: start from `revealed` or later.
pub(crate) fn retire(r: &Rules, g: &mut GameState) {
    g.run.enabled_panels.insert("retirement".into());
    r.apply(g, &Action::Retire).unwrap();
}

/// Pays project `id` all but one step of every cost at the engine's price
/// (`projects::cost`), with one of each resource in stock and its rate at the most it may
/// take, so a day at its rates completes it.
pub(crate) fn nearly_paid(r: &Rules, g: &mut GameState, id: &str) {
    let p = content().project(id).unwrap();
    for res in p.costs.keys() {
        let c = projects::cost(r, g, p, res);
        let store = match p.scope {
            Scope::Forever => &mut g.career.forever_projects,
            _ => &mut g.career.projects,
        };
        store.progress.entry(id.into()).or_default().insert(res.clone(), c - Fx::EPSILON);
        g.run.resources.insert(res.clone(), Fx::from_int(1));
        let rate = projects::max_rate(r, g, p, res);
        r.apply(g, &Action::SetProjectRate { project: id.into(), resource: res.clone(), rate }).unwrap();
    }
}
