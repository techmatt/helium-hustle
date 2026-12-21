//! The planner's proposals (docs/planner.md): the growth chains worth buying
//! ([`Brain::growth`], [`Brain::least_growth`]), the needs refined against the model
//! ([`Brain::refine`]), the offer at a look ([`Brain::propose`]) and what the author
//! settles on ([`Brain::settle`]). Split from `under.rs` (230).

use super::*;

impl Brain {
    /// The growth chains worth buying, best first: each with the days to afford it plus
    /// the days its added income takes to pay it back, kept when that fits the days left.
    pub(super) fn growth(&self, cx: &Cx, evals: &[(Vec<Item>, Eval)]) -> Vec<Proposal> {
        let fits = cx.left.mul_ratio(self.fit, 100);
        let mut out: Vec<(Fx, Proposal)> = Vec::new();
        for (chain, ev) in evals {
            let gain = ev.gain;
            if gain <= Fx::ONE.mul_ratio(1, 100) {
                continue;
            }
            let recoup = ev.days + ev.cost / gain;
            // What it nets over the run's days left once it stands (197).
            let net = gain * (cx.left - ev.days) - ev.cost.mul_ratio(100 + self.over, 100);
            if recoup < fits && net > Fx::ZERO {
                out.push((net, Proposal { chain: chain.clone(), recoup, why: "growth" }));
            }
        }
        // The chain that nets the most by the run's end first (197: ranked by the days to
        // pay back, a pad's small quick chain went ahead of a line worth six times it,
        // and the run never came back to the line); ties to the quicker, then the shorter.
        out.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.recoup.cmp(&b.1.recoup)).then(a.1.chain.len().cmp(&b.1.chain.len())));
        out.into_iter().map(|x| x.1).collect()
    }

    /// Against a quest's project out of the run's reach, from the strategy's `goal_from`
    /// percent of the run's expected days (199; Matt's ruling: such a run plays for the
    /// project's least-paid cost, the one it completes on): the chain after which the
    /// least-paid cost's share stands highest at the run's end, by the model. A cost's
    /// share then is what is paid, what the model's stock holds once the chain stands and
    /// what still comes in over the days left from then, over what the project asks.
    /// (The stock over a chain's wait is the model's, held to each store's cap and at the
    /// rates before Fund is seated; with no chain it is today's stock and rates.)
    /// A credit growth chain goes first when buying it first gets that chain sooner.
    /// None when no chain raises it: credit growth goes on.
    pub(super) fn least_growth(&self, cx: &Cx, evals: &[(Vec<Item>, Eval)], growth: &[Proposal]) -> Option<Proposal> {
        let v = cx.v;
        if !self.hopeless || self.strat.goal_from >= 100 {
            return None;
        }
        let total = v.day as i64 + cx.left.floor_int().max(0);
        if (v.day as i64) * 100 < i64::from(self.strat.goal_from) * total {
            return None;
        }
        let e = v.quest.as_ref().and_then(|q| content().events.iter().find(|e| e.id.as_str() == &*q.id))?;
        let Condition::ProjectCompleted { project } = &e.condition else { return None };
        let p = v.projects.iter().find(|p| p.id == project.as_str() && !p.completed)?;
        // The least share and the shares' sum (each of 1) at the run's end.
        let shares = |fl: &Flow, wait: Fx, left: Fx, st: &[Fx]| -> (Fx, Fx) {
            let days = (left - wait).max(Fx::ZERO);
            let (mut least, mut sum) = (Fx::ONE, Fx::ZERO);
            for (res, cost) in p.costs.iter().filter(|x| *x.1 > Fx::ZERO) {
                let i = cx.m.idx(res);
                let paid = p.progress.get(res).copied().unwrap_or(Fx::ZERO);
                let rate = if i == cx.e.credits { fl.credits } else { fl.made[i] };
                let mut got = st[i].max(Fx::ZERO) + rate.max(Fx::ZERO) * days;
                if let Some(most) = p.max_rates.get(res).copied().filter(|m| *m > Fx::ZERO) {
                    got = got.min(most * left);
                }
                let share = (paid + got).min(*cost) / *cost;
                least = least.min(share);
                sum += share;
            }
            (least, sum)
        };
        let now = shares(&cx.goal0, Fx::ZERO, cx.left, &cx.st);
        let step = Fx::ONE.mul_ratio(1, 10_000);
        let (_, chain, alone) = evals
            .iter()
            // (One that could not stand before the run ends is no chain to buy: its
            // stock would count income from past the run's end.)
            .filter(|(chain, ev)| !chain.is_empty() && ev.days < ev.left)
            .map(|(chain, ev)| (shares(&ev.goal, ev.days, ev.left, &ev.st), chain, ev.days))
            .filter(|(s, _, _)| s.0 >= now.0 + step)
            .max_by(|a, b| a.0.cmp(&b.0).then(b.1.len().cmp(&a.1.len())))?;
        let sooner = growth
            .iter()
            .filter(|g| matches!(g.chain.first(), Some(Item::Build(_))))
            .take(5)
            .filter_map(|g| {
                // What both chains name is bought once.
                let mut spare = g.chain.clone();
                let rest = chain.iter().filter(|it| match spare.iter().position(|x| x == *it) {
                    Some(i) => {
                        spare.remove(i);
                        false
                    }
                    None => true,
                });
                let both: Vec<Item> = g.chain.iter().chain(rest).cloned().collect();
                Self::eval(cx, &both).map(|ev| (ev.days, g))
            })
            .filter(|(days, _)| *days + Fx::ONE < alone)
            .min_by_key(|(days, _)| *days)
            .map(|(_, g)| Proposal { chain: g.chain.clone(), recoup: Fx::ZERO, why: "least, growth first" });
        Some(sooner.unwrap_or(Proposal { chain: chain.clone(), recoup: Fx::ZERO, why: "least" }))
    }

    /// Sets what the goal changes in the model: goods its basket asks for are not sold,
    /// and a lab is counted (and advised) as paused when no research on the critical path,
    /// no Promote's research and no basket asks for science. (The rule is written for any
    /// maker at its cap with no pad to carry it and nothing eating it, running again
    /// under half its cap, but only the labs are considered: see the loop.)
    pub(super) fn refine(&mut self, cx: &mut Cx, needs: &[Need]) {
        let v = cx.v;
        let mut science = false;
        let mut reserved: Vec<usize> = Vec::new();
        for need in needs {
            match need {
                Need::Research(id) => science |= v.research.iter().any(|r| r.id == id.as_str() && r.visible && !r.done),
                Need::Basket(b) | Need::Project(_, b) => {
                    for (res, _, _) in b {
                        if res == "science" {
                            science = true;
                        } else if !res.starts_with('~') && res != "credits" {
                            reserved.push(cx.m.idx(res));
                        }
                    }
                }
                _ => {}
            }
        }
        self.science_spoken = science;
        science |= cx.e.promote.values().any(|n| !n.is_empty());
        let held = |res: &str| self.advice.hold.contains_key(res);
        let mut idle: Vec<String> = Vec::new();
        // Science makers first: what only an idle lab eats is unwanted too.
        let mut makers: Vec<&hh_core::view::BuildingView> = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0 && !b.produces.is_empty() && !b.produces.contains_key("energy"))
            .collect();
        makers.sort_by_key(|b| !b.produces.contains_key("science"));
        // Only the labs for now: a capped maker counted as absent had the chains buy
        // another of it (nine Excavators in one read), so the rule for the others waits
        // on a model that wakes an idle maker when a chain needs it.
        for b in makers.into_iter().filter(|b| b.produces.contains_key("science")) {
            let eaten = |res: &str| {
                v.buildings
                    .iter()
                    .any(|x| x.owned > 0 && x.upkeep.contains_key(res) && !idle.iter().any(|id| id == x.id))
            };
            let paused = b.active < b.owned;
            let unwanted = b.produces.keys().all(|res| {
                if res == "science" {
                    return !science;
                }
                let Some(cap) = crate::agents::cap(v, res) else { return false };
                let full = if paused { amount(v, res).mul_int(2) >= cap } else { amount(v, res) >= cap };
                // A good a pad carries is wanted whatever its pile (a full pad waiting on
                // its cooldown is no reason to stop the Refinery); so is any good while a
                // second pad stands, which takes what piles up.
                let shipped = v.pads.len() > 1 || v.pads.iter().any(|p| p.good.as_deref() == Some(res.as_str()));
                full && !shipped && !eaten(res) && !held(res) && !reserved.contains(&cx.m.idx(res))
            });
            if unwanted && self.pause_idle {
                idle.push(b.id.to_string());
                if let Some(j) = cx.m.recipe(b.id) {
                    cx.n0[j] = Fx::ZERO;
                }
            }
        }
        self.idle = idle;
        cx.e.reserved = reserved;
        cx.flow0 = cx.e.flow(&cx.m, &cx.n0, cx.side, false, &[]);
        cx.goal0 = cx.e.flow(&cx.m, &cx.n0, cx.side, true, &[]);
    }

    /// The way to go on from here. The build slot holds the model's pick (an empty chain:
    /// buy nothing for now). The research slot is filled beside it: the research of the chain
    /// followed (a growth chain's too, while nothing critical is being bought), else what
    /// the critical path waits on, else the best growth research.
    /// `side`: processors on the author's side programs but Fund's and the market's;
    /// `funding`: on Fund.
    pub fn propose(&mut self, s: &Session, v: &View, dir: &Directives, side: i64, funding: i64) -> Offer {
        let mut offer = self.propose_inner(s, v, dir, side, funding);
        // With the strategy's `learn` (200): a free research slot buys the cheapest
        // research an event of this run showed that no run of the career has bought, so
        // every later run starts with it shown. Content-blind: any such research.
        if self.strat.learn && offer.research.is_none() {
            let c = content();
            let found_this_run = |id: &str| {
                c.research.iter().any(|x| {
                    x.id == id
                        && !s.state.career.researched.contains(&x.id)
                        && matches!(
                            x.visible_when,
                            hh_core::content::Visibility::EventCompleted { .. }
                                | hh_core::content::Visibility::EventSeen { .. }
                        )
                })
            };
            offer.research = v
                .research
                .iter()
                .filter(|r| r.visible && !r.done && !roles::only_a_flag(r.id) && found_this_run(r.id))
                .min_by_key(|r| r.cost)
                .map(|r| r.id.to_string());
            // (A research slot in use keeps the labs running.)
            if offer.research.is_some() {
                self.idle.retain(|id| !v.building(id).is_some_and(|b| b.produces.contains_key("science")));
            }
        }
        // With the strategy's `rest` (197): while nothing is being bought and no goal
        // still owes credits, the spare steps leave a command that adds boredom for the
        // best that adds none. Credits with no use are not worth the run's days.
        let buying = !offer.build.chain.is_empty() || offer.research.is_some();
        if self.strat.rest && !buying && !self.owes_credits {
            self.fill = self.fill_quiet.clone();
        }
        offer
    }

    pub(super) fn propose_inner(&mut self, s: &Session, v: &View, dir: &Directives, side: i64, funding: i64) -> Offer {
        let mut cx = self.cx(s, v, dir, side);
        if cx.e.fund.is_none() && funding > 0 {
            cx.side += funding;
        }
        self.left = cx.left;
        let (text, needs) = self.needs(&cx, dir);
        self.refine(&mut cx, &needs);
        self.income = cx.flow0.credits;
        self.made =
            cx.m.res
                .iter()
                .zip(&cx.flow0.made)
                .filter(|(id, _)| !id.starts_with('~'))
                .map(|(id, x)| (id.clone(), *x))
                .collect();
        self.seats = cx.e.fund.as_ref().map(|_| cx.goal0.seats);
        self.land_scale = v.land_step;
        let evals = Self::candidates(&cx);
        let Critical { must, better, waiting } = self.critical(&cx, &needs, &evals);
        let note = format!(
            "goal {}: {} days of {} left, {}/d ({} launches), score {}%/d",
            text.trim(),
            self.goal_days.floor_int().min(NEVER),
            cx.left.floor_int(),
            cx.flow0.credits.floor_int(),
            cx.flow0.launch.floor_int(),
            cx.goal0.score.mul_int(100).floor_int()
        );
        // The spare steps' command: the earner that can run now worth the most a step,
        // counting the share of the main steps its inputs cover (what the buildings make
        // and a month of the stock on hand; a step short of an input is a step lost).
        let steps = Fx::from_int((cx.m.processors(&cx.n0) - cx.side).max(1));
        let cover = |e: &Earner| {
            e.ins
                .iter()
                .map(|&(i, a)| (cx.flow0.made[i].max(Fx::ZERO) + cx.st[i].max(Fx::ZERO).mul_ratio(1, 30)) / (a * steps))
                .fold(Fx::ONE, Fx::min)
        };
        self.fill =
            cx.e.earners
                .iter()
                .filter(|e| cx.m.runs(e.j, &cx.n0))
                .max_by_key(|e| e.credits * cover(e))
                .map(|e| cx.m.recipes[e.j].command.clone());
        self.fill_quiet =
            cx.e.earners
                .iter()
                .filter(|e| e.bored <= Fx::ZERO && cx.m.runs(e.j, &cx.n0))
                .max_by_key(|e| e.credits * cover(e))
                .map(|e| cx.m.recipes[e.j].command.clone());
        // Credits still have a use: a project the goal or the plan names owes some, or
        // Fund's steps do.
        self.owes_credits = needs.iter().any(|n| match n {
            Need::Basket(b) | Need::Project(_, b) => b.iter().any(|x| cx.m.idx(&x.0) == cx.e.credits && x.1 > Fx::ZERO),
            _ => false,
        }) || cx.e.fund.as_ref().is_some_and(|f| f.need > Fx::ZERO && f.credits > Fx::ZERO);
        // Held back by `pay_from`, a project is still paid from the day its most a day
        // would leave something unpaid by the run's end: what it could take of a cost
        // (what is on hand and what the days left bring, up to what it still asks) no
        // longer fits under that cost's most a day over those days.
        if !self.paying(v) {
            let due = needs.iter().any(|n| match n {
                Need::Basket(b) | Need::Project(_, b) => b.iter().any(|(res, need, most)| {
                    let Some(most) = most.filter(|m| *m > Fx::ZERO) else { return false };
                    let i = cx.m.idx(res);
                    let rate = if i == cx.e.credits { cx.flow0.credits } else { cx.flow0.made[i] }.max(Fx::ZERO);
                    (*need).min(cx.st[i].max(Fx::ZERO) + rate * cx.left) > most * cx.left
                }),
                _ => false,
            });
            if due {
                self.pay_due = Some(v.run);
            }
        }
        let growth = self.growth(&cx, &evals);
        let head_build = |p: &Proposal| matches!(p.chain.first(), Some(Item::Build(_)));
        let pressed =
            !self.hopeless && self.goal_days > Fx::ZERO && self.goal_days + Fx::from_int(self.margin) >= cx.left;
        let quick = growth.iter().find(|g| head_build(g)).is_some_and(|g| g.recoup <= Fx::from_int(self.quick));
        // The chain under way goes on while its last piece was bought (not on a timed
        // look again: a chain that stalls is chosen afresh) and its next can still be.
        let bought = self.at.as_ref().is_some_and(|at| {
            let now = Self::sig(v);
            at.0 == now.0 && (at.3 != now.3 || at.4 != now.4)
        });
        let mut kept = std::mem::take(&mut self.kept);
        // A research the chain was waiting on, bought since: the chain goes on past it.
        while matches!(kept.first(), Some(Item::Research(id)) if v.research.iter().any(|r| r.id == id.as_str() && r.done))
        {
            kept.remove(0);
        }
        let next_ok = match kept.first() {
            Some(Item::Build(id)) => v.building(id).is_some_and(|b| b.unlocked && !b.at_limit),
            Some(Item::Research(id)) => v.research.iter().any(|r| r.id == id.as_str() && r.visible && !r.done),
            None => false,
        };
        // Growth ahead of a step the goal can't move without, when buying it first gets
        // that step sooner on the model (191: a run 2 that built its labs on one
        // processor's income opened Fund on day 380 and ended short of its rank).
        let sooner = must.as_ref().filter(|_| !(bought && next_ok)).and_then(|m| {
            let alone = Self::eval(&cx, m)?.days;
            growth
                .iter()
                .filter(|g| head_build(g))
                .take(5)
                .filter_map(|g| {
                    // What both chains name is bought once.
                    let mut spare = g.chain.clone();
                    let rest = m.iter().filter(|it| match spare.iter().position(|x| x == *it) {
                        Some(i) => {
                            spare.remove(i);
                            false
                        }
                        None => true,
                    });
                    let both: Vec<Item> = g.chain.iter().chain(rest).cloned().collect();
                    Self::eval(&cx, &both).map(|ev| (ev.days, g))
                })
                .filter(|(days, _)| *days + Fx::ONE < alone)
                .min_by_key(|(days, _)| *days)
                .map(|(_, g)| g.chain.clone())
        });
        let main = if bought && next_ok {
            Some(Proposal { chain: kept, recoup: Fx::ZERO, why: "chain" })
        } else if let Some(chain) = sooner {
            Some(Proposal { chain, recoup: Fx::ZERO, why: "sooner" })
        } else if let Some(chain) = must {
            Some(Proposal { chain, recoup: Fx::ZERO, why: "must" })
        } else {
            better.filter(|_| self.strat.shortcuts && (pressed || !quick)).map(|(chain, _)| Proposal {
                chain,
                recoup: Fx::ZERO,
                why: "critical",
            })
        };
        // With nothing critical, the growth chain that nets the most is the chain to
        // follow even when a research heads it (197: only its research was taken, and a
        // line behind a research was never built).
        // Against a goal out of reach (199): the chain that most raises the goal's
        // least-paid cost by the run's end, from the strategy's `goal_from` day.
        let main = main.or_else(|| self.least_growth(&cx, &evals, &growth));
        let main = main.or_else(|| growth.first().filter(|g| !pressed && !head_build(g)).cloned());
        // The build slot until something fills it: buy nothing for now.
        let wait = Proposal { chain: Vec::new(), recoup: Fx::ZERO, why: "wait" };
        let mut offer =
            Offer { build: wait, research: waiting, main_head: false, must_research: false, rest: Vec::new(), note };
        let shown = |id: &str| v.research.iter().any(|r| r.id == id && r.visible && !r.done);
        match main {
            Some(p) if head_build(&p) => {
                // A research further down the chain is saved for from now.
                if offer.research.is_none() {
                    offer.research = p.chain.iter().find_map(|x| {
                        if let Item::Research(id) = x {
                            Some(id.clone()).filter(|id| shown(id))
                        } else {
                            None
                        }
                    });
                }
                offer.build = p;
                return offer;
            }
            // Its head is research: science buys it. Meanwhile the chain's next building
            // that is open already is bought ahead (197), the rest kept behind the
            // research; with none, the build slot is free.
            Some(p) => {
                offer.note = format!(
                    "{}; {} [{}]",
                    offer.note,
                    p.why,
                    p.chain.iter().map(Item::id).collect::<Vec<_>>().join(" ")
                );
                offer.research = p.chain.first().map(|x| x.id().to_string());
                offer.main_head = true;
                offer.must_research = p.why == "must";
                let mut rest = p.chain;
                let ahead = rest.iter().position(
                    |x| matches!(x, Item::Build(id) if v.building(id).is_some_and(|b| b.unlocked && !b.at_limit)),
                );
                if let Some(i) = ahead {
                    let it = rest.remove(i);
                    offer.rest = rest;
                    offer.build = Proposal { chain: vec![it], recoup: Fx::ZERO, why: "ahead" };
                    return offer;
                }
                offer.rest = rest;
            }
            None => {}
        }
        // Pressed with nothing critical to buy: the goal's basket takes the income.
        if pressed {
            offer.build = Proposal { chain: Vec::new(), recoup: Fx::ZERO, why: "pressed" };
            return offer;
        }
        // The research slot, when the critical path leaves it free: what opens Promote
        // (its payoff is in what is built once it is open), else the best
        // growth research.
        // (Promote's only while the run has the days left to wait for its science and
        // then sell on it: three times the wait.)
        if offer.research.is_none() && self.promo {
            let rate = cx.flow0.made[cx.e.science];
            offer.research = cx.e.promote.values().filter(|needs| !needs.is_empty()).find_map(|needs| {
                let cost: Fx =
                    needs.iter().filter_map(|id| v.research.iter().find(|r| r.id == id.as_str())).map(|r| r.cost).sum();
                let short = (cost - amount(v, "science")).max(Fx::ZERO);
                (short <= Fx::ZERO || (rate > Fx::ZERO && (short / rate).mul_int(3) <= cx.left))
                    .then(|| needs[0].clone())
            });
        }
        if offer.research.is_none() {
            offer.research =
                growth.iter().find(|g| !head_build(g)).and_then(|g| g.chain.first()).map(|x| x.id().to_string());
        }
        // A research slot in use keeps the labs running.
        if offer.research.is_some() {
            self.idle.retain(|id| !v.building(id).is_some_and(|b| b.produces.contains_key("science")));
        }
        if let Some(g) = growth.into_iter().find(|g| head_build(g)) {
            offer.build = g;
        }
        offer
    }

    /// Takes the offer's build as the standing advice.
    pub fn settle(&mut self, v: &View, offer: &Offer) {
        let p = &offer.build;
        let mut a = Advice {
            note: format!("{}; {} [{}]", offer.note, p.why, p.chain.iter().map(Item::id).collect::<Vec<_>>().join(" ")),
            drop: self.dropped.clone(),
            pause: self.idle.clone(),
            science_spoken: self.science_spoken,
            ..Advice::default()
        };
        a.research = offer.research.clone();
        a.research_must = offer.must_research;
        // Science is bought with credits for a research cheap enough, or one the chain
        // under way opens with while nothing makes science; else it waits on the labs.
        if let Some(r) = a.research.as_deref().and_then(|id| v.research.iter().find(|r| r.id == id)) {
            let short = (r.cost - amount(v, "science")).max(Fx::ZERO);
            let price = v
                .commands
                .iter()
                .find(|c| c.id == roles::buy("science") && c.unlocked)
                .and_then(|c| c.costs.get("credits").copied());
            let made = crate::agents::made(v, "science");
            a.buy_science = short > Fx::ZERO
                && price.is_some_and(|p| short * p <= Fx::from_int(self.sci_buy) || (offer.main_head && !made));
        }
        // Credits going to science are not also saved for a building: the chain's head
        // then stays in the chain (dropped with it, a panel a chain led with was never
        // bought once its cheap research was).
        if !a.buy_science {
            if let Some(Item::Build(id)) = p.chain.first() {
                a.target = Some(id.clone());
            }
        }
        let head_taken = a.target.is_some() || !matches!(p.chain.first(), Some(Item::Build(_)));
        self.kept = if offer.main_head {
            // (Behind the research that heads the rest, where it was taken from.)
            let mut rest = offer.rest.clone();
            if !head_taken && p.why == "ahead" {
                rest.splice(rest.len().min(1)..rest.len().min(1), p.chain.first().cloned());
            }
            rest
        } else {
            p.chain.iter().skip(usize::from(head_taken)).cloned().collect()
        };
        if let Some(b) = a.target.as_deref().and_then(|t| v.building(t)) {
            a.hold = b.cost.clone();
            // With the land it lacks (each purchase dearer by the view's `land_step`, as
            // `Sim::cost` counts it): held at its price alone, a depot short of land sat
            // unbought for 700 days while Fund took every credit past it.
            let short = i64::from(b.land) - amount(v, "land").floor_int();
            if short > 0 {
                let per = v.land_per_purchase.floor_int().max(1);
                let land: Fx = (0..(short + per - 1) / per)
                    .map(|q| v.land_price * self.land_scale.pow_int(q).unwrap_or(Fx::MAX))
                    .sum();
                *a.hold.entry("credits".to_string()).or_insert(Fx::ZERO) += land;
            }
            a.growing = true;
        }
        self.advice = a;
        self.at = Some(Self::sig(v));
    }
}
