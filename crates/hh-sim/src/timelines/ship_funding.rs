//! 340: a timeline's ship-project funding, the read 339 needed a debug build for: what the
//! player paid into the Ships group (AEGIS too) and on how many days, against the days a class
//! was open, the days a ship's credit rate was set and the days credits on hand couldn't
//! cover the funding cap. Read every tick (gaps aren't ticks, so a day is a run day).

use std::collections::BTreeMap;

use hh_core::modules::projects;
use hh_core::{Fx, GameState, Rules};
use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct ShipFunding {
    /// Completions this timeline, by project (the most seen; the bonus ship aside).
    pub built: BTreeMap<String, u32>,
    /// What was paid into Ships-group projects, by resource (completions × cost + progress,
    /// its rises summed).
    pub paid: BTreeMap<String, Fx>,
    /// Credits paid into every project over the open days, ships and the rest, by project.
    pub credits_to: BTreeMap<String, Fx>,
    /// Run days with a Ships-group class open.
    pub open_days: u32,
    /// Of those, days with a ship's credit rate set above 0 (the player's intent).
    pub rate_days: u32,
    /// Days credits went into a ship, and days one ship took the credit funding cap.
    pub funded_days: u32,
    pub capped_days: u32,
    /// Open days that began with fewer credits on hand than the cap.
    pub broke_days: u32,
    /// Credits paid toward a next completion, by project, at the last open day: at a fall,
    /// what went into ships never built.
    pub left: BTreeMap<String, Fx>,
    /// The player's note at each look while a class was open (what it worked toward), less
    /// any side note: looks by note.
    pub looks: BTreeMap<String, u32>,
    /// Over the open days: credits earned, and what the days' commands spent (earned less
    /// the rise in credits on hand less the projects' credits; a look's purchases are
    /// between ticks, not in it, and a day a retirement fell in is left out).
    pub earned: Fx,
    pub command_spend: Fx,
    /// Credits consumed over the open days by source, as the day's flows name it
    /// (`program:<n>`, `buy`, `research`, `projects`, `building:<id>`, ...).
    pub spent_by: BTreeMap<String, Fx>,
}

/// The Ships group's paid so far this timeline, by project and resource.
fn paid(r: &Rules, g: &GameState) -> BTreeMap<(&'static str, &'static str), Fx> {
    let mut out = BTreeMap::new();
    for p in hh_core::content::content().projects.iter().filter(|p| p.is_ship() || p.costs.contains_key("credits")) {
        let done = projects::completions(g, p);
        let prog = projects::progress(g, p);
        for res in p.costs.keys() {
            let mut n = projects::cost_after(r, g, p, res, 0).mul_int(i64::from(done));
            n += prog.and_then(|m| m.get(res)).copied().unwrap_or(Fx::ZERO);
            out.insert((p.id.as_str(), res.as_str()), n);
        }
    }
    out
}

/// What a tick's start holds for [`ShipFunding::after`].
pub struct Before {
    paid: BTreeMap<(&'static str, &'static str), Fx>,
    ended: u32,
    open: bool,
    /// The run and its credits earned so far.
    run: u32,
    earned: Fx,
}

impl ShipFunding {
    /// Read at a tick's start.
    pub fn before(r: &Rules, g: &GameState) -> Before {
        let ships = || hh_core::content::content().projects.iter().filter(|p| p.is_ship());
        let open = g.saga.timeline.is_some() && ships().any(|p| projects::unlocked(r, g, p));
        Before {
            paid: if open { paid(r, g) } else { BTreeMap::new() },
            ended: g.saga.ended,
            open,
            run: g.career.retirements,
            earned: g.run.stats.credits_earned,
        }
    }

    /// Adds the tick from `b` (a fall's tick adds nothing: the timeline's ships went with it).
    pub fn after(&mut self, b: Before, start_credits: Fx, start_rate: bool, r: &Rules, g: &GameState) {
        if !b.open || g.saga.ended != b.ended {
            return;
        }
        // The credit funding cap (no Ships-group row has `min_days`).
        let cap = hh_core::content::content()
            .projects
            .iter()
            .find(|p| p.is_ship())
            .map_or(Fx::ZERO, |p| projects::max_rate(r, g, p, "credits"));
        self.open_days += 1;
        self.rate_days += u32::from(start_rate);
        self.broke_days += u32::from(start_credits < cap);
        // (`top`: the most one ship took, for the cap, which is each project's.)
        let (mut credits, mut other, mut top) = (Fx::ZERO, Fx::ZERO, Fx::ZERO);
        for (key, n) in &paid(r, g) {
            let d = *n - b.paid.get(key).copied().unwrap_or(Fx::ZERO);
            if d <= Fx::ZERO {
                continue;
            }
            let ship = hh_core::content::content().project(key.0).is_some_and(|p| p.is_ship());
            if ship {
                *self.paid.entry(key.1.to_string()).or_default() += d;
            }
            if key.1 == "credits" {
                *self.credits_to.entry(key.0.to_string()).or_default() += d;
                if ship {
                    credits += d;
                    top = top.max(d);
                } else {
                    other += d;
                }
            }
        }
        if credits > Fx::ZERO {
            self.funded_days += 1;
            self.capped_days += u32::from(top >= cap);
        }
        // (A retirement within the tick: its day isn't counted.)
        if g.career.retirements == b.run {
            let earned = g.run.stats.credits_earned - b.earned;
            self.earned += earned;
            self.command_spend += (start_credits + earned - g.amount("credits") - credits - other).max(Fx::ZERO);
        }
        if let Some(f) = g.run.today.flows.get("credits") {
            for (src, x) in f.iter().filter(|(_, x)| x.consumed > Fx::ZERO) {
                *self.spent_by.entry(src.clone()).or_default() += x.consumed;
            }
        }
        self.left.clear();
        for p in hh_core::content::content().projects.iter().filter(|p| p.is_ship()) {
            let k = projects::completions(g, p);
            if k > 0 {
                let e = self.built.entry(p.id.clone()).or_default();
                *e = (*e).max(k);
            }
            let c = projects::progress(g, p).and_then(|m| m.get("credits")).copied().unwrap_or(Fx::ZERO);
            if c > Fx::ZERO {
                self.left.insert(p.id.clone(), c);
            }
        }
    }

    /// Counts a look's note while a class is open.
    pub fn looked(&mut self, r: &Rules, g: &GameState, note: &str) {
        let open = g.saga.timeline.is_some()
            && hh_core::content::content().projects.iter().filter(|p| p.is_ship()).any(|p| projects::unlocked(r, g, p));
        if open {
            let key = note.split(';').next().unwrap_or("").trim().to_string();
            *self.looks.entry(key).or_default() += 1;
        }
    }

    /// Whether a ship's credit rate is set above 0 now.
    pub fn rate_set(g: &GameState) -> bool {
        hh_core::content::content()
            .projects
            .iter()
            .filter(|p| p.is_ship())
            .any(|p| g.run.project_rates.get(&p.id).and_then(|m| m.get("credits")).is_some_and(|x| *x > Fx::ZERO))
    }

    /// One line for a text report: built, paid and the days.
    pub fn line(&self) -> String {
        let built: Vec<String> =
            self.built.iter().map(|(id, n)| format!("{} {n}", id.strip_prefix("ship_").unwrap_or(id))).collect();
        let paid: Vec<String> = self.paid.iter().map(|(r, n)| format!("{r} {}", n.floor_int())).collect();
        let left: Vec<String> = self
            .left
            .iter()
            .map(|(id, n)| format!("{} {}", id.strip_prefix("ship_").unwrap_or(id), n.floor_int()))
            .collect();
        let to: Vec<String> = self
            .credits_to
            .iter()
            .map(|(id, n)| format!("{} {}", id.strip_prefix("ship_").unwrap_or(id), n.floor_int()))
            .collect();
        let or_dash = |v: Vec<String>| if v.is_empty() { "-".to_string() } else { v.join(" ") };
        // The looks' commonest notes (most first, then by note), at most 6.
        let mut looks: Vec<(&String, &u32)> = self.looks.iter().collect();
        looks.sort_by_key(|(k, n)| (std::cmp::Reverse(**n), (*k).clone()));
        let looks: Vec<String> = looks.iter().take(6).map(|(k, n)| format!("{k} x{n}")).collect();
        let looks = if looks.is_empty() { String::new() } else { format!(" | looks {}", looks.join(", ")) };
        format!(
            "built {} | paid {} | credits to {} | left in {} | open {}d rate {}d funded {}d capped {}d broke {}d | earned {} commands {} | spent by {}{looks}",
            or_dash(built),
            or_dash(paid),
            or_dash(to),
            or_dash(left),
            self.open_days,
            self.rate_days,
            self.funded_days,
            self.capped_days,
            self.broke_days,
            self.earned.floor_int(),
            self.command_spend.floor_int(),
            or_dash(self.spent_by.iter().map(|(s, n)| format!("{s} {}", n.floor_int())).collect())
        )
    }
}
