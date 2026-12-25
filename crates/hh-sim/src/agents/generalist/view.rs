//! The generalist's free view helpers (split from `generalist.rs`): what it reads off the
//! view (its aim, flows, bottleneck, earner, makers and prices), with no state of its own.

use super::*;

/// The main quest's ask, from its content condition.
pub(super) fn aim(v: &View) -> Aim {
    let Some(q) = &v.quest else { return Aim::Free };
    match content().event(q.id).map(|e| &e.condition) {
        Some(Condition::BuildingOwned { building, .. }) => Aim::Build(building.clone()),
        Some(Condition::LaunchCargo { resource, .. } | Condition::LaunchFull { resource }) => {
            Aim::Ship(resource.clone())
        }
        // 299: Feed the Yards (launches while it is open, 363) is shipping, as trade is.
        Some(Condition::TradeCredits { .. } | Condition::LaunchCredits { .. } | Condition::QuestLaunches { .. }) => {
            Aim::Trade
        }
        Some(Condition::IdeologyRankAny { .. } | Condition::IdeologyRank { .. }) => Aim::Rank,
        Some(Condition::ProjectCompleted { project }) => Aim::Project(project.clone()),
        _ => Aim::Free,
    }
}

/// Research the generalist would buy now: shown (the view hides a row until its
/// prerequisite is done this run, 281), not done, and not a flag-only row.
pub(super) fn researchable(r: &hh_core::view::ResearchView) -> bool {
    r.visible && !r.done && crate::agents::buys_research(r.id) && !roles::only_a_flag(r.id) && !unknown(r.id)
}

/// Whether the player does not know this research (433, `promote=0`): Promote's own (Trade
/// Promotion) and the one that makes engines remove more speculators (Speculator Analysis).
/// Market Awareness, which also opens the Arbitrage Engine, reveals demand and is bought by
/// every tier.
fn unknown(id: &str) -> bool {
    NO_PROMOTE.with(std::cell::Cell::get)
        && (roles::engine_booster() == Some(id)
            || content().commands.iter().any(|c| {
                matches!(c.effect, Some(hh_core::content::CommandEffect::Promote { .. }))
                    && roles::research_of(&c.id) == Some(id)
            }))
}

/// The research to buy next, with its science: the one the objective needs (`focus`)
/// while it is open, then the table's ([`cases::research`]), else the cheapest.
pub(super) fn next_research<'v>(v: &'v View, focus: Option<&str>) -> Option<(&'v str, Fx)> {
    let open = || v.research.iter().filter(|r| researchable(r));
    let cheapest = open().min_by_key(|r| r.cost)?;
    // Cheap research (its science worth at most `RESEARCH_FIRST` credits) still comes first.
    if cheapest.cost * unit_price("science") <= Fx::from_int(RESEARCH_FIRST) {
        return Some((cheapest.id, cheapest.cost));
    }
    open()
        .find(|r| Some(r.id) == focus)
        .or_else(|| open().find(|r| cases::research().any(|x| x == r.id)))
        .or(Some(cheapest))
        .map(|r| (r.id, r.cost))
}

/// Whether the target costs more energy than is on hand, within the energy cap (335's
/// `energy_hold`: a cost past the cap never gathers, and the hold would last the run).
pub(super) fn energy_short(v: &View, target: Option<&str>) -> bool {
    target
        .and_then(|t| v.building(t))
        .and_then(|b| b.cost.get("energy").copied())
        .is_some_and(|n| n > amount(v, "energy") && cap(v, "energy").is_none_or(|c| n <= c))
}

/// The export line, the run's credit engine: a pad while none is owned (and what pads carry
/// can be made), then a maker of the pads' good.
pub(super) fn export_line(v: &View) -> Option<(String, &'static str)> {
    let pad = roles::pad();
    let owned = v.building(pad).map_or(0, |b| b.owned);
    if owned == 0
        && v.building(pad).is_some_and(|b| b.unlocked && reachable(v, b))
        && v.pad_goods.first().is_some_and(|g| owns_maker(v, g) || chain_maker(v, g).is_some())
    {
        return Some((pad.to_string(), "the export line"));
    }
    if owned > 0 {
        if let Some(m) = v.pad_goods.first().filter(|g| !owns_maker(v, g)).and_then(|g| chain_maker(v, g)) {
            return Some((m, "the export line"));
        }
    }
    None
}

/// Whether the run builds an export line under `aim` ([`cases::Rule::NoExportForRankOrProject`],
/// Act 1 only: in Act 2 launches are the main income, so it ships under every aim).
pub(super) fn shipping(aim: &Aim, act2: bool) -> bool {
    act2 || !(cases::rule(cases::Rule::NoExportForRankOrProject) && matches!(aim, Aim::Rank | Aim::Project(_)))
}

/// The table's project ([`cases::projects`]) that is open and not completed, if any; never a
/// [`cases::Case::Rebuild`] row (those take a ship's place, [`ship_project`]).
pub(super) fn table_project(v: &View) -> Option<&'static str> {
    cases::projects().find(|id| v.projects.iter().any(|x| x.id == *id && x.unlocked && !x.completed))
}

/// Credits held back for the target: its price, and the land's when it is short of land.
pub(super) fn held_credits(v: &View, target: Option<&str>) -> Fx {
    target.and_then(|t| v.building(t)).map_or(Fx::ZERO, |b| {
        credits_price(b) + if amount(v, "land") < Fx::from_int(i64::from(b.land)) { v.land_price } else { Fx::ZERO }
    })
}

/// The science the next research costs.
pub(super) fn cheapest_research(v: &View, focus: Option<&str>) -> Option<Fx> {
    next_research(v, focus).map(|x| x.1)
}

/// Credits the science short of the next research costs, when that is at most
/// [`RESEARCH_FIRST`] and a command buys science.
pub(super) fn research_first(v: &View, focus: Option<&str>) -> Option<Fx> {
    let c = cheapest_research(v, focus)?;
    let cmd = roles::buy("science");
    let price = (c - amount(v, "science")) * unit_price("science");
    (price > Fx::ZERO && price <= Fx::from_int(RESEARCH_FIRST) && !cmd.is_empty() && command_unlocked(v, cmd))
        .then_some(price)
}

/// A command's inputs other than energy and credits, as the view prices it now (Dream's
/// He-3, halved while the Humanist rank-10 passive is on).
pub(super) fn tool_inputs<'v>(v: &'v View, tool: &'v str) -> impl Iterator<Item = (&'v str, Fx)> {
    v.commands
        .iter()
        .filter(move |c| c.id == tool)
        .flat_map(|c| c.costs.iter())
        .filter(|(r, _)| *r != "energy" && *r != "credits")
        .map(|(r, q)| (r.as_str(), *q))
}

/// A resource id as `'static` (content's), for the buy-command lookup.
pub(super) fn intern(res: &str) -> &'static str {
    content().resources.iter().find(|r| r.id == res).map_or("", |r| r.id.as_str())
}

/// Credits a unit of `res`: its buy command's price over what a step makes (272: Buy
/// Power's 20 energy were priced as one, so the Fusion Plant's ignition read as 750 × 40
/// credits), else [`UNPRICED`].
pub fn unit_price(res: &str) -> Fx {
    let cmd = roles::buy(res);
    content()
        .command(cmd)
        .and_then(|c| {
            let made = c.produces.get(res).copied().filter(|x| *x > Fx::ZERO)?;
            c.costs.get("credits").map(|n| *n / made)
        })
        .unwrap_or(Fx::from_int(UNPRICED))
}

/// Whether a command open now buys `res`.
pub(super) fn buyable(v: &View, res: &str) -> bool {
    let cmd = roles::buy(res);
    !cmd.is_empty() && command_unlocked(v, cmd)
}

/// What `n` of `res` is worth in credits: credits as they are, the rest at the buy price
/// ([`unit_price`]), [`MADE_SHARE`] of it when an owned building makes it.
pub(super) fn credit_worth(v: &View, res: &str, n: Fx) -> Fx {
    if res == "credits" {
        n
    } else if owns_maker(v, res) {
        (n * unit_price(res)).mul_int(MADE_SHARE) / Fx::from_int(100)
    } else {
        n * unit_price(res)
    }
}

/// Whether an owned building makes `res`.
pub(super) fn owns_maker(v: &View, res: &str) -> bool {
    v.buildings.iter().any(|b| b.owned > 0 && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO))
}

/// Whether owned buildings make `res` past what they eat of it (content rates).
pub(super) fn net_made(v: &View, res: &str) -> bool {
    match flows(v).get(res) {
        Some((supply, used)) => supply > used,
        None => owns_maker(v, res),
    }
}

/// Whether every cost of `b` can be met: on hand, made by a building it owns, or bought
/// by an open command; and fits under its resource's cap, or a store that itself fits
/// could lift that cap (430: a Solar Panel priced at 346 titanium past the 340 cap, with the
/// Storage Depot priced past the regolith cap and no Vault open in Act 1, stayed the target
/// at every look for ~1,500 days and nothing else was bought).
pub(super) fn reachable(v: &View, b: &BuildingView) -> bool {
    b.cost.iter().all(|(r, n)| {
        (r == "credits" || amount(v, r) >= *n || owns_maker(v, r) || buyable(v, r))
            && (cap(v, r).is_none_or(|c| *n <= c)
                || v.buildings
                    .iter()
                    .any(|x| x.unlocked && !x.at_limit && !cases::never(x.id) && stores(x.id, r) && within_caps(v, x)))
    })
}

/// The unlocked maker of `res` cheapest in credits' worth per unit of `res` it makes a day
/// (277: by the copy alone, a Solar Panel's 6 energy always beat a Fusion Plant's 60 and a
/// Smelter's titanium Regolith Electrolysis's).
pub(super) fn cheapest_maker(v: &View, res: &str) -> Option<String> {
    v.buildings
        .iter()
        .filter(|b| {
            b.unlocked
                && !b.at_limit
                && !cases::never(b.id)
                && reachable(v, b)
                && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO)
        })
        .min_by_key(|b| per_unit(v, b, res))
        .map(|b| b.id.to_string())
}

/// A building's next copy's worth, plus its upkeep over [`UPKEEP_DAYS`] (energy at
/// `ENERGY_VALUE`, the rest at buy prices, [`MADE_SHARE`] of them when made), over what it
/// makes of `res` a day.
pub(super) fn per_unit(v: &View, b: &BuildingView, res: &str) -> Fx {
    let upkeep = b.upkeep.iter().fold(Fx::ZERO, |a, (r, n)| {
        a + match r.as_str() {
            "energy" => n.mul_int(ENERGY_VALUE),
            _ => credit_worth(v, r, *n),
        }
    });
    let made = b.produces.get(res).copied().unwrap_or(Fx::ZERO).max(Fx::ONE / Fx::from_int(100));
    (Generalist::worth(v, b) + upkeep.mul_int(UPKEEP_DAYS)) / made
}

/// The energy a step of the programs costs, at most (the credit command's).
pub(super) fn step_energy(v: &View) -> Fx {
    earner_cmd(v).and_then(|c| c.costs.get("energy").copied()).unwrap_or(Fx::ZERO)
}

/// Each input's supply and use a day (content rates of owned buildings; energy also
/// the processors' steps).
pub(super) fn flows(v: &View) -> BTreeMap<&str, (Fx, Fx)> {
    let mut f: BTreeMap<&str, (Fx, Fx)> = BTreeMap::new();
    // (A glutted maker, idle, eats nothing: 249, else its input reads as a bottleneck and
    // the run buys makers of it for goods with nowhere to go.) Horizon 0: a maker
    // `idle_makers` keeps on for a pad back within `max_gap` (406's `return_room`) still counts
    // as idle here, so its inputs read a little under their use while that pad returns.
    for b in v.buildings.iter().filter(|b| b.owned > 0 && !glutted(v, b, 0)) {
        let n = i64::from(b.owned);
        for (r, x) in b.upkeep {
            f.entry(r.as_str()).or_default().1 += x.mul_int(n);
        }
    }
    let e = f.entry("energy").or_default();
    e.1 += step_energy(v).mul_int(i64::from(v.processors.min(FED.with(std::cell::Cell::get))));
    // The Mass Driver (272): its good a day, and its pulse spread over the days a launch
    // takes to load.
    if let Some(d) = &v.mass_driver {
        if let Some(g) = d.good.as_deref().filter(|_| d.capacity > Fx::ZERO) {
            e.1 += d.energy * d.per_day / d.capacity;
            f.entry(intern(g)).or_default().1 += d.per_day;
        }
    }
    // The credit command's other inputs, a step a processor a day. (Every processor, Fund's
    // too: an overcount of Run Simulations' ice, the one earner with a non-energy input.)
    for (r, x) in earner_cmd(v)
        .map(|c| c.costs.iter().filter(|(r, _)| *r != "energy" && *r != "credits").collect::<Vec<_>>())
        .unwrap_or_default()
    {
        f.entry(r.as_str()).or_default().1 += x.mul_int(i64::from(v.processors));
    }
    // The tool program's command (245): its inputs a step a seat a day, as the view prices
    // them now (Dream's He-3 halved by the Humanist rank-10 passive); its energy in place of
    // the credit command's step counted above for that seat.
    if let Some(x) = v.programs.get(TOOL as usize).filter(|x| x.processors > 0) {
        let n = i64::from(x.processors);
        for id in x.entries.iter().filter_map(|e| e.command_id()) {
            let energy =
                v.commands.iter().find(|c| c.id == id).and_then(|c| c.costs.get("energy").copied()).unwrap_or(Fx::ZERO);
            f.entry("energy").or_default().1 += (energy - step_energy(v)).mul_int(n);
            for (r, q) in tool_inputs(v, id) {
                f.entry(r).or_default().1 += q.mul_int(n);
            }
        }
    }
    let keys: Vec<&str> = f.keys().copied().collect();
    for b in v.buildings.iter().filter(|b| b.owned > 0) {
        let n = i64::from(b.owned);
        for r in &keys {
            if let Some(x) = b.produces.get(*r) {
                f.get_mut(r).expect("a key").0 += x.mul_int(n);
            }
        }
    }
    f
}

/// Whether `b` would only burn a material into goods with nowhere to go (249): it eats
/// something other than energy, and every product is at its cap with nothing to take it:
/// no pad with room for it, and nothing eating it ([`eaten`]). [`Generalist::idle_makers`]
/// idles it.
/// `horizon` (406): a pad on the good with room, back within that many days, counts as
/// taking it (0: only a pad loading now).
pub(super) fn glutted(v: &View, b: &BuildingView, horizon: u32) -> bool {
    let back_soon = |r: &str| {
        v.pads.iter().any(|p| p.active && p.good.as_deref() == Some(r) && p.cargo < p.capacity && p.cooldown <= horizon)
    };
    !b.produces.is_empty()
        && b.upkeep.keys().any(|r| r != "energy")
        && b.produces.keys().all(|r| at_cap(v, r) && !crate::agents::pad_takes(v, r) && !back_soon(r) && !eaten(v, r))
}

/// Whether something draws on `res` as it runs: an owned building's upkeep, a command a
/// seated program runs (Dream's He-3), an open project's funding rate,
/// the pads' fuel while a pad runs, or science (research).
pub(super) fn eaten(v: &View, res: &str) -> bool {
    res == "science"
        || (res == crate::agents::planner::model::FUEL && v.pads.iter().any(|x| x.active))
        || v.mass_driver.as_ref().is_some_and(|d| d.good.as_deref() == Some(res))
        || v.buildings.iter().any(|x| x.owned > 0 && x.upkeep.contains_key(res))
        || v.projects.iter().any(|x| crate::agents::fundable(x) && x.rates.get(res).is_some_and(|q| *q > Fx::ZERO))
        || v.programs
            .iter()
            .filter(|x| x.processors > 0)
            .flat_map(|x| x.entries.iter().filter_map(|e| e.command_id()))
            .any(|id| v.commands.iter().any(|c| c.id == id && c.costs.contains_key(res)))
}

/// Whether buying `res` beats making more of it (272: the Ice Extractor's ×1.6): a buy
/// command is open, and the cheapest maker's next copy is worth more than [`BUY_DAYS`] of
/// buying what it makes, at the buy's credits plus a step of the credit command (a buy
/// takes a program step the earner would have run).
pub(super) fn buy_instead(v: &View, res: &str) -> bool {
    let cmd = roles::buy(res);
    // (Never energy: the main program's buy line skips it, so it would be neither made nor
    // bought.)
    if res == "energy" || cmd.is_empty() || !command_unlocked(v, cmd) {
        return false;
    }
    let Some(m) = cheapest_maker(v, res).and_then(|m| v.building(&m)) else { return false };
    let per_day = m.produces.get(res).copied().unwrap_or(Fx::ZERO);
    let step = earner_cmd(v).and_then(|c| c.produces.get("credits").copied());
    let a_unit = unit_price(res) + step.unwrap_or(Fx::ZERO);
    Generalist::worth(v, m) > (per_day * a_unit).mul_int(BUY_DAYS)
}

/// The input whose makers cover the least of its use, under [`COVER`] percent, that an
/// unlocked building makes, and that isn't cheaper bought ([`buy_instead`]).
pub(super) fn bottleneck(v: &View) -> Option<String> {
    flows(v)
        .into_iter()
        .filter(|(_, (supply, used))| *used > Fx::ZERO && supply.mul_int(100) < used.mul_int(COVER))
        .filter(|(r, _)| cheapest_maker(v, r).is_some() && !buy_instead(v, r))
        .min_by_key(|(_, (supply, used))| supply.mul_int(1000) / *used)
        .map(|(r, _)| r.to_string())
}

/// Spare energy a day (content rates of owned buildings, less the steps').
pub(super) fn spare_energy(v: &View) -> Fx {
    flows(v).get("energy").map_or(Fx::ZERO, |(s, u)| *s - *u)
}

/// What `id` needs bought first: an energy maker when it would eat more energy than is
/// spare, storage when its price is past a cap.
pub(super) fn resolve<'a>(v: &'a View, id: &'a str) -> &'a str {
    let Some(b) = v.building(id) else { return id };
    let uses = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
    // (Energy sitting at its cap is spare enough, whatever the content rates say.)
    let grows = FED.with(std::cell::Cell::get) != u32::MAX;
    if !grows && uses > Fx::ZERO && spare_energy(v) < uses && !at_cap(v, "energy") {
        if let Some(m) = v
            .buildings
            .iter()
            .filter(|x| {
                x.unlocked
                    && !x.at_limit
                    && !cases::never(x.id)
                    && x.produces.get("energy").is_some_and(|e| *e > Fx::ZERO)
                    && x.upkeep.keys().all(|r| r == "energy" || owns_maker(v, r))
            })
            .min_by_key(|x| per_unit(v, x, "energy"))
        {
            if m.id != id {
                return m.id;
            }
        }
    }
    // A material short whose owned makers all starve for an input nothing owned makes and
    // none is on hand (430: a Fabricator with no Smelter left a Research Lab's circuits
    // short for a whole Act 2 run, the lab the quest's target at every look): that input's
    // maker first.
    for (res, price) in &b.cost {
        if res == "credits" || *price <= amount(v, res) || !owns_maker(v, res) {
            continue;
        }
        if let Some(m) = unmade_input(v, res, 3).filter(|u| *u != res.as_str()).and_then(|u| chain_maker(v, u)) {
            if m != id {
                return v.building(&m).map_or(id, |x| x.id);
            }
        }
    }
    // Make, don't buy, when making is cheaper: a material short by more than its cheapest
    // maker is worth, and not made past what owned buildings eat, gets that maker first.
    for (res, price) in &b.cost {
        let gap = *price - amount(v, res);
        if res != "credits" && gap > Fx::ZERO && !net_made(v, res) {
            if let Some(m) = v
                .buildings
                .iter()
                .filter(|x| {
                    x.unlocked
                        && !x.at_limit
                        && !cases::never(x.id)
                        && reachable(v, x)
                        && x.produces.get(res.as_str()).is_some_and(|e| *e > Fx::ZERO)
                })
                .min_by_key(|x| Generalist::worth(v, x))
            {
                if m.id != id && gap * unit_price(res) > Generalist::worth(v, m) {
                    return m.id;
                }
            }
        }
    }
    for (res, price) in &b.cost {
        if cap(v, res).is_some_and(|c| *price > c) {
            // (A store whose own price is past a cap can't be bought: 272, the Depot
            // ceiling, a Storage Depot's regolith past the regolith cap it raises. The
            // Lava-Tube Vault, priced in credits, lifts it.)
            if let Some(s) = v
                .buildings
                .iter()
                .filter(|x| x.unlocked && !x.at_limit && !cases::never(x.id) && stores(x.id, res) && within_caps(v, x))
                .min_by_key(|x| Generalist::worth(v, x))
            {
                if s.id != id {
                    return s.id;
                }
            }
        }
    }
    id
}

/// What project `x` still needs of `r` (its cost less its progress).
pub(super) fn owed(x: &hh_core::view::ProjectView, r: &str) -> Fx {
    x.costs.get(r).copied().unwrap_or(Fx::ZERO) - x.progress.get(r).copied().unwrap_or(Fx::ZERO)
}

/// Of the materials project `x` still needs past what is on hand, the one an owned maker
/// makes that would take longest at what the owned makers spare of it (the working-or-idle,
/// not glutted, copies' output less what [`flows`] has eaten; a copy short of an input
/// still counts at its full output), with its days (`Fx::MAX` when
/// nothing is spared) (430).
pub(super) fn slowest_cost<'v>(v: &'v View, x: &'v hh_core::view::ProjectView) -> Option<(&'v str, Fx)> {
    let flows = flows(v);
    let days = |r: &str| {
        let made = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0 && !glutted(v, b, 0))
            .filter_map(|b| b.produces.get(r).map(|q| q.mul_int(i64::from(b.owned))))
            .fold(Fx::ZERO, |a, q| a + q);
        let spare = made - flows.get(r).map_or(Fx::ZERO, |f| f.1);
        let left = (owed(x, r) - amount(v, r)).max(Fx::ZERO);
        if left <= Fx::ZERO {
            Fx::ZERO
        } else if spare <= Fx::ZERO {
            Fx::MAX
        } else {
            left / spare
        }
    };
    x.costs
        .keys()
        .filter(|r| *r != "credits" && owns_maker(v, r))
        .map(|r| (r.as_str(), days(r)))
        .max_by_key(|(_, d)| *d)
}

/// The first resource down `res`'s supply chain (up to `depth` steps) that no owned working
/// maker makes and none is on hand: `res` itself when no owned maker makes it, an input when
/// every owned maker of `res` starves for one (430). `None` when `res` is made.
fn unmade_input<'a>(v: &'a View, res: &'a str, depth: u32) -> Option<&'a str> {
    let makers: Vec<&BuildingView> =
        v.buildings.iter().filter(|x| x.owned > 0 && x.produces.get(res).is_some_and(|e| *e > Fx::ZERO)).collect();
    if makers.is_empty() {
        return Some(res);
    }
    if depth == 0 {
        return None;
    }
    let lacks = |x: &BuildingView| {
        x.upkeep
            .iter()
            .filter(|(u, q)| u.as_str() != "energy" && amount(v, u) < **q)
            .find_map(|(u, _)| unmade_input(v, u.as_str(), depth - 1))
    };
    // Made when any owned maker lacks nothing; else the first maker's missing input.
    let missing: Option<Vec<&str>> = makers.into_iter().map(lacks).collect();
    missing.and_then(|m| m.first().copied())
}

/// The research building `id` waits on, while it is locked behind one not done (272).
pub(super) fn building_research(v: &View, id: &str) -> Option<&'static str> {
    if v.building(id).is_some_and(|b| b.unlocked) {
        return None;
    }
    match content().building(id).map(|b| &b.requires) {
        Some(hh_core::content::Requirement::Research { research }) => {
            v.research.iter().find(|r| r.id == research && !r.done).map(|r| r.id)
        }
        _ => None,
    }
}

/// What owned buildings make of `res` a day (content rates, working copies).
pub(super) fn made_a_day(v: &View, res: &str) -> Fx {
    v.buildings
        .iter()
        .filter_map(|b| b.produces.get(res).map(|x| x.mul_int(i64::from(b.active))))
        .fold(Fx::ZERO, |a, x| a + x)
}

/// What the owned copies, working or idle, make of `res` a day (272: the Mass Driver's pick).
pub(super) fn could_make_a_day(v: &View, res: &str) -> Fx {
    v.buildings
        .iter()
        .filter_map(|b| b.produces.get(res).map(|x| x.mul_int(i64::from(b.owned))))
        .fold(Fx::ZERO, |a, x| a + x)
}

/// The cheapest building that raises `res`'s cap and can be bought under the caps.
pub(super) fn cheapest_store(v: &View, res: &str) -> Option<String> {
    v.buildings
        .iter()
        .filter(|x| {
            x.unlocked
                && !x.at_limit
                && !cases::never(x.id)
                && stores(x.id, res)
                && within_caps(v, x)
                && reachable(v, x)
        })
        .min_by_key(|x| Generalist::worth(v, x))
        .map(|x| x.id.to_string())
}

/// Whether every cost of `b` fits under its resource's cap (no cap: fits).
pub(super) fn within_caps(v: &View, b: &BuildingView) -> bool {
    b.cost.iter().all(|(r, n)| cap(v, r).is_none_or(|c| *n <= c))
}

/// Whether building `id` raises the cap of `res` (content: the sim players' view leaves
/// the cards' `stores` out).
pub(super) fn stores(id: &str, res: &str) -> bool {
    content().building(id).is_some_and(|b| {
        b.effects.iter().any(|e| matches!(e, BuildingEffect::Store { resource, .. } if resource == res))
    })
}

/// Whether the bit of everything would buy `b`: unlocked, and it makes something not at
/// its cap or grants something (processors), or it is a pad while a good it carries is
/// made. Not storage alone (that comes by [`resolve`]), not a special case's skip.
pub(super) fn useful(v: &View, b: &BuildingView) -> bool {
    if !b.unlocked || b.at_limit || cases::skipped(b.id) || !reachable(v, b) {
        return false;
    }
    if b.id == roles::pad() || b.id == MASS_DRIVER {
        return v.pad_goods.iter().any(|g| owns_maker(v, g));
    }
    // Every input must have a maker it could have (else it starves at once).
    if b.upkeep
        .keys()
        .any(|r| r != "energy" && !owns_maker(v, r) && cheapest_maker(v, r).is_none() && amount(v, r) <= Fx::ZERO)
    {
        return false;
    }
    grants(b.id)
        || b.produces.iter().any(|(r, x)| *x > Fx::ZERO && !at_cap(v, r))
        // (A Dream's relief while it dreams, 277: the Meditation Garden.)
        || (dream_relief(b.id) > Fx::ZERO && dreams_a_day(v) > Fx::ZERO)
}

/// Whether building `id` grants something (processors): content, as [`stores`].
pub(super) fn grants(id: &str) -> bool {
    content().building(id).is_some_and(|b| b.effects.iter().any(|e| matches!(e, BuildingEffect::Grant { .. })))
}

/// What building `id` grants a copy, summed over its grant effects (processors).
pub(super) fn granted(id: &str) -> Fx {
    content().building(id).map_or(Fx::ZERO, |b| {
        b.effects
            .iter()
            .filter_map(|e| match e {
                BuildingEffect::Grant { amount, .. } => Some(*amount),
                _ => None,
            })
            .fold(Fx::ZERO, |a, x| a + x)
    })
}

/// What to buy toward a maker of `res`: its cheapest reachable maker, else the maker of
/// what the cheapest unlocked maker can't get (one level down).
pub(super) fn chain_maker(v: &View, res: &str) -> Option<String> {
    if let Some(m) = cheapest_maker(v, res) {
        return Some(m);
    }
    let m = v
        .buildings
        .iter()
        .filter(|b| {
            b.unlocked && !b.at_limit && !cases::never(b.id) && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO)
        })
        .min_by_key(|b| Generalist::worth(v, b))?;
    m.cost.keys().filter(|r| *r != "credits").find_map(|r| cheapest_maker(v, r).filter(|_| !owns_maker(v, r)))
}

/// [`earner`]'s content row.
pub(super) fn earner_cmd(v: &View) -> Option<&'static hh_core::content::Command> {
    earner(v).and_then(|e| content().command(e))
}

/// The best credit command it can run: makes credits alone, no effect; the most credits
/// a step less its non-energy costs at their prices.
pub(super) fn earner(v: &View) -> Option<&'static str> {
    earner_at(v, false)
}

/// [`earner`], with `no_energy` only one that eats no energy (`energy_hold`, 335).
pub(super) fn earner_at(v: &View, no_energy: bool) -> Option<&'static str> {
    let price = boredom_price(v);
    let open = |c: &&hh_core::content::Command| {
        c.effect.is_none()
            && c.produces.len() == 1
            && c.produces.get("credits").is_some_and(|x| *x > Fx::ZERO)
            && command_unlocked(v, &c.id)
            && c.costs.keys().all(|r| r == "energy" || owns_maker(v, r))
            && !(no_energy && c.costs.contains_key("energy"))
            // (Boredom priced, 277: a sale whose boredom costs more run than it earns is
            // no earner.)
            && step_worth(v, c, price) > Fx::ZERO
    };
    // The table's earner first, once it runs, while the objective is a project.
    if matches!(aim(v), Aim::Project(_)) {
        if let Some(c) = cases::earners().filter_map(|id| content().command(id)).find(|c| open(c)) {
            return Some(c.id.as_str());
        }
    }
    content().commands.iter().filter(open).max_by_key(|c| step_worth(v, c, price)).map(|c| c.id.as_str())
}

thread_local! {
    /// The processors whose steps [`flows`] counts as eating energy (484). Set at each look.
    static FED: std::cell::Cell<u32> = const { std::cell::Cell::new(u32::MAX) };
    /// `promote=0` (433): Promote's research is not [`researchable`]. Set at each look.
    static NO_PROMOTE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Sets how many processors' steps [`flows`] counts as eating energy (484).
pub(super) fn set_fed_steps(n: u32) {
    FED.with(|x| x.set(n));
}

/// Sets whether the player leaves Promote's research alone ([`researchable`]).
pub(super) fn set_no_promote(on: bool) {
    NO_PROMOTE.with(|x| x.set(on));
}

/// The maker of an input an unlocked credit command (as [`earner`] reads one) lacks.
pub(super) fn earner_input(v: &View) -> Option<String> {
    content()
        .commands
        .iter()
        .filter(|c| {
            c.effect.is_none()
                && c.produces.len() == 1
                && c.produces.contains_key("credits")
                && command_unlocked(v, &c.id)
        })
        // (The table's earner only where [`earner`] would run it: under a project.)
        .filter(|c| matches!(aim(v), Aim::Project(_)) || !cases::earners().any(|e| e == c.id))
        .flat_map(|c| c.costs.keys())
        .filter(|r| *r != "energy" && !owns_maker(v, r))
        .find_map(|r| cheapest_maker(v, r))
}
