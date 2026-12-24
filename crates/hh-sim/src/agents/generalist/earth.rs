//! The generalist's Earth Tech (picks, ticks, the funnel) and Cortex points.

use super::*;

impl Generalist {
    /// Earth Tech (272): each "Pick one" the table's part (else the first); the tracks
    /// ticked: the first of the table's rows not yet reached ([`cases::track_first`]), else
    /// the open passive track whose next row is nearest, plus Fringe until its first row, while
    /// that is near (`fringe_years`; it grows only while ticked; 297); and the funnel: all science income to
    /// Earth while no research waits and the objective's project asks no science, else none.
    pub(super) fn earth_tech(&self, p: &mut Player, aim: &Aim) {
        let c = content();
        let picks: Vec<Action> = c
            .earth_tech
            .iter()
            .filter(|t| hh_core::modules::earth_tech::waiting(&p.session().state, t))
            .filter_map(|t| {
                let parts: Vec<&str> = t.parts.iter().flatten().map(|x| x.id.as_str()).collect();
                let part = lean_part(self.lean, t)
                    .or(cases::cells_pick(&t.id).filter(|x| self.cells && parts.contains(x)))
                    .or(cases::pick(&t.id).filter(|x| parts.contains(x)))
                    .or(parts.first().copied())?;
                Some(Action::EarthTechPick { upgrade: t.id.clone(), part: part.to_string() })
            })
            .collect();
        let mut picked = false;
        for a in picks {
            picked |= p.apply(&a).is_ok();
        }
        if picked {
            // `one_view`: a pick opens tracks and rows the rest of the look reads.
            p.refresh();
        }
        if !self.et {
            return;
        }
        let number = p.session().state.saga.timeline.as_ref().map_or(0, |t| t.number);
        // `fringe_years` (447): the points the ticked tracks get over that many years, by halves.
        let fringe_reach = (self.fringe_years > 0).then(|| {
            let (r, g) = (&p.session().rules, &p.session().state);
            let year = r.config.module("economy").map_or(365, |e| e.int("days_per_year")).max(1);
            directed_a_day(r, g).mul_int(self.fringe_years as i64 * year) / Fx::from_int(2)
        });
        let ship_focus = self.ships > 0 && number >= self.ships;
        let v = p.view();
        let Some(et) = &v.earth_tech else { return };
        let open = |id: &str| et.tracks.iter().find(|t| t.id == id && t.locked.is_none());
        // The Industry focus holds while Industry has a row left (331): past its capstone
        // the ticks fall back to the rule below (the table's next row, else the nearest).
        let industry_left = open("industry").is_none_or(|t| t.upgrades.iter().any(|u| !u.reached));
        let industry_focus = self.industry > 0 && number >= self.industry && (industry_left || !self.fallback);
        let reached = |row: &str| {
            et.tracks.iter().flat_map(|t| t.upgrades.iter()).find(|u| u.id == row).is_none_or(|u| u.reached)
        };
        let track_of = |row: &str| c.earth_tech.iter().find(|t| t.id == row).map(|t| t.track.as_str());
        let firsts: Vec<&str> =
            cases::track_first().filter(|r| !reached(r)).filter_map(track_of).filter(|t| open(t).is_some()).collect();
        let mut want: Vec<&str> = Vec::new();
        // A ship-focused timeline (`ships`, 278): the fleet's two tracks.
        if ship_focus {
            want.extend(SHIP_TRACKS.iter().copied().filter(|t| open(t).is_some()));
        } else if industry_focus {
            want.extend(["industry"].into_iter().filter(|t| open(t).is_some()));
        }
        // The first table row on a passive track, else the nearest next row's track.
        let passive = firsts.iter().copied().find(|t| open(t).is_some_and(|x| x.passive)).or_else(|| {
            et.tracks
                .iter()
                .filter(|t| t.locked.is_none() && t.passive)
                .filter_map(|t| {
                    let next = t.upgrades.iter().filter(|u| !u.reached).map(|u| u.threshold).min()?;
                    Some((t.id, next - t.points))
                })
                .min_by_key(|(_, gap)| *gap)
                .map(|(id, _)| id)
        });
        if !ship_focus && !industry_focus {
            want.extend(passive);
        }
        // (484: the yards worth most for a ship's price come before the rest from timeline 2,
        // nothing else ticked meanwhile; a ship rule, so not with `simple_ships`.)
        if !self.simple_ships && number >= 2 {
            let yard = cases::yards_first().find(|r| !reached(r)).and_then(track_of);
            if let Some(t) = yard.filter(|t| open(t).is_some()) {
                want = vec![t];
            }
        }
        // A track with no passive growth (Fringe) grows only while ticked: ticked until
        // its first table row (Fringe Dividends) is reached, or when nothing else is (297:
        // ticked always, it took half of what was sent from the table's Industry and
        // Aerospace; stopping at the first row won seeds 1-6 a timeline or two sooner, where
        // 272, with no Proving Grounds, saw seed 6 lose a wave-1 win).
        // (`fringe`, 447: until that many of its rows; `fringe_alone`: nothing else meanwhile.)
        // (`fringe_years`: and only while the next of them is near enough.)
        let short = |t: &hh_core::view::TrackView| {
            let near = fringe_reach.is_none_or(|reach| {
                t.upgrades
                    .iter()
                    .filter(|u| !u.reached)
                    .map(|u| u.threshold - t.points)
                    .min()
                    .is_some_and(|d| d <= reach)
            });
            near && (t.upgrades.iter().filter(|u| u.reached).count() as u32) < self.fringe.min(t.upgrades.len() as u32)
        };
        let idle = want.is_empty();
        let fringe: Vec<&str> =
            et.tracks.iter().filter(|t| t.locked.is_none() && !t.passive && (idle || short(t))).map(|t| t.id).collect();
        if self.fringe_alone && !fringe.is_empty() {
            want.clear();
        }
        want.extend(fringe);
        let ticks: Vec<Action> = et
            .tracks
            .iter()
            .filter(|t| t.locked.is_none() && t.ticked != want.contains(&t.id))
            .map(|t| Action::SetEarthTechTrack { track: t.id.to_string(), on: !t.ticked })
            .collect();
        // The funnel: none while research waits on science or the objective's project still
        // asks for science.
        // (Research waits when the labs make its science within [`RESEARCH_REACH_DAYS`], when
        // the main program would buy its science ([`Self::buys_science_for`]), or when it is
        // the objective's own (2.1's Proving Grounds Charter, before any lab). Any research
        // left open held the funnel shut for good; the funnel open over cheap research
        // starved the first research.)
        let reach = amount(v, "science") + made_a_day(v, "science").mul_int(RESEARCH_REACH_DAYS);
        let focus = self.focus(v);
        let fits = |cost: Fx| cap(v, "science").is_none_or(|c| cost <= c);
        let research_waits = next_research(v, focus).is_some_and(|(id, cost)| {
            fits(cost) && (cost <= reach || Some(id) == focus || self.buys_science_for(v, aim, cost))
        });
        let owes_science = |id: &str| {
            v.projects.iter().any(|x| {
                x.id == id
                    && x.costs
                        .get("science")
                        .is_some_and(|n| x.progress.get("science").copied().unwrap_or(Fx::ZERO) < *n)
            })
        };
        // (`grant`, 448: nor while the grant being funded does.)
        let project_science =
            matches!(aim, Aim::Project(id) if owes_science(id)) || self.granting.is_some_and(owes_science);
        // `funnel_day` (331; 600 by default since 332): from that run day on, from timeline 2,
        // waiting research no longer holds the funnel shut (the hands-free set's `send science
        // 100%`), unless (`charter_wait`, 335) the run's Proving Grounds Charter still shows
        // undone: a run that reached the day without it sent its science to Earth and built
        // no Proving Grounds (332's seed 4908).
        let charter_due =
            self.charter_wait && v.research.iter().any(|r| r.id == roles::earth_tech_charter() && r.visible && !r.done);
        let late = self.funnel_day > 0 && number >= 2 && v.day >= self.funnel_day && !charter_due;
        // (And from timeline 2 the Charter undone shuts the funnel whatever research waits:
        // with no lab, or with Fund open, nothing else held it shut.)
        let percent =
            if (research_waits && !late) || project_science || (charter_due && number >= 2) { 0 } else { 100 };
        let funnel = (et.funnel != percent).then_some(Action::SetEarthTechFunnel { percent });
        for a in ticks.into_iter().chain(funnel) {
            let _ = p.apply(&a);
        }
    }

    /// Free talent points go along the table's path ([`cases::cortex_path`]), then to whatever
    /// opens in the tree's order.
    pub(super) fn cortex(&self, p: &mut Player) {
        let learn =
            p.view().cortex.as_ref().and_then(|cx| cx.theorems.iter().find(|t| t.can_learn).map(|t| t.id.to_string()));
        if let Some(theorem) = learn {
            let _ = p.apply(&Action::CortexLearn { theorem });
            p.refresh();
        }
        let nodes = &hh_core::content::content().cortex.nodes;
        // A path entry `node#k` takes a split's part k (part 0 when none is named).
        let order: Vec<&str> = match &self.talents {
            Some(own) => own.iter().map(String::as_str).collect(),
            None => cases::cortex_path(self.simple_talents).to_vec(),
        };
        let path: Vec<(&str, u32)> = order
            .iter()
            .map(|e| e.split_once('#').map_or((*e, 0), |(id, k)| (id, k.parse().unwrap_or(0))))
            .chain(nodes.iter().map(|n| (n.id.as_str(), 0)))
            .collect();
        for _ in 0..nodes.len() {
            let Some(cx) = &p.view().cortex else { return };
            if cx.free == 0 {
                return;
            }
            let next = path
                .iter()
                .filter_map(|(id, k)| cx.nodes.iter().find(|n| n.id == *id).map(|n| (n, *k)))
                .find(|(n, _)| n.rank < n.ranks && n.state != hh_core::modules::cortex::NodeState::Locked);
            let Some((node, part)) = next.map(|(n, k)| (n.id.to_string(), (!n.parts.is_empty()).then_some(k))) else {
                return;
            };
            if p.apply(&Action::CortexAdd { node, part }).is_err() {
                return;
            }
            // `one_view`: the next point reads this one's rank.
            p.refresh();
        }
    }
}

/// The part of Earth Tech's "Pick one" `t` that opens building `lean` (`lean`, 385): one
/// setting the career flag the building requires.
pub(super) fn lean_part(lean: Option<&str>, t: &hh_core::content::EarthTech) -> Option<&'static str> {
    let b = content().building(lean?)?;
    let hh_core::content::Requirement::Flag { flag } = &b.requires else { return None };
    let row = content().earth_tech.iter().find(|x| x.id == t.id)?;
    row.parts.iter().flatten().find_map(|x| {
        x.effects
            .iter()
            .any(|e| matches!(e, hh_core::content::TechEffect::Flag { flag: f } if f == flag))
            .then_some(x.id.as_str())
    })
}
