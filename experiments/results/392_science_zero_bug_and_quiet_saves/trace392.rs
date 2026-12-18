// 392's trace: replays a play log and dumps Science each day from tick FROM. Kept as text:
// copy to crates/hh-sim/examples/, then `cargo build --release -p hh-sim --example trace392`
// and `target/release/examples/trace392.exe LOG.jsonl FROM`.
use hh_core::Session;
use hh_sim::playlog::Log;

fn main() {
    let path = std::env::args().nth(1).expect("log path");
    let from: u64 = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(0);
    let text = std::fs::read_to_string(&path).unwrap();
    let log = Log::parse(&text).unwrap();
    let mut s = Session::new(&log.config, log.seed, log.scenario.as_ref()).unwrap();
    let mut i = 0usize;
    loop {
        while i < log.actions.len() && log.actions[i].tick == s.state.tick {
            if let Err(e) = s.apply(&log.actions[i].action) {
                println!("action {i} at {} failed: {e}", s.state.tick);
            }
            i += 1;
        }
        let g = &s.state;
        if g.tick >= from {
            let sci = g.run.resources.get("science").copied().unwrap_or_default();
            println!(
                "tick {} run {} day {} science {} funnel {} research {:?}",
                g.tick, g.career.run_number, g.run.day, sci, g.saga.earth_tech.funnel, g.run.research
            );
            println!("  lab {:?}", g.run.buildings.get("research_lab"));
            for (res, m) in &g.run.today.flows {
                if res.contains("science") || res.contains("earth_tech") {
                    for (src, f) in m {
                        println!("  flow {res} {src}: +{} -{}", f.produced, f.consumed);
                    }
                }
            }
            for (k, sh) in &g.run.today.shorts {
                println!("  short {k}: {sh:?}");
            }
            if let Some(l) = g.run.today.lines.get(&0) {
                println!("  prog0 lines {l:?}");
            }
            let v = s.rules.view(g);
            for r in v.resources.iter().filter(|r| r.id == "science") {
                println!("  view per_day {} change {} overflow {} unmet {}", r.per_day, r.change_per_day, r.overflow, r.unmet);
            }
            match v.breakdown.iter().find(|b| b.resource == "science") {
                None => println!("  breakdown: none (Nothing moved it)"),
                Some(b) => {
                    for x in &b.rows {
                        println!(
                            "  breakdown {} [{}]: day +{} -{}, avg +{} -{}",
                            x.label, x.source, x.produced, x.consumed, x.avg_produced, x.avg_consumed
                        );
                    }
                }
            }
        }
        if g.tick >= log.last_tick && i >= log.actions.len() {
            break;
        }
        s.advance(1);
    }
    println!("fingerprint {} log {:?}", s.state.fingerprint(), log.last_fingerprint);
}
