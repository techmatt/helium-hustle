//! Who flies where: the flights a timeline's table brings, a scout's points and its darts between
//! them, and the warships' trips after them (docs/rules/scouts.md). [`super::day`] runs each step.

use std::collections::BTreeMap;

use super::{battle, Fx, GameState, Point, Rules, Scout, Swarm, Warship, HOME};
use crate::rng::Stream;

/// Draws a point tries before it settles for one short of the spacing rules (a search
/// bound, not a tunable: the area validates roomy enough that a few tries find one).
const POINT_TRIES: u32 = 64;

/// The scouts' draws, their points and dwells (`rng.rs`): one stream for each move ([`next_move`]).
const SCOUTS: &str = "scouts";

/// Calendar days from point `a` to point `b` at battle speed `speed`: the distance over
/// `speed × travel_per_speed`, rounded up, at least one.
pub fn travel_days(r: &Rules, a: Point, b: Point, speed: Fx) -> u64 {
    let dist = ((a.x - b.x).sq() + (a.y - b.y).sq()).root();
    let per_day = (speed * r.p.scouts.travel_per_speed).max(Fx::EPSILON);
    (dist / per_day).ceil_int().max(1) as u64
}

/// Whether `a` and `b` are nearer than `d` field units.
fn within(a: Point, b: Point, d: i64) -> bool {
    (a.x - b.x).sq() + (a.y - b.y).sq() < Fx::from_int(d).sq()
}

/// One move of a scout, its arrival or a dart: how long it stays, the point its draws gave
/// (`drawn`) and the one it goes to (`at`: `drawn`, unless another scout is too near it).
struct Move {
    dwell: u64,
    drawn: Point,
    at: Point,
}

/// A scout's move number `dart` (0: its arrival), drawn from the game's seed, the timeline, its
/// place in the flights table (`row`, `place`) and the move, on a stream of its own (634, Matt):
/// nothing here depends on what became of other scouts but `at`.
///
/// The point (241): whole field units in the box `area_half_width` by `area_half_height` round
/// Earth, at least `area_clear` from its center and `dart_min` from `last` (its drawn point
/// before): the first draw that does is `drawn`. `at` is the first of those also
/// `scout_spacing` from every point in `others`, else `drawn`. After `POINT_TRIES` draws it settles
/// for the first clear of Earth.
fn next_move(r: &Rules, key: (u64, u32, u32, u32, u32), last: Option<Point>, others: &[Point]) -> Move {
    let p = &r.p.scouts;
    let (seed, timeline, row, place, dart) = key;
    let mut draws = Stream::new(seed, &format!("{SCOUTS}:{timeline}:{row}:{place}:{dart}"));
    let dwell = u64::from(draws.int_in(p.dwell_min_days, p.dwell_max_days));
    let (w, h) = (p.area_half_width, p.area_half_height);
    let (mut clear, mut drawn) = (None, None);
    for _ in 0..POINT_TRIES {
        let x = i64::from(draws.below((2 * w + 1) as u32)) - w;
        let y = i64::from(draws.below((2 * h + 1) as u32)) - h;
        let pt = Point { x: Fx::from_int(x), y: Fx::from_int(y) };
        if within(pt, HOME, p.area_clear) {
            continue;
        }
        clear.get_or_insert(pt);
        if last.is_some_and(|l| within(pt, l, p.dart_min)) {
            continue;
        }
        let drawn = *drawn.get_or_insert(pt);
        if !others.iter().any(|o| within(pt, *o, p.scout_spacing)) {
            return Move { dwell, drawn, at: pt };
        }
    }
    let drawn = drawn.or(clear).unwrap_or(Point { x: Fx::from_int(w), y: Fx::ZERO });
    Move { dwell, drawn, at: drawn }
}

/// Row `row` of the flights table comes on day `d` of timeline `timeline` (634): its scouts in the
/// table's order, as many as `scouts_max` leaves room for, each at its own point ([`next_move`]).
/// With no room the flight doesn't come: no note, and the next one to come takes its number (608).
/// Whether it came.
pub(super) fn flight(r: &Rules, g: &mut GameState, sw: &mut Swarm, d: u64, timeline: u32, row: usize) -> bool {
    let p = &r.p.scouts;
    let room = (p.scouts_max as usize).saturating_sub(sw.scouts.len());
    let kinds = &p.flights[row].scouts;
    let count = kinds.len().min(room);
    if count == 0 {
        return false;
    }
    sw.waves += 1;
    let row = row as u32;
    for (place, kind) in (0u32..).zip(&kinds[..count]) {
        let others: Vec<Point> = sw.scouts.iter().map(|c| c.at).collect();
        let m = next_move(r, (g.seed, timeline, row, place, 0), None, &others);
        let hull = battle::shipped().cfg.enemy(kind).map(|e| e.hull).unwrap_or(Fx::ONE);
        sw.arrived += 1;
        sw.scouts.push(Scout {
            number: sw.arrived,
            kind: kind.clone(),
            wave: sw.waves,
            row,
            place,
            darts: 0,
            hull,
            max_hull: hull,
            arrived: d,
            from: m.at,
            at: m.at,
            drawn: m.drawn,
            depart: d,
            land: d,
            leave: d + m.dwell,
        });
    }
    g.note("scouts", &format!("wave_{}_{}", sw.waves, count));
    true
}

/// Each scout whose dwell is up on day `d` darts to a new point, away from its last drawn one and
/// the other scouts'. Its trip takes the days between its drawn points, wherever it was moved to
/// (634: its days never depend on the others). The ships on it go with it, and those on
/// their way still arrive on the day their trip ends (596).
pub(super) fn dart(r: &Rules, seed: u64, timeline: u32, sw: &mut Swarm, d: u64) {
    for i in 0..sw.scouts.len() {
        let s = &sw.scouts[i];
        if d < s.leave {
            continue;
        }
        let (number, dart) = (s.number, s.darts + 1);
        let others: Vec<Point> = sw.scouts.iter().filter(|c| c.number != number).map(|c| c.at).collect();
        let to = next_move(r, (seed, timeline, s.row, s.place, dart), Some(s.drawn), &others);
        let speed = battle::shipped().cfg.enemy(&s.kind).map(|e| e.speed).unwrap_or(Fx::ONE);
        let land = d + travel_days(r, s.drawn, to.drawn, speed);
        let s = &mut sw.scouts[i];
        (s.from, s.at, s.drawn, s.darts) = (s.at, to.at, to.drawn, dart);
        (s.depart, s.land, s.leave) = (d, land, land + to.dwell);
        for w in sw.ships.iter_mut().filter(|w| w.target == Some(number)) {
            w.at = to.at;
        }
    }
}

/// Where warship `w` is on day `d`: at `at` once its trip is over (one on a darting scout counts as
/// at the dart's end already), or its share of the way there.
fn place(w: &Warship, d: u64) -> Point {
    if d >= w.land {
        return w.at;
    }
    let (gone, trip) = ((d - w.depart) as i64, (w.land - w.depart) as i64);
    let part = |a: Fx, b: Fx| a + (b - a).mul_ratio(gone, trip);
    Point { x: part(w.from.x, w.at.x), y: part(w.from.y, w.at.y) }
}

/// Timeline 1's first scout, come in the retirement's gap being played (`gap`, its first day):
/// Earth's ships leave it alone until the next run begins, so its own kill never follows First
/// Contact at once (608, Matt: that one scout only; a second flight in the same gap is hunted).
pub(super) fn held(s: &Scout, timeline: u32, gap: Option<u64>) -> bool {
    timeline == 1 && s.wave == 1 && gap.is_some_and(|from| s.arrived >= from)
}

/// Where the warships go on day `d`: a ship keeps its scout while it lives; a free one takes the
/// live scout with the fewest ships (the earliest on a tie) and sets off for it from where it is,
/// in one trip; with no scout to hunt it goes home to Earth. One `held` is left alone.
pub(super) fn send_warships(r: &Rules, sw: &mut Swarm, d: u64, held: impl Fn(&Scout) -> bool) {
    let alive: Vec<u32> = sw.scouts.iter().filter(|s| !held(s)).map(|s| s.number).collect();
    let mut count: BTreeMap<u32, u32> = alive.iter().map(|n| (*n, 0)).collect();
    for w in &mut sw.ships {
        if w.target.is_some_and(|n| !alive.contains(&n)) {
            w.target = None;
        }
        if let Some(n) = w.target {
            *count.get_mut(&n).expect("alive") += 1;
        }
    }
    for w in sw.ships.iter_mut().filter(|w| w.target.is_none()) {
        let goal = match count.iter().min_by(|a, b| a.1.cmp(b.1).then(a.0.cmp(b.0))) {
            Some((&n, _)) => {
                w.target = Some(n);
                *count.get_mut(&n).expect("alive") += 1;
                sw.scouts.iter().find(|s| s.number == n).expect("alive").at
            }
            // Home already, or on its way there.
            None if w.at == HOME => continue,
            None => HOME,
        };
        let from = place(w, d);
        let speed = battle::shipped().cfg.ship(&w.kind).map(|s| s.class.speed).unwrap_or(Fx::ONE);
        (w.from, w.at, w.depart, w.land) = (from, goal, d, d + travel_days(r, from, goal, speed));
    }
}
