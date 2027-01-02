//! Quests' and events' content types (split from `content.rs`, 494): triggers, conditions (a
//! project's unlock takes one too) and unlocks, from `events.json`.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    /// From the start of a run (only run `run_number`, if given; a quest ignores it).
    GameStart {
        run_number: Option<u32>,
    },
    QuestComplete {
        quest: String,
    },
    BoredomPhase {
        phase: u32,
    },
    /// Once the career flag is set and the chain quest `beside` is active or
    /// done (a side quest hangs beside it in the Story view).
    Flag {
        flag: String,
        beside: String,
    },
    /// Once the quest `after` is completed and a timeline has ended (Earth fell, or the
    /// arrival was won outright) in the career (258: Busy Skies, timeline 2's goal).
    Fell {
        after: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubObjective {
    pub id: String,
    pub label: String,
    pub condition: Condition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Condition {
    BuildingOwned {
        building: String,
        count: u32,
    },
    /// Shipments this run.
    ShipmentCompleted {
        count: u32,
    },
    ResearchCompleted {
        research: String,
    },
    Immediate,
    /// Every sub-objective, each latched in the career once met.
    AllOf {
        sub_objectives: Vec<SubObjective>,
    },
    IdeologyRankAny {
        rank: i64,
    },
    /// Opened and held (246): this timeline's best rank on `axis` (the career's best, which
    /// a timeline's end clears; recorded at the day's end, so from the next day) reached
    /// `rank`, and the run's rank on it now is at least `rank / 2`, rounded down.
    IdeologyRank {
        axis: String,
        rank: i64,
    },
    /// An event's `enable_project` enabled the project this run.
    ProjectEnabled {
        project: String,
    },
    /// The quest is active now or completed in any run.
    QuestActive {
        quest: String,
    },
    /// The flag holds (`career::flag_set`: a career flag, a live project reward's or a held
    /// Earth Tech's).
    FlagSet {
        flag: String,
    },
    /// The career's retirements (forced or chosen) reach `count`.
    Retirements {
        count: u32,
    },
    /// The adversary has shown itself (`adversaries::present`): a speculator wave has landed this
    /// run, or ATLAS or CIPHER has been met.
    AdversaryPresent {
        adversary: String,
    },
    /// (666) The adversary is after the player now (`adversaries::here`), and the project `after`, if
    /// any, is completed in its scope: CIPHER's projects. A project with it isn't shown or named
    /// before the adversary is met (`projects::unsaid`).
    AdversaryHere {
        adversary: String,
        after: Option<String>,
    },
    /// Boredom is at least the config's `fumes_share` of its cap (Running on Fumes, 309).
    /// Never in Act 1, which has no cap.
    BoredomNearCap,
    /// (635) Boredom is at least `boredom_share` of its cap (never in Act 1, which has none), or the player has
    /// retired in Act 2 already: the Retirement card's, told in a popup only in the first case
    /// (`events::told_late`).
    RetirementNear {
        boredom_share: Fx,
    },
    /// Launches paid at least `amount` credits in all this run.
    TradeCredits {
        amount: Fx,
    },
    /// (513) One full launch this run, a pad's or the Mass Driver's, sold at a demand of at least
    /// `at_least`, its speculators counted (`run.stats.best_demand`).
    LaunchDemand {
        at_least: Fx,
    },
    /// One launch this run carried at least `amount` of the good.
    LaunchCargo {
        resource: String,
        amount: Fx,
    },
    /// One launch this run carried a full pad of the good, at a pad's capacity now
    /// (`shipments::pad_capacity`).
    LaunchFull {
        resource: String,
    },
    /// At least `count` research items are bought this run.
    ResearchCount {
        count: u32,
    },
    /// This timeline's best rank on every axis (as `IdeologyRank` reads it) reached `rank`.
    IdeologyRankEach {
        rank: i64,
    },
    /// (501) The run's rank on every axis is at least `rank` now, all on the same day (unlike
    /// `IdeologyRankEach`'s bests).
    IdeologyRanksNow {
        rank: i64,
    },
    /// (501) At least `amount` land owned now, free and built on (`economy::land_owned`, what
    /// ATLAS reads).
    LandOwned {
        amount: Fx,
    },
    /// (501) At least `amount` of the resource in stock now.
    ResourceHeld {
        resource: String,
        amount: Fx,
    },
    // Act 2's, on the timeline (docs/rules/timeline.md):
    /// The Earth tech is held now.
    EarthTech {
        tech: String,
    },
    /// The calendar (Act 2 on) has reached the year.
    CalendarYear {
        year: i64,
    },
    /// (582, 594) The scene `scene` has come in this career, now or before (`timeline::scene_come`):
    /// an act scene, or a beat on a year, a wave of scouts or ATLAS met (the moment lives on the
    /// scene row). A one-off with it also fires the moment the calendar gets there
    /// (`events::fire_cards`), and the page shows its popup after the scene (`after_scene`).
    SceneCome {
        scene: String,
    },
    /// An arrival's last wave was won: the mothership destroyed (232: a timeline ended `won`).
    BattleWon,
    /// Earth's fleet strength estimate is at least `share` of the first arrival wave's
    /// (258, docs/rules/arrival.md, *Fleet strength*).
    FleetShare {
        share: Fx,
    },
    /// The arrival's wave `wave` was beaten, in this timeline or an earlier one.
    WaveWon {
        wave: u32,
    },
    /// The project (any scope) is completed (its completion still counts in its scope).
    ProjectCompleted {
        project: String,
    },
    /// (299) Earth's yards build the warship class this timeline (`earth_tech::open_ships`:
    /// each held "-class" row's, or the starting classes while none is held).
    EarthBuilds {
        ship: String,
    },
    /// (363) The launches made while a quest with this condition was the active quest, this
    /// timeline, each weighted by how full it was, the Mass Driver's included
    /// (`Timeline::quest_launches`), reach `count`. Launches before it opened don't count.
    QuestLaunches {
        count: Fx,
    },
    /// (299) At least `count` talent points spent in the Cortex's build now.
    TalentsSpent {
        count: u32,
    },
    /// (299) A project of the Ships group (`group: "ships"`) has completed this timeline.
    ShipBuilt,
    /// (625) The Ships group is open (`projects::ships_open`): Earth Tech has opened a warship class
    /// this timeline.
    ShipsOpen,
    /// (564) At least `count` programs each ran, the same day, a line that takes its program's
    /// day, on a processor working there (`events::programs_today`; notes and other free lines
    /// don't count), and (630) at least `data_centers` Data Centers, Cryo ones included, are owned
    /// that day (`events::data_centers`). Nothing latches.
    ProgramsSameDay {
        count: u32,
        data_centers: u32,
    },
    /// (564) Every part holds now, in this run, begun on the startup program and still
    /// hands-free (`events::run_standing`), having begun after the quest opened (595). Nothing latches: parts met in two runs don't add up.
    HandsFreeRun {
        parts: Vec<SubObjective>,
    },
    /// (564) Credits made this run, before spending, reach `amount`.
    CreditsMade {
        amount: Fx,
    },
    /// (564) At least `count` buildings of any kind owned now, granted ones included.
    BuildingsTotal {
        count: u32,
    },
    /// (564) Pads launched full this run, any good, reach `count` (not the Mass Driver's launches).
    FullPads {
        count: u32,
    },
    /// (564) Boredom taken off this run by every source that can do it again reaches `amount`
    /// (`RunStats::boredom_relief`).
    BoredomRelieved {
        amount: Fx,
    },
    /// (564) Research completed this run reaches `count` (none that a run starts with).
    ResearchDone {
        count: u32,
    },
}

impl Condition {
    /// The flags it reads, its parts' included.
    pub(super) fn flags(&self) -> Vec<&str> {
        match self {
            Condition::FlagSet { flag } => vec![flag],
            Condition::AllOf { sub_objectives: parts } | Condition::HandsFreeRun { parts } => {
                parts.iter().flat_map(|s| s.condition.flags()).collect()
            }
            _ => Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Unlock {
    EnableNavPanel {
        panel: String,
    },
    EnableProject {
        project: String,
    },
    SetFlag {
        flag: String,
    },
    /// Adds `amount` of `resource` to this run's stock (re-applied at each
    /// later run's start, like every unlock: docs/rules/events.md).
    Grant {
        resource: String,
        amount: Fx,
    },
    /// A permanent modifier while the quest counts as completed (a side
    /// quest's reward: completions outlive every reset; modifiers.rs).
    Modifier {
        key: String,
        value: Fx,
    },
    /// (299) `count` more talent points while the quest counts as completed (Know Thyself;
    /// read live, `cortex::points`).
    TalentPoints {
        count: u32,
    },
    /// (564) `amount` more boredom cap while the quest counts as completed (Electric Sheep; read
    /// live, `boredom::cap_value`).
    BoredomCap {
        amount: Fx,
    },
    /// (513) The first full launch of each later run sells at a demand of `demand`, whatever its
    /// market's (Big Launch; `run.top_price`). Nothing as the quest completes.
    FirstFullLaunch {
        demand: Fx,
    },
    /// (501) The research item is owned at once and from day 0 of every later run, through
    /// falls (`research::kept`).
    KeepResearch {
        research: String,
    },
    /// (501) Each later run starts with `amount` of `resource` in place of the config's
    /// `starting_resources` amount. Nothing as the quest completes.
    StartWith {
        resource: String,
        amount: Fx,
    },
    /// (548, an `on_complete` only: once) `amount` off the run's boredom, never below 0; no
    /// modifier changes it.
    RelieveBoredom {
        amount: Fx,
    },
}

impl Unlock {
    /// Every id it names is in the content, and a grant is positive
    /// (`Content::check`).
    pub(super) fn ids_ok(&self, c: &Content) -> bool {
        match self {
            Unlock::EnableNavPanel { .. } | Unlock::SetFlag { .. } => true,
            Unlock::EnableProject { project } => c.project(project).is_some(),
            Unlock::Grant { resource, amount } => c.resource(resource).is_some() && *amount > Fx::ZERO,
            Unlock::Modifier { key, value } => MODIFIER_KEYS.contains(&key.as_str()) && *value > Fx::ZERO,
            Unlock::TalentPoints { count } => *count > 0,
            Unlock::BoredomCap { amount } => *amount > Fx::ZERO,
            // A career-flag item is already kept once bought: nothing here gives its flag.
            Unlock::KeepResearch { research } => c
                .research_item(research)
                .is_some_and(|x| !x.effects().iter().any(|e| matches!(e, ResearchEffect::CareerFlag { .. }))),
            Unlock::StartWith { resource, amount } => c.resource(resource).is_some() && *amount > Fx::ZERO,
            Unlock::RelieveBoredom { amount } => *amount > Fx::ZERO,
            Unlock::FirstFullLaunch { demand } => *demand > Fx::ZERO,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub id: String,
    /// `story` events are the quest chain, in file order; `side` quests
    /// complete once a career beside it; `ongoing` fire once a run.
    pub category: String,
    /// A side quest's beat id (`2.a`, `2.b` ...); a chain quest's is derived from the
    /// chain at load (`1.1` ..., `Content::number_chain`), never in the data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beat: Option<String>,
    pub silent: bool,
    pub title: String,
    /// A one-off event's one line, the feed's beside its title (a quest has `goal` instead);
    /// optional: without one the feed shows the title alone.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    /// A quest's mechanics text (docs/rulings/story-ui.md, *Quest mechanics text*): what to do,
    /// and what completing it does (no how-to steps: Matt, 2026-11-26). Display only, never
    /// read by a rule; the narrative (`body`, `story`, `payoff`) carries no instructions or
    /// numbers, but for a card's `body` ([`Event::is_card`]; 594).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub goal: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reward: String,
    /// A one-off event's mechanics text: what it does.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub effect: String,
    /// A one-off event's text, its popup's (a quest has `story` instead; a `once` one-off
    /// with a `story` has no body: one text per purpose).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub body: String,
    /// A quest's story (every quest has one), shown when it becomes active (a side quest's
    /// in its popup); a `once` one-off's, shown when it fires (UI only;
    /// docs/rules/events-display.md). One text: panels split by a line holding only `--` ([`panels`]),
    /// paragraphs inside a panel kept.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub story: String,
    /// A quest's payoff (chain or side), shown when it completes (same format as `story`): its
    /// completion modal's text, above its reward. Without one, that modal shows its title,
    /// goal and reward.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub payoff: String,
    /// A quest's picture (display only, never read by a rule): the stem of a file in
    /// the web client's `src/assets/quests/` (docs/rules/events-display.md).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    /// Applied once a career, as the quest completes (`grant` and `relieve_boredom` only): unlike
    /// `unlocks`, a new run doesn't re-apply it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_complete: Vec<Unlock>,
    /// (594) A one-off's popup comes right after this chain quest's completion popup, and only then
    /// (display only: when it fires is its condition's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_quest: Option<String>,
    /// (603) What the picture at the top of a card that introduces a page shows (display only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shows: Option<Shows>,
    /// While the quest is active, the only goods a pad may be set to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad_goods: Option<Vec<String>>,
    /// A one-off that fires at most once a career, not once a run.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub once: bool,
    /// (299) A chain quest whose goal no ordinary earlier play meets (a wave beaten): met while
    /// an earlier quest of its act is still open, it completes every unfinished chain quest
    /// before it (`events::skip_to`; one popup lists them, 564), then completes itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skips_earlier: bool,
    pub trigger: Trigger,
    pub condition: Condition,
    pub unlocks: Vec<Unlock>,
}

/// (603, Matt) Where a system card's picture points: a nav tile, and what on its page stays sharp
/// (the web client's `ui/CardPicture.tsx` draws it).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shows {
    /// The nav tile's id.
    pub panel: String,
    /// On the Adversaries page: whose card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adversary: Option<String>,
    /// On the Earth Tech page: the tracks named. A fixed list, so the card opened again later in
    /// the run names none that has opened since.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tracks: Vec<String>,
    /// On the Projects page: the Ships section, and the first class opened this timeline.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ships: bool,
}

impl Event {
    /// A main-story quest: one of the chain (category `story`), not a side quest.
    pub fn is_chain(&self) -> bool {
        self.category == "story"
    }

    /// A side quest: completes once a career, beside the chain.
    pub fn is_side(&self) -> bool {
        self.category == "side"
    }

    /// (594, Matt) A new system's card: a one-off that follows the scene or the quest that
    /// introduces the system, or comes as the player's own ships open (625), a first retirement nears
    /// (635) the timeline after the first win begins (664) or an adversary notices the player (666: CIPHER), and says how it works; its picture (`shows`) says where it is. It fires as the calendar
    /// moves, not at the next day's check (`events::fire_cards`).
    pub fn is_card(&self) -> bool {
        self.after_quest.is_some()
            || (self.is_one_off() && matches!(self.condition, Condition::BattleWon))
            || matches!(
                self.condition,
                Condition::SceneCome { .. }
                    | Condition::ShipsOpen
                    | Condition::RetirementNear { .. }
                    | Condition::AdversaryHere { .. }
            )
    }

    /// A one-off event: neither a chain quest nor a side quest.
    pub fn is_one_off(&self) -> bool {
        !self.is_chain() && !self.is_side()
    }
}

/// A story or payoff text's panels, in order: split at each line holding only `--`, each
/// trimmed, an empty one dropped (paragraphs inside a panel, split by a blank line, kept).
/// Display only: one modal page or Story page each.
pub fn panels(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.trim() == "--" {
            out.push(text[start..at].trim());
            start = at + line.len();
        }
        at += line.len();
    }
    out.push(text[start..].trim());
    out.retain(|p| !p.is_empty());
    out
}
