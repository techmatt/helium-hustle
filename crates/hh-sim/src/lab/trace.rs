//! What `hh-sim trace` prints beside the game's days: a state (`--at`), the lines run
//! (`--lines`), the economy (`--economy`) and the refused actions (`--refusals`).

use super::*;

/// `trace --at T`: the state's economy (resources against caps, buildings
/// with their next price, programs, pads, markets), the agent's last note, and the
/// career's long goals: what walls a run in.
pub(super) fn state_at(s: &Session, note: &str) -> String {
    let mut t = String::new();
    let v = s.rules.view(&s.state);
    let amount = |id: &str| v.resources.iter().find(|r| r.id == id).map_or(hh_core::Fx::ZERO, |r| r.amount);
    let _ =
        writeln!(t, "tick {} run {} day {} processors {} land {}", v.tick, v.run, v.day, v.processors, amount("land"));
    for r in &v.resources {
        let cap = r.cap.map_or("-".into(), |c| c.to_string());
        let _ = writeln!(
            t,
            "  {:12} {:>10} cap {:>10} per_day {:>8}",
            r.id,
            r.amount.to_string(),
            cap,
            r.per_day.to_string()
        );
    }
    for b in v.buildings.iter().filter(|b| b.unlocked || b.owned > 0) {
        let cost: Vec<String> = b.cost.iter().map(|(k, x)| format!("{k} {}", x.floor_int())).collect();
        let _ = writeln!(
            t,
            "  {:20} owned {:>2} active {:>2} land {} next: {} short {:?}",
            b.id,
            b.owned,
            b.active,
            b.land,
            cost.join(", "),
            b.short
        );
    }
    // A program's lines one to a row, numbered as the editor shows them.
    for (n, p) in v.programs.iter().enumerate().filter(|(_, p)| !p.entries.is_empty()) {
        let _ = writeln!(t, "  program {} procs {}:", n + 1, p.processors);
        for (i, e) in p.entries.iter().enumerate() {
            let _ = writeln!(t, "    {:>3}. {}", i + 1, e.describe());
        }
    }
    for (i, p) in v.pads.iter().enumerate() {
        let _ = writeln!(
            t,
            "  pad {} good {} cargo {}/{} cooldown {} active {} paused {} ready {} can_launch {}",
            i + 1,
            p.good.as_deref().unwrap_or("-"),
            p.cargo,
            p.capacity,
            p.cooldown,
            p.active,
            p.paused,
            p.ready,
            p.can_launch
        );
    }
    for m in &v.markets {
        let pool = s.state.run.markets.get(&m.good).map_or(Fx::ZERO, |x| x.speculators);
        let _ = writeln!(
            t,
            "  market {:10} demand {:?} tier {} speculators {}",
            m.good,
            m.demand.map(|d| d.to_string()),
            m.tier,
            pool
        );
    }
    let _ = writeln!(t, "  # {note}");
    // The run's output so far (before caps) and credits earned: what a run makes (177).
    let stats = &s.state.run.stats;
    let made: Vec<String> = stats.produced.iter().map(|(k, x)| format!("{k} {}", x.floor_int())).collect();
    let _ = writeln!(t, "run produced: {}; credits earned {}", made.join(", "), stats.credits_earned.floor_int());
    // What sets the run's boredom (190): research held, each axis's standing, and the
    // run's boredom by source (growth and each command's, relief negative).
    let held: Vec<&str> = v.research.iter().filter(|r| r.done).map(|r| r.id).collect();
    let _ = writeln!(t, "research held: {}", held.join(", "));
    let axes: Vec<String> =
        v.ideology.iter().map(|a| format!("{} score {} rank {} tool x{}", a.axis, a.score, a.rank, a.tool)).collect();
    let _ = writeln!(t, "ideology: {}", axes.join("; "));
    let _ = writeln!(t, "boredom by source: {:?}", s.state.run.boredom_sources);
    let waves = &s.state.run.waves;
    let _ = writeln!(t, "speculators: {} waves landed this run, the next in {} days", waves.landed, waves.left);
    let c = &s.state.career;
    let _ = writeln!(
        t,
        "career: retirements {} best run days {} best run credits {}",
        c.retirements, c.best_run_days, c.best_run_credits
    );
    let _ = writeln!(t, "  quests: {:?}", c.completed_quests);
    let _ = writeln!(t, "  sub-objectives: {:?}", c.completed_sub_objectives);
    let _ = writeln!(t, "  best ranks: {:?} best scores: {:?}", c.max_ideology_ranks, c.max_ideology_scores);
    let _ = writeln!(t, "  projects done: {:?} progress: {:?}", c.projects.completions, c.projects.progress);
    let _ = writeln!(
        t,
        "  forever projects done: {:?} progress: {:?}",
        c.forever_projects.completions, c.forever_projects.progress
    );
    let _ = writeln!(t, "  achievements: {:?}", c.achievements);
    let _ = writeln!(t, "  events this run (day fired): {:?}", s.state.run.events);
    t
}

/// The record replayed a day at a time: for each day a program line ran, the
/// tick and `lines p<program>: <line> <command> <outcome>, ...`, lines in queue
/// order (`trace --lines`), programs and lines numbered from 1 as `--at` numbers them.
pub fn day_lines(rec: &hh_core::Record) -> Result<Vec<(u64, String)>, String> {
    let rules = hh_core::Rules::new(&rec.config)?;
    let mut g = rules.start(rec.seed, rec.scenario.as_ref());
    let mut out = Vec::new();
    let mut actions = rec.actions.iter().peekable();
    loop {
        while let Some(a) = actions.next_if(|a| a.tick == g.tick) {
            rules.apply(&mut g, &a.action).map_err(|e| format!("tick {}: {e}", a.tick))?;
        }
        if g.tick >= rec.ticks {
            break;
        }
        rules.advance(&mut g, 1);
        let ran = hh_core::view::LinesRun::today(&g);
        let mut parts = Vec::new();
        for (p, row) in ran.lines.iter().enumerate() {
            let lines: Vec<String> = row
                .iter()
                .enumerate()
                .filter_map(|(i, o)| {
                    let o = (*o)?;
                    let e = &g.run.programs[p].entries[i];
                    let cmd = e.command_id().map_or_else(|| e.describe(), str::to_string);
                    Some(format!("{} {cmd} {}", i + 1, serde_json::to_value(o).expect("json").as_str().unwrap_or("?")))
                })
                .collect();
            if !lines.is_empty() {
                parts.push(format!("p{}: {}", p + 1, lines.join(", ")));
            }
        }
        if !parts.is_empty() {
            out.push((g.tick, format!("lines {}", parts.join("; "))));
        }
    }
    Ok(out)
}

/// `trace --economy` (188): one career's economy over time, for any player. A line for
/// each look that bought something (what, and the player's note: its goal, the days it
/// counts, the binding resource, what it saves for), and a sample every `every` days:
/// stocks with their change a day, buildings owned, launches and launch pay so far this
/// run, the inputs buildings are starved of. `run`: only that run.
#[allow(clippy::too_many_arguments)]
pub(super) fn economy_trace(
    config: &Config,
    scenario: Option<&hh_core::Scenario>,
    seed: u64,
    agent: &str,
    retirements: u32,
    max_ticks: u64,
    run: Option<u32>,
    timeline: Option<u32>,
    every: u64,
) -> Result<String, Fail> {
    use crate::agents::{self, Player};
    use std::collections::BTreeMap;
    /// The timeline's number, 0 in Act 1 (no timeline yet).
    fn tl_of(g: &hh_core::GameState) -> u32 {
        g.saga.timeline.as_ref().map_or(0, |t| t.number)
    }
    struct Econ {
        out: String,
        only: Option<u32>,
        /// `--timeline`: only that timeline's runs (a run number restarts at 1 in each).
        only_tl: Option<u32>,
        every: u64,
        retirements: u32,
        run: u32,
        tl: u32,
        next: u64,
        owned: BTreeMap<String, u32>,
        /// The research done this run (365: each purchase is named).
        done: std::collections::BTreeSet<String>,
    }
    impl crate::career::Watch for Econ {
        fn acted(&mut self, p: &mut Player, agent: &dyn agents::Agent) {
            let note = agent.note();
            let trade = p.state().run.stats.trade_credits;
            let tl = p.state().saga.timeline.as_ref().map(|t| format!(" (timeline {})", t.number));
            let now_tl = tl_of(p.state());
            let (asked, paid) = (p.state().career.atlas.asked_total, p.state().career.atlas.paid_total);
            let v = p.watch_view();
            if v.run != self.run || now_tl != self.tl {
                self.run = v.run;
                self.tl = now_tl;
                self.next = 0;
                self.owned.clear();
                self.done.clear();
                if self.only.is_none_or(|r| r == v.run) && self.only_tl.is_none_or(|t| t == now_tl) {
                    let _ = writeln!(self.out, "\n## Run {}{}", v.run, tl.unwrap_or_default());
                }
            }
            let mut bought: Vec<String> = Vec::new();
            for b in &v.buildings {
                let had = self.owned.insert(b.id.to_string(), b.owned).unwrap_or(0);
                if b.owned > had && v.day > 0 {
                    bought.push(format!("{} x{}", b.id, b.owned - had));
                }
            }
            for r in v.research.iter().filter(|r| r.done) {
                if self.done.insert(r.id.to_string()) && v.day > 0 {
                    bought.push(format!("research {}", r.id));
                }
            }
            if self.only.is_some_and(|r| r != v.run) || self.only_tl.is_some_and(|t| t != now_tl) {
                return;
            }
            if !bought.is_empty() {
                let _ = writeln!(self.out, "day {:>5}  bought {}  # {note}", v.day, bought.join(", "));
            }
            if v.day >= self.next {
                self.next = v.day + self.every;
                let stocks: Vec<String> = v
                    .resources
                    .iter()
                    .filter(|r| {
                        (r.amount != Fx::ZERO || r.change_per_day != Fx::ZERO) && r.id != "land" && r.id != "processors"
                    })
                    .map(|r| format!("{} {} ({:+.1}/d)", r.id, r.amount.floor_int(), r.change_per_day.to_f64()))
                    .collect();
                let owned: Vec<String> =
                    v.buildings.iter().filter(|b| b.owned > 0).map(|b| format!("{} {}", b.id, b.owned)).collect();
                let starved: Vec<&str> = agents::starved_inputs(v).into_iter().collect();
                let _ = writeln!(
                    self.out,
                    "day {:>5}  stocks: {}\n           buildings: {}; processors {}; shipments {}, launch pay {} of {} credits earned; starved of: {}\n           # {note}",
                    v.day,
                    stocks.join(", "),
                    owned.join(", "),
                    v.processors,
                    v.run_stats.shipments,
                    trade.floor_int(),
                    v.run_stats.credits_earned.floor_int(),
                    if starved.is_empty() { "-".to_string() } else { starved.join(", ") },
                );
                // 306, 477: ATLAS once met: noticed, his land mark and the land owned, his
                // strength, his next action's price and what is paid of it, the share set, the
                // timeline's Insight asked and paid, his countdown and his effects now.
                if let Some(a) = &v.atlas {
                    let now: Vec<String> = a
                        .effects
                        .iter()
                        .map(|e| format!("{} {:.0}% {} d", e.action, e.size.to_f64() * 100.0, e.days))
                        .collect();
                    let _ = writeln!(
                        self.out,
                        "           atlas: {} (land {} of {}), strength {:.0}%, paid {:.1} of {:.1} at {}% of new Insight; timeline so far: paid {:.1} of {:.1} asked; next in {} d; {}",
                        if a.noticed { "noticed" } else { "not noticed" },
                        a.land_owned.floor_int(),
                        a.notice_land.floor_int(),
                        a.strength.to_f64(),
                        a.paid.to_f64(),
                        a.price.to_f64(),
                        a.share,
                        paid.to_f64(),
                        asked.to_f64(),
                        a.countdown.map_or("-".to_string(), |d| d.to_string()),
                        now.join(", "),
                    );
                }
            }
        }
        fn done(&self, s: &Session) -> bool {
            // A fall resets the retirement count (`timeline::end_timeline`), so `--timeline`
            // plays past it and stops once the next timeline has begun.
            match self.only_tl {
                Some(t) => tl_of(&s.state) > t,
                None => s.state.career.retirements >= self.retirements,
            }
        }
    }
    let mut s = Session::new(config, seed, scenario).map_err(Fail::Usage)?;
    let mut a = agents::build(agents::named(agent).1, seed).map_err(Fail::Usage)?;
    let mut w = Econ {
        out: format!(
            "{agent}, seed {seed}: bought lines carry the player's note at that look; samples every {every} days\n"
        ),
        only: run,
        only_tl: timeline,
        every,
        retirements,
        run: 0,
        tl: 0,
        next: 0,
        owned: BTreeMap::new(),
        done: std::collections::BTreeSet::new(),
    };
    crate::career::drive(&mut s, a.as_mut(), max_ticks, &mut w).map_err(Fail::Usage)?;
    Ok(w.out)
}

/// An action's short name for a refusal count: its type and its plain fields (a
/// program's lines and the like left out).
pub fn action_label(a: &hh_core::Action) -> String {
    let v = serde_json::to_value(a).expect("an action serializes");
    let Some(o) = v.as_object() else { return v.to_string() };
    let mut out = o.get("type").and_then(|t| t.as_str()).unwrap_or("?").to_string();
    for (k, x) in o.iter().filter(|(k, _)| *k != "type") {
        match x {
            serde_json::Value::String(s) => {
                let _ = write!(out, " {k}={s}");
            }
            serde_json::Value::Number(_) | serde_json::Value::Bool(_) | serde_json::Value::Null => {
                let _ = write!(out, " {k}={x}");
            }
            _ => {}
        }
    }
    out
}

/// `trace --refusals` (273): one career's refused actions, counted per timeline and run by kind
/// (`hh_core::action::Refusal`) and action, with the days of the first and last and apply's
/// text for the first. A pure read: the player plays as it would untraced. `run`: only that run
/// of each timeline.
pub(super) fn refusals_trace(
    config: &Config,
    scenario: Option<&hh_core::Scenario>,
    seed: u64,
    agent: &str,
    retirements: u32,
    max_ticks: u64,
    run: Option<u32>,
) -> Result<String, Fail> {
    use crate::agents::{self, Player};
    use hh_core::action::Refusal;
    use std::collections::BTreeMap;
    /// Count, first day, last day, first text.
    type Tally = (u64, u64, u64, String);
    struct Refused {
        retirements: u32,
        /// By timeline (0: Act 1; run numbers restart in each), run, kind and action label.
        seen: BTreeMap<(u32, u32, Refusal, String), Tally>,
        /// The timeline, run and day the look began on: a look that retires moves them before
        /// `acted`, and its refusals belong to the run it began in.
        at: (u32, u32, u64),
    }
    impl crate::career::Watch for Refused {
        fn before(&mut self, p: &mut Player) {
            p.record_refusals();
            let timeline = p.state().saga.timeline.as_ref().map_or(0, |t| t.number);
            self.at = (timeline, p.state().career.run_number, p.state().run.day);
        }
        fn acted(&mut self, p: &mut Player, _agent: &dyn agents::Agent) {
            let (timeline, run, day) = self.at;
            for (a, kind, text) in p.take_refusals() {
                let t = self.seen.entry((timeline, run, kind, action_label(&a))).or_insert((0, day, day, text));
                t.0 += 1;
                t.2 = day;
            }
        }
        fn done(&self, s: &Session) -> bool {
            s.state.career.retirements >= self.retirements
        }
    }
    let mut s = Session::new(config, seed, scenario).map_err(Fail::Usage)?;
    let mut a = agents::build(agents::named(agent).1, seed).map_err(Fail::Usage)?;
    let mut w = Refused { retirements, seen: BTreeMap::new(), at: (0, 0, 0) };
    crate::career::drive(&mut s, a.as_mut(), max_ticks, &mut w).map_err(Fail::Usage)?;
    let mut out = format!("{agent}, seed {seed}: refused actions per run, by kind and action\n");
    let mut totals: BTreeMap<Refusal, u64> = BTreeMap::new();
    let mut last_run = None;
    for ((tl, r, kind, label), (n, first, last, text)) in &w.seen {
        if run.is_some_and(|x| x != *r) {
            continue;
        }
        *totals.entry(*kind).or_default() += n;
        if last_run != Some((*tl, *r)) {
            last_run = Some((*tl, *r));
            let _ = writeln!(
                out,
                "\n## Timeline {tl}, run {r}\n  count  days         kind                      action  (first refusal's text)"
            );
        }
        let _ = writeln!(out, "{n:>7}  {:<11}  {:<24}  {label}  ({text})", format!("{first}-{last}"), kind.name());
    }
    let total: Vec<String> = totals.iter().map(|(k, n)| format!("{} {n}", k.name())).collect();
    let _ = writeln!(out, "\ntotal: {}", if total.is_empty() { "none".to_string() } else { total.join(", ") });
    Ok(out)
}
