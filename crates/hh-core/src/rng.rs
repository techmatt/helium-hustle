//! Seeded random streams, one per purpose, never held in the game state.
//!
//! What the world does is fixed by the game's seed and when it happens, never by what the player
//! did before (634, Matt; docs/rulings/engine.md). So a rule opens a fresh stream for each thing
//! it draws, with a purpose that names that thing: `scouts:<timeline>:<row>:<place>:<dart>`,
//! `demand_noise:<timeline>:<run>:<good>`. No draw follows another thing's in one stream, so
//! none can depend on how many came before. A stream is a ChaCha8 stream keyed by the game seed
//! and the FNV-1a hash of its purpose.
//!
//! A battle ([`crate::battle`]) keeps the one stream it plays on, opened from its own seed.
//!
//! A [`Stream`]'s draws: `new(seed, purpose)`, `below(n)` (0..n), `int_in(lo, hi)`
//! and `fx_in(lo, hi)` (inclusive ranges).

use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Serialize, Serializer};

use crate::fx::Fx;
use crate::hash::{as_string, fnv1a64};

/// A ChaCha8 stream. It serializes, as `{"seed": "<64 hex>", "stream": "<u64>", "word_pos": "<u128>"}`,
/// only for a battle's fingerprint ([`crate::battle`]): nothing reads one back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stream(ChaCha8Rng);

impl Stream {
    pub fn new(seed: u64, purpose: &str) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        rng.set_stream(fnv1a64(purpose.as_bytes()));
        Stream(rng)
    }

    /// Uniform in `0..n`, `n >= 1`. Drawn on `u32` words only, never `usize`
    /// (rand samples `usize` differently on 64-bit and wasm32), and by
    /// rejection, so every value is equally likely and independent of rand's
    /// sampling code.
    pub fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "below(0)");
        let threshold = n.wrapping_neg() % n;
        loop {
            let x = self.0.next_u32();
            if x >= threshold {
                return x % n;
            }
        }
    }

    /// Uniform whole number in `lo..=hi`.
    pub fn int_in(&mut self, lo: u32, hi: u32) -> u32 {
        assert!(lo <= hi, "int_in({lo}, {hi})");
        match (hi - lo).checked_add(1) {
            Some(n) => lo + self.below(n),
            None => self.0.next_u32(),
        }
    }

    /// Uniform in `lo..=hi` in steps of `Fx::EPSILON` (a span of more than
    /// 2^32 - 1 steps is refused).
    pub fn fx_in(&mut self, lo: Fx, hi: Fx) -> Fx {
        assert!(lo <= hi, "fx_in({lo}, {hi})");
        let span = u32::try_from((hi - lo).steps()).ok().and_then(|s| s.checked_add(1));
        let span = span.unwrap_or_else(|| panic!("fx_in({lo}, {hi}): span too wide"));
        lo.plus_steps(self.below(span) as i64)
    }
}

#[derive(Serialize)]
struct StreamJson {
    seed: String,
    #[serde(with = "as_string")]
    stream: u64,
    #[serde(with = "as_string")]
    word_pos: u128,
}

impl Serialize for Stream {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let seed: String = self.0.get_seed().iter().map(|b| format!("{b:02x}")).collect();
        StreamJson { seed, stream: self.0.get_stream(), word_pos: self.0.get_word_pos() }.serialize(s)
    }
}
