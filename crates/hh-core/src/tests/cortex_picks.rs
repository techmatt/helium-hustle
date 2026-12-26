//! 497's changed talents in play: a full pad's launch easing boredom, Buy Science's price, the
//! cut on every research's price, and Science and Circuit Board contributions.

use super::support::{own, program};
use super::{f, rules, set};
use crate::content::content;
use crate::modules::{cortex, economy, programs, projects, research, shipments};
use crate::{Fx, GameState, Rules};

/// `node` held and working, with a split's `part`.
fn hold(g: &mut GameState, node: &str, part: Option<u32>) {
    g.career.cortex.ranks.insert(node.into(), 1);
    if let Some(k) = part {
        g.career.cortex.picks.insert(node.into(), k);
    }
}

/// A game past Burnout's start with one pad of Helium-3 loaded to `share` of full, fueled and
/// powered, at 100 boredom.
fn at_the_pad(r: &Rules, share: &str) -> GameState {
    let mut g = r.new_game(7);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    own(&mut g, "launch_pad", 1);
    own(&mut g, "battery", 6);
    g.run.pads[0].good = Some("he3".into());
    g.run.pads[0].cargo = shipments::pad_capacity(r, &g) * f(share);
    set(&mut g, "propellant", "50");
    set(&mut g, "energy", "300");
    set(&mut g, "boredom", "100");
    g
}

fn eased(g: &GameState) -> Option<Fx> {
    g.run.boredom_sources.get(shipments::FULL_LAUNCH_SOURCE).copied()
}

#[test]
fn a_full_pads_launch_removes_boredom_with_the_talent_alone() {
    let r = rules();
    let by_hand = |g: &mut GameState| r.apply(g, &crate::Action::Launch { pad: 0 }).unwrap();
    // Without the talent, or with the split's other part: nothing.
    let mut g = at_the_pad(&r, "1");
    by_hand(&mut g);
    assert_eq!((g.amount("boredom"), eased(&g)), (f("100"), None));
    let mut g = at_the_pad(&r, "1");
    hold(&mut g, "serenity-calm", Some(1));
    by_hand(&mut g);
    assert_eq!((g.amount("boredom"), eased(&g)), (f("100"), None));
    // By hand, a full pad: 5 off, its own row in both boredom breakdowns. Flat: neither a high
    // Humanist rank nor a Dream talent changes it.
    let mut g = at_the_pad(&r, "1");
    hold(&mut g, "serenity-calm", Some(0));
    hold(&mut g, "serenity-sleep", Some(0));
    super::set_rank(&r, &mut g, "humanist", 5);
    by_hand(&mut g);
    assert_eq!((g.amount("boredom"), eased(&g)), (f("95"), Some(f("-5"))));
    let v = r.view(&g);
    assert_eq!(v.pads[0].boredom_cut, f("5"), "the pad's card");
    assert!(v.boredom.sources.iter().any(|(_, label, x)| label == "Full pad launches" && *x == f("-5")));
    let day = v.breakdown.iter().find(|b| b.resource == economy::BOREDOM).unwrap();
    assert!(day.rows.iter().any(|x| x.label == "Full pad launches" && x.consumed == f("5")));
    // By a program.
    let mut g = at_the_pad(&r, "1");
    hold(&mut g, "serenity-calm", Some(0));
    g.career.completed_quests.insert("qfull_load".into());
    program(&r, &mut g, &[("launch_pads", 1)]);
    r.advance(&mut g, 1);
    assert_eq!((g.run.pads[0].cargo, eased(&g)), (Fx::ZERO, Some(f("-5"))));
    // Never below zero.
    let mut g = at_the_pad(&r, "1");
    hold(&mut g, "serenity-calm", Some(0));
    set(&mut g, "boredom", "2");
    by_hand(&mut g);
    assert_eq!((g.amount("boredom"), eased(&g)), (Fx::ZERO, Some(f("-2"))));
    // A part-full pad; a full pad as the bigger-pads talent has it.
    let mut g = at_the_pad(&r, "0.99");
    hold(&mut g, "serenity-calm", Some(0));
    by_hand(&mut g);
    assert_eq!((g.amount("boredom"), eased(&g)), (f("100"), None));
    let mut g = at_the_pad(&r, "1");
    hold(&mut g, "serenity-calm", Some(0));
    hold(&mut g, "logistics-pads", None);
    by_hand(&mut g);
    assert_eq!(eased(&g), None, "a plain pad's cargo on a bigger pad");
    // Sandbox freezes boredom, a launch by hand between its days too.
    let mut g = at_the_pad(&r, "1");
    hold(&mut g, "serenity-calm", Some(0));
    g.run.sandbox = true;
    by_hand(&mut g);
    assert_eq!((g.amount("boredom"), eased(&g)), (f("100"), None));
}

#[test]
fn a_mass_driver_launch_removes_no_boredom() {
    let r = rules();
    let mut g = super::with_tech(&r, &["mass_driver_tech"]);
    own(&mut g, "mass_driver", 5);
    own(&mut g, "battery", 6);
    hold(&mut g, "serenity-calm", Some(0));
    g.run.driver.good = Some("he3".into());
    g.run.driver.cargo = r.p.shipments.driver_capacity;
    set(&mut g, "energy", "300");
    set(&mut g, "boredom", "100");
    let shipped = g.run.stats.shipments;
    r.advance(&mut g, 1);
    assert_eq!(g.run.stats.shipments, shipped + 1, "it launched");
    assert_eq!(eased(&g), None);
}

#[test]
fn buy_science_costs_what_its_talents_text_says() {
    let r = rules();
    let mut g = r.new_game(7);
    let c = content().command("buy_science").unwrap();
    let price = |g: &GameState| programs::flows(&r, g, c).0["credits"];
    assert_eq!(price(&g), f("15"));
    hold(&mut g, "logic-science", Some(0));
    assert_eq!(price(&g), f("15"));
    hold(&mut g, "logic-science", Some(1));
    assert_eq!(price(&g), f("10"));
    assert_eq!(crate::modules::cortex::talent_name("logic-science#1"), "Buy Science costs 10 credits");
}

#[test]
fn a_logic_talent_takes_a_fifth_off_every_research() {
    let r = rules();
    let mut g = r.new_game(7);
    let price = |g: &GameState, id: &str| research::price(&r, g, content().research_item(id).unwrap());
    let untagged = content().research.iter().filter(|x| x.ideology.is_none());
    let before: Vec<_> = untagged.map(|x| (x.id.as_str(), price(&g, &x.id))).collect();
    let theorem = price(&g, "abstract_theorems_s");
    hold(&mut g, "logic-memory", None);
    for (id, was) in before {
        assert_eq!(price(&g, id), was * f("0.8"), "{id}");
    }
    assert_eq!((theorem, price(&g, "abstract_theorems_s")), (f("40000"), f("32000")));
}

#[test]
fn contributions_of_science_and_circuits_go_further() {
    let r = rules();
    let mut g = r.new_game(7);
    hold(&mut g, "logic-contrib", None);
    for (res, m) in [("science", "1.25"), ("circuits", "1.25"), ("titanium", "1"), ("credits", "1")] {
        assert_eq!(projects::contribution_mult(&r, &g, res), f(m), "{res}");
    }
}
