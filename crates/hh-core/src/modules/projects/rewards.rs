//! What completed projects give: standing rewards and the readers the other modules ask, research and
//! resources at a run's start, land and ships. Split from `projects.rs`, whose names it shares.

use super::*;

/// The rewards of every completed project, in content order (the order their
/// multipliers apply in, so the products floor the same way everywhere).
pub fn live_rewards(g: &GameState) -> impl Iterator<Item = &'static ProjectReward> + '_ {
    completed_in_order(g).into_iter().flat_map(|(p, _)| p.rewards.iter())
}

/// A completed project's multiplier reward, stacked per completion by the
/// bonus-stacking ruling: one source's bonuses add, so `n` completions of a
/// ×`v` reward give `1 + (v − 1) × n` (a one-off row: `v`).
pub fn stacked(v: Fx, n: u32) -> Fx {
    (Fx::ONE + (v - Fx::ONE).mul_int(i64::from(n))).max(Fx::ZERO)
}

/// Like [`live_rewards`], with each reward's project.
pub fn live_rewards_of(g: &GameState) -> impl Iterator<Item = (&'static Project, &'static ProjectReward)> + '_ {
    completed_in_order(g).into_iter().flat_map(|(p, _)| p.rewards.iter().map(move |r| (p, r)))
}

/// What completed projects add to Earth's own research a day (444, `earth_research_per_day`),
/// each with its amount times its completions, in content order.
pub fn earth_research(g: &GameState) -> Vec<(&'static Project, Fx)> {
    amounts(g, |r| match r {
        ProjectReward::EarthResearchPerDay { amount } => Some(*amount),
        _ => None,
    })
}

/// What completed projects add to Focus's share (448, `focus_add`), each with its amount
/// times its completions, in content order.
pub fn focus_added(g: &GameState) -> Vec<(&'static Project, Fx)> {
    amounts(g, |r| match r {
        ProjectReward::FocusAdd { amount } => Some(*amount),
        _ => None,
    })
}

/// Each completed project's reward `amount` picks, times its completions, in content order.
fn amounts(g: &GameState, amount: impl Fn(&ProjectReward) -> Option<Fx>) -> Vec<(&'static Project, Fx)> {
    let mut v = Vec::new();
    for (p, n) in completed_in_order(g) {
        v.extend(p.rewards.iter().filter_map(&amount).map(|a| (p, a.mul_int(i64::from(n)))));
    }
    v
}

/// Like [`live_rewards`], with each reward's project's completion count.
pub fn live_rewards_counted(g: &GameState) -> impl Iterator<Item = (&'static ProjectReward, u32)> + '_ {
    completed_in_order(g).into_iter().flat_map(|(p, n)| p.rewards.iter().map(move |r| (r, n)))
}

/// (515) A completed project's `land_owned_add` rewards, once a completion: that share of the
/// land owned now (free plus built on), rounded down to whole land, as free land.
pub(super) fn grant_land(g: &mut GameState, p: &Project) {
    for rw in &p.rewards {
        if let ProjectReward::LandOwnedAdd { share } = rw {
            let land = (crate::modules::economy::land_owned(g) * *share).floor_whole();
            g.add(crate::modules::economy::LAND, land);
            g.track(&format!("project:{}", p.id), crate::modules::economy::LAND, land, Fx::ZERO);
        }
    }
}

/// A completed project's `ship` rewards join the timeline's fleet at Earth, one each a
/// completion (248: AEGIS; 299: a Ships-group row's every completion adds one). Not rebuilt
/// if lost; a fall takes it with the fleet.
pub(super) fn grant_ships(g: &mut GameState, p: &Project) {
    for rw in &p.rewards {
        if let ProjectReward::Ship { ship } = rw {
            add_ship(g, ship, true);
        }
    }
}

/// One warship of `kind` joins the timeline's fleet at Earth, at full hull, today.
fn add_ship(g: &mut GameState, kind: &str, yours: bool) {
    let Some(t) = g.saga.timeline.as_mut() else { return };
    let ship = crate::modules::scouts::new_ship(kind.to_string(), t.day, yours);
    t.swarm.ships.push(ship);
}

/// Ships-group completions this timeline (299; the `ship_built` condition).
pub fn ships_built(g: &GameState) -> u32 {
    content().projects.iter().filter(|p| p.is_ship()).map(|p| completions(g, p)).sum()
}

/// (299, A Ship of Your Own's reward, once) A second ship of the class of this timeline's
/// first Ships-group completion (the career log's, since the timeline's start) joins the
/// fleet, from Earth's yards. AEGIS (the group's one project built once) gives the strongest
/// class Earth's yards build instead (`battle::unit_strength`; the first in config order on a
/// tie).
pub fn bonus_ship(g: &mut GameState) {
    let start = g.career.log.iter().rposition(|e| e.kind == "timeline_end").map_or(0, |i| i + 1);
    let first = g.career.log[start..]
        .iter()
        .filter(|e| e.kind == "project")
        .find_map(|e| content().project(&e.id).filter(|p| p.is_ship()));
    let again = first.is_some_and(|p| p.repeat.is_some());
    let Some(kind) = first.and_then(|p| {
        p.rewards.iter().find_map(|r| if let ProjectReward::Ship { ship } = r { Some(ship.clone()) } else { None })
    }) else {
        return;
    };
    let kind = if again {
        kind
    } else {
        let rules = crate::battle::shipped();
        let mut best: Option<(Fx, String)> = None;
        for s in crate::modules::earth_tech::open_ships(g) {
            let v = crate::battle::unit_strength(rules, &s);
            if best.as_ref().is_none_or(|(b, _)| v > *b) {
                best = Some((v, s));
            }
        }
        let Some((_, s)) = best else { return };
        s
    };
    add_ship(g, &kind, false);
}

/// A live project reward holds the flag (a `flag` reward lives only while
/// its project counts as completed).
pub fn flag_live(g: &GameState, flag: &str) -> bool {
    // The projects rewarding each flag, found once (content is fixed for the process):
    // `career::flag_set` asks many times a day, each ask a scan of every project's rewards
    // before (262).
    static INDEX: std::sync::OnceLock<BTreeMap<&'static str, Vec<&'static Project>>> = std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| {
        let mut ix: BTreeMap<&'static str, Vec<&'static Project>> = BTreeMap::new();
        for p in &content().projects {
            for r in &p.rewards {
                if let ProjectReward::Flag { flag, .. } = r {
                    ix.entry(flag.as_str()).or_default().push(p);
                }
            }
        }
        ix
    });
    index.get(flag).is_some_and(|ps| ps.iter().any(|p| completions(g, p) > 0))
}

/// Every live `starting_research` reward's items count as bought this run
/// (and known to the career): at completion and at a scenario's start (a run's start grants
/// them itself, `career::new_run`).
pub fn grant_starting_research(g: &mut GameState) {
    for (_, id) in starting_research(g) {
        grant_research(g, id);
    }
}

/// The items live `starting_research` rewards give, each with its project, in content order.
pub fn starting_research(g: &GameState) -> Vec<(&'static Project, &'static str)> {
    live_rewards_of(g)
        .filter_map(
            |(p, r)| if let ProjectReward::StartingResearch { research } = r { Some((p, research)) } else { None },
        )
        .flat_map(|(p, research)| research.iter().map(move |id| (p, id.as_str())))
        .collect()
}

/// Item `id` counts as bought this run, and is known to the career.
pub(in crate::modules) fn grant_research(g: &mut GameState, id: &str) {
    g.run.research.insert(id.to_string());
    g.career.researched.insert(id.to_string());
}

/// Completed projects' `command_costs` on `command` (283), summed by resource: each
/// execution's extra price.
pub fn command_costs(g: &GameState, command: &str) -> Vec<(String, Fx)> {
    // Each command's `command_costs` rewards (project, costs) in content order, found once
    // (305: asked at every command a program runs).
    type Ix = BTreeMap<&'static str, Vec<(&'static Project, &'static Amounts)>>;
    static INDEX: std::sync::OnceLock<Ix> = std::sync::OnceLock::new();
    let ix = INDEX.get_or_init(|| {
        let mut ix = Ix::new();
        for p in &content().projects {
            for r in &p.rewards {
                if let ProjectReward::CommandCosts { command: c, costs } = r {
                    ix.entry(c.as_str()).or_default().push((p, costs));
                }
            }
        }
        ix
    });
    let mut out: Vec<(String, Fx)> = Vec::new();
    for &(p, costs) in ix.get(command).map_or(&[][..], Vec::as_slice) {
        if completions(g, p) > 0 {
            out.extend(costs.iter().map(|(res, &v)| (res.clone(), v)));
        }
    }
    out
}

/// The completed project whose `replace_command` stands in for `command` (513), with the costs
/// and output it gives; the last in content order, if several did.
pub fn replaced_command(
    g: &GameState,
    command: &str,
) -> Option<(&'static Project, &'static Amounts, &'static Amounts)> {
    static GIVERS: std::sync::OnceLock<Vec<(&'static Project, &'static ProjectReward)>> = std::sync::OnceLock::new();
    let givers = GIVERS.get_or_init(|| {
        let all = content().projects.iter().flat_map(|p| p.rewards.iter().map(move |r| (p, r)));
        all.filter(|(_, r)| matches!(r, ProjectReward::ReplaceCommand { .. })).collect()
    });
    givers.iter().rev().find_map(|&(p, r)| match r {
        ProjectReward::ReplaceCommand { command: c, costs, produces } if c == command && completions(g, p) > 0 => {
            Some((p, costs, produces))
        }
        _ => None,
    })
}

/// Completed projects' `sell_excess` rewards (283), content order: (project, resource,
/// credits a unit past its cap).
pub fn sell_excess(g: &GameState) -> Vec<(&'static str, &'static str, Fx)> {
    let mut out = Vec::new();
    for (p, _) in completed_in_order(g) {
        for r in &p.rewards {
            if let ProjectReward::SellExcess { resource, credits } = r {
                out.push((p.id.as_str(), resource.as_str(), *credits));
            }
        }
    }
    out
}

/// What completed projects make this day (486, `produce_per_day`), each its amount times its
/// completions through a building's multipliers (`economy::as_produced`), as production under
/// the project's name (`project:<id>`). Energy passes ATLAS's Grid disruption as buildings'
/// does. After the buildings, so from the day after the completion; a retirement's gap plays no
/// days.
pub fn day(r: &Rules, g: &mut GameState) {
    for (p, n) in completed_in_order(g) {
        for reward in &p.rewards {
            let ProjectReward::ProducePerDay { resource, amount } = reward else { continue };
            let made = crate::modules::economy::as_produced(r, g, resource, amount.mul_int(i64::from(n)));
            crate::modules::income::produce(r, g, &format!("project:{}", p.id), resource, made);
            if resource == ENERGY {
                crate::modules::atlas::drain(g, made);
            }
        }
    }
}

/// The completed projects whose reward keeps research across runs (`starting_research`), in
/// content order, each once (429: the Research header names them).
pub fn research_keepers(g: &GameState) -> Vec<&'static Project> {
    let mut out: Vec<&'static Project> = Vec::new();
    for (p, r) in live_rewards_of(g) {
        if matches!(r, ProjectReward::StartingResearch { .. }) && !out.iter().any(|x| x.id == p.id) {
            out.push(p);
        }
    }
    out
}

/// Resources added at the start of every run from completed projects' `starting_resources`
/// (271), once each (a project done for good has one completion).
pub fn starting_resources(g: &GameState) -> Vec<(&'static Project, String, Fx)> {
    let mut out = Vec::new();
    for (p, r) in live_rewards_of(g) {
        if let ProjectReward::StartingResources { resources } = r {
            out.extend(resources.iter().map(|(res, &v)| (p, res.clone(), v)));
        }
    }
    out
}

/// Every completed project's `demand_nudge` (271), summed: each market's demand level
/// rises by it a day.
pub fn demand_nudge(g: &GameState) -> Fx {
    live_rewards(g).fold(Fx::ZERO, |s, r| if let ProjectReward::DemandNudge { amount } = r { s + *amount } else { s })
}

/// `good`'s demand factor at launch from completed projects' `demand_mult` (271), multiplied.
pub fn demand_mult(g: &GameState, good: &str) -> Fx {
    live_rewards(g).fold(Fx::ONE, |m, r| match r {
        ProjectReward::DemandMult { good: x, value } if x == good => m * *value,
        _ => m,
    })
}

/// Free buildings at the start of every run from completed projects.
pub fn starting_bonus(g: &GameState) -> Vec<(&'static Project, String, u32)> {
    // Stacked per completion (bonus stacking): n completions give n × each.
    let mut out = Vec::new();
    for (p, times) in completed_in_order(g) {
        for reward in &p.rewards {
            if let ProjectReward::StartingBuildings { buildings } = reward {
                out.extend(buildings.iter().map(|(b, &n)| (p, b.clone(), n.saturating_mul(times))));
            }
        }
    }
    out
}
