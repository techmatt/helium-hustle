//! Seeded random streams: one per purpose, in range.

use crate::rng::Stream;

fn draws(s: &mut Stream, n: usize) -> Vec<u32> {
    (0..n).map(|_| s.below(1000)).collect()
}

#[test]
fn a_purpose_is_its_own_stream() {
    let a = draws(&mut Stream::new(7, "sunlight"), 20);
    assert_eq!(a, draws(&mut Stream::new(7, "sunlight"), 20));
    assert_ne!(a, draws(&mut Stream::new(7, "events"), 20));
    assert_ne!(a, draws(&mut Stream::new(8, "sunlight"), 20));
}

#[test]
fn below_stays_in_range() {
    let mut s = Stream::new(1, "x");
    assert!((0..1000).all(|_| s.below(3) < 3));
    assert!((0..100).all(|_| s.below(1) == 0));
}
