//! The live autoplayer (Matt, 2026-11-28; 158): a sim player handed the page's game at
//! whatever speed the page plays it, and handed back when switched off. The page ticks
//! the game itself; at each of the player's looks it hands the state here, gets back the
//! actions the player took and the ticks to its next look, and applies those actions
//! through its own action path (tagged as the autoplayer's in the play log). No stop
//! conditions, no clock, no boost: integer math only, so a look decides alike natively
//! and in wasm.
//!
//! [`Seat`] is the one bot: an agent, its look gap and the run it last saw. The debug
//! autopilot (`crate::autopilot`, the fast-forward accelerator) plays from the same seat.

use hh_core::content::AXES;
use hh_core::{Action, GameState, Session};
use serde::Serialize;

use crate::agents::{self, Agent, Player};
use crate::milestones::Milestones;

/// A sim player at the game: the agent, the ticks to its next look, the run it last saw.
pub struct Seat {
    pub agent: Box<dyn Agent>,
    /// Ticks left before the next look (0: look now).
    pub gap: u64,
    seen_run: u32,
}

impl Seat {
    pub fn new(agent: Box<dyn Agent>, run: u32) -> Seat {
        Seat { agent, gap: 0, seen_run: run }
    }

    /// Another agent in the seat, looking at once (the run it saw stays: a run that
    /// changed since gets the new agent's new-run hook).
    pub fn replace(&mut self, agent: Box<dyn Agent>) {
        self.agent = agent;
        self.gap = 0;
    }

    /// One look on `s`: the new-run hook when the run changed (before the look, and after
    /// it when the look retired), the agent's actions, then its next gap (at least 1),
    /// which it also returns. `watch` sees the session after the actions.
    pub fn look(&mut self, s: &mut Session, watch: impl FnOnce(&Session)) -> u64 {
        let mut p = Player::new(s);
        let run = p.view().run;
        if run != self.seen_run {
            self.agent.new_run(&mut p);
            self.seen_run = run;
        }
        self.agent.act(&mut p);
        watch(p.session());
        let run = p.view().run;
        if run != self.seen_run {
            self.agent.new_run(&mut p);
            self.seen_run = run;
        }
        self.gap = self.agent.next_look(&mut p).max(1);
        self.gap
    }
}

/// The players the toolbar offers, weakest first: name, what it is (with an ideology, see
/// [`ideology_says`]).
pub const PLAYERS: &[(&str, &str)] = &[
    ("casual", "the author at casual's sparse looks on casual's plan (with an ideology: see Ideology)"),
    ("medium", "the author on the medium plan (with an ideology: see Ideology)"),
    ("skilled", "the skilled proxy: the author on the skilled plan, no oracle rollouts (with an ideology: its skilled axis plan)"),
];

/// The ideologies the toolbar offers: `none`, then the axes (`hh_core::content::AXES`).
pub fn ideologies() -> Vec<&'static str> {
    std::iter::once("none").chain(AXES.iter().copied()).collect()
}

/// An Ideology option's tooltip: what the players play with it (`spec_for`).
pub fn ideology_says(id: &str) -> String {
    if id == "none" {
        return "no axis: each player's own plan".into();
    }
    format!(
        "funds {id}: skilled plays the {id} skilled plan; medium and casual their own plan until the medium start's projects \
         (Blueprint Archive, Lunar Cartography, Foundation Grant) are done, then the {id} medium plan"
    )
}

/// The agent spec for a player and an ideology on `g` (player strategy, docs/rulings/sim.md).
/// An axis plays that axis's plan (`axis_<axis>_<skill>`, with the `commit` knob, as
/// `hh-sim axes`); casual, with no axis plan of its own, plays the medium axis plan at
/// its own looks. The medium axis plans are searched from the medium start (its projects
/// done, `axes::MEDIUM_START`) and bank for those projects from day 0: until the career has
/// them, medium and casual play their own plan committed to the axis (165: from a fresh
/// game they bought almost nothing in run 1).
pub fn spec_for(player: &str, ideology: &str, g: &GameState) -> Result<String, String> {
    let s = spec(player, ideology)?;
    let started = crate::axes::MEDIUM_START.iter().all(|p| hh_core::modules::projects::completed(g, p));
    if ideology == "none" || player == "skilled" || started {
        return Ok(s);
    }
    let k = AXES.iter().position(|a| *a == ideology).map_or(0, |k| k + 1);
    let looks = if player == "casual" { format!("{},", crate::search::CASUAL_KNOBS) } else { String::new() };
    Ok(format!("author:{looks}commit={k},plan={player}"))
}

/// [`spec_for`] on a career with the medium start's projects done: the axis plans as named.
pub fn spec(player: &str, ideology: &str) -> Result<String, String> {
    let looks = match player {
        "casual" => format!("{},", crate::search::CASUAL_KNOBS),
        "medium" | "skilled" => String::new(),
        _ => return Err(format!("autoplayer: unknown player {player:?} (casual, medium, skilled)")),
    };
    if ideology == "none" {
        return Ok(format!("author:{looks}plan={player}"));
    }
    let Some(k) = AXES.iter().position(|a| *a == ideology) else {
        return Err(format!("autoplayer: unknown ideology {ideology:?} (none, {})", AXES.join(", ")));
    };
    let skill = if player == "skilled" { "skilled" } else { "medium" };
    Ok(format!("author:{looks}commit={},plan={}", k + 1, crate::axes::plan_name(ideology, skill)))
}

/// What a look did: the actions taken, in order, and the ticks to the next look.
#[derive(Debug, Clone, Serialize)]
pub struct Look {
    pub actions: Vec<Action>,
    pub next: u64,
}

/// The live autoplayer: a seat, and a session it looks from (the page's state is put in
/// it at each look; the rules are built once).
pub struct Live {
    s: Session,
    seat: Seat,
    ms: Milestones,
    pub player: String,
    pub ideology: String,
    pub spec: String,
}

impl Live {
    pub fn new(state: GameState, ms: Milestones, player: &str, ideology: &str) -> Result<Live, String> {
        let spec = spec_for(player, ideology, &state)?;
        let s = Session::resume(state)?;
        let seat = Seat::new(agents::build(&spec, s.state.seed, &ms)?, s.state.career.run_number);
        Ok(Live { s, seat, ms, player: player.into(), ideology: ideology.into(), spec })
    }

    /// Another player or ideology: a fresh seat at the same game, looking at once.
    pub fn set(&mut self, player: &str, ideology: &str) -> Result<(), String> {
        let spec = spec_for(player, ideology, &self.s.state)?;
        let agent = agents::build(&spec, self.s.state.seed, &self.ms)?;
        // The run it last saw is the game's now: no new-run hook for a run under way.
        self.seat = Seat::new(agent, self.s.state.career.run_number);
        (self.player, self.ideology, self.spec) = (player.into(), ideology.into(), spec);
        Ok(())
    }

    /// A look at `state` (the page's game now): the actions the player took on it, in
    /// order, and the ticks to its next look. The page applies the same actions to its
    /// own copy, which then equals [`Live::state`].
    pub fn look(&mut self, state: GameState) -> Look {
        self.s.state = state;
        // The medium start's projects done since: the axis plan takes the seat.
        if let Ok(spec) = spec_for(&self.player, &self.ideology, &self.s.state) {
            if spec != self.spec {
                if let Ok(agent) = agents::build(&spec, self.s.state.seed, &self.ms) {
                    self.seat.replace(agent);
                    self.spec = spec;
                }
            }
        }
        let from = self.s.actions().len();
        let next = self.seat.look(&mut self.s, |_| {});
        let actions = self.s.actions()[from..].iter().map(|a| a.action.clone()).collect();
        // The page keeps the record: the session's own list is dropped now and then, so a
        // long live session doesn't grow it without end.
        if self.s.actions().len() > 4096 {
            self.s = self.s.fork();
        }
        Look { actions, next }
    }

    /// The game as the last look left it.
    pub fn state(&self) -> &GameState {
        &self.s.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(seed: u64) -> (hh_core::Rules, Milestones, GameState) {
        let c = hh_core::Config::from_json(include_str!("../../../configs/baseline.json")).unwrap();
        let ms = Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).unwrap();
        let r = hh_core::Rules::new(&c).unwrap();
        let g = r.start(seed, None);
        (r, ms, g)
    }

    /// Plays `ticks` the page's way: the page ticks, the autoplayer looks, the page
    /// applies its actions to its own copy.
    fn play(r: &hh_core::Rules, live: &mut Live, g: &mut GameState, ticks: u64) -> u32 {
        let (mut until, mut acted) = (0u64, 0u32);
        for _ in 0..ticks {
            if until == 0 {
                let look = live.look(g.clone());
                for a in &look.actions {
                    r.apply(g, a).expect("the autoplayer's action applies on the page's copy");
                    acted += 1;
                }
                assert_eq!(g.fingerprint(), live.state().fingerprint(), "tick {}", g.tick);
                until = look.next;
            }
            let run = g.career.run_number;
            r.advance(g, 1);
            until -= 1;
            // A forced retirement wakes it, as the page does.
            if g.career.run_number != run {
                until = 0;
            }
        }
        acted
    }

    #[test]
    fn specs_name_the_plans() {
        assert_eq!(spec("skilled", "none").unwrap(), "author:plan=skilled");
        assert_eq!(spec("casual", "none").unwrap(), "author:min_gap=120,plan=casual");
        assert_eq!(spec("casual", "humanist").unwrap(), "author:min_gap=120,commit=2,plan=axis_humanist_medium");
        assert_eq!(spec("skilled", "rationalist").unwrap(), "author:commit=3,plan=axis_rationalist_skilled");
        assert!(spec("oracle", "none").is_err() && spec("medium", "x").is_err());
        let ms = Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).unwrap();
        for (p, _) in PLAYERS {
            for i in ideologies() {
                agents::build(&spec(p, i).unwrap(), 0, &ms).unwrap();
            }
        }
    }

    #[test]
    fn the_page_applying_its_looks_plays_run_1_on() {
        let (r, ms, mut g) = fresh(5);
        let mut live = Live::new(g.clone(), ms, "skilled", "none").unwrap();
        let acted = play(&r, &mut live, &mut g, 1500);
        let built = g.career.lifetime.buildings_built + g.run.stats.buildings_built;
        assert!(acted > 10, "{acted} actions");
        assert!(built > 3, "buildings bought: {built}");
        assert!(g.career.researched.contains("basic_blueprints"), "research bought");
        assert!(!g.career.completed_quests.is_empty(), "a quest advanced");
    }

    #[test]
    fn the_ideology_changes_what_it_plays() {
        let (r, ms, g0) = fresh(7);
        let mut fps = Vec::new();
        for i in ["none", "nationalist", "humanist"] {
            let mut g = g0.clone();
            let mut live = Live::new(g.clone(), ms.clone(), "medium", i).unwrap();
            play(&r, &mut live, &mut g, 2500);
            fps.push(g.fingerprint());
        }
        assert!(fps[0] != fps[1] && fps[1] != fps[2], "{fps:?}");
        // Switching mid-game takes a fresh seat and goes on.
        let mut g = g0.clone();
        let mut live = Live::new(g.clone(), ms, "casual", "none").unwrap();
        play(&r, &mut live, &mut g, 300);
        live.set("skilled", "rationalist").unwrap();
        play(&r, &mut live, &mut g, 300);
    }

    /// Medium and casual with an ideology, from a fresh game, play their own plan committed
    /// to the axis and build (165: the axis medium plan banked for the medium start's
    /// projects and bought almost nothing); once those projects are done, the axis plan.
    #[test]
    fn an_ideology_from_a_fresh_game_still_builds() {
        let (r, ms, g0) = fresh(7);
        assert_eq!(spec_for("medium", "humanist", &g0).unwrap(), "author:commit=2,plan=medium");
        assert_eq!(spec_for("casual", "nationalist", &g0).unwrap(), "author:min_gap=120,commit=1,plan=casual");
        assert_eq!(spec_for("skilled", "humanist", &g0).unwrap(), spec("skilled", "humanist").unwrap());
        for i in AXES {
            let mut g = g0.clone();
            let mut live = Live::new(g.clone(), ms.clone(), "medium", i).unwrap();
            play(&r, &mut live, &mut g, 1500);
            let built = g.career.lifetime.buildings_built + g.run.stats.buildings_built;
            assert!(built > 3, "{i}: buildings bought: {built}");
        }
        let started = r.start(7, Some(&crate::axes::medium_start()));
        let mut live = Live::new(g0.clone(), ms, "medium", "humanist").unwrap();
        assert_eq!(live.spec, "author:commit=2,plan=medium");
        live.look(started);
        assert_eq!(live.spec, spec("medium", "humanist").unwrap(), "the axis plan once the medium start's projects are done");
    }
}
