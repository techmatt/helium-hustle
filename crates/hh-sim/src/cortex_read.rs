//! `hh-sim cortex-read`: each Cortex talent's effect, read on a played state (266). The
//! generalist plays a career until the Cortex is open in a later timeline, after a
//! retirement; from that state each talent (every node, each split's part, each Grand
//! Theorem) is set alone as the active setup, prerequisites aside, and the state plays on
//! `--days` days with the programs as they stand (no player) beside a copy with no talent,
//! then both retire. A talent takes hold when a number its rule moves differs from the copy's:
//! in play (what the days made, or what the retirement did), or only in its rule (the system
//! isn't reached in the played state: listed so, never faked).

use std::collections::BTreeMap;

use hh_core::content::{content, NodeKind};
use hh_core::modules::{
    atlas, boredom, career, cortex, dream, earth_tech, economy, ideology, programs, projects, research, scouts,
    shipments, speculators,
};
use hh_core::state::CortexSetup;
use hh_core::{Action, Fx, GameState, Rules, Session};

use crate::career::{drive, Watch};
use crate::{agents, load_config, usage, Fail, BASELINE};

pub const USAGE: &str = "usage: hh-sim cortex-read [--seed S] [--player SPEC] [--days D] [--max-ticks T] [--config F]
  plays SPEC (default skilled) until the Cortex is open after a fall and a retirement, then reads
  every talent alone against no talent over D days (default 120) and a retirement";

/// Plays until the Cortex is open in a timeline after the first, a run after a retirement,
/// `day` days in.
struct Until {
    day: u64,
}

impl Watch for Until {
    fn done(&self, s: &Session) -> bool {
        let g = &s.state;
        g.saga.ended >= 1
            && cortex::unlocked(g)
            && g.saga.timeline.is_some()
            && g.career.retirements >= 1
            && g.run.day >= self.day
    }
}

/// Every talent: (id, its setup alone).
fn talents() -> Vec<(String, CortexSetup)> {
    let c = &content().cortex;
    let mut out = Vec::new();
    for n in &c.nodes {
        match n.kind {
            NodeKind::Split => {
                for k in 0..n.parts.len() as u32 {
                    let mut s = CortexSetup::default();
                    s.ranks.insert(n.id.clone(), 1);
                    s.picks.insert(n.id.clone(), k);
                    out.push((format!("{}#{k}", n.id), s));
                }
            }
            _ => {
                let mut s = CortexSetup::default();
                s.ranks.insert(n.id.clone(), n.ranks);
                out.push((n.id.clone(), s));
            }
        }
    }
    for t in &c.theorems {
        let mut s = CortexSetup::default();
        s.theorems.insert(t.id.clone());
        out.push((t.id.clone(), s));
    }
    out
}

type Numbers = BTreeMap<String, Fx>;

fn put(m: &mut Numbers, k: impl Into<String>, v: Fx) {
    m.insert(k.into(), v);
}

/// The rules' numbers a talent may move, read on the state as it stands.
fn rule_numbers(r: &Rules, g: &GameState) -> Numbers {
    let mut m = Numbers::new();
    let c = content();
    put(&mut m, "boredom cap", boredom::cap_value(r, g));
    put(&mut m, "boredom growth multiplier", boredom::multiplier(r, g));
    put(&mut m, "processors", g.amount("processors"));
    put(&mut m, "pad capacity", shipments::pad_capacity(r, g));
    put(&mut m, "land price", economy::land_price(r, g));
    put(&mut m, "storage cap (regolith)", economy::cap(r, g, "regolith").unwrap_or(Fx::ZERO));
    let ch = economy::base_changes(g);
    for b in ["battery", "proving_grounds"].into_iter().filter_map(|id| c.building(id)) {
        for (res, x) in ch.made(b) {
            put(&mut m, format!("made a day: {} {res}", b.name), economy::base_output(&ch, b, res, x));
        }
    }
    if let Some(b) = c.building("fabricator") {
        for (res, x) in &b.upkeep {
            put(&mut m, format!("upkeep: {} {res}", b.name), economy::base_upkeep(&ch, b, res, *x));
        }
    }
    let most = |id: &str| projects::max_rate(r, g, c.project(id).expect("a project"), "credits");
    put(&mut m, "most a project takes a day: credits", most("science_institute_grant"));
    for b in ["data_center", "solar_panel", "excavator"] {
        if let Some(b) = c.building(b) {
            let p = economy::price(r, g, b);
            put(&mut m, format!("price: {}", b.name), p.values().fold(Fx::ZERO, |a, x| a.saturating_add(*x)));
        }
    }
    put(&mut m, "energy upkeep factor", economy::upkeep_factor(r, g, "energy"));
    for res in ["energy", "regolith", "ice", "he3", "titanium", "circuits", "propellant", "science"] {
        put(&mut m, format!("output factor: {res}"), economy::resource_factor(r, g, res));
    }
    let mut science = Fx::ZERO;
    for item in &c.research {
        science = science.saturating_add(research::price(r, g, item));
    }
    put(&mut m, "research costs (all items)", science);
    for res in ["titanium", "science"] {
        let sum = c.projects.iter().fold(Fx::ZERO, |a, p| a.saturating_add(projects::cost(r, g, p, res)));
        put(&mut m, format!("project costs: {res}"), sum);
    }
    let cmd = |id: &str| c.command(id).expect("a command");
    let flow = |id: &str, costs: bool, res: &str| {
        let (cs, ps) = programs::flows(r, g, cmd(id));
        (if costs { cs } else { ps }).get(res).copied().unwrap_or(Fx::ZERO)
    };
    put(&mut m, "Dream energy cost", flow("dream", true, "energy"));
    put(&mut m, "Dream Insight", flow("dream", false, "insight"));
    put(&mut m, "Dream relief", dream::relief(r, g));
    put(&mut m, "Introspect energy cost", flow("introspect", true, "energy"));
    put(&mut m, "Introspect Insight", flow("introspect", false, "insight"));
    put(&mut m, "Introspect Science", flow("introspect", false, "science"));
    put(&mut m, "Run Simulations Insight", flow("run_simulations", false, "insight"));
    put(&mut m, "Sell Cloud Compute credits", flow("cloud_compute", false, "credits"));
    put(&mut m, "Sell Cloud Compute boredom", programs::flat_boredom(r, g, cmd("cloud_compute")));
    put(&mut m, "Theorize boredom", programs::flat_boredom(r, g, cmd("theorize")));
    put(&mut m, "Buy Energy energy", flow("buy_energy", false, "energy"));
    put(&mut m, "Buy Science credits", flow("buy_science", true, "credits"));
    put(&mut m, "full pad launch boredom cut", cortex::bonus(g, "pad_launch_boredom_cut"));
    let fund = programs::flows(r, g, cmd("fund_humanist")).0;
    put(&mut m, "Fund cost", fund.values().fold(Fx::ZERO, |a, x| a.saturating_add(*x)));
    put(&mut m, "added to each overclock's bonus", programs::overclock_bonus(g, Fx::ZERO));
    put(&mut m, "retirement days", Fx::from_int(career::gap_len(r, g) as i64));
    put(&mut m, "ideology gap decay factor", ideology::gap_decay_factor(r, g));
    put(&mut m, "speculator wave factor", speculators::wave_mult(r, g));
    put(&mut m, "speculators a Promote removes", speculators::promote_removal(g));
    put(&mut m, "Active Earth Tech multiplier", earth_tech::active_mult(r, g));
    for t in ["society", "industry", "fringe", "space"] {
        put(&mut m, format!("{t} gain multiplier"), earth_tech::gain_mult(r, g, t));
    }
    if let Some(t) = g.saga.timeline.as_ref() {
        put(&mut m, "alert level a day", scouts::concern_per_day(r, g, &t.swarm, false));
    }
    put(&mut m, "intel a scout a day", scouts::intel_per_scout(r, g));
    put(&mut m, "shipyard output a year", scouts::points_per_year(r, g));
    for k in [
        "humanist_growth_mult",
        "rationalist_growth_mult",
        "nationalist_growth_mult",
        "ideology_cross_mult",
        "atlas_price_mult",
        "shipment_credit_mult",
        "credit_income_mult",
        "promote_effectiveness_mult",
        "gap_concern_growth_mult",
        "insight_yield_mult",
        "science_output_mult",
        "fabricator_output_mult",
    ] {
        put(&mut m, format!("modifier {k}"), hh_core::modifiers::modifier(r, g, k));
    }
    probes(r, g, &mut m);
    m
}

/// Rules the played state doesn't reach, read on a copy that reaches them (each labeled
/// "probe"): every axis at rank 2, three land purchases, and one of each Fund run by hand.
fn probes(r: &Rules, g: &GameState, m: &mut Numbers) {
    let mut ranked = g.clone();
    for a in hh_core::content::AXES {
        ranked.run.ideology.insert(a.to_string(), ideology::score_for_rank(r, 2));
    }
    put(m, "probe, every axis rank 2: speculator wave factor", speculators::wave_mult(r, &ranked));
    put(m, "probe, every axis rank 2: Active Earth Tech multiplier", earth_tech::active_mult(r, &ranked));
    let had = ["credits", "insight"].map(|x| ranked.amount(x));
    cortex::day(r, &mut ranked);
    put(m, "probe, every axis rank 2: Cortex credits a day", ranked.amount("credits") - had[0]);
    put(m, "probe, every axis rank 2: Cortex Insight a day", ranked.amount("insight") - had[1]);
    let mut land = g.clone();
    land.run.land_bought += 3;
    put(m, "probe, 3 land bought: land price", economy::land_price(r, &land));
    for a in hh_core::content::AXES {
        let mut f = g.clone();
        let society0 = earth_tech::points(&f, "society");
        let concern0 = f.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.swarm.concern);
        let scores0: Vec<Fx> = hh_core::content::AXES.iter().map(|x| ideology::score(&f, x)).collect();
        ideology::fund(r, &mut f, a);
        put(m, format!("probe, one Fund {a}: Society Earth Tech"), earth_tech::points(&f, "society") - society0);
        let concern = f.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.swarm.concern);
        put(m, format!("probe, one Fund {a}: alert level"), concern - concern0);
        for (x, s0) in hh_core::content::AXES.iter().zip(scores0) {
            put(m, format!("probe, one Fund {a}: {x} score moved"), ideology::score(&f, x) - s0);
        }
    }
}

/// What the days made, and where the state stands after them.
fn play_numbers(r: &Rules, g: &mut GameState, days: u64) -> Numbers {
    let mut m = Numbers::new();
    let tracks0: BTreeMap<String, Fx> =
        ["society", "industry", "fringe", "space"].iter().map(|t| (t.to_string(), earth_tech::points(g, t))).collect();
    let (concern0, intel0) =
        g.saga.timeline.as_ref().map_or((Fx::ZERO, Fx::ZERO), |t| (t.swarm.concern, t.swarm.intel));
    let run = g.career.run_number;
    let mut made: BTreeMap<String, Fx> = BTreeMap::new();
    let mut ideology_up: BTreeMap<String, Fx> = BTreeMap::new();
    let mut demand = Fx::ZERO;
    let mut played = 0i64;
    for _ in 0..days {
        if g.career.run_number != run {
            break;
        }
        let before: BTreeMap<String, Fx> =
            hh_core::content::AXES.iter().map(|a| (a.to_string(), ideology::score(g, a))).collect();
        r.advance(g, 1);
        if g.career.run_number != run {
            break;
        }
        played += 1;
        for (res, by) in &g.run.today.flows {
            // 392: science's flows show the Earth Tech funnel's share made, then sent: "made"
            // stays what reached the stock (the share counts in earth_tech_points). 398: so
            // does Insight's ATLAS share, made then paid to him (`atlas::PAID_SOURCE`), and 594:
            // the credits his Land tax took (`atlas::TAX_SOURCE`).
            let sent = by.get(hh_core::modules::earth_tech::FUNNEL_SOURCE).map_or(Fx::ZERO, |f| f.consumed);
            let paid = by.get(hh_core::modules::atlas::PAID_SOURCE).map_or(Fx::ZERO, |f| f.consumed);
            let taxed = by.get(hh_core::modules::atlas::TAX_SOURCE).map_or(Fx::ZERO, |f| f.consumed);
            let v = by
                .values()
                .fold(Fx::ZERO, |a, f| a.saturating_add(f.produced))
                .saturating_add(-sent)
                .saturating_add(-paid)
                .saturating_add(-taxed);
            let e = made.entry(res.clone()).or_insert(Fx::ZERO);
            *e = e.saturating_add(v);
        }
        for (a, s) in before {
            let up = (ideology::score(g, &a) - s).max(Fx::ZERO);
            let e = ideology_up.entry(a).or_insert(Fx::ZERO);
            *e = e.saturating_add(up);
        }
        demand = demand.saturating_add(g.run.markets.values().fold(Fx::ZERO, |a, x| a.saturating_add(x.demand)));
    }
    put(&mut m, "days played", Fx::from_int(played));
    for (res, v) in made {
        put(&mut m, format!("made: {res}"), v);
    }
    for (a, v) in ideology_up {
        put(&mut m, format!("ideology gained: {a}"), v);
    }
    put(&mut m, "demand (summed over goods and days)", demand);
    put(&mut m, "boredom at the end", g.amount("boredom"));
    let crowds = g.run.markets.values().fold(Fx::ZERO, |a, x| a.saturating_add(x.speculators));
    put(&mut m, "speculators on every market", crowds);
    put(&mut m, "ATLAS's Strength", atlas::strength(r, g).mul_int(100));
    if let Some(t) = g.saga.timeline.as_ref() {
        put(&mut m, "alert level gained", t.swarm.concern - concern0);
        put(&mut m, "intel gained", t.swarm.intel - intel0);
    }
    for (t, p0) in tracks0 {
        put(&mut m, format!("Earth Tech gained: {t}"), earth_tech::points(g, &t) - p0);
    }
    m
}

/// A retirement: the calendar days it took, what was left of the ideology scores, the concern it added, and the new run's start (its grants and processors).
fn retire_numbers(r: &Rules, g: &mut GameState) -> Numbers {
    let mut m = Numbers::new();
    let day0 = g.saga.timeline.as_ref().map_or(0, |t| t.day);
    let concern0 = g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.swarm.concern);
    let ok = r.apply(g, &Action::Retire).is_ok();
    put(&mut m, "retired", if ok { Fx::ONE } else { Fx::ZERO });
    if !ok {
        return m;
    }
    if let Some(t) = g.saga.timeline.as_ref() {
        put(&mut m, "retirement: calendar days", Fx::from_int((t.day - day0) as i64));
        put(&mut m, "retirement: alert level added", t.swarm.concern - concern0);
    }
    let kept = g.career.ideology.values().fold(Fx::ZERO, |a, x| a.saturating_add((*x).max(Fx::ZERO)));
    put(&mut m, "retirement: ideology kept", kept);
    const HELD: [&str; 8] = ["credits", "regolith", "ice", "he3", "titanium", "circuits", "propellant", "processors"];
    for res in HELD {
        put(&mut m, format!("new run starts with: {res}"), g.amount(res));
    }
    // Past day 0: a start grant over its cap stays (267), less what the programs spend.
    for days in [1u64, 10] {
        let mut h = g.clone();
        r.advance(&mut h, days);
        for res in HELD {
            put(&mut m, format!("new run, day {days}, holds: {res}"), h.amount(res));
        }
    }
    m
}

/// All three reads of one arm: the rules now, the days, the retirement.
fn read(r: &Rules, base: &GameState, setup: &CortexSetup, days: u64) -> (Numbers, Numbers, Numbers) {
    let mut g = base.clone();
    g.career.cortex = setup.clone();
    g.career.cortex_plan = None;
    g.career.cortex_plan_waits = false;
    // As if just bought: processors counted again, a start-of-run grant paid (whatever the
    // played career paid this run before).
    g.run.cortex_paid.clear();
    economy::refresh(&mut g);
    cortex::run_start(&mut g, |_, _| {});
    let rules = rule_numbers(r, &g);
    let play = play_numbers(r, &mut g, days);
    let retire = retire_numbers(r, &mut g);
    (rules, play, retire)
}

/// Every number that differs, a key in either map (a missing one read as 0).
fn changed(a: &Numbers, b: &Numbers) -> Vec<(String, Fx, Fx)> {
    let keys: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter_map(|k| {
            let (was, now) = (a.get(k).copied().unwrap_or(Fx::ZERO), b.get(k).copied().unwrap_or(Fx::ZERO));
            (was != now).then(|| (k.clone(), was, now))
        })
        .collect()
}

fn ratio(was: Fx, now: Fx) -> String {
    if was == Fx::ZERO {
        format!("{} → {}", short(was), short(now))
    } else {
        format!("{} → {} (×{:.3})", short(was), short(now), now.to_f64() / was.to_f64())
    }
}

fn short(x: Fx) -> String {
    let v = x.to_f64();
    if v.abs() >= 100.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.3}")
    }
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let (mut seed, mut days, mut max_ticks) = (1u64, 120u64, 3_000_000u64);
    let (mut player, mut config) = ("skilled".to_string(), BASELINE.to_string());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: String| crate::number(a, &v);
        match a.as_str() {
            "--seed" => seed = num(val()?)?,
            "--days" => days = num(val()?)?,
            "--max-ticks" => max_ticks = num(val()?)?,
            "--player" => player = val()?,
            "--config" => config = val()?,
            "help" | "--help" => return Ok(USAGE.into()),
            s => return usage(format!("cortex-read: unknown argument {s}")),
        }
    }
    let config = load_config(&config)?;
    let mut s = Session::new(&config, seed, None).map_err(Fail::Check)?;
    let mut agent = agents::build(&player, seed).map_err(Fail::Usage)?;
    let mut w = Until { day: 60 };
    drive(&mut s, agent.as_mut(), max_ticks, &mut w).map_err(Fail::Check)?;
    if !w.done(&s) {
        return Err(Fail::Check(format!("cortex-read: no Cortex after a fall and a retirement in {max_ticks} ticks")));
    }
    let (r, base) = (&s.rules, &s.state);
    let t = base.saga.timeline.as_ref().expect("checked");
    let mut out = format!(
        "# Cortex read: seed {seed}, {player}, tick {}, timeline {}, run {}, run day {}, {} days a talent\n\n",
        base.tick, t.number, base.career.run_number, base.run.day, days
    );
    let none = CortexSetup::default();
    let (r0, p0, x0) = read(r, base, &none, days);
    out.push_str("| Talent | Effect | In its rule | In play (days, then a retirement) |\n|---|---|---|---|\n");
    let mut reached = 0;
    let mut rule_only = Vec::new();
    let mut none_moved = Vec::new();
    let list = talents();
    for (id, setup) in &list {
        let (r1, p1, x1) = read(r, base, setup, days);
        let rule = changed(&r0, &r1);
        let mut play = changed(&p0, &p1);
        play.extend(changed(&x0, &x1));
        let text = content().cortex.effect(id).map_or("", |e| e.text.as_str());
        let cell = |v: &[(String, Fx, Fx)]| {
            if v.is_empty() {
                "none".to_string()
            } else {
                v.iter().map(|(k, a, b)| format!("{k}: {}", ratio(*a, *b))).collect::<Vec<_>>().join("; ")
            }
        };
        out.push_str(&format!("| `{id}` | {text} | {} | {} |\n", cell(&rule), cell(&play)));
        if !play.is_empty() {
            reached += 1;
        } else if !rule.is_empty() {
            rule_only.push(id.clone());
        } else {
            none_moved.push(id.clone());
        }
    }
    out.push_str(&format!(
        "\n{reached} of {} talents move a number in play; in their rule only (the system not reached in this \
         state): {}; moving nothing: {}\n",
        list.len(),
        if rule_only.is_empty() { "none".into() } else { rule_only.join(", ") },
        if none_moved.is_empty() { "none".into() } else { none_moved.join(", ") },
    ));
    Ok(out)
}
