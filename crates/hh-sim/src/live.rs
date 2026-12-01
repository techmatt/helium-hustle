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
    ("skilled", "the skilled player: the author with the economy planner under it, its rollouts included (with an ideology: committed to it; with none: to the Nationalist)"),
];

/// The ideologies the toolbar offers: `none`, then the axes (`hh_core::content::AXES`).
pub fn ideologies() -> Vec<&'static str> {
    std::iter::once("none").chain(AXES.iter().copied()).collect()
}

/// An Ideology option's tooltip: what the players play with it ([`spec`]).
pub fn ideology_says(id: &str) -> String {
    if id == "none" {
        return "no axis: each player's own plan".into();
    }
    format!("funds {id}: skilled commits to {id}; medium and casual play the {id} medium plan (casual at its own looks)")
}

/// The agent spec for a player and an ideology (player strategy, docs/rulings/sim.md): an
/// axis plays that axis's plan (`axis_<axis>_<skill>`, with the `commit` knob, as `hh-sim
/// axes`); casual, with no axis plan of its own, the medium axis plan at its own looks. The
/// medium axis plans are searched from a new game (170), so they play from the start (165's
/// stopgap, the player's own plan until the medium start's projects, went with that).
pub fn spec(player: &str, ideology: &str) -> Result<String, String> {
    let looks = match player {
        "casual" => format!("{},", crate::search::CASUAL_KNOBS),
        "medium" | "skilled" => String::new(),
        _ => return Err(format!("autoplayer: unknown player {player:?} (casual, medium, skilled)")),
    };
    let axis = if ideology == "none" {
        None
    } else {
        let Some(k) = AXES.iter().position(|a| *a == ideology) else {
            return Err(format!("autoplayer: unknown ideology {ideology:?} (none, {})", AXES.join(", ")));
        };
        Some(k + 1)
    };
    // Skilled (191): the planner under the author, whatever the ideology. With none it
    // commits to the default axis: uncommitted it funds no rank and stalls at 1.5.
    if player == "skilled" {
        return Ok(crate::agents::skilled(Some(axis.unwrap_or(crate::agents::SKILLED_AXIS))));
    }
    match axis {
        None => Ok(format!("author:{looks}plan={player}")),
        Some(k) => Ok(format!("author:{looks}commit={k},plan={}", crate::axes::plan_name(ideology, "medium"))),
    }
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
        let spec = spec(player, ideology)?;
        let s = Session::resume(state)?;
        let seat = Seat::new(agents::build(&spec, s.state.seed, &ms)?, s.state.career.run_number);
        Ok(Live { s, seat, ms, player: player.into(), ideology: ideology.into(), spec })
    }

    /// Another player or ideology: a fresh seat at the same game, looking at once.
    pub fn set(&mut self, player: &str, ideology: &str) -> Result<(), String> {
        let spec = spec(player, ideology)?;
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
        assert_eq!(spec("skilled", "none").unwrap(), "author:econ=1,cond=0,commit=1,fund_procs=3,plan=econ_arc");
        assert_eq!(spec("casual", "none").unwrap(), "author:min_gap=110,plan=casual");
        assert_eq!(spec("casual", "humanist").unwrap(), "author:min_gap=110,commit=2,plan=axis_humanist_medium");
        assert_eq!(spec("skilled", "rationalist").unwrap(), "author:econ=1,cond=0,commit=3,fund_procs=3,plan=econ_arc");
        assert!(spec("oracle", "none").is_err() && spec("medium", "x").is_err());
        let ms = Milestones::from_json(include_str!("../../../configs/sim/milestones.json")).unwrap();
        for (p, _) in PLAYERS {
            for i in ideologies() {
                agents::build(&spec(p, i).unwrap(), 0, &ms).unwrap();
            }
        }
    }

    /// The skilled seat (191: the planner under the author, its rollouts included) plays
    /// from the page's state too. Its first look alone rolls the run out under every
    /// strategy, so it is no fast-lane test.
    #[test]
    #[ignore = "slow lane: the skilled player's strategy rollouts (~10 s)"]
    fn the_skilled_seat_plays_live() {
        let (r, ms, mut g) = fresh(5);
        let mut live = Live::new(g.clone(), ms, "skilled", "none").unwrap();
        let acted = play(&r, &mut live, &mut g, 200);
        let built = g.career.lifetime.buildings_built + g.run.stats.buildings_built;
        assert!(acted > 3 && built > 0, "{acted} actions, {built} built");
    }

    #[test]
    fn the_page_applying_its_looks_plays_run_1_on() {
        let (r, ms, mut g) = fresh(5);
        let mut live = Live::new(g.clone(), ms, "medium", "none").unwrap();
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
        live.set("medium", "rationalist").unwrap();
        play(&r, &mut live, &mut g, 300);
    }

    /// Medium and casual with an ideology, from a fresh game, play the axis medium plan
    /// from the start and build (165: a plan searched from the medium start banked for its
    /// projects and bought almost nothing; 170 searches them from a new game).
    #[test]
    fn an_ideology_from_a_fresh_game_still_builds() {
        let (r, ms, g0) = fresh(7);
        for i in AXES {
            for player in ["medium", "casual"] {
                let mut g = g0.clone();
                let mut live = Live::new(g.clone(), ms.clone(), player, i).unwrap();
                assert_eq!(live.spec, spec(player, i).unwrap());
                play(&r, &mut live, &mut g, 1500);
                let built = g.career.lifetime.buildings_built + g.run.stats.buildings_built;
                assert!(built > 3, "{player} {i}: buildings bought: {built}");
            }
        }
    }
}
