//! **Reserves** (663, Matt): one for each resource, which what drains a stock on its own respects: the
//! project drain, Load Pads, the Mass Driver's loading and CIPHER's Autopay (docs/rules/reserves.md). [`kept`] is the one place
//! that says what is held back; building, land, research, costs, upkeep, a launch, the Science sent to Earth,
//! excess production and a ransom paid by hand or by a line never ask it. Career settings: kept through retirements, falls and wins.

use super::economy::{self, BOREDOM, LAND, PROCESSORS};
use crate::content::content;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, Reserve};

/// `reserve on` and `reserve off`: the switch, in the resource's place on a program line.
pub const ON: &str = "on";
pub const OFF: &str = "off";

/// All of a storage, in a percent reserve.
pub const WHOLE: u32 = 100;

/// The resources with no reserve: land, processors and boredom (Matt), and the two nothing that
/// respects one ever takes.
const NONE: &[&str] = &[LAND, PROCESSORS, BOREDOM, super::earth_tech::EARTH_TECH_POINTS, super::cortex::INSIGHT];

/// `id` is a resource that can have a reserve.
pub fn takes(id: &str) -> bool {
    content().resource(id).is_some() && !NONE.contains(&id)
}

/// The resources that can have one, in content order.
pub fn all() -> impl Iterator<Item = &'static crate::content::Resource> {
    content().resources.iter().filter(|x| takes(&x.id))
}

/// `res`'s reserve is the player's to see and set: a resource shown, or one with a reserve already.
pub fn listed(g: &GameState, res: &crate::content::Resource) -> bool {
    takes(&res.id) && (economy::shown(g, res) || g.career.reserves.amounts.contains_key(&res.id))
}

/// Why a reserve of `n` percent is none, whatever it is of.
pub fn check_percent(n: u32) -> Result<(), String> {
    if n > WHOLE {
        return Err(format!("a reserve is at most {WHOLE}% of storage"));
    }
    Ok(())
}

/// Why `resource` can't be given `reserve`, if it can't.
pub fn check(resource: &str, reserve: Reserve) -> Result<(), String> {
    let Some(res) = content().resource(resource) else { return Err(format!("unknown resource {resource:?}")) };
    let many = res.name.ends_with('s');
    if !takes(resource) {
        return Err(format!("{} {} no reserve", res.name, if many { "take" } else { "takes" }));
    }
    match reserve {
        Reserve::N(_) => Ok(()),
        Reserve::Percent(_) if res.cap.is_none() => Err(format!(
            "{} {} no storage limit to take a percent of, so write an amount: reserve {} 1k",
            res.name,
            if many { "have" } else { "has" },
            res.name.to_lowercase()
        )),
        Reserve::Percent(n) => check_percent(n),
    }
}

/// The reserve set on `resource`, whether or not the switch is on (0: none).
pub fn set_on(g: &GameState, resource: &str) -> Reserve {
    g.career.reserves.amounts.get(resource).copied().unwrap_or(Reserve::N(0))
}

/// What a reserve of `reserve` keeps of `resource` now: its number, or that percent of its storage.
pub fn amount(r: &Rules, g: &GameState, resource: &str, reserve: Reserve) -> Fx {
    match reserve {
        Reserve::N(n) => Fx::from_int(i64::from(n)),
        Reserve::Percent(n) => economy::cap(r, g, resource)
            .map_or(Fx::ZERO, |cap| cap.mul_div(Fx::from_int(i64::from(n)), Fx::from_int(i64::from(WHOLE)))),
    }
}

/// What is held back of `resource` now: 0 with reserves off, or with none set.
pub fn kept(r: &Rules, g: &GameState, resource: &str) -> Fx {
    match g.career.reserves.amounts.get(resource) {
        Some(&x) if !g.career.reserves.off => amount(r, g, resource, x),
        _ => Fx::ZERO,
    }
}

/// What is on hand of `resource` over its reserve: what a drain or a Load may take.
pub fn spare(r: &Rules, g: &GameState, resource: &str) -> Fx {
    (g.amount(resource) - kept(r, g, resource)).max(Fx::ZERO)
}

/// `reserve`, or `None` where it keeps nothing (0 and 0% alike).
fn some(reserve: Reserve) -> Option<Reserve> {
    (!matches!(reserve, Reserve::N(0) | Reserve::Percent(0))).then_some(reserve)
}

/// Setting `resource`'s reserve to `reserve` would change it.
fn changes(g: &GameState, resource: &str, reserve: Reserve) -> bool {
    g.career.reserves.amounts.get(resource).copied() != some(reserve)
}

/// Sets `resource`'s reserve, by hand or by a program's line: the last to set it wins. The switch stays
/// as it is. Whether it changed (0 and 0% are both none).
pub fn set(g: &mut GameState, resource: &str, reserve: Reserve) -> Result<bool, String> {
    check(resource, reserve).map_err(|why| format!("reserve: {why}"))?;
    if !changes(g, resource, reserve) {
        return Ok(false);
    }
    let amounts = &mut g.career.reserves.amounts;
    match some(reserve) {
        Some(x) => amounts.insert(resource.to_string(), x),
        None => amounts.remove(resource),
    };
    Ok(true)
}

/// Turns every reserve on or off; the numbers stay. Whether that changed anything.
pub fn switch(g: &mut GameState, on: bool) -> bool {
    std::mem::replace(&mut g.career.reserves.off, !on) == on
}
