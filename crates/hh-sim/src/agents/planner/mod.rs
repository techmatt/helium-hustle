//! The economy model the expert plans with (188, 189; docs/planner.md): [`model`]
//! is the flow model read from content and the config, [`under`] the planner that decides
//! what the program author builds and researches from it (under every author since 200;
//! `econ=0` is refused in `agents::build`). This file
//! holds what a chain of purchases is made of ([`Item`]) and how one is tried on the model
//! ([`Sim`]). By Matt's ruling (2026-11-30, docs/rulings/sim-players.md) they read content,
//! the config and the state directly.

pub mod econ;
pub mod model;
pub mod under;

use std::collections::BTreeMap;

use hh_core::content::content;
use hh_core::{Fx, Session, View};

use super::amount;
use model::{Counts, Model};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Item {
    Build(String),
    Research(String),
}

impl Item {
    pub fn id(&self) -> &str {
        match self {
            Item::Build(s) | Item::Research(s) => s,
        }
    }
}

/// A purchase chain tried on the model: each item priced as the chain stands ([`Sim::cost`])
/// and applied ([`Sim::take`]); the waiting is the caller's (`under::Brain::pay`).
pub(super) struct Sim<'a> {
    s: &'a Session,
    v: &'a View,
    pub(super) m: Model,
    pub(super) n: Counts,
    pub(super) st: Vec<Fx>,
    pub(super) caps: Vec<Option<Fx>>,
    free_land: i64,
    land_bought: i64,
    added: BTreeMap<String, i64>,
}

impl<'a> Sim<'a> {
    /// A simulation from counts `n` (each building's owned copies) and stocks `st`.
    pub(super) fn new(s: &'a Session, v: &'a View, m: &Model, n: &Counts, st: &[Fx]) -> Sim<'a> {
        Sim {
            s,
            v,
            m: m.clone(),
            n: n.clone(),
            st: st.to_vec(),
            caps: m.cap.clone(),
            free_land: amount(v, "land").floor_int(),
            land_bought: 0,
            added: BTreeMap::new(),
        }
    }

    /// The item's price now: the view's next price scaled by the copies the chain already
    /// added, plus the land it lacks.
    pub(super) fn cost(&self, item: &Item) -> Vec<(usize, Fx)> {
        let mut cost: BTreeMap<usize, Fx> = BTreeMap::new();
        match item {
            Item::Research(id) => {
                if let Some(r) = self.v.research.iter().find(|r| r.id == id.as_str()) {
                    cost.insert(self.m.idx("science"), r.cost);
                }
            }
            Item::Build(id) => {
                let (Some(bv), Some(b)) =
                    (self.v.buildings.iter().find(|b| b.id == id.as_str()), content().building(id))
                else {
                    return Vec::new();
                };
                let k = self.added.get(id).copied().unwrap_or(0);
                let scale = b.cost_scaling.pow_int(k).unwrap_or(Fx::MAX);
                for (res, x) in &bv.cost {
                    cost.insert(self.m.idx(res), (*x * scale).round_whole());
                }
                let per = self.v.land_per_purchase.floor_int().max(1);
                let short = i64::from(b.land) - self.free_land;
                if short > 0 {
                    let ls = self.s.rules.config.module("economy").expect("economy module").fx("land_cost_scaling");
                    for q in 0..(short + per - 1) / per {
                        let price = self.v.land_price * ls.pow_int(self.land_bought + q).unwrap_or(Fx::MAX);
                        *cost.entry(self.m.idx("credits")).or_insert(Fx::ZERO) += price;
                    }
                }
            }
        }
        cost.into_iter().collect()
    }

    /// A capped resource the item's price asks more of than the cap holds.
    pub(super) fn over_cap(&self, cost: &[(usize, Fx)]) -> Option<usize> {
        cost.iter().find(|(i, x)| self.caps[*i].is_some_and(|c| *x > c)).map(|x| x.0)
    }

    /// Applies the item to the model (its price already paid): research opens and scales
    /// recipes, a building adds a copy, its land and its storage.
    pub(super) fn take(&mut self, item: &Item) {
        match item {
            Item::Research(id) => self.m = self.m.with_research(id),
            Item::Build(id) => {
                let Some(j) = self.m.recipe(id) else { return };
                self.n[j] += Fx::ONE;
                *self.added.entry(id.clone()).or_insert(0) += 1;
                let per = self.v.land_per_purchase.floor_int().max(1);
                let land = i64::from(self.m.recipes[j].land);
                while self.free_land < land {
                    self.free_land += per;
                    self.land_bought += 1;
                }
                self.free_land -= land;
                for &(i, x) in &self.m.recipes[j].stores {
                    self.caps[i] = self.caps[i].map(|c| c + x);
                }
            }
        }
    }
}
