//! `handsoff`: how far the best known loadout carries a run with no hand on
//! it. Its programs are data: [`LOADOUT`] (`configs/sim/handsoff_loadout.txt`,
//! the form in [`super::loadout`]), updated when the rules or the best
//! loadout change.
//!
//! Its first runs, every run until `if` opens and that one (049), are the
//! author's (with its knobs), with one hand of its own: it buys Programming, then
//! Conditional Logic, the research that opens `if`, which the author never buys.
//! The loadout guards
//! with `if`. From the next run
//! on, at each reset it puts the loadout's tabs in their programs through the
//! library, as a player keeping them would (written and saved as
//! `hands-off N` the first time, loaded after), and seats processors by the
//! loadout's `seat` line. Its only other hand move is a
//! stale-run retirement: once the run has bought nothing (building, research
//! or land) for `stale_days` days, it retires (no reading says a run
//! is stale since 431 removed Days since a purchase, so no loadout line does).
//! docs/agents.md says the same; docs/experiments.md has the measure.

use hh_core::state::Amount;
use hh_core::{Action, Fx};

use super::author::{self, Author};
use super::loadout::{self, Loadout};
use super::{Agent, Knobs, Player};

/// The loadout it plays (built in, so the native and wasm players match).
pub const LOADOUT: &str = include_str!("../../../../configs/sim/handsoff_loadout.txt");

/// The author's knobs (its first runs), how often it looks afterwards, and
/// the stale-run retirement's days (`stale_days`, shared with the author).
pub fn knobs() -> Vec<&'static str> {
    let mut k = author::KNOBS.to_vec();
    k.push("every");
    k
}

/// The library name a tab's lines are saved under.
fn slot_name(tab: usize) -> String {
    format!("hands-off {}", tab + 1)
}

pub struct HandsOff {
    author: Author,
    loadout: Loadout,
    /// The loadout's file, for a refused tab's message.
    path: String,
    /// The run `if` first opened in, and the run last loaded, each as (timeline, run): run
    /// numbers start over in a new timeline.
    first_run: Option<(u32, u32)>,
    loaded_run: (u32, u32),
    stale_days: u64,
    every: u64,
    /// What it has bought this run (buildings owned and research done, and
    /// the land price, which rises with each land bought) and the day that
    /// last changed: the stale-run retirement's clock.
    bought: ((u32, Fx), u64),
}

impl HandsOff {
    /// `file` is another loadout to play, as `(path, text)` (the native-only
    /// `loadout=<path>` knob, [`super::build`]); `None` plays [`LOADOUT`].
    pub fn new(k: &Knobs, file: Option<(&str, &str)>) -> Result<Self, String> {
        let (path, text) = file.unwrap_or(("configs/sim/handsoff_loadout.txt", LOADOUT));
        let mut loadout = loadout::parse(text).map_err(|e| format!("{path}: {e}"))?;
        // 328: `var_<name>=N` knobs (a loadout search's axes) set the file's variables.
        for (k, v) in &k.0 {
            if let Some(name) = k.strip_prefix("var_") {
                let name = name.to_uppercase();
                let x = loadout
                    .variables
                    .iter_mut()
                    .find(|(n, _)| *n == name)
                    .ok_or_else(|| format!("{path}: knob {k}: the loadout gives no {name}"))?;
                x.1 = Fx::from_int(*v);
            }
        }
        // Its runs before `if` are the expert's at medium's looks, committed to the default
        // axis (221: the medium tier is the generalist, but this loadout needs the Blueprint
        // Archive the expert finishes in run 1). A knob given wins over these.
        let mut k = k.clone();
        let axis = super::SKILLED_AXIS;
        k.0.entry("min_gap".to_string()).or_insert(i64::from(super::MEDIUM_GAP));
        let mut author = super::expert_author(Some(axis), &k)?;
        author.strategies = super::strategy::File::built_in().career_runs(Some(axis));
        Ok(HandsOff {
            author,
            loadout,
            path: path.to_string(),
            first_run: None,
            loaded_run: (0, 0),
            stale_days: k.get("stale_days", 300).max(1) as u64,
            every: k.get("every", 10).max(1) as u64,
            bought: ((0, Fx::ZERO), 0),
        })
    }

    fn hands_off(&self, run: (u32, u32)) -> bool {
        self.first_run.is_some_and(|r| run != r)
    }

    /// This run as (timeline, run).
    fn run_key(p: &mut Player) -> (u32, u32) {
        let timeline = p.session().state.saga.timeline.as_ref().map_or(0, |t| t.number);
        (timeline, p.view().run)
    }

    /// A retirement this look began a hands-off run: its reset now, on its day 0 (326: at the
    /// next look, `every` days in, the load and seats broke the fixed program challenge, a
    /// program change after the first day, in every run a chosen retirement began).
    fn load_new_run(&mut self, p: &mut Player) {
        let run = Self::run_key(p);
        if self.hands_off(run) && self.loaded_run != run && p.view().day == 0 {
            self.bought = ((u32::MAX, Fx::ZERO), 0);
            self.loaded_run = run;
            self.load(p);
        }
    }

    /// The reset: each of the loadout's tabs into its program, then the seats.
    fn load(&mut self, p: &mut Player) {
        // 328: the file's variables, set before the tabs that name them.
        for (name, value) in &self.loadout.variables {
            // A refused variable would only show as its tab refused, below: say why here.
            if let Err(e) = p.apply(&hh_core::Action::SetVariable { name: name.clone(), value: *value }) {
                panic!("loadout variable {name} refused: {e}");
            }
        }
        for (tab, entries) in &self.loadout.programs {
            let _ = p.put_program(*tab as u32, entries.clone(), Some(&slot_name(*tab)));
            // A tab the game refused would sit empty every run and the read
            // mean nothing: never silently.
            let held = p.view().programs.get(*tab).is_some_and(|x| x.entries == *entries);
            assert!(held, "{}: Program {} refused at run {}", self.path, tab + 1, p.view().run);
        }
        let v = p.view();
        let n = v.programs.len();
        let mut want = vec![0u32; n];
        let mut left = v.processors;
        for &(t, a) in self.loadout.seat.iter().filter(|(t, _)| *t < n) {
            let k = match a {
                Amount::All => left,
                Amount::N(k) => k.min(left),
            };
            want[t] += k;
            left -= k;
        }
        let cur: Vec<u32> = v.programs.iter().map(|p| p.processors).collect();
        p.set_seats(&cur, &want[..n]);
    }
}

impl Agent for HandsOff {
    fn act(&mut self, p: &mut Player) {
        let run = Self::run_key(p);
        let v = p.view();
        // The loadout guards with `if`: the author plays every run until
        // `if` opens (`builder::learn_if` buys it, for good), and that run.
        if v.if_open {
            self.first_run.get_or_insert(run);
        }
        if !self.hands_off(run) {
            self.author.act(p);
            if !p.view().if_open {
                super::builder::learn_if(p);
            }
            // The author retired the `if` run: the next run is hands-off from its day 0.
            self.load_new_run(p);
            return;
        }
        if self.loaded_run == run {
            // The stale-run retirement.
            let owned =
                v.buildings.iter().map(|b| b.owned).sum::<u32>() + v.research.iter().filter(|r| r.done).count() as u32;
            let have = (owned, v.land_price);
            if have != self.bought.0 {
                self.bought = (have, v.day);
            } else if v.day.saturating_sub(self.bought.1) >= self.stale_days && p.apply(&Action::Retire).is_ok() {
                self.load_new_run(p);
            }
            return;
        }
        self.bought = ((u32::MAX, Fx::ZERO), v.day);
        self.loaded_run = run;
        self.load(p);
    }

    fn next_look(&mut self, p: &mut Player) -> u64 {
        if self.hands_off(Self::run_key(p)) {
            self.every
        } else {
            self.author.next_look(p)
        }
    }

    fn note(&self) -> String {
        if self.loaded_run != (0, 0) {
            let tabs: Vec<String> =
                self.loadout.programs.iter().map(|(t, e)| format!("{}: {} lines", t + 1, e.len())).collect();
            format!("hands off: loadout tabs {}", tabs.join(", "))
        } else {
            self.author.note()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped loadout reads, and every tab fits a program.
    #[test]
    fn the_loadout_reads() {
        let l = loadout::parse(LOADOUT).unwrap();
        assert!(!l.programs.is_empty());
        let cfg = crate::test_config();
        let s = hh_core::Session::new(&cfg, 1, None).unwrap();
        let v = s.rules.view(&s.state);
        for (t, e) in &l.programs {
            assert!(*t < v.programs.len(), "tab {}", t + 1);
            assert!(e.len() <= v.max_program_lines, "tab {}: {} lines", t + 1, e.len());
        }
    }

    /// `loadout=<path>` plays a file; a missing or bad one is a build error.
    #[test]
    fn the_loadout_knob_reads_a_file() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let good = format!(
            "handsoff:loadout={root}/experiments/results/060_loadout_exploration/loadouts/L3_one_tab.txt,every=5"
        );
        assert!(super::super::build(&good, 1).is_ok());
        let missing = format!("handsoff:loadout={root}/no_such_loadout.txt");
        assert!(super::super::build(&missing, 1).err().unwrap().contains("no_such_loadout.txt"));
        assert!(super::super::build("author:loadout=x.txt", 1).is_err());
    }
}
