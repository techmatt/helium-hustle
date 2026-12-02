//! An adversary's life in one sim career (155): each day's speculator pressure and
//! speculator count, beside the Attention the rules-53 formula (1 per unit launched, 0.5 a
//! day lost, present at 500) would have reached on the same launches. Prints the
//! first day each reaches its first arrival, and a sample line every 100 days.
//! Since 162 (rules 55) pressure comes from credits earned, not cargo: the `launched` and
//! `old` columns, read back from the pressure, are credits × `speculator_per_credit`, not
//! cargo; `trace --at` prints the adversary lines for a current read.
//! `cargo run --release -p hh-sim --example adversary_probe -- [agent] [seed] [retirements]`
use hh_core::modules::attention;
use hh_core::record::Session;
use hh_core::{Config, Fx};
use hh_sim::agents::{self, Player};
use hh_sim::career::{drive, Watch};

struct Probe {
    retirements: u32,
    old: Fx,
    cargo_seen: Fx,
    last: Fx,
    decay: Fx,
    old_first: Option<(u32, u64)>,
    new_first: Option<(u32, u64)>,
    max_count: u32,
}

impl Watch for Probe {
    fn before(&mut self, _p: &mut Player) {}
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        s.advance(1);
        let g = &s.state;
        // Today's cargo, read back from the pressure: decay first, then the day's launches.
        let p = attention::pressure(g, attention::SPECULATORS);
        let d = self.decay;
        let today = (p - (self.last - self.last * d)).max(Fx::ZERO);
        self.last = p;
        self.cargo_seen += today;
        let sold = self.cargo_seen;
        self.old = (self.old + today - Fx::parse("0.5").unwrap()).max(Fx::ZERO);
        let (run, day) = (g.career.run_number, g.run.day);
        if self.old_first.is_none() && self.old >= Fx::from_int(500) {
            self.old_first = Some((run, day));
        }
        let n = attention::count(g, attention::SPECULATORS);
        self.max_count = self.max_count.max(n);
        if self.new_first.is_none() && n > 0 {
            self.new_first = Some((run, day));
        }
        if day % 100 == 0 {
            println!(
                "run {run} day {day:>5}: launched {:>10.0} old {:>8.1} | pressure {:>8.1} speculators {n}",
                sold.to_f64(),
                self.old.to_f64(),
                attention::pressure(g, attention::SPECULATORS).to_f64()
            );
        }
        Ok(())
    }
    fn done(&self, s: &Session) -> bool {
        s.state.career.retirements >= self.retirements
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let medium = agents::medium(Some(agents::SKILLED_AXIS));
    let agent = a.first().map_or(medium.as_str(), |s| s.as_str());
    let seed: u64 = a.get(1).map_or(3200, |s| s.parse().unwrap());
    let retirements: u32 = a.get(2).map_or(3, |s| s.parse().unwrap());
    let text = std::fs::read_to_string("configs/baseline.json").unwrap();
    let c = Config::from_json(&text).unwrap();
    let j: serde_json::Value = serde_json::from_str(&text).unwrap();
    let decay = Fx::parse(j["modules"]["attention"]["params"]["speculator_decay"].as_str().unwrap()).unwrap();
    let ms = hh_sim::milestones::Milestones::from_json(&std::fs::read_to_string("configs/sim/milestones.json").unwrap()).unwrap();
    let mut s = Session::new(&c, seed, None).unwrap();
    let mut ag = agents::build(agent, seed, &ms).unwrap();
    let mut w = Probe { retirements, old: Fx::ZERO, cargo_seen: Fx::ZERO, last: Fx::ZERO, decay, old_first: None, new_first: None, max_count: 0 };
    drive(&mut s, ag.as_mut(), 60_000, &mut w).unwrap();
    println!("old first present (run, day): {:?}; new first speculator: {:?}; most speculators at once: {}", w.old_first, w.new_first, w.max_count);
}
