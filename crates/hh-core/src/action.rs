//! Player actions, applied between ticks. JSON: `{"type": "buy", "building": "solar_panel"}`.
//! Program, pad and processor indices are 0-based.

use serde::{Deserialize, Serialize};

use crate::fx::Fx;
use crate::state::{Entry, GameState, Reserve, VarLife, VarType, VarValue};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Buy one building (a content id) at its current price.
    Buy {
        building: String,
    },
    /// Sell one: a bought copy refunds its land and half its average price paid, a free copy
    /// nothing (`economy::sell`).
    Sell {
        building: String,
    },
    /// Set how many of a building type run.
    SetActive {
        building: String,
        active: u32,
    },
    BuyLand,
    /// Replace a program's lines; its pointer restarts at the top.
    SetProgram {
        program: u32,
        entries: Vec<Entry>,
    },
    /// Edit a program's lines, its pointer kept on its instruction
    /// (`programs::edit_program`): `from[j]` is the old line new line `j`
    /// came from, null for a new line.
    EditProgram {
        program: u32,
        entries: Vec<Entry>,
        from: Vec<Option<u32>>,
    },
    /// (377) Restart a program: its pointer back to line 1 and its run state cleared (every
    /// `until done` pass and repeat block's progress), its lines unchanged. Not a program
    /// edit: a hands-free run stays one.
    RestartProgram {
        program: u32,
    },
    /// (645) Run a program's line again on its next step, alone: the pointer waits where it stands. The
    /// page sends it as play goes on from a `load` line that broke and is fixed
    /// (`programs::retry_line`). Not a program edit, as `RestartProgram`.
    RetryLine {
        program: u32,
        line: u32,
    },
    /// (443) Undo an emptied tab: into a tab with no lines, the lines of one of its clears
    /// come back with the source (or inline mark) they had ([`crate::state::Cleared`]): clear
    /// `at` (its place in `Program::cleared`), the latest with none named.
    UndoClear {
        program: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<u32>,
    },
    /// (398) The page's Text editor holds a draft of this tab not applied yet (`draft`
    /// true), or no longer does (applied or discarded): while it stands a program's `load`
    /// into the tab is held back as for unsaved edits. Not a program edit.
    SetProgramDraft {
        program: u32,
        draft: bool,
    },
    /// (524) Declare a program variable: puts `var <NAME> = <value>` at the top of tab `program`,
    /// after the `var` lines it has, (527) `life` its lifetime (the run's when left out).
    AddVariable {
        program: u32,
        name: String,
        value: VarValue,
        #[serde(default, skip_serializing_if = "crate::state::is_default")]
        life: VarLife,
    },
    /// (328, 487) Set a program variable's start value, of its type (its current value too): (524)
    /// rewrites the `var` line that gives it, in its tab or its Library program.
    SetVariable {
        name: String,
        value: VarValue,
    },
    /// (487) Change the type of a program variable no other program line names: its `var` line takes
    /// that type's default.
    SetVariableType {
        name: String,
        kind: VarType,
    },
    /// (527) Change how long a program variable's value lasts: rewrites the `var` line that gives it;
    /// its current value stays.
    SetVariableLife {
        name: String,
        life: VarLife,
    },
    /// (328) Remove the `var` line of a program variable no program line uses, (527) its value too when
    /// no other program declares it.
    RemoveVariable {
        name: String,
    },
    /// Set how many processors run a program.
    SetProcessors {
        program: u32,
        processors: u32,
    },
    /// Save a program's lines to the loadout library: a new slot (`slot`
    /// null; 389: over the first loadout already of that name, if any) or over slot `slot`.
    SaveLoadout {
        program: u32,
        slot: Option<u32>,
        name: String,
    },
    /// Replace a program's lines with a saved loadout's.
    LoadLoadout {
        loadout: u32,
        program: u32,
    },
    RenameLoadout {
        loadout: u32,
        name: String,
    },
    DeleteLoadout {
        loadout: u32,
    },
    /// (344) Replace the whole loadout library with these saved programs: the web client's
    /// copy kept outside the game save (browser storage), so a library carries across new
    /// games and loaded saves (Matt, 396: the library is the player's, not a save's).
    ImportLibrary {
        library: Vec<crate::state::Loadout>,
    },
    /// The good a pad carries; `good` null returns it to No cargo.
    SetPadGood {
        pad: u32,
        good: Option<String>,
    },
    SetPadPaused {
        pad: u32,
        paused: bool,
    },
    /// The good the Mass Driver carries (271); `good` null: No cargo, which stops it and keeps what
    /// is aboard (513).
    SetMassDriverGood {
        good: Option<String>,
    },
    /// Launch a pad now (works on a paused pad; needs cargo, fuel and the launch's energy).
    Launch {
        pad: u32,
    },
    /// Every tradeable good once, first loaded first.
    SetLoadingPriority {
        goods: Vec<String>,
    },
    Research {
        research: String,
    },
    /// A project's funding rate for one resource, per day (0 stops it).
    SetProjectRate {
        project: String,
        resource: String,
        rate: Fx,
    },
    /// (299) "Send excess production to projects" on or off (a career setting, on by default).
    SetExcessFunding {
        on: bool,
    },
    /// (663) What is kept of a resource (0: nothing); the switch stays as it is.
    SetReserve {
        resource: String,
        reserve: Reserve,
    },
    /// (663) Every reserve on or off (on by default), their amounts kept.
    SetReservesOn {
        on: bool,
    },
    /// (477) The percent of new Insight that goes to ATLAS until his price is met, 0 to 100.
    SetAtlasShare {
        percent: u32,
    },
    /// (666) Pays CIPHER's ransom, the whole price at once.
    PayCipher,
    /// (666) The switch that pays CIPHER's ransom whenever his hold would return.
    SetCipherAutopay {
        on: bool,
    },
    /// Voluntary retirement (once unlocked).
    Retire,
    /// A debug cheat (`cheat.rs`): marks the game as cheated for good.
    Cheat {
        cheat: Cheat,
    },
    // Earth Tech (docs/rules/earth_tech.md):
    /// The funnel's share of what is left of each day's new science, in percent (a multiple of `funnel_step`).
    SetEarthTechFunnel {
        percent: u32,
    },
    /// Ticks or unticks a track: the funnel's and Proving Grounds' Earth Tech goes to
    /// the ticked ones.
    SetEarthTechTrack {
        track: String,
        on: bool,
    },
    /// Picks one part of a "Pick one" upgrade waiting on its track.
    EarthTechPick {
        upgrade: String,
        part: String,
    },
    /// (664) Takes a pick of Chorus Tech's for its cores, for the rest of the timeline; `track`, the
    /// Earth Tech track it is for, where the pick takes one (Leap Ahead).
    ChorusPick {
        pick: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        track: Option<String>,
    },
    /// Marks a saved program as the startup program (293, Metaprogramming's; `loadout` null: none).
    SetStartup {
        loadout: Option<u32>,
    },
    // The Cortex (docs/rules/cortex.md):
    /// A rank in a node, or a split socket's part (picked, or switched free once owned).
    CortexAdd {
        node: String,
        part: Option<u32>,
    },
    /// Takes a rank back from a node.
    CortexRemove {
        node: String,
    },
    /// Learns a Grand Theorem with Axioms.
    CortexLearn {
        theorem: String,
    },
    /// (461) Takes back a Theorem learned but not working yet (one learned while paused).
    CortexUnlearn {
        theorem: String,
    },
    /// Every talent point and Axiom back, free.
    CortexRespec,
    /// (376) Opens a Cortex draft (the client sends it before a Cortex edit made while the
    /// game is paused): until the next day played, Cortex edits change only the build;
    /// nothing works or pays until then (`cortex::open_draft`). Nothing if one is open.
    CortexDraft,
    /// (360) Saves the Cortex setup into the Talents library: a new setup (`slot` null) or
    /// over setup `slot`, named `name` (389: `slot` null over the first setup already of
    /// that name, if any). (432) With `plan`, the planner's plan is what is saved (a legal
    /// tree of any size, checked: `cortex::save_setup`); the build is neither read nor changed.
    SaveTalents {
        slot: Option<u32>,
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plan: Option<crate::state::CortexSetup>,
    },
    /// Switches to a saved talent setup (a free respec into it).
    LoadTalents {
        setup: u32,
    },
    RenameTalents {
        setup: u32,
        name: String,
    },
    DeleteTalents {
        setup: u32,
    },
    /// (360) Replace the whole Talents library: the web client's copy kept outside the
    /// save, as `ImportLibrary`'s, so saved setups carry across new games and loaded saves.
    ImportTalents {
        talents: Vec<crate::state::TalentSetup>,
    },
}

/// The debug cheats (`cheat.rs`). JSON: `{"type": "cheat", "cheat": {"kind": "grant",
/// "resource": "credits", "amount": "500"}}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Cheat {
    /// Adds to a resource, up to its cap (not processors or boredom).
    Grant { resource: String, amount: Fx },
    /// Sets boredom, up to its cap (at the cap the run retires on the next tick).
    SetBoredom { amount: Fx },
    /// Marks a jump of `days` days; the client then advances them as usual,
    /// so a replay plays them like any others.
    JumpAhead { days: u32 },
    /// An accelerator (`cheat.rs`, docs/rules/cheats.md): sets the
    /// career's debug boost. Each factor multiplies for the rest of the career
    /// (1 is off): `production` every resource made but science (buildings,
    /// commands, launch payouts), `research` science made, `boredom` boredom
    /// growth. Marks the game accelerated too.
    Boost { production: Fx, research: Fx, boredom: Fx },
    /// An accelerator: marks the start of an autopilot run (a sim player
    /// playing on toward `target`); its actions follow as usual, so a replay
    /// plays them like any others. Marks the game accelerated.
    Autopilot { target: String },
    /// Buys one cheat building for `cheat::CHEAT_BUILDING_COST` credits: each
    /// makes a day, for the rest of the run, `cheat::CHEAT_BUILDING_RATE` of
    /// every shown resource but land, processors and boredom
    /// (`CHEAT_BUILDING_CREDITS_RATE` of credits) and takes
    /// `CHEAT_BUILDING_RATE` off boredom (`cheat::tick`).
    CheatBuilding,
    /// Completes every research item not done this run, free.
    CompleteResearch,
    /// Completes the active main quest as play would (its unlocks and
    /// `on_complete` grants), its condition unmet: the debug "Set current
    /// quest" uses it past where a sim player gets. Refused once the
    /// last one is done.
    CompleteQuest,
    /// Sets what a project's completions cost, for the rest of the career, in place of
    /// its content row's costs (`GameState::cost_overrides`): the same resources, each
    /// above zero. A debug checkpoint's override (a very large Telescope); the content
    /// row is untouched.
    ProjectCosts { project: String, costs: std::collections::BTreeMap<String, Fx> },
    /// Earth builds `count` warships at once, free, at full hull, home at Earth (232, a debug
    /// timeline's strong fleet): each the type least spent on over every colored type,
    /// unlocks aside. Needs a timeline. Sets `scouts_seen`, so the Space screen shows them.
    /// Marks the game accelerated.
    Warships { count: u32 },
    /// Moves the calendar to the arrival's eve (232, a debug timeline), nothing played in
    /// between; the swarm comes the next day. Needs a timeline before its arrival.
    ToArrival,
    /// Reaches an Earth Tech row (or a "Pick one" part, its row with it) at once, no points
    /// added (277: a late row's worth read from a checkpoint, buying against barring). Needs
    /// a timeline; the row holds as a reached one does, for the rest of the timeline.
    EarthTechRow { upgrade: String },
    /// One research kept for good (a career-flag item: Programming, say) owned free, as one
    /// bought in an earlier run is (476, a debug checkpoint's override). Refused on any other
    /// research, or before the one it builds on. Not an accelerator.
    KeptResearch { research: String },
    /// One side quest counted as completed in an earlier run (501, a debug checkpoint's
    /// override): its lasting reward holds from now, nothing given once (a ship) is. Nothing
    /// for one already completed. Not an accelerator.
    SideQuest { quest: String },
    /// (564) A sim player's: the active main quest completes, if it is one that teaches a person
    /// to run the base by program (`events::sim_completes`), which no sim player plays for. Refused
    /// on any other. `hh-sim`'s `Player::new` sends it, never the page for a person. Not an
    /// accelerator.
    SimQuest,
}

/// Why an action was refused, by kind (273): a diagnostic for sim tooling (`hh-sim trace
/// --refusals`), never read by play. Only a buy and a research are told apart; every other
/// refusal is [`Refusal::Other`], its reason the text [`Rules::apply`](crate::Rules::apply)
/// returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// No such building or research id.
    Unknown,
    /// Not open or not shown yet: the research panel closed, the row hidden, the
    /// building locked.
    Locked,
    /// A research already done this run.
    Done,
    /// A research whose `requires` was done in an earlier run but not this one.
    PrerequisiteEarlierRun,
    /// A research whose `requires` was never done.
    Prerequisite,
    /// Not enough land for a building.
    NoLand,
    /// A cost past its resource's cap (267).
    OverCap,
    /// A cost the stocks don't cover.
    Unaffordable,
    /// Any other refusal, or one of a buy or research not told apart here.
    Other,
}

impl Refusal {
    pub fn name(self) -> &'static str {
        match self {
            Refusal::Unknown => "unknown",
            Refusal::Locked => "locked",
            Refusal::Done => "done",
            Refusal::PrerequisiteEarlierRun => "prerequisite_earlier_run",
            Refusal::Prerequisite => "prerequisite",
            Refusal::NoLand => "no_land",
            Refusal::OverCap => "over_cap",
            Refusal::Unaffordable => "unaffordable",
            Refusal::Other => "other",
        }
    }
}

/// The kind of refusal of `a` on `g`, for an action [`Rules::apply`](crate::Rules::apply)
/// refused (a pure read: the checks of `economy::buy_blocker` and `research::blocker`, in
/// their order, through the same predicates). On an action that would apply it says
/// [`Refusal::Other`]; [`refusal`] asks apply first.
pub fn classify(r: &crate::Rules, g: &GameState, a: &Action) -> Refusal {
    use crate::content::content;
    use crate::modules::{economy, research};
    match a {
        Action::Buy { building } => {
            let Some(b) = content().building(building) else { return Refusal::Unknown };
            match economy::buy_blocked(r, g, b) {
                Some(economy::Blocked::Locked) => Refusal::Locked,
                Some(economy::Blocked::Land) => Refusal::NoLand,
                Some(economy::Blocked::OverCap(_)) => Refusal::OverCap,
                Some(economy::Blocked::Afford) => Refusal::Unaffordable,
                None => Refusal::Other,
            }
        }
        Action::Research { research: id } => {
            let Some(item) = content().research_item(id) else { return Refusal::Unknown };
            match research::blocked(r, g, item) {
                Some(research::Blocked::Closed | research::Blocked::Hidden) => Refusal::Locked,
                Some(research::Blocked::Done) => Refusal::Done,
                Some(research::Blocked::Prerequisite(req)) if g.career.researched.contains(req) => {
                    Refusal::PrerequisiteEarlierRun
                }
                Some(research::Blocked::Prerequisite(_)) => Refusal::Prerequisite,
                Some(research::Blocked::OverCap(_)) => Refusal::OverCap,
                Some(research::Blocked::Short) => Refusal::Unaffordable,
                None => Refusal::Other,
            }
        }
        _ => Refusal::Other,
    }
}

/// Why `a` would be refused on `g` now, if it would: its kind ([`classify`]) and the text
/// apply returns. Applies to a copy, so `g` is untouched.
pub fn refusal(r: &crate::Rules, g: &GameState, a: &Action) -> Option<(Refusal, String)> {
    r.apply(&mut g.clone(), a).err().map(|e| (classify(r, g, a), e))
}

/// The career's debug boost (`Cheat::Boost`): factors, 1 = off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boost {
    pub production: Fx,
    pub research: Fx,
    pub boredom: Fx,
}

#[cfg(test)]
mod refusal_tests {
    use super::{refusal, Action, Refusal};
    use crate::tests::{rules, set};

    #[test]
    fn a_research_whose_prerequisite_was_an_earlier_runs_is_told_apart() {
        let r = rules();
        let mut g = r.new_game(1);
        let res = |id: &str| Action::Research { research: id.into() };
        assert_eq!(refusal(&r, &g, &res("basic_blueprints")).map(|x| x.0), Some(Refusal::Locked), "panel closed");
        g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
        g.run.events.insert("speculators_arrive".into(), 0);
        set(&mut g, "science", "1000");
        // Speculator Analysis bought in an earlier run shows; Market Awareness, its
        // `requires`, was bought then too but not this run (272's stall).
        g.career.researched.insert("market_awareness".into());
        g.career.researched.insert("speculator_analysis".into());
        let before = g.clone();
        let (kind, text) = refusal(&r, &g, &res("speculator_analysis")).expect("refused");
        assert_eq!(kind, Refusal::PrerequisiteEarlierRun);
        assert!(text.contains("needs market_awareness first"), "{text}");
        assert_eq!(g, before, "a pure read");
        g.career.researched.remove("market_awareness");
        assert_eq!(refusal(&r, &g, &res("speculator_analysis")).map(|x| x.0), Some(Refusal::Prerequisite));
        assert_eq!(refusal(&r, &g, &res("no_such_row")).map(|x| x.0), Some(Refusal::Unknown));
        assert_eq!(refusal(&r, &g, &res("market_awareness")), None, "it would apply");
    }

    #[test]
    fn an_unaffordable_buy_is_unaffordable() {
        let r = rules();
        let mut g = r.new_game(1);
        let buy = Action::Buy { building: "solar_panel".into() };
        set(&mut g, "credits", "0");
        assert_eq!(refusal(&r, &g, &buy).map(|x| x.0), Some(Refusal::Unaffordable));
        assert_eq!(refusal(&r, &g, &Action::Buy { building: "excavator".into() }).map(|x| x.0), Some(Refusal::Locked));
        assert_eq!(refusal(&r, &g, &Action::BuyLand).map(|x| x.0), Some(Refusal::Other));
    }
}
