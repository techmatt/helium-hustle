//! Where to look for a unit's targets, its pairs' partners and its nearest foe (262): a
//! grid of square cells over the field, each holding its units by side and size, so a
//! unit looks only at the cells near it instead of at every unit. It only narrows the
//! candidates: every rule still compares the same exact distances and keeps its tie order
//! (`pick` sorts on a total order that ends in the unit id; the nearest foe ties on the
//! unit's index), so a battle plays the same with or without it ([`Near::All`], kept for
//! the test that checks this).

use super::{Rules, Size, Unit};
use crate::fx::Fx;

/// The swarm; humanity's small ships; humanity's big ships (an enemy reckons those
/// `screen` times nearer, `seen2`, so they are searched apart).
const ENEMY: usize = 0;
const SMALL: usize = 1;
const BIG: usize = 2;
const GROUPS: usize = 3;

/// A cell's side in field units (262: of 100 to 250, 200-250 played a 1,000-ship and a
/// 200-ship arrival fastest; most reaches span one to three cells).
const CELL: i64 = 250;

/// Fewer units than this scan each other instead (262: the grid's upkeep outweighs it there).
pub(super) const SCAN_BELOW: usize = 64;
/// At most this many cells a side: a wider spread (the scatter after a win) takes bigger
/// cells.
const MAX_SIDE: i64 = 64;

/// Where a unit looks for others.
#[derive(Clone, Copy)]
pub(super) enum Near<'a> {
    /// Every unit (the scan the grid replaces).
    All,
    Grid(&'a Grid),
}

pub(super) struct Grid {
    /// A cell's side and the first cell's corner, in `Fx` steps.
    cell: i64,
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    /// Each group's cells, row by row, as ranges of `items`: cell `k`'s units are
    /// `items[start[k]..start[k + 1]]`, `k = group × w × h + y × w + x`.
    start: Vec<u32>,
    items: Vec<u32>,
    /// Each item's position, beside it: where the unit is (305: a unit is ~100 bytes, so a
    /// search reading positions here, not from the units, touches a line for several).
    /// [`Grid::moved`] keeps it current; the unit stays in the cell it was built in.
    at: Vec<(Fx, Fx)>,
    /// Each unit's place in `items` and `at`.
    slot: Vec<u32>,
    count: [usize; GROUPS],
    /// How far, at most, a unit may be from where the grid holds it (`movement` moves
    /// units one by one, each at most one step, while the grid stands), in steps.
    slack: i64,
}

fn group(rules: &Rules, u: &Unit) -> usize {
    if !u.human {
        ENEMY
    } else if rules.defs[u.def as usize].size == Size::Big {
        BIG
    } else {
        SMALL
    }
}

/// The groups holding the side `human`.
fn side(human: bool) -> &'static [usize] {
    if human {
        &[SMALL, BIG]
    } else {
        &[ENEMY]
    }
}

impl Grid {
    /// The units where they are now; `slack`: how far any may move before the grid's last use.
    pub(super) fn build(rules: &Rules, units: &[Unit], slack: Fx) -> Grid {
        let slack = slack.steps().max(0);
        let (mut lo_x, mut lo_y, mut hi_x, mut hi_y) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
        for u in units {
            lo_x = lo_x.min(u.x.steps());
            lo_y = lo_y.min(u.y.steps());
            hi_x = hi_x.max(u.x.steps());
            hi_y = hi_y.max(u.y.steps());
        }
        if units.is_empty() {
            (lo_x, lo_y, hi_x, hi_y) = (0, 0, 0, 0);
        }
        // Wide enough that a unit moved by up to `slack` is still inside.
        let (x0, y0) = (lo_x - slack, lo_y - slack);
        let span = (hi_x - lo_x).max(hi_y - lo_y) + 2 * slack + 1;
        let cell = Fx::from_int(CELL).steps().max(span / MAX_SIDE + 1);
        let (w, h) = ((hi_x + slack - x0) / cell + 1, (hi_y + slack - y0) / cell + 1);
        let cells = (w * h) as usize;
        let key =
            |u: &Unit| group(rules, u) * cells + ((u.y.steps() - y0) / cell * w + (u.x.steps() - x0) / cell) as usize;
        let mut start = vec![0u32; GROUPS * cells + 1];
        let mut count = [0usize; GROUPS];
        for u in units {
            start[key(u) + 1] += 1;
            count[group(rules, u)] += 1;
        }
        for k in 1..start.len() {
            start[k] += start[k - 1];
        }
        let mut fill = start.clone();
        let mut items = vec![0u32; units.len()];
        let mut at = vec![(Fx::ZERO, Fx::ZERO); units.len()];
        let mut slot = vec![0u32; units.len()];
        for (j, u) in units.iter().enumerate() {
            let k = key(u);
            items[fill[k] as usize] = u32::try_from(j).expect("a short list");
            at[fill[k] as usize] = (u.x, u.y);
            slot[j] = fill[k];
            fill[k] += 1;
        }
        Grid { cell, x0, y0, w, h, start, items, at, slot, count, slack }
    }

    /// Unit `j` moved to `(x, y)`: within the grid's slack of where it was built.
    pub(super) fn moved(&mut self, j: usize, x: Fx, y: Fx) {
        self.at[self.slot[j] as usize] = (x, y);
    }

    /// The cell column (or row) holding coordinate `v` (steps) on the axis starting at `o`,
    /// `n` cells long, clamped to it.
    fn index(&self, v: i64, o: i64, n: i64) -> i64 {
        ((v - o).max(0) / self.cell).min(n - 1)
    }

    /// Group `g`'s units in cell `(x, y)`, each with its position.
    fn cell(&self, g: usize, x: i64, y: i64) -> impl Iterator<Item = (usize, Fx, Fx)> + '_ {
        let k = g * (self.w * self.h) as usize + (y * self.w + x) as usize;
        let span = self.start[k] as usize..self.start[k + 1] as usize;
        self.items[span.clone()].iter().zip(&self.at[span]).map(|(&j, &(ux, uy))| (j as usize, ux, uy))
    }

    /// Calls `f` with every unit of side `human` that may lie within `reach` of `(x, y)`, and
    /// its position as the grid holds it (each once; the caller checks the true distance).
    /// Exact only for a grid built with no slack, as `fire`'s is.
    pub(super) fn near(&self, human: bool, x: Fx, y: Fx, reach: Fx, mut f: impl FnMut(usize, Fx, Fx)) {
        let r = reach.steps();
        let (x, y) = (x.steps(), y.steps());
        let (ax, bx) = (self.index(x - r, self.x0, self.w), self.index(x + r, self.x0, self.w));
        let (ay, by) = (self.index(y - r, self.y0, self.h), self.index(y + r, self.y0, self.h));
        for &g in side(human) {
            if self.count[g] == 0 {
                continue;
            }
            for cy in ay..=by {
                for cx in ax..=bx {
                    for (j, ux, uy) in self.cell(g, cx, cy) {
                        f(j, ux, uy);
                    }
                }
            }
        }
    }

    /// The least `(key(j), j)` over the units `j` of side `human`, where `key` is a unit's
    /// distance² from `(x, y)` (where it is, [`Grid::moved`]) scaled by `scale(group)`
    /// (`Sq::scaled`, as `seen2`). Rings
    /// of cells outward from `(x, y)`'s, until no unit beyond can match the best so far.
    pub(super) fn nearest(
        &self,
        human: bool,
        x: Fx,
        y: Fx,
        scale: impl Fn(bool) -> Fx,
    ) -> Option<(i128, usize)> {
        let (px, py) = (x.steps(), y.steps());
        let (mx, my) = (self.index(px, self.x0, self.w), self.index(py, self.y0, self.h));
        let last = mx.max(self.w - 1 - mx).max(my).max(self.h - 1 - my);
        let mut best: Option<(i128, usize)> = None;
        for &g in side(human) {
            if self.count[g] == 0 {
                continue;
            }
            let k = scale(g == BIG);
            let mut mine: Option<(i128, usize)> = None;
            let visit = |cx: i64, cy: i64, mine: &mut Option<(i128, usize)>| {
                for (j, ux, uy) in self.cell(g, cx, cy) {
                    let c = (((x - ux).sq() + (y - uy).sq()).scaled(k), j);
                    if mine.is_none_or(|m| c < m) {
                        *mine = Some(c);
                    }
                }
            };
            for ring in 0..=last {
                // The ring's cells on the grid: its top and bottom rows whole, its two
                // columns between.
                let (ax, bx) = ((mx - ring).max(0), (mx + ring).min(self.w - 1));
                for cy in [my - ring, my + ring] {
                    if (0..self.h).contains(&cy) && (ring > 0 || cy == my - ring) {
                        (ax..=bx).for_each(|cx| visit(cx, cy, &mut mine));
                    }
                }
                for cy in (my - ring + 1).max(0)..=(my + ring - 1).min(self.h - 1) {
                    for cx in [mx - ring, mx + ring] {
                        if (0..self.w).contains(&cx) {
                            visit(cx, cy, &mut mine);
                        }
                    }
                }
                // A unit not yet seen sits, as the grid holds it, in a cell past this ring:
                // more than `ring` cells from (x, y) on some axis, so truly more than that
                // less `slack`. Done once that bound's key passes the best.
                let bound = ring * self.cell - self.slack;
                if let Some(m) = mine {
                    if bound > 0 && m.0 < Fx::EPSILON.mul_int(bound).sq().scaled(k) {
                        break;
                    }
                }
            }
            if let Some(m) = mine {
                if best.is_none_or(|b| m < b) {
                    best = Some(m);
                }
            }
        }
        best
    }
}
