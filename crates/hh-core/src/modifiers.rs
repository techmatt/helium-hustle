//! The shared modifier framework (docs/rules/modifiers.md): a
//! modifier key's value is the product of every live source naming it
//! (earned achievements, completed quests' `modifier` unlocks, completed
//! projects, research done this run, held Earth Tech upgrades, career bonuses, Cortex
//! talents, Humanist ranks, ideology milestone passives), 1 with none.
//! Derived on demand, never stored, so it can't go stale.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::content::{content, AchievementReward, Project, ProjectReward, ResearchEffect, Unlock, WaveReward};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

/// One key's possible sources, each list in content order (the order the product is
/// taken in, so it rounds as a scan of all content would).
#[derive(Default)]
struct Sources {
    achievements: Vec<(&'static str, Fx)>,
    waves: Vec<(u32, &'static str, Fx)>,
    quests: Vec<(&'static str, Fx)>,
    projects: Vec<(&'static Project, Fx)>,
    research: Vec<(&'static str, Fx)>,
    /// The key is one of the rules' own sources' keys (305: compared once, here): the
    /// shipments' launches, the Humanist ranks' Insight yield, Buy Power's career scaling.
    launches: bool,
    humanist: bool,
    career: bool,
    /// The key's Earth Tech rows, track levers and Cortex terms, each found once (305).
    tech: &'static [crate::modules::earth_tech::HeldModifier],
    levers: Vec<&'static crate::content::EarthTechTrack>,
    talents: Option<&'static crate::modules::cortex::Terms>,
}

/// Every key's sources, found once (content is fixed for the process): `modifier`
/// is asked many times a day (each cap, rate and price), and scanning every
/// achievement, quest unlock, project and research item for each ask was a large
/// share of a tick and a view (137). Every known key has an entry (305).
fn sources(key: &str) -> Option<&'static Sources> {
    static INDEX: OnceLock<BTreeMap<&'static str, Sources>> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            let c = content();
            let mut ix: BTreeMap<&'static str, Sources> = BTreeMap::new();
            for &k in crate::content::MODIFIER_KEYS {
                ix.insert(
                    k,
                    Sources {
                        launches: k == crate::modules::scouts::LAUNCH_KEY,
                        humanist: k == crate::modules::cortex::YIELD_KEY,
                        career: k == BUY_POWER_KEY,
                        ..Default::default()
                    },
                );
            }
            for a in &c.achievement_rows {
                if let AchievementReward::Modifier { key: k, value } = &a.reward {
                    ix.entry(k.as_str()).or_default().achievements.push((&a.id, *value));
                }
            }
            for w in &c.wave_achievements {
                if let WaveReward::Modifier { key: k, value } = &w.reward {
                    ix.entry(k.as_str()).or_default().waves.push((w.wave, &w.id, *value));
                }
            }
            for e in &c.events {
                for u in &e.unlocks {
                    if let Unlock::Modifier { key: k, value } = u {
                        ix.entry(k.as_str()).or_default().quests.push((&e.id, *value));
                    }
                }
            }
            for p in &c.projects {
                for r in &p.rewards {
                    if let ProjectReward::Modifier { key: k, value } = r {
                        ix.entry(k.as_str()).or_default().projects.push((p, *value));
                    }
                }
            }
            for item in &c.research {
                for e in item.effects() {
                    match e {
                        ResearchEffect::Modifier { key: k, value } => {
                            ix.entry(k.as_str()).or_default().research.push((&item.id, *value))
                        }
                        ResearchEffect::Modifiers { values } => {
                            for (k, value) in values {
                                ix.entry(k.as_str()).or_default().research.push((&item.id, *value));
                            }
                        }
                        _ => {}
                    }
                }
            }
            for (k, s) in ix.iter_mut() {
                s.tech = crate::modules::earth_tech::modifier_rows(k);
                s.levers = crate::modules::earth_tech::levers_on(k);
                s.talents = crate::modules::cortex::index(k);
            }
            ix
        })
        .get(key)
}

/// One live source of a modifier key, for a display's breakdown ([`modifier_sources`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A paid row of the achievements grid (282).
    Achievement(&'static str),
    /// A wave achievement (290), by its id.
    Wave(&'static str),
    /// A completed quest's `modifier` unlock (a side quest's permanent reward).
    Quest(&'static str),
    /// A completed project, with its completion count (its value is the stacked one).
    Project(&'static str, u32),
    Research(&'static str),
    /// A held Earth Tech upgrade, or a picked part of one.
    EarthTech(&'static str),
    /// An Earth Tech track's lever (270): the track and its rows reached.
    TrackLever(&'static str, u32),
    /// Shipments build Earth's industry (270): this timeline's launches, weighted by how full
    /// each pad was (`scouts::launch_factor`, on `earth_production_mult`).
    Launches(Fx),
    /// Buy Power's career scaling from peak production.
    Career,
    /// A Cortex talent (a node, a split's part `node#k`, a Grand Theorem).
    Cortex(&'static str),
    /// Insight yield from positive Humanist ranks.
    Humanist,
    /// An axis's milestone passive (283: on while its rank is at least `passive_rank`).
    Ideology(&'static str),
}

impl Source {
    /// The source's display name ("Regolith Processing", "Panel Efficiency ×2").
    pub fn label(self) -> String {
        let c = content();
        match self {
            Source::Achievement(id) => format!("Achievements: {}", c.achievement_row(id).map_or(id, |a| &a.name)),
            Source::Wave(id) => format!(
                "Wave achievement: {}",
                c.wave_achievements.iter().find(|w| w.id == id).map_or(id, |w| w.name.as_str())
            ),
            Source::Quest(id) => c.event(id).map_or(id, |e| &e.title).to_string(),
            Source::Project(id, n) => {
                let name = c.project(id).map_or(id, |p| &p.name);
                if n > 1 {
                    format!("{name} ×{n}")
                } else {
                    name.to_string()
                }
            }
            Source::Research(id) => c.research_item(id).map_or(id, |x| &x.name).to_string(),
            Source::EarthTech(id) => c.earth_tech_name(id).to_string(),
            Source::TrackLever(track, n) => {
                let name = c.earth_tech_track(track).map_or(track, |t| &t.name);
                format!("{name} track, {n} {} reached", if n == 1 { "node" } else { "nodes" })
            }
            Source::Launches(l) => {
                // Whole launches (fullness-weighted, rounded): "Shipments: 12 launches this timeline".
                let n = l.round_whole().floor_int();
                // Grouped as the client's numbers are (280: "1106 launches" by a late timeline).
                format!("Shipments: {} {} this timeline", grouped(n), if n == 1 { "launch" } else { "launches" })
            }
            Source::Career => "Career peak power".to_string(),
            Source::Cortex(id) => format!("{} (Cortex)", crate::modules::cortex::talent_name(id)),
            Source::Humanist => "Humanist ranks".to_string(),
            Source::Ideology(axis) => {
                let mut ch = axis.chars();
                let name: String = ch.next().map_or(String::new(), |f| f.to_uppercase().chain(ch).collect());
                format!("{name} milestone passive")
            }
        }
    }
}

/// A whole number with thousands separators, "1,106" (a label's count, display only).
fn grouped(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Calls `f` with each live source of `key` and its factor, in the order
/// [`modifier`] takes the product in (Buy Power's career scaling always, even at 1).
fn each_source(r: &Rules, g: &GameState, key: &str, mut f: impl FnMut(Source, Fx)) {
    let s = sources(key);
    if let Some(s) = s {
        for &(id, value) in &s.achievements {
            if crate::modules::achievements::row_paid(r, g, id) {
                f(Source::Achievement(id), value);
            }
        }
        for &(wave, id, value) in &s.waves {
            if g.saga.waves_beaten.contains(&wave) {
                f(Source::Wave(id), value);
            }
        }
        for &(id, value) in &s.quests {
            if g.career.completed_quests.contains(id) {
                f(Source::Quest(id), value);
            }
        }
        for &(p, value) in &s.projects {
            let n = crate::modules::projects::completions(g, p);
            if n > 0 {
                f(Source::Project(&p.id, n), crate::modules::projects::stacked(value, n));
            }
        }
        for &(id, value) in &s.research {
            if g.run.research.contains(id) {
                f(Source::Research(id), value);
            }
        }
    }
    match s {
        Some(s) => {
            crate::modules::earth_tech::held_modifiers_in(r, g, s.tech, |id, x| f(Source::EarthTech(id), x));
            let levers = s.levers.iter().copied();
            crate::modules::earth_tech::lever_sources_in(g, levers, |track, n, x| f(Source::TrackLever(track, n), x));
        }
        None => {
            crate::modules::earth_tech::held_modifiers(r, g, key, |id, x| f(Source::EarthTech(id), x));
            crate::modules::earth_tech::lever_sources(g, key, |track, n, x| f(Source::TrackLever(track, n), x));
        }
    }
    // An unknown key (none in play: `modifier`'s debug check) compares as before.
    let is = |flag: fn(&Sources) -> bool, k: &str| s.map_or(key == k, flag);
    // 270: while a timeline runs, even before its first launch (×1), so the production
    // breakdown always carries the shipments line; 299: only once Feed the Yards is done
    // (hidden before, when launches give nothing).
    if is(|s| s.launches, crate::modules::scouts::LAUNCH_KEY) && crate::modules::scouts::launches_count(g) {
        if let Some(t) = g.saga.timeline.as_ref() {
            f(Source::Launches(t.launches), crate::modules::scouts::launch_factor(r, g));
        }
    }
    match s {
        Some(s) => crate::modules::cortex::sources_in(r, g, s.talents, |id, x| f(Source::Cortex(id), x)),
        None => crate::modules::cortex::sources(r, g, key, |id, x| f(Source::Cortex(id), x)),
    }
    if is(|s| s.humanist, crate::modules::cortex::YIELD_KEY) {
        f(Source::Humanist, crate::modules::cortex::humanist_factor(r, g));
    }
    crate::modules::ideology::passive_sources(r, g, key, |a, x| f(Source::Ideology(a), x));
    if is(|s| s.career, BUY_POWER_KEY) {
        f(Source::Career, crate::modules::career::buy_power_mult(r, g));
    }
}

/// Buy Power's career scaling's key (`Source::Career`).
const BUY_POWER_KEY: &str = "buy_power_mult";

/// `key`'s live sources other than ×1, each with its factor, in product order: the
/// breakdown a card shows under [`modifier`]'s value.
pub fn modifier_sources(r: &Rules, g: &GameState, key: &str) -> Vec<(Source, Fx)> {
    let mut v = Vec::new();
    each_source(r, g, key, |s, x| {
        // The shipments line shows at ×1 too (270: its own line in the production breakdown).
        if x != Fx::ONE || matches!(s, Source::Launches(_)) {
            v.push((s, x));
        }
    });
    v
}

thread_local! {
    /// The view being built's state and its modifiers so far ([`ViewMemo`]).
    static VIEW_MEMO: std::cell::RefCell<Option<Remembered>> = const { std::cell::RefCell::new(None) };
}

/// One state's modifiers, by key, while a view of it is built.
struct Remembered {
    r: *const Rules,
    g: *const GameState,
    seen: Vec<(String, Fx)>,
}

/// While it lives, [`modifier`] on this rules and state remembers each key's value (305:
/// a view asks the same keys for every building, command, research and project). A view is
/// built from a state it holds borrowed, unchanged throughout (no part of `GameState` can
/// change behind a shared borrow), so a remembered value is the value. Another state (the
/// view's day-on copy, a next-run preview) is never remembered: it lives at another
/// address. The one before it is put back when it ends (a view built within a view).
pub struct ViewMemo<'a> {
    before: Option<Remembered>,
    /// Holds the state borrowed (so nothing changes it while this lives), on this thread.
    _borrow: std::marker::PhantomData<(&'a Rules, &'a GameState, *const ())>,
}

impl<'a> ViewMemo<'a> {
    pub fn new(r: &'a Rules, g: &'a GameState) -> ViewMemo<'a> {
        let now = Remembered { r, g, seen: Vec::new() };
        ViewMemo { before: VIEW_MEMO.with(|m| m.borrow_mut().replace(now)), _borrow: std::marker::PhantomData }
    }
}

impl Drop for ViewMemo<'_> {
    fn drop(&mut self) {
        let before = self.before.take();
        VIEW_MEMO.with(|m| *m.borrow_mut() = before);
    }
}

pub fn modifier(r: &Rules, g: &GameState, key: &str) -> Fx {
    let mine = |m: &Remembered| std::ptr::eq(m.r, r) && std::ptr::eq(m.g, g);
    let hit = VIEW_MEMO.with(|m| {
        m.borrow().as_ref().filter(|m| mine(m)).map(|m| m.seen.iter().find(|(k, _)| k == key).map(|&(_, v)| v))
    });
    match hit {
        // Not remembering this state.
        None => modifier_now(r, g, key),
        Some(Some(v)) => v,
        Some(None) => {
            let v = modifier_now(r, g, key);
            VIEW_MEMO.with(|m| {
                if let Some(m) = m.borrow_mut().as_mut().filter(|m| mine(m)) {
                    m.seen.push((key.to_string(), v));
                }
            });
            v
        }
    }
}

/// [`modifier`] worked out.
fn modifier_now(r: &Rules, g: &GameState, key: &str) -> Fx {
    // An unknown key would silently read 1: catch a typo at a call site in tests.
    debug_assert!(crate::content::MODIFIER_KEYS.contains(&key), "unknown modifier key {key:?}");
    // The Earth techs' product is taken apart and joins the rest after it (then the
    // career's), the grouping this has always rounded with.
    let mut m = Fx::ONE;
    let mut techs = Fx::ONE;
    each_source(r, g, key, |s, x| match s {
        Source::EarthTech(_) => techs = techs * x,
        Source::Career => {
            m = m * techs * x;
            techs = Fx::ONE;
        }
        _ => m = m * x,
    });
    m * techs
}

/// [`modifier`]s remembered for one unchanging state (305): it holds the state borrowed, so
/// nothing can change it while the memory lives, and each key is worked out once. For a
/// pass that reads many caps or factors of one state (the building pass, the clamp's
/// first read).
pub struct Memo<'a> {
    pub r: &'a Rules,
    pub g: &'a GameState,
    seen: Vec<(&'a str, Fx)>,
}

impl<'a> Memo<'a> {
    pub fn new(r: &'a Rules, g: &'a GameState) -> Self {
        Memo { r, g, seen: Vec::new() }
    }

    /// [`modifier`] of `key` on this state.
    pub fn get(&mut self, key: &'a str) -> Fx {
        if let Some(&(_, v)) = self.seen.iter().find(|(k, _)| *k == key) {
            return v;
        }
        let v = modifier(self.r, self.g, key);
        self.seen.push((key, v));
        v
    }
}

/// Modifier keys whose display name doesn't read from the key's own words: one table for
/// every view that names a key (a project's reward, an ideology passive; 285).
const DISPLAY_NAMES: &[(&str, &str)] = &[
    ("dream_he3_mult", "Dream's Helium-3 cost"),
    ("earth_tech_gain_mult", "Every Earth Tech gain"),
    ("earth_production_mult", "Shipyard output"),
];

/// A modifier key's display name from [`DISPLAY_NAMES`], if it has one.
pub fn display_name(key: &str) -> Option<&'static str> {
    DISPLAY_NAMES.iter().find(|(k, _)| *k == key).map(|(_, name)| *name)
}

/// A modifier key's display name, or its own words (`_mult` trimmed, the first capitalized).
pub fn display_name_or_words(key: &str) -> String {
    if let Some(name) = display_name(key) {
        return name.to_string();
    }
    let words = key.trim_end_matches("_mult").replace('_', " ");
    let mut cs = words.chars();
    cs.next().map_or_else(String::new, |f| f.to_uppercase().chain(cs).collect())
}

#[cfg(test)]
mod grouped_tests {
    #[test]
    fn a_label_count_is_grouped_by_thousands() {
        let g = super::grouped;
        assert_eq!(
            [g(0), g(12), g(999), g(1106), g(1_234_567), g(-4200)],
            ["0", "12", "999", "1,106", "1,234,567", "-4,200"]
        );
    }
}
