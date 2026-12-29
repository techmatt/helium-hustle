//! `--stop-losing`: a read's careers stop together once their mean score is lost.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// `--stop-losing MEAN` (305): each seed's best possible score so far (a career not begun 1,
/// one playing the timeline after its last ended, one done its score); once their mean is
/// above `bar` no career can bring it back, and every career stops.
#[derive(Debug)]
pub struct StopLosing {
    pub bar: f64,
    best: Mutex<BTreeMap<u64, u32>>,
    stop: AtomicBool,
}

impl StopLosing {
    pub fn new(bar: f64, seeds: &[u64]) -> Self {
        StopLosing { bar, best: Mutex::new(seeds.iter().map(|&s| (s, 1)).collect()), stop: AtomicBool::new(false) }
    }

    /// Seed `seed` can score no better than `score` now: stops every career once the mean of
    /// the bests is above the bar.
    pub(super) fn bound(&self, seed: u64, score: u32) {
        let mut best = self.best.lock().expect("no career panicked holding it");
        best.insert(seed, score);
        if mean_of(&best) > self.bar {
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// The bests' mean as it stands.
    pub fn mean(&self) -> f64 {
        mean_of(&self.best.lock().expect("no career panicked holding it"))
    }
}

/// The mean of the seeds' bests.
fn mean_of(best: &BTreeMap<u64, u32>) -> f64 {
    best.values().map(|&v| f64::from(v)).sum::<f64>() / best.len().max(1) as f64
}
