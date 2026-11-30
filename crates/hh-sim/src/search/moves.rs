//! The search's moves: coarse plans ([`coarse`], [`coarsen`]), casual's research phase,
//! the fields a plan may set ([`RESEARCH`], [`BUILD`], [`LANDMARKS`]), the one- and
//! two-field neighborhoods ([`neighbors`]) and a plan's [`size`].

use super::*;

/// Phases a coarse (medium) plan may have.
pub const COARSE_PHASES: usize = 3;

/// Whether `p` is coarse: few phases, and only labs, research (at most three),
/// bank, fund and hold set (148: the medium player's plan).
pub fn coarse(p: &Plan) -> bool {
    p.phases.len() <= COARSE_PHASES
        && p.phases.iter().all(|ph| {
            ph.build.is_empty()
                && ph.research.len() <= 3
                && ph.science.is_none()
                && ph.reserve.is_none()
                && ph.diversify.is_none()
                && ph.market.is_none()
                && ph.main_last.is_none()
                && ph.pause.is_none()
                && ph.sustain.is_none()
                && ph.stale_days.is_none()
        })
}

/// `p` cut down to a coarse plan: its first phases, the coarse fields.
pub fn coarsen(p: &Plan) -> Plan {
    let mut q = p.clone();
    q.phases.truncate(COARSE_PHASES);
    for ph in &mut q.phases {
        *ph = Phase {
            from: ph.from.clone(),
            labs: ph.labs,
            research: ph.research.iter().take(3).cloned().collect(),
            bank: ph.bank.clone(),
            fund: ph.fund.clone(),
            hold: ph.hold,
            ..Phase::default()
        };
    }
    q
}

/// Whether `p` keeps a research phase after the Blueprints (Matt, 2026-11-28; 164:
/// casual's plan does, so its run 1 gets past the Blueprints, 149's bar): a phase
/// from a landmark past the start, with a Research Lab and research other than the
/// Blueprints. (The search also scores a run 1 that stops at the Blueprints out:
/// [`past_blueprints`].)
pub fn has_research_phase(p: &Plan) -> bool {
    p.phases.iter().any(|ph| ph.from != "start" && ph.labs > 0 && ph.research.iter().any(|r| !r.ends_with("_blueprints")))
}

/// Whether a run 1 bought research past the Blueprints (149's bar for casual).
pub fn past_blueprints(r: &Run1) -> bool {
    r.research.iter().any(|(id, _)| !id.ends_with("_blueprints"))
}

/// `p` with a research phase after the Blueprints where it has none, the casual search's
/// starts: a new phase from Advanced Blueprints (one Research Lab, Propellant Synthesis
/// then Regolith Processing) after the start's, when the plan has room for a coarse
/// phase; else its first later phase takes the lab and that research (no phase dropped).
pub fn with_research_phase(p: &Plan) -> Plan {
    if has_research_phase(p) {
        return p.clone();
    }
    let mut q = p.clone();
    let want = ["propellant_synthesis", "regolith_processing"];
    let later = q.phases.iter().position(|x| x.from != "start");
    match later {
        Some(i) if q.phases.len() >= COARSE_PHASES || q.phases[i].from == "research:advanced_blueprints" => {
            let x = &mut q.phases[i];
            x.labs = x.labs.max(1);
            for r in want.iter().rev() {
                x.research.retain(|y| y != r);
                x.research.insert(0, r.to_string());
            }
            x.research.truncate(3);
        }
        _ => {
            let ph = Phase { from: "research:advanced_blueprints".into(), labs: 1, research: want.iter().map(|r| r.to_string()).collect(), ..Phase::default() };
            // After the phases from the start, before any later landmark's.
            let at = q.phases.iter().take_while(|x| x.from == "start").count();
            q.phases.insert(at, ph);
        }
    }
    q.normalized()
}

/// Research a plan may list (the visible run-1 research worth buying; search strategy).
const RESEARCH: &[&str] = &[
    "basic_blueprints",
    "advanced_blueprints",
    "regolith_processing",
    "propellant_synthesis",
    "liquid_cooling",
    "geopolitical_intelligence",
    "market_awareness",
    "trade_promotion",
    "shipping_efficiency",
    "programming",
];
/// Buildings a plan's build order may name (search strategy).
const BUILD: &[&str] = &[
    "fabricator",
    "data_center",
    "ice_extractor",
    "electrolysis",
    "launch_pad",
    "solar_panel",
    "excavator",
    "smelter",
    "refinery",
    "storage_depot",
];
/// Landmarks a phase may start at.
const LANDMARKS: &[&str] = &[
    "start",
    "research:basic_blueprints",
    "research:advanced_blueprints",
    "quest:qfirst_shipment",
    "building:refinery:1",
    "building:storage_depot:1",
    "building:launch_pad:1",
    "building:research_lab:1",
    // 164: a phase may start once a research is in (fund after Propellant Synthesis).
    "research:propellant_synthesis",
    "research:regolith_processing",
    "building:electrolysis:1",
    "quest:qfull_load",
    "quest:qtrade",
    "project:blueprint_archive",
    "project:lunar_cartography",
    // 180, the skilled axis plans' three-run arc ([`ARC_LANDMARKS`]): run 2's play before
    // rank 5, 1.6's (career-wide, so every later run's until a later phase), run 3's.
    "run:2",
    "quest:qa_voice",
    "run:3",
];

/// Landmarks only the skilled axis searches play (180: past run 1, the three-run arc).
pub const ARC_LANDMARKS: &[&str] = &["run:2", "quest:qa_voice", "run:3"];

/// Whether `p` plays the arc as Matt set it (2026-11-30; 180): run 2 retires at rank 5,
/// not held open (its 1.6 phase retires and holds no boredom with Dream, nor does a run-2
/// phase); run 3's own phase is the economy.
pub fn retires_at_rank5(p: &Plan) -> bool {
    let Some(v) = p.phases.iter().position(|ph| ph.from == "quest:qa_voice") else { return false };
    let voice = &p.phases[v];
    // Only run 3's phases after it, so it is run 2's phase from rank 5 on, and one at least
    // (else run 3 retires at once too: 1.6 is career-wide).
    let after = &p.phases[v + 1..];
    voice.retire
        && voice.sustain != Some(true)
        && !after.is_empty()
        && after.iter().all(|ph| ph.from == "run:3" && !ph.retire)
        && p.phases.iter().all(|ph| ph.from != "run:2" || ph.sustain != Some(true))
}

/// Whether `p` has a phase from an arc landmark ([`ARC_LANDMARKS`]).
pub fn uses_arc(p: &Plan) -> bool {
    p.phases.iter().any(|ph| ARC_LANDMARKS.contains(&ph.from.as_str()))
}

/// Every plan one field away from `p`.
pub fn neighbors(p: &Plan) -> Vec<Plan> {
    let mut out: Vec<Plan> = Vec::new();
    // Shadowed phases dropped (`Plan::normalized`): a landmark moved onto a later
    // phase's plays as that phase's removal.
    let mut push = |q: Plan| {
        let q = q.normalized();
        if q != *p && !out.contains(&q) {
            out.push(q);
        }
    };
    let funds: [&[&str]; 4] = [&RULING, &["lunar_cartography", "blueprint_archive"], &["blueprint_archive", "lunar_cartography", "foundation_grant"], &[]];
    for i in 0..p.phases.len() {
        let with = |f: &dyn Fn(&mut Phase)| {
            let mut q = p.clone();
            f(&mut q.phases[i]);
            q
        };
        let ph = &p.phases[i];
        for d in [-1i64, 1] {
            let n = ph.labs as i64 + d;
            if (0..=5).contains(&n) {
                push(with(&|x| x.labs = n as u32));
            }
        }
        for r in RESEARCH {
            if !ph.research.iter().any(|x| x == r) {
                push(with(&|x| x.research.insert(0, r.to_string())));
                push(with(&|x| x.research.push(r.to_string())));
            }
        }
        for k in 0..ph.research.len() {
            push(with(&|x| {
                x.research.remove(k);
            }));
            if k + 1 < ph.research.len() {
                push(with(&|x| x.research.swap(k, k + 1)));
            }
        }
        for b in BUILD {
            match ph.build.iter().position(|(id, _)| id == b) {
                Some(k) => {
                    push(with(&|x| x.build[k].1 += 1));
                    push(with(&|x| {
                        if x.build[k].1 > 1 {
                            x.build[k].1 -= 1;
                        } else {
                            x.build.remove(k);
                        }
                    }));
                    if k > 0 {
                        push(with(&|x| x.build.swap(k - 1, k)));
                    }
                }
                None => {
                    push(with(&|x| x.build.push((b.to_string(), 1))));
                    push(with(&|x| x.build.insert(0, (b.to_string(), 1))));
                }
            }
        }
        for r in [None, Some(100), Some(300)] {
            push(with(&|x| x.reserve = r));
        }
        // Whole lists cleared: a plateau's way out (one entry at a time each costs
        // timing before the last one pays).
        push(with(&|x| x.build.clear()));
        push(with(&|x| x.research.clear()));
        push(with(&|x| x.bank = if x.bank.is_empty() { RULING.iter().map(|s| s.to_string()).collect() } else { Vec::new() }));
        for f in funds {
            push(with(&|x| x.fund = f.iter().map(|s| s.to_string()).collect()));
        }
        push(with(&|x| x.hold = !x.hold));
        // An arc phase may retire the run at once (180: run 2 at rank 5).
        if ARC_LANDMARKS.contains(&ph.from.as_str()) {
            push(with(&|x| x.retire = !x.retire));
        }
        for sd in [None, Some(150), Some(500)] {
            push(with(&|x| x.stale_days = sd));
        }
        let cycle = |b: Option<bool>| match b {
            None => Some(true),
            Some(true) => Some(false),
            Some(false) => None,
        };
        push(with(&|x| x.diversify = cycle(x.diversify)));
        push(with(&|x| x.market = cycle(x.market)));
        push(with(&|x| x.main_last = cycle(x.main_last)));
        push(with(&|x| x.sustain = cycle(x.sustain)));
        push(with(&|x| x.pause = cycle(x.pause)));
        // `science` false plays as unset: a toggle, not a cycle.
        push(with(&|x| x.science = if x.science.is_some() { None } else { Some(true) }));
        if i > 0 {
            for l in LANDMARKS {
                push(with(&|x| x.from = l.to_string()));
            }
            push({
                let mut q = p.clone();
                q.phases.remove(i);
                q
            });
        }
    }
    // Run 2's own phase (180), copying the phase before 1.6's, inserted before it: run 2
    // otherwise plays run 1's last phase until rank 5.
    if let Some(v) = p.phases.iter().position(|x| x.from == "quest:qa_voice") {
        if v > 0 && p.phases.iter().all(|x| x.from != "run:2") {
            let mut q = p.clone();
            q.phases.insert(v, Phase { from: "run:2".into(), hold: false, ..p.phases[v - 1].clone() });
            push(q);
        }
    }
    // A new phase after the last, copying it, at a later landmark.
    if let Some(last) = p.phases.last() {
        for l in LANDMARKS.iter().filter(|l| p.phases.iter().all(|x| x.from != **l)) {
            let mut q = p.clone();
            q.phases.push(Phase { from: l.to_string(), ..last.clone() });
            push(q);
        }
    }
    for q in compound(p) {
        push(q);
    }
    out
}

/// Two-field moves (164): changes that each lose alone but may pay together, so the
/// one-field steepest ascent can't reach them.
/// - funding pushed later: a funding phase's `fund` moved onto a new phase at a later
///   landmark, the projects banked meanwhile, with science bought for a research
///   (put first) ahead of it;
/// - science and research together: `science` set on a phase along with a research put
///   first on its list.
fn compound(p: &Plan) -> Vec<Plan> {
    let mut out = Vec::new();
    for i in 0..p.phases.len() {
        let ph = &p.phases[i];
        for r in RESEARCH {
            if ph.science.is_none() || ph.research.first().map(String::as_str) != Some(*r) {
                let mut q = p.clone();
                let x = &mut q.phases[i];
                x.science = Some(true);
                x.research.retain(|y| y != r);
                x.research.insert(0, r.to_string());
                out.push(q);
            }
        }
        if ph.fund.is_empty() {
            continue;
        }
        let at = LANDMARKS.iter().position(|l| *l == ph.from);
        for l in LANDMARKS.iter().skip(at.map_or(0, |k| k + 1)).filter(|l| p.phases.iter().all(|x| x.from != **l)) {
            for r in [None, Some("propellant_synthesis"), Some("regolith_processing")] {
                let mut q = p.clone();
                let mut later = Phase { from: l.to_string(), ..q.phases[i].clone() };
                let x = &mut q.phases[i];
                x.bank = x.fund.iter().filter(|f| RULING.contains(&f.as_str())).cloned().collect();
                x.fund.clear();
                if let Some(r) = r {
                    x.science = Some(true);
                    x.research.retain(|y| y != r);
                    x.research.insert(0, r.to_string());
                    later.research.retain(|y| y != r);
                }
                q.phases.insert(i + 1, later);
                out.push(q);
            }
        }
    }
    out
}

/// A plan's size, for the casual search's simplest plan: its phases and every
/// entry they set (labs counted per lab).
pub fn size(p: &Plan) -> usize {
    p.phases.iter().map(|ph| 1 + ph.labs as usize + ph.research.len() + ph.bank.len() + ph.fund.len() + usize::from(ph.hold) + ph.build.len()).sum()
}
