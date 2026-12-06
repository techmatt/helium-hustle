//! Player actions, applied between ticks. JSON: `{"type": "buy", "building": "solar_panel"}`.
//! Program, pad and processor indices are 0-based.

use serde::{Deserialize, Serialize};

use crate::fx::Fx;
use crate::state::Entry;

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
    /// Set how many processors run a program.
    SetProcessors {
        program: u32,
        processors: u32,
    },
    /// Save a program's lines to the loadout library: a new slot (`slot`
    /// null) or over slot `slot`.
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
    /// The good a pad carries; `good` null returns it to No cargo.
    SetPadGood {
        pad: u32,
        good: Option<String>,
    },
    SetPadPaused {
        pad: u32,
        paused: bool,
    },
    /// The good the Mass Driver carries (271); `good` null: none.
    SetMassDriverGood {
        good: Option<String>,
    },
    /// Launch a pad now (works on a paused pad; needs cargo and fuel).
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
    /// Voluntary retirement (once unlocked).
    Retire,
    /// A debug cheat (`cheat.rs`): marks the game as cheated for good.
    Cheat {
        cheat: Cheat,
    },
    // Earth Tech (docs/rules/earth_tech.md):
    /// The funnel's share of science income, in percent (a multiple of `funnel_step`).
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
    // Draft (042), the later acts (docs/rules/timeline.md):
    /// The Meta panel's reset plan: load `loadout` into `program` at each
    /// new run (`null` clears the tab's entry).
    SetResetPlan {
        program: u32,
        loadout: Option<u32>,
    },
    /// Move the run's whole stock of a resource into the vault.
    Deposit {
        resource: String,
    },
    /// Spend the vault on a super timeline.
    BeginSuperTimeline,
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
    /// Every talent point and Axiom back, free.
    CortexRespec,
    /// Saves the Cortex setup into a library loadout.
    SaveCortex {
        loadout: u32,
    },
    /// Switches to a loadout's saved Cortex setup (a free respec into it).
    LoadCortex {
        loadout: u32,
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
    /// quest" uses it past where a sim player gets. Refused on a quest that
    /// never completes (the Epilogue).
    CompleteQuest,
    /// Sets what a project's completions cost, for the rest of the career, in place of
    /// its content row's costs (`GameState::cost_overrides`): the same resources, each
    /// above zero. A debug checkpoint's override (a very large Telescope); the content
    /// row is untouched.
    ProjectCosts { project: String, costs: std::collections::BTreeMap<String, Fx> },
    /// Earth builds `count` warships at once, free, whole, at the first site (232, a debug
    /// timeline's strong fleet): each drawn by production's draw over every ship type
    /// (multiplier 1), unlocks aside. Needs a timeline. Sets `scouts_seen`, so the Space screen shows them.
    /// Marks the game accelerated.
    Warships { count: u32 },
    /// Moves the calendar to the arrival's eve (232, a debug timeline), nothing played in
    /// between; the swarm comes the next day. Needs a timeline before its arrival.
    ToArrival,
    /// Switches Sandbox on or off for the current run, at once (256, `cheat::sandbox_hold`):
    /// while on, boredom and the calendar are frozen, the run can't retire, and nothing
    /// counts toward career bests, timeline records or achievements.
    Sandbox { on: bool },
}

/// The career's debug boost (`Cheat::Boost`): factors, 1 = off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boost {
    pub production: Fx,
    pub research: Fx,
    pub boredom: Fx,
}
