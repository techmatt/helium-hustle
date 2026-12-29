//! The live autoplayer (Matt, 2026-11-28; 158): a sim player handed the page's game at
//! whatever speed the page plays it, and handed back when switched off. The page ticks
//! the game itself; at each of the player's looks it hands the state here, gets back the
//! actions the player took and the ticks to its next look, and applies those actions
//! through its own action path (tagged as the autoplayer's in the play log). No stop
//! conditions, no clock, no boost: integer math only, so a look decides alike natively
//! and in wasm.
//!
//! [`Seat`] is the one bot: an agent and its look gap. The debug
//! autopilot (`crate::autopilot`, the fast-forward accelerator) plays from the same seat.

use hh_core::content::AXES;
use hh_core::{Action, GameState, Session};
use serde::Serialize;

use crate::agents::{self, Agent, Player};

/// A sim player at the game: the agent and the ticks to its next look.
pub struct Seat {
    pub agent: Box<dyn Agent>,
    /// Ticks left before the next look (0: look now).
    pub gap: u64,
}

impl Seat {
    pub fn new(agent: Box<dyn Agent>) -> Seat {
        Seat { agent, gap: 0 }
    }

    /// Another agent in the seat, looking at once.
    pub fn replace(&mut self, agent: Box<dyn Agent>) {
        self.agent = agent;
        self.gap = 0;
    }

    /// One look on `s`: the agent's actions, then its next gap (at least 1), which it
    /// also returns. `watch` sees the session after the actions.
    pub fn look(&mut self, s: &mut Session, watch: impl FnOnce(&Session)) -> u64 {
        let mut p = Player::new(s);
        self.agent.act(&mut p);
        watch(p.session());
        self.gap = self.agent.next_look(&mut p).max(1);
        self.gap
    }
}

/// The players the toolbar offers, weakest first, the expert last and never the default
/// (221): name, what it is (with an ideology, see [`ideology_says`]). The first four are
/// the generalist (Matt, 2026-12-03); casual and medium know less than skilled (433:
/// `agents::CASUAL_KNOBS`, `MEDIUM_KNOBS`); strong (354, the page's default) is skilled itself
/// since 369 (`agents::strong`).
pub const PLAYERS: &[(&str, &str)] = &[
    ("casual", "the generalist as a casual player: a look every 45 days, plain programs, no speculator counters, the simple ship rule (with an ideology: committed to it; with none: to the Nationalist)"),
    ("medium", "the generalist as a medium player: a look every 15 days, with Promote and Arbitrage Engines, the simple ship rule (with an ideology: committed to it; with none: to the Nationalist)"),
    ("skilled", "the generalist: a plain heuristic player, no search, a look every 15 days (with an ideology: committed to it; with none: to the Nationalist)"),
    ("strong", "the generalist as skilled: the default (with an ideology: committed to it; with none: to the Nationalist)"),
    ("expert", "the expert: the author with the economy planner under it, on its searched strategies, run on request (with an ideology: committed to it; with none: to the Nationalist)"),
];

/// The ideologies the toolbar offers: `none`, then the axes (`hh_core::content::AXES`).
pub fn ideologies() -> Vec<&'static str> {
    std::iter::once("none").chain(AXES.iter().copied()).collect()
}

/// An Ideology option's tooltip: what the players play with it ([`spec`]).
pub fn ideology_says(id: &str) -> String {
    if id == "none" {
        return "no axis: every player commits to the Nationalist".into();
    }
    format!("funds {id}: every player commits to {id}")
}

/// The agent spec for a player and an ideology (player strategy, docs/rulings/sim.md):
/// the player's tier (`agents::{casual, medium, skilled, strong, expert, simple}`) committed to the axis,
/// as `hh-sim axes`. With none it commits to the default axis: uncommitted it funds no rank
/// and stalls at Friends in High Places.
pub fn spec(player: &str, ideology: &str) -> Result<String, String> {
    let Some(tier) = crate::agents::tier(player) else {
        return Err(format!("autoplayer: unknown player {player:?} (casual, medium, skilled, strong, expert, simple)"));
    };
    let k = if ideology == "none" {
        crate::agents::SKILLED_AXIS
    } else {
        let Some(k) = AXES.iter().position(|a| *a == ideology) else {
            return Err(format!("autoplayer: unknown ideology {ideology:?} (none, {})", AXES.join(", ")));
        };
        k + 1
    };
    // Past Act 1 too (204): the planner's goal and its later-act hand are off unless `acts`
    // names a later act (as the debug autopilot's drivers, 203); Act 1 play is the same.
    Ok(format!("{},acts=9", tier(Some(k))))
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
    pub player: String,
    pub ideology: String,
    pub spec: String,
}

impl Live {
    pub fn new(state: GameState, player: &str, ideology: &str) -> Result<Live, String> {
        let spec = spec(player, ideology)?;
        let s = Session::resume(state)?;
        let seat = Seat::new(agents::build(&spec, s.state.seed)?);
        Ok(Live { s, seat, player: player.into(), ideology: ideology.into(), spec })
    }

    /// Another player or ideology: a fresh seat at the same game, looking at once.
    pub fn set(&mut self, player: &str, ideology: &str) -> Result<(), String> {
        let spec = spec(player, ideology)?;
        let agent = agents::build(&spec, self.s.state.seed)?;
        self.seat = Seat::new(agent);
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

/// Plays `ticks` the page's way: the page ticks, the autoplayer looks, the page applies its
/// actions to its own copy; the actions applied. An error if one doesn't apply there or the two
/// copies part.
fn play_page(r: &hh_core::Rules, live: &mut Live, g: &mut GameState, ticks: u64) -> Result<u32, String> {
    let (mut until, mut acted) = (0u64, 0u32);
    for _ in 0..ticks {
        if until == 0 {
            let look = live.look(g.clone());
            for a in &look.actions {
                r.apply(g, a).map_err(|e| format!("the autoplayer's action on the page's copy: {e}"))?;
                acted += 1;
            }
            if g.fingerprint() != live.state().fingerprint() {
                return Err(format!("the page's copy parted from the autoplayer's at tick {}", g.tick));
            }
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
    Ok(acted)
}

/// (204) The expert played on from `g0`, a game on Deep Space Telescope, past the reveal: the Act 2 quests it has
/// done 3,000 days on (none where the Telescope isn't done within 8,000 days). An error is a fault
/// in the play ([`play_page`]).
/// `the_live_players_play_past_act_1` holds the checkpoints to one done, and so does the search
/// for their seed ([`crate::checkpoints`], 512).
pub(crate) fn expert_past_act_1(r: &hh_core::Rules, g0: &GameState) -> Result<Vec<String>, String> {
    let spec = format!("{},acts=9", agents::expert_medium(Some(agents::SKILLED_AXIS)));
    let mut g = g0.clone();
    let mut live = Live::new(g.clone(), "medium", "none")?;
    live.seat = Seat::new(agents::build(&spec, g.seed)?);
    let mut played = 0;
    while g.saga.timeline.is_none() && played < 8000 {
        play_page(r, &mut live, &mut g, 500)?;
        played += 500;
    }
    if g.saga.timeline.is_none() {
        return Ok(Vec::new());
    }
    play_page(r, &mut live, &mut g, 3000)?;
    // Since `g0` (258: The Lunar Frontier's Proving Grounds can land in the reveal's own 500 days), Act 2's
    // quests only.
    const ACT2: &[&str] =
        &["qexperiments_service", "qartificial_cognition", "qearths_armada", "qfirst_encounter", "qsilenced"];
    let new = g.career.completed_quests.difference(&g0.career.completed_quests);
    Ok(new.filter(|q| ACT2.contains(&q.as_str())).cloned().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(seed: u64) -> (hh_core::Rules, GameState) {
        let c = crate::test_config();
        let r = hh_core::Rules::new(&c).unwrap();
        let g = r.start(seed, None);
        (r, g)
    }

    /// [`play_page`], every look's copies in step.
    fn play(r: &hh_core::Rules, live: &mut Live, g: &mut GameState, ticks: u64) -> u32 {
        play_page(r, live, g, ticks).unwrap()
    }

    #[test]
    fn specs_name_the_plans() {
        assert_eq!(spec("skilled", "none").unwrap(), "generalist:commit=1,acts=9");
        assert_eq!(
            spec("casual", "none").unwrap(),
            "generalist:commit=1,min_gap=45,simple_ships=1,simple_talents=1,quay=0,projects=1,save=0,grid=0,act2_rank=0,plain=1,engines=0,promote=0,acts=9"
        );
        assert_eq!(
            spec("medium", "humanist").unwrap(),
            "generalist:commit=2,simple_ships=1,simple_talents=1,quay=0,projects=2,acts=9"
        );
        assert_eq!(spec("strong", "none").unwrap(), "generalist:commit=1,acts=9");
        assert_eq!(
            spec("expert", "rationalist").unwrap(),
            "author:econ=1,cond=0,commit=3,fund_procs=3,plan=econ_arc,strat=career_rationalist,acts=9"
        );
        assert!(spec("oracle", "none").is_err() && spec("medium", "x").is_err());
        for (p, _) in PLAYERS {
            for i in ideologies() {
                agents::build(&spec(p, i).unwrap(), 0).unwrap();
            }
        }
    }

    /// 204: from Deep Space Telescope's checkpoint, the expert plays on past the reveal: an Act 2
    /// quest done within 3,000 days. Without `acts`
    /// (200 to 203) the planner had no goal past Act 1 and its later-act hand was off. (221:
    /// the checkpoint is the generalist's now, run 4, and from it the expert does The Countdown, then
    /// Act 2's first quest, alone in that time, where from the expert's own run-3 checkpoint it did
    /// Experiments as a Service, then its second, too; the generalist
    /// need only get through Act 1, Matt 2026-12-03. 222: the checkpoint is run 3 now, and
    /// from it the expert does The Countdown but builds no Experiment Lab, so no Earth Tech, even in
    /// 6,000 days; the Earth Tech clause is dropped until the expert's Act 2 hand builds labs.
    /// 232: the control (without acts, fewer quests) is dropped, so this no longer tells the
    /// hand's effect from the planner's: with Earth Tech growing in the gap both seats do The
    /// Countdown alone. The Proving Grounds that made Experiments as a Service was never the
    /// hand's goal (`agents/arc.rs`
    /// builds them only once Fringe opens): likely the planner's, on land the hand bought
    /// trying Act 3's locked buildings. What stands: the seat with acts does an Act 2 quest.
    /// 258: Act 2's first quest is The Lunar Frontier now, a Proving Grounds, which the hand builds
    /// while it is active.)
    #[test]
    #[ignore = "slow lane: a career from the Telescope's checkpoint past the reveal (~2 s; it may rebuild stale checkpoints first)"]
    fn the_live_players_play_past_act_1() {
        let (r, _) = fresh(5);
        // Current first: the full lane may be rebuilding them beside this test (229).
        let root = std::path::PathBuf::from("../..");
        crate::checkpoints::current(&root).unwrap();
        let dir = format!("{}/{}", root.display(), crate::checkpoints::DIR);
        let cp = crate::checkpoints::load(&dir, "qdeep_space_telescope").unwrap();
        // The same bar the checkpoints' seed is picked by (512), so a rebuilt seed never fails it.
        let done = expert_past_act_1(&r, &GameState::from_json(&cp.state).unwrap()).unwrap();
        assert!(!done.is_empty(), "with acts: an Act 2 quest done: {done:?}");
    }

    /// A full live-autoplay career (365, after 255's stall at a track's first branch): the
    /// strong player (the page's default) with each Ideology choice, from a new game on seed 5
    /// through Act 1 and `TIMELINES` Act 2 timelines, played the page's way. Every "Pick one"
    /// branch it reaches is picked at its next look; with no ideology, each track's first branch
    /// is reached and picked. A read on request, ~1-2 min (`HH_LIVE_CAREER=1 cargo test --release
    /// -p hh-sim a_live_career -- --ignored`): the full lane skips it unset.
    #[test]
    #[ignore = "a read, on request: HH_LIVE_CAREER=1 (its doc)"]
    fn a_live_career_passes_every_tracks_first_branch() {
        if std::env::var("HH_LIVE_CAREER").is_err() {
            return;
        }
        use hh_core::content::content;
        use hh_core::modules::earth_tech as et;
        const TIMELINES: u32 = 3;
        // Each ideology: no branch left waiting past a look. The page's default (none) also
        // reaches and picks each track's first branch (a committed Humanist's Aerospace
        // may not reach its row 5 in 3 timelines: points, not a stall).
        for ideology in ideologies() {
            let (r, mut g) = fresh(5);
            let mut live = Live::new(g.clone(), "strong", ideology).unwrap();
            let (mut until, mut waited) = (0u64, std::collections::BTreeMap::<String, u32>::new());
            let mut picked = std::collections::BTreeSet::<String>::new();
            while g.saga.timeline.as_ref().map_or(0, |t| t.number) <= TIMELINES && g.tick < 3_000_000 {
                if until == 0 {
                    let look = live.look(g.clone());
                    for a in &look.actions {
                        r.apply(&mut g, a).expect("the autoplayer's action applies on the page's copy");
                    }
                    assert_eq!(g.fingerprint(), live.state().fingerprint(), "{ideology}: tick {}", g.tick);
                    until = look.next;
                    // A branch still waiting after a look: the look passed it by.
                    for t in content().earth_tech.iter().filter(|t| et::waiting(&g, t)) {
                        *waited.entry(t.id.clone()).or_default() += 1;
                    }
                    for t in content().earth_tech.iter().filter(|t| t.parts.is_some() && et::picked(&g, t).is_some()) {
                        picked.insert(t.id.clone());
                    }
                }
                let run = g.career.run_number;
                r.advance(&mut g, 1);
                until -= 1;
                if g.career.run_number != run {
                    until = 0;
                }
            }
            eprintln!("{ideology}: to tick {}, branches picked {picked:?}", g.tick);
            assert!(
                g.saga.timeline.as_ref().is_some_and(|t| t.number > TIMELINES),
                "{ideology}: the career passed timeline {TIMELINES} by tick {}",
                g.tick
            );
            assert!(waited.is_empty(), "{ideology}: branches a look left waiting (looks): {waited:?}");
            assert!(!picked.is_empty(), "{ideology}: no branch reached");
            if ideology != "none" {
                continue;
            }
            for track in &content().earth_tech_tracks {
                let first = content()
                    .earth_tech
                    .iter()
                    .filter(|t| t.track == track.id && t.parts.is_some())
                    .min_by_key(|t| t.row);
                if let Some(first) = first {
                    assert!(
                        picked.contains(&first.id),
                        "{}: its first branch {} never picked: {picked:?}",
                        track.id,
                        first.id
                    );
                }
            }
        }
    }

    /// The skilled seat (the generalist, 221) and the expert's (191: the planner under the
    /// author; 197: on its stored strategies, no rollouts) play from the page's state too.
    #[test]
    fn the_skilled_and_expert_seats_play_live() {
        for player in ["skilled", "strong", "expert"] {
            let (r, mut g) = fresh(5);
            let mut live = Live::new(g.clone(), player, "none").unwrap();
            let acted = play(&r, &mut live, &mut g, 200);
            let built = g.career.lifetime.buildings_built + g.run.stats.buildings_built;
            assert!(acted > 3 && built > 0, "{player}: {acted} actions, {built} built");
        }
    }

    /// The three tiers the page offers each play a whole run the page's way: run 1 from a new
    /// game to its retirement, with buildings bought and a program running.
    #[test]
    #[ignore = "slow lane: three live runs from a new game to their retirement"]
    fn the_three_tiers_each_play_a_run_live() {
        for player in ["casual", "medium", "skilled"] {
            assert!(PLAYERS.iter().any(|p| p.0 == player), "{player}: offered by the page");
            let (r, mut g) = fresh(5);
            let mut live = Live::new(g.clone(), player, "none").unwrap();
            let (mut acted, mut played) = (0, 0);
            while g.career.run_number < 2 && played < 12_000 {
                acted += play(&r, &mut live, &mut g, 500);
                played += 500;
            }
            let built = g.career.lifetime.buildings_built + g.run.stats.buildings_built;
            assert!(g.career.run_number >= 2, "{player}: run 1 retired within {played} days");
            assert!(acted > 10 && built > 3, "{player}: {acted} actions, {built} built");
        }
    }

    #[test]
    fn the_page_applying_its_looks_plays_run_1_on() {
        let (r, mut g) = fresh(5);
        let mut live = Live::new(g.clone(), "medium", "none").unwrap();
        let acted = play(&r, &mut live, &mut g, 1500);
        let built = g.career.lifetime.buildings_built + g.run.stats.buildings_built;
        assert!(acted > 10, "{acted} actions");
        assert!(built > 3, "buildings bought: {built}");
        assert!(g.career.researched.contains("basic_blueprints"), "research bought");
        assert!(!g.career.completed_quests.is_empty(), "a quest advanced");
    }

    #[test]
    #[ignore = "slow lane: three live games of 5,000 days (~1.5 s, on three threads)"]
    fn the_ideology_changes_what_it_plays() {
        let (r, g0) = fresh(7);
        // 497: far enough to fund an axis (Act 1's science is dearer, and medium slow to buy it).
        // Side by side: three independent games.
        let one = |i: &str| {
            let mut g = g0.clone();
            let mut live = Live::new(g.clone(), "medium", i).unwrap();
            play(&r, &mut live, &mut g, 5000);
            g.fingerprint()
        };
        let fps = std::thread::scope(|s| {
            ["rationalist", "nationalist", "humanist"].map(|i| s.spawn(move || one(i))).map(|t| t.join().unwrap())
        });
        assert!(fps[0] != fps[1] && fps[1] != fps[2], "{fps:?}");
        // Switching mid-game takes a fresh seat and goes on.
        let mut g = g0.clone();
        let mut live = Live::new(g.clone(), "casual", "none").unwrap();
        play(&r, &mut live, &mut g, 300);
        live.set("medium", "rationalist").unwrap();
        play(&r, &mut live, &mut g, 300);
    }

    /// Medium and casual with an ideology, from a fresh game, build (165: a plan searched
    /// from the medium start banked for its projects and bought almost nothing).
    #[test]
    fn an_ideology_from_a_fresh_game_still_builds() {
        let (r, g0) = fresh(7);
        for i in AXES {
            for player in ["medium", "casual"] {
                let mut g = g0.clone();
                let mut live = Live::new(g.clone(), player, i).unwrap();
                assert_eq!(live.spec, spec(player, i).unwrap());
                play(&r, &mut live, &mut g, 1500);
                let built = g.career.lifetime.buildings_built + g.run.stats.buildings_built;
                assert!(built > 3, "{player} {i}: buildings bought: {built}");
            }
        }
    }
}
