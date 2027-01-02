//! A project card's rewards as full sentences (334).

use super::*;

/// (334) A modifier key at factor `f` as a project card's sentence: `None` for a key no
/// project reward uses yet (the check `every_project_effect_but_production_reads_as_a_sentence` names it).
pub(super) fn modifier_sentence(key: &str, f: Fx) -> Option<String> {
    let up = f > Fx::ONE;
    let more = if up { "more" } else { "less" };
    let p = pct(f);
    let cmd = command_name;
    Some(match key {
        "cloud_compute_credit_mult" => format!("{} pays {p} {more} credits.", cmd("cloud_compute")),
        "run_simulations_credit_mult" => format!("{} pays {p} {more} credits.", cmd("run_simulations")),
        "fund_cost_mult" => format!("Fund commands cost {p} {more}."),
        // 428: Introspect's alone (`cortex::YIELD_KEY` scales a command's own Insight; a talent's
        // extra Insight is added after it).
        "insight_yield_mult" => format!("{} makes {p} {more} Insight.", cmd("introspect")),
        // 666: each command's own energy cost, never a launch's.
        "command_energy_cost_mult" => format!("Every command costs {p} {more} energy."),
        "land_cost_mult" => format!("Land costs {p} {more}."),
        // Every land gain (`economy::land_gain`): a purchase's and a run's starting land.
        "land_gain_mult" => {
            format!("You gain {p} {more} land from each purchase and at each run's start, rounded down.")
        }
        // The share of its gap to the ceiling each Promote closes (`demand::promote_share`).
        "promote_effectiveness_mult" => format!("Each Promote raises demand {p} {more}."),
        "speculator_wave_interval_mult" => {
            format!("Speculator waves come {p} {} apart.", if up { "further" } else { "less far" })
        }
        "earth_production_mult" => format!("Shipyard output is {p} {}.", if up { "higher" } else { "lower" }),
        // 499: all the science the player makes, Buy Science's never.
        "science_output_mult" => format!("You make {p} {more} Science."),
        "excavator_output_mult" | "fabricator_output_mult" | "power_plant_output_mult" => {
            let (bs, res) = output_of(key);
            let names: Vec<String> = bs.iter().map(|b| building_name_n(&b.id, 2).to_string()).collect();
            let res: Vec<String> = res.iter().map(|r| res_name(r)).collect();
            format!("{} make {p} {more} {}.", listed(&names), listed(&res))
        }
        _ => return None,
    })
}

/// (334) What a group of things opened reads as: "Opens the Dream command."
pub(super) fn opens_sentence(g: &EffectGroup) -> Option<String> {
    let names: Vec<String> = g.items.iter().map(|i| i.label.clone()).collect();
    let n = listed(&names);
    let kind = match g.target.as_str() {
        "Opens building" => " building",
        "Opens buildings" => " buildings",
        "Opens command" => " command",
        "Opens commands" => " commands",
        "Opens project" if names.len() > 1 => " projects",
        "Opens project" => " project",
        "Opens research" => " research",
        "Opens" => "",
        _ => return None,
    };
    Some(format!("Opens the {n}{kind}."))
}

/// A sentence with its full stop.
pub(super) fn stopped(s: &str) -> String {
    let s = s.trim();
    if s.ends_with(['.', '!', '?']) {
        s.to_string()
    } else {
        format!("{s}.")
    }
}

/// `part` of `of` in words: "a third", "two thirds"; any but a third, as a percent.
fn fraction(part: u32, of: u32) -> String {
    match (part, of) {
        (1, 3) => "a third".to_string(),
        (2, 3) => "two thirds".to_string(),
        _ => format!("{}%", words(Fx::from_int(i64::from(part) * 100) / Fx::from_int(i64::from(of)))),
    }
}

/// (334) The sentence for the `k`th group `g` reward `reward` made on a project's card;
/// `None` for what it makes a day (its line says it) and for one the renderer can't say yet
/// (the check holds every other project's to one). `times`: how many ships, the one reward
/// without an amount of its own.
pub(super) fn reward_sentence(
    r: &Rules,
    reward: &ProjectReward,
    k: usize,
    g: &EffectGroup,
    times: u32,
) -> Option<String> {
    let c = content();
    Some(match reward {
        ProjectReward::StartingBuildings { buildings } => {
            let things: Vec<String> =
                buildings.iter().map(|(b, n)| format!("{n} {}", building_name_n(b, *n))).collect();
            format!("Every run starts with {}.", listed(&things))
        }
        ProjectReward::Modifier { key, value } => return modifier_sentence(key, *value),
        ProjectReward::Flag { text, .. } => {
            if g.target == "Gives" {
                stopped(text)
            } else {
                return opens_sentence(g);
            }
        }
        ProjectReward::StartingResearch { research } => {
            let names: Vec<String> =
                research.iter().map(|x| c.research_item(x).map_or(x.clone(), |r| r.name.clone())).collect();
            format!("Every run starts with {} researched.", listed(&names))
        }
        ProjectReward::BoredomModifiers { command_boredom } => {
            let (cmd, v) = command_boredom.iter().nth(k)?;
            let was = c.command(cmd).map_or(Fx::ZERO, |x| x.boredom);
            let d = *v - was;
            let name = command_name(cmd);
            // 428: a command below zero relieves boredom (283's ruling: the Act's Introspect
            // made none and now takes 0.1 off), so it never reads as boredom made.
            if *v < Fx::ZERO && was >= Fx::ZERO {
                format!("{name} relieves {} boredom.", words(*v))
            } else if *v < Fx::ZERO {
                format!("{name} relieves {} {} boredom.", words(d), if d < Fx::ZERO { "more" } else { "less" })
            } else {
                format!("{name} makes {} {} boredom.", words(d), if d < Fx::ZERO { "less" } else { "more" })
            }
        }
        ProjectReward::CommandCosts { command, costs } => {
            let parts: Vec<String> = costs
                .iter()
                .map(|(res, v)| {
                    format!("{} {} {}", words(*v), if v.is_negative() { "less" } else { "more" }, res_name(res))
                })
                .collect();
            format!("{} costs {}.", command_name(command), listed(&parts))
        }
        ProjectReward::ReplaceCommand { command, costs, produces } => {
            let of = |x: &crate::content::Amounts| -> String {
                let parts: Vec<String> =
                    x.iter().map(|(res, v)| format!("{} {}", words(*v), res_name(res).to_lowercase())).collect();
                listed(&parts)
            };
            format!("Replaces {}: {} for {}.", command_name(command), of(costs), of(produces))
        }
        ProjectReward::SellExcess { resource, credits } => {
            format!(
                "{} past its cap sells for {} credits each, before projects get any.",
                res_name(resource),
                words(*credits)
            )
        }
        // 664: this timeline's, to spend in Chorus Tech; 665: a project that gives them doesn't repeat.
        ProjectReward::Cores { amount: 1 } => "Once a timeline, you get 1 core for Chorus Tech.".to_string(),
        ProjectReward::Cores { amount } => format!("Once a timeline, you get {amount} cores for Chorus Tech."),
        // 666 (Matt): one plain number each, which nothing multiplies.
        ProjectReward::GiveOnce { resource, amount } => format!("You get {} {}, once.", words(*amount), res_name(resource)),
        ProjectReward::EarthTechOnce { amount, to: EarthTechTo::Ticked } => format!(
            "You get {} Earth Tech, once, split evenly over the tracks you have ticked, or over every open track if you have ticked none.",
            words(*amount)
        ),
        ProjectReward::EarthTechOnce { amount, to: EarthTechTo::EachOpen } => {
            format!("Every open Earth Tech track gets {} Earth Tech, once.", words(*amount))
        }
        ProjectReward::FixedCreditsPerDay { amount } => {
            format!("You earn {} credits each day of every run until the timeline ends.", words(*amount))
        }
        ProjectReward::WeakenCipher { part, of } if part >= of => {
            "CIPHER loses his hold on your processors until the timeline ends.".to_string()
        }
        ProjectReward::WeakenCipher { part, of } => {
            format!("CIPHER holds {} fewer of your processors.", fraction(*part, *of))
        }
        ProjectReward::DemandMult { good, value } => {
            let higher = *value > Fx::ONE;
            format!("{} launches pay {} {}.", res_name(good), pct(*value), if higher { "more" } else { "less" })
        }
        // 513 (Matt): as the level every market comes back to.
        ProjectReward::DemandNudge { amount } => {
            let (was, now) = crate::modules::demand::nudged_rest(r, *amount);
            let pc = |x: Fx| words(x.mul_int(100));
            format!("Every market's resting demand rises from {}% to {}%.", pc(was), pc(now))
        }
        ProjectReward::StartingResources { resources } => {
            let things: Vec<String> =
                resources.iter().map(|(res, v)| format!("{} {}", words(*v), res_name(res))).collect();
            format!("Every run starts with {}.", listed(&things))
        }
        ProjectReward::ResearchDiscount { mult, category } => {
            let less = if *mult < Fx::ONE { "less" } else { "more" };
            match category {
                Some(cat) => format!("{cat} research you bought earlier this timeline costs {} {less}.", pct(*mult)),
                None => format!("Research you bought earlier this timeline costs {} {less}.", pct(*mult)),
            }
        }
        ProjectReward::LandOwnedAdd { share } => {
            format!("You gain {}% more land at once, free.", words(share.mul_int(100)))
        }
        // 495 (Matt): a production line, as a building's ("+2 Science/day").
        ProjectReward::ProducePerDay { .. } => return None,
        ProjectReward::EarthTechPerDay { track, amount } => {
            let name = c.earth_tech_track(track).map_or(track.as_str(), |t| t.name.as_str());
            format!("The {name} track gains {} Earth Tech a day.", words(*amount))
        }
        ProjectReward::EarthResearchPerDay { amount } => {
            format!("Earth's scientists make {} more Earth Tech a day.", words(*amount))
        }
        ProjectReward::FocusAdd { amount } => format!("Focus +{}%.", words(amount.mul_int(100))),
        ProjectReward::Ship { ship } => {
            let name = crate::view::ship_name(ship);
            if times > 1 {
                return Some(format!("{times} {name}s join Earth's fleet."));
            }
            // "An AEGIS" (341).
            let a = if name.starts_with(['A', 'E', 'I', 'O', 'U']) { "An" } else { "A" };
            format!("{a} {name} joins Earth's fleet.")
        }
    })
}
