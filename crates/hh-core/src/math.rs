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

/// The `k`-th root of `x` as a float (`libm::pow(x, 1/k)`), for a caller outside `hh-core`
/// that needs a root with the same bits natively and in wasm (hh-sim's priced purchases).
pub fn root_f64(x: f64, k: u32) -> f64 {
    libm::pow(x, 1.0 / f64::from(k))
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

/// The soft average of `xs` (555, arrival-fleets.md *Strength by color*):
/// `(Σ w·x^power / Σ w) ^ (1 / power)`, 0 when every `x` is 0 (none may be below it). Equal ones
/// average to themselves exactly.
pub fn soft_mean(xs: &[Fx], weights: &[Fx], power: Fx) -> Fx {
    let most = xs.iter().copied().fold(Fx::ZERO, Fx::max);
    let all: f64 = weights.iter().map(|w| w.to_f64()).sum();
    if most <= Fx::ZERO || all <= 0.0 {
        return Fx::ZERO;
    }
    let p = power.to_f64();
    // Each over the greatest, so equal ones are 1 whatever the power.
    let sum: f64 = xs.iter().zip(weights).map(|(x, w)| w.to_f64() * libm::pow(x.to_f64() / most.to_f64(), p)).sum();
    most * Fx::try_from_f64(libm::pow(sum / all, 1.0 / p)).unwrap_or(Fx::ONE).min(Fx::ONE)
}

/// The strength a fleet of `fleet` has left after beating a wave of `wave` (555, arrival-fleets.md
/// *Strength left after a wave*): `(fleet^power − wave^power) ^ (1 / power)`, 0 when the wave is as strong.
pub fn strength_left(fleet: Fx, wave: Fx, power: Fx) -> Fx {
    if fleet <= wave || fleet <= Fx::ZERO {
        return Fx::ZERO;
    }
    let p = power.to_f64();
    let share = libm::pow(1.0 - libm::pow(wave.max(Fx::ZERO).to_f64() / fleet.to_f64(), p), 1.0 / p);
    fleet * Fx::try_from_f64(share).unwrap_or(Fx::ONE).min(Fx::ONE)
}

/// How many points fit round a circle of `radius` at least `spacing` apart along its
/// arc: the circumference over the spacing, floored (at least one).
pub fn fit_round(radius: Fx, spacing: Fx) -> u32 {
    let n = Fx::from_f64(std::f64::consts::TAU * radius.to_f64() / spacing.to_f64()).floor_int();
    u32::try_from(n.max(1)).unwrap_or(u32::MAX)
}
