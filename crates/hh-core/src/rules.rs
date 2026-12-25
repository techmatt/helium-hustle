//! The engine: a config compiled into its modules' params. Time advances only
//! through [`Rules::advance`] (N ticks, 1 tick = 1 in-game day); player actions
//! apply between ticks through [`Rules::apply`].

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::action::Action;
use crate::config::Config;
use crate::content::content;
use crate::modules::{self, *};
use crate::rng::Stream;
use crate::scenario::Scenario;
use crate::state::{Career, GameState, Run};
use crate::view::View;

#[derive(Clone)]
pub struct Rules {
    /// Shared with every game it starts and every copy of it (`Session::fork`),
    /// so neither copies the config.
    pub config: Arc<Config>,
    pub config_hash: String,
    /// Every module's params (shared by copies, as the config).
    pub(crate) p: Arc<modules::Params>,
}

impl Rules {
    pub fn new(config: &Config) -> Result<Rules, String> {
        config.check()?;
        let p = modules::Params::new(|id| config.module(id).cloned())?;
        Ok(Rules { config: Arc::new(config.clone()), config_hash: config.hash(), p: Arc::new(p) })
    }

    /// The rules a state plays under (its embedded config).
    pub fn for_state(g: &GameState) -> Result<Rules, String> {
        Rules::new(&g.config)
    }

    /// A new game: run 1 of a fresh career, at tick 0.
    pub fn new_game(&self, seed: u64) -> GameState {
        let mut rng = BTreeMap::new();
        for (id, mc) in &self.config.modules {
            for &p in modules::rng_purposes(id, &mc.variant) {
                let fresh = rng.insert(p.to_string(), Stream::new(seed, p)).is_none();
                assert!(fresh, "rng purpose {p:?} declared twice");
            }
        }
        let mut g = GameState {
            seed,
            config: Arc::clone(&self.config),
            tick: 0,
            career: Career { run_number: 1, ..Career::default() },
            run: Run::default(),
            rng,
            cheated: false,
            accelerated: false,
            boost: None,
            cost_overrides: BTreeMap::new(),
            saga: Default::default(),
        };
        career::new_run(self, &mut g);
        g
    }

    /// A new game, then a scenario's starting state over it.
    pub fn start(&self, seed: u64, scenario: Option<&Scenario>) -> GameState {
        let mut g = self.new_game(seed);
        if let Some(s) = scenario {
            s.apply_to(self, &mut g);
        }
        g
    }

    /// Runs `n` ticks.
    pub fn advance(&self, g: &mut GameState, n: u64) {
        for _ in 0..n {
            // 376: playing on (Resume) commits a Cortex draft first. Here, not in `tick`:
            // the view's one-day peek leaves a draft open, so its rates count nothing of it.
            cortex::commit_draft(self, g);
            self.tick(g);
        }
    }

    /// One day, in this order (docs/rules/day.md).
    fn tick(&self, g: &mut GameState) {
        g.tick += 1;
        // 288: the Telescope's completion today (step 12 sets the reveal) ends Act 1's run.
        let act1 = career::act1(g);
        economy::fold_flow_average(self, g);
        g.run.today = Default::default();
        // The stock as the day begins: the day's rate is the day's change.
        let start = g.run.resources.clone();
        // Sandbox (`cheat.rs`) freezes boredom: no growth, no phase change, and its stock
        // put back, whatever moved it, before the day's rate is taken.
        let sandbox = g.run.sandbox;
        let sources = sandbox.then(|| g.run.boredom_sources.clone());
        if !sandbox {
            boredom::grow(self, g);
        }
        // Debug only: a no-op unless the cheat building was bought.
        crate::cheat::tick(g);
        programs::expire_overclocks(g);
        crate::modules::atlas::day(self, g);
        speculators::day(self, g);
        demand::update(self, g);
        // Programs are paid before buildings that take upkeep, from the stock
        // and what the upkeep-free buildings made today.
        let free_energy = economy::produce_free(self, g);
        // 306: ATLAS's Grid disruption drains energy before programs and upkeep pay.
        crate::modules::atlas::drain(g, free_energy);
        programs::run(self, g);
        economy::resolve(self, g, free_energy);
        projects::day(self, g);
        cortex::day(self, g);
        achievements::day(self, g);
        projects::drain(self, g);
        shipments::driver_day(self, g);
        shipments::tick(g);
        speculators::waves(self, g);
        // 271: Scout Study's science from the scouts alive, in the run's day (its rate, the
        // clamp) and before Earth Tech's day takes the funnel's share.
        if !g.saga.victory {
            earth_tech::scout_science(self, g);
        }
        if let Some(sources) = sources {
            crate::cheat::sandbox_hold(g, &start, sources);
        }
        programs::note_day_net(g, &start);
        economy::clamp(self, g);
        events::check(self, g);
        achievements::auto_research(self, g);
        achievements::check(self, g);
        if !sandbox {
            ideology::track(self, g);
        }
        cortex::promote(self, g);
        // 376: the career's unlocked set (the Programs editor's lists), before a retirement.
        career::note_unlocked(self, g);
        g.run.day += 1;
        if act1 && !career::act1(g) {
            // Act 1's end (288): Selene retires the run at once, no choice, Sandbox or not;
            // timeline 1 starts below, on the new run's first day, the gap not counted.
            career::retire_as(self, g, career::Ending::Act1End);
        } else if sandbox {
            g.run.sandbox_days += 1;
        } else if boredom::at_cap(self, g) {
            career::retire(self, g, true);
        } else if g.run.retire_asked {
            // A program's `retire` line (docs/rules/programs-verbs.md).
            career::retire(self, g, false);
        }
        timeline::tick(self, g);
        events::trim_activity(self, g);
    }

    /// Applies a player action between ticks. An `Err` leaves `g` untouched.
    pub fn apply(&self, g: &mut GameState, a: &Action) -> Result<(), String> {
        let mut h = g.clone();
        match a {
            Action::Buy { building } => economy::buy(self, &mut h, building),
            Action::Sell { building } => economy::sell(self, &mut h, building),
            Action::SetActive { building, active } => economy::set_active(&mut h, building, *active),
            Action::BuyLand => economy::buy_land(self, &mut h),
            Action::SetProgram { program, entries } => programs::set_program(self, &mut h, *program, entries),
            Action::EditProgram { program, entries, from } => {
                programs::edit_program(self, &mut h, *program, entries, from)
            }
            Action::RestartProgram { program } => programs::restart(&mut h, *program),
            Action::UndoClear { program, at } => programs::undo_clear(self, &mut h, *program, *at),
            Action::SetProgramDraft { program, draft } => programs::set_draft(&mut h, *program, *draft),
            Action::SetProcessors { program, processors } => programs::set_processors(&mut h, *program, *processors),
            Action::SetVariable { name, value } => programs::variables::set_variable(self, &mut h, name, value),
            Action::SetVariableType { name, kind } => programs::variables::set_type(self, &mut h, name, *kind),
            Action::RemoveVariable { name } => programs::variables::remove_variable(&mut h, name),
            Action::SaveLoadout { program, slot, name } => programs::save_loadout(self, &mut h, *program, *slot, name),
            Action::LoadLoadout { loadout, program } => programs::load_loadout(self, &mut h, *loadout, *program),
            Action::RenameLoadout { loadout, name } => programs::rename_loadout(self, &mut h, *loadout, name),
            Action::DeleteLoadout { loadout } => programs::delete_loadout(&mut h, *loadout),
            Action::ImportLibrary { library } => programs::import_library(self, &mut h, library),
            Action::SetPadGood { pad, good } => shipments::set_pad_good(self, &mut h, *pad, good.as_deref()),
            Action::SetMassDriverGood { good } => shipments::set_driver_good(self, &mut h, good.as_deref()),
            Action::SetPadPaused { pad, paused } => shipments::set_pad_paused(&mut h, *pad, *paused),
            Action::Launch { pad } => shipments::launch_action(self, &mut h, *pad),
            Action::SetLoadingPriority { goods } => shipments::set_loading_priority(self, &mut h, goods),
            Action::Research { research } => research::buy(self, &mut h, research),
            Action::SetProjectRate { project, resource, rate } => {
                projects::set_rate(self, &mut h, project, resource, *rate)
            }
            Action::SetExcessFunding { on } => {
                projects::set_excess(&mut h, *on);
                Ok(())
            }
            Action::SetAtlasShare { percent } => crate::modules::atlas::set_share(&mut h, *percent),
            Action::Retire => career::retire_action(self, &mut h),
            Action::Cheat { cheat } => crate::cheat::apply(self, &mut h, cheat),
            Action::SetEarthTechFunnel { percent } => earth_tech::set_funnel(self, &mut h, *percent),
            Action::SetEarthTechTrack { track, on } => earth_tech::set_track(self, &mut h, track, *on),
            Action::EarthTechPick { upgrade, part } => earth_tech::pick(self, &mut h, upgrade, part),
            Action::SetStartup { loadout } => programs::set_startup(&mut h, *loadout),
            Action::Deposit { resource } => timeline::deposit(&mut h, resource),
            Action::BeginSuperTimeline => timeline::begin_super(self, &mut h),
            Action::CortexAdd { node, part } => cortex::add(self, &mut h, node, *part),
            Action::CortexRemove { node } => cortex::remove(self, &mut h, node),
            Action::CortexLearn { theorem } => cortex::learn(self, &mut h, theorem),
            Action::CortexUnlearn { theorem } => cortex::unlearn(self, &mut h, theorem),
            Action::CortexRespec => cortex::respec(&mut h),
            Action::CortexDraft => cortex::open_draft(&mut h),
            Action::SaveTalents { slot, name, plan } => cortex::save_setup(self, &mut h, *slot, name, plan.as_ref()),
            Action::LoadTalents { setup } => cortex::load_setup(self, &mut h, *setup),
            Action::RenameTalents { setup, name } => cortex::rename_setup(self, &mut h, *setup, name),
            Action::DeleteTalents { setup } => cortex::delete_setup(&mut h, *setup),
            Action::ImportTalents { talents } => cortex::import_setups(self, &mut h, talents),
            Action::SetAutoResearch { research, on } => achievements::set_auto(self, &mut h, research, *on),
        }?;
        // 282: the fixed program challenge (achievements.md).
        // 492: blank lines alone are neither an edit nor an order.
        let blanks = programs::blanks_only(g, a);
        if !blanks && achievements::touches_program(a, h.run.day) {
            h.run.program_touched = true;
        }
        // 376: opening a Cortex draft is the client's bookkeeping, not an order; so is 398's
        // Text draft flag.
        if !blanks && !matches!(a, Action::Cheat { .. } | Action::CortexDraft | Action::SetProgramDraft { .. }) {
            h.run.last_order = Some(h.run.day);
        }
        events::trim_activity(self, &mut h);
        *g = h;
        Ok(())
    }

    /// Whether `a` would apply now (tests and debugging: it applies to a copy; the
    /// view uses each module's blocker functions instead).
    pub fn is_legal(&self, g: &GameState, a: &Action) -> bool {
        self.apply(&mut g.clone(), a).is_ok()
    }

    pub fn view(&self, g: &GameState) -> View {
        crate::view::build(self, g)
    }

    /// The sim players' view (docs/rulings/sim.md, *View*): the full view without the
    /// fields no sim player reads (`view::Shown`; reading one panics). Play on it is
    /// identical to play on [`Rules::view`].
    pub fn agent_view(&self, g: &GameState) -> View {
        crate::view::build_for(self, g, true, true)
    }

    /// [`agent_view`](Self::agent_view) with no day played on a copy (394: a sim player's
    /// speed knob, the generalist's `no_peek`): the resources' rates and Earth Tech's are the
    /// last played day's, read from the state (`view::stock::resources_played`), and
    /// `retires_next` is false. Every other field is the same. Play on it is not identical.
    pub fn agent_view_no_peek(&self, g: &GameState) -> View {
        crate::view::build_for(self, g, true, false)
    }

    /// The state one day on, for the view's expected change per day.
    pub(crate) fn peek(&self, g: &GameState) -> GameState {
        let mut h = g.clone();
        self.tick(&mut h);
        h
    }

    /// [`peek`](Self::peek) with the swarm held off for the day: no arrival and no wave,
    /// so no fall. The view's rates on a day a fall ends (the arrival's eve, a losing
    /// wave's) are the run's own day, not a new timeline's first (234).
    pub(crate) fn peek_held(&self, g: &GameState) -> GameState {
        let mut h = g.clone();
        if let Some(t) = h.saga.timeline.as_mut() {
            if t.battle.begun {
                t.battle.next = None;
            } else {
                // No scout wave either: the real day has none at the arrival (`d < arrival`).
                t.swarm.next_wave = t.swarm.next_wave.max(t.arrival);
                t.arrival = u64::MAX;
            }
        }
        self.tick(&mut h);
        h
    }

    /// A save from before the demand level (483) loads with no markets: this starts them, and
    /// the waves, as a new run's. A state with markets is left alone.
    pub fn start_missing_markets(&self, g: &mut GameState) {
        if g.run.markets.is_empty() {
            demand::init(self, g);
            speculators::init(self, g);
        }
    }

    /// A state fits these rules: its config is this one and it holds every
    /// content resource and declared RNG stream.
    pub fn check_state(&self, g: &GameState) -> Result<(), String> {
        if *g.config != *self.config {
            return Err("state: its config differs from the rules'".into());
        }
        for r in &content().resources {
            if !g.run.resources.contains_key(&r.id) {
                return Err(format!("state: missing resource {:?}", r.id));
            }
        }
        for (id, mc) in &self.config.modules {
            for p in modules::rng_purposes(id, &mc.variant) {
                if !g.rng.contains_key(*p) {
                    return Err(format!("state: missing rng stream {p:?}"));
                }
            }
        }
        Ok(())
    }
}
