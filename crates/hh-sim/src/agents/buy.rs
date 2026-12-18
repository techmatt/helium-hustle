//! The purchase every player that buys buildings shares (the author, the generalist and the
//! `greedy` fixture): a building, land first when it is short ([`try_buy`]), and land alone
//! as a step for sparse looks ([`buy_land_for`]). Split from `builder.rs` (230), which keeps
//! the `greedy` fixture's scores.

use hh_core::{Action, Fx};

use super::{amount, credits_price, Player};

/// Buys `id` if it can (land first when short and credits allow).
/// Returns whether a building was bought.
pub fn try_buy(p: &mut Player, id: &str) -> bool {
    let v = p.view();
    let Some(b) = v.building(id) else { return false };
    if amount(v, "land") < Fx::from_int(b.land as i64) {
        let price_credits = credits_price(b);
        if amount(v, "credits") >= v.land_price + price_credits {
            let _ = p.apply(&Action::BuyLand);
            // A kept view (`Player::set_seat`) still shows the land short.
            p.refresh();
        }
    }
    let v = p.view();
    let Some(b) = v.building(id) else { return false };
    if b.affordable {
        let a = b.buy.clone();
        return p.apply(&a).is_ok();
    }
    false
}

/// Land as a step of the purchase chain, for sparse looks (Matt, 2026-11-29; 171:
/// casual's sparse-look purchases include land, as a human glancing in would): buys
/// land when `id` is short of it and credits cover the land alone, not only the land
/// and the price ([`try_buy`]), so the next look's buy doesn't wait on it.
/// Returns whether it bought.
pub fn buy_land_for(p: &mut Player, id: &str) -> bool {
    let v = p.view();
    let Some(b) = v.building(id) else { return false };
    amount(v, "land") < Fx::from_int(i64::from(b.land))
        && amount(v, "credits") >= v.land_price
        && p.apply(&Action::BuyLand).is_ok()
}
