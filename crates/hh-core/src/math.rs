//! Float factors (a curve with a fractional exponent), computed only
//! through the `libm` crate so native and wasm get the same bits, and handed back
//! as [`Fx`] at once. Platform `f64` transcendentals are banned in `hh-core`
//! (`clippy.toml`); add a function here instead of calling one. Whole powers need
//! no float: [`Fx::pow_int`].

use crate::fx::Fx;

/// `base ^ exp` for a fractional exponent: `libm::pow`, then `Fx::try_from_f64`
/// (floor of the float). `None` when out of `Fx`'s range or not a number.
pub fn pow_frac(base: Fx, exp: Fx) -> Option<Fx> {
    Fx::try_from_f64(libm::pow(base.to_f64(), exp.to_f64()))
}

/// `scale × (num / den) ^ exp`, a fractional exponent: one float product (`libm::pow`), then
/// `Fx::try_from_f64` (floor), so a small ratio keeps the scale's precision (268: Earth
/// Tech's row thresholds). `None` when out of `Fx`'s range, not a number, or `den` is 0.
pub fn scaled_pow_ratio(scale: Fx, num: i64, den: i64, exp: Fx) -> Option<Fx> {
    if den == 0 {
        return None;
    }
    Fx::try_from_f64(scale.to_f64() * libm::pow(num as f64 / den as f64, exp.to_f64()))
}

/// The point `turns` of a full turn round a circle of `radius` (0 is the +x axis, a
/// quarter turn +y): `libm::cos` and `libm::sin`, each floored to `Fx` at once.
pub fn on_circle(radius: Fx, turns: Fx) -> (Fx, Fx) {
    let a = std::f64::consts::TAU * turns.to_f64();
    let r = radius.to_f64();
    (Fx::from_f64(r * libm::cos(a)), Fx::from_f64(r * libm::sin(a)))
}

/// The odds a battle at strength ratio `ratio` is won (278, arrival.md *Odds*): `r^k / (1 +
/// r^k)`, `k = ln 9 / ln ratio_for_90`, so ratio 1 is even and `ratio_for_90` wins 9 in 10.
/// `ratio_for_90` must be above 1; a ratio of 0 or less has no chance.
pub fn win_odds(ratio: Fx, ratio_for_90: Fx) -> Fx {
    if ratio <= Fx::ZERO {
        return Fx::ZERO;
    }
    let k = libm::log(9.0) / libm::log(ratio_for_90.to_f64());
    let rk = libm::pow(ratio.to_f64(), k);
    Fx::try_from_f64(rk / (1.0 + rk)).unwrap_or(Fx::ONE).min(Fx::ONE)
}

/// The fortune a uniform draw `u` (0 to 1, exclusive) gives (278): `(u / (1 - u))^(1/k_f)`,
/// its log logistic and centered on 0. The battle's own error against the estimate (its win
/// curve's steepness `battle_k`, measured) already spreads the outcome, so the fortune adds
/// only the rest: `1/k_f² = 1/k² - 1/battle_k²`, `k` as in [`win_odds`] (logistic spreads add
/// as variances), and the two together give about [`win_odds`]. 1 (no fortune) when the
/// battle alone is already as spread as `ratio_for_90` asks.
pub fn fortune(u: Fx, ratio_for_90: Fx, battle_k: Fx) -> Fx {
    let k = libm::log(9.0) / libm::log(ratio_for_90.to_f64());
    let rest = 1.0 / (k * k) - 1.0 / (battle_k.to_f64() * battle_k.to_f64());
    if rest <= 0.0 {
        return Fx::ONE;
    }
    let u = u.to_f64();
    Fx::from_f64(libm::pow(u / (1.0 - u), libm::sqrt(rest)))
}

/// How many points fit round a circle of `radius` at least `spacing` apart along its
/// arc: the circumference over the spacing, floored (at least one).
pub fn fit_round(radius: Fx, spacing: Fx) -> u32 {
    let n = Fx::from_f64(std::f64::consts::TAU * radius.to_f64() / spacing.to_f64()).floor_int();
    u32::try_from(n.max(1)).unwrap_or(u32::MAX)
}
