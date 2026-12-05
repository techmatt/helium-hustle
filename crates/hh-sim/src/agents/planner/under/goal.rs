//! The planner's goal (docs/planner.md): Fund's seats while a rank is the goal
//! ([`Brain::fund`]), the goal read from content and walked back to what is unmet now
//! ([`Brain::needs`]), the days a basket takes ([`Brain::basket_days`]) and the critical
//! path's steps at a look ([`Brain::critical`]).

use super::*;

impl Brain {
    /// The author's Fund program as the flow counts it: only while the quest asks for a
    /// rank and this run goes for it (`rank_run`).
    pub(super) fn fund(&self, s: &Session, v: &View, dir: &Directives) -> Option<Fund> {
        let c = content();
        let e = v.quest.as_ref().and_then(|q| c.events.iter().find(|e| e.id.as_str() == &*q.id))?;
        let rank = match &e.condition {
            Condition::IdeologyRankAny { rank } | Condition::IdeologyRank { rank, .. } => *rank,
            _ => return None,
        };
        if v.run < self.rank_run {
            return None;
        }
        let axis = dir.commit.as_deref()?;
        let cmd =
            c.commands.iter().find(|x| matches!(&x.effect, Some(CommandEffect::Fund { axis: a }) if a == axis))?;
        let need = (hh_core::modules::ideology::score_for_rank(&s.rules, rank)
            - hh_core::modules::ideology::score(&s.state, axis))
        .max(Fx::ZERO);
        let cost = |r: &str| cmd.costs.get(r).copied().unwrap_or(Fx::ZERO);
        Some(Fund { seats: i64::from(dir.fund_procs), credits: cost("credits"), energy: cost("energy"), need })
    }

    /// What the goal asks for now, walked back from content: the active quest's condition,
    /// the plan phase's side-by-side projects, the research of the author's boredom tool.
    pub(super) fn needs(&self, cx: &Cx, dir: &Directives) -> (String, Vec<Need>) {
        let c = content();
        let v = cx.v;
        let mut needs = Vec::new();
        let mut text = String::new();
        let project = |id: &str| -> Option<Need> {
            let p = v.projects.iter().find(|p| p.id == id && !p.completed)?;
            let left: Basket = p
                .costs
                .iter()
                .map(|(res, cost)| {
                    (
                        res.clone(),
                        *cost - p.progress.get(res).copied().unwrap_or(Fx::ZERO),
                        p.max_rates.get(res).copied(),
                    )
                })
                .filter(|x| x.1 > Fx::ZERO)
                .collect();
            (!left.is_empty()).then_some(Need::Basket(left))
        };
        // Quests past the last act it plays (`acts`) are no goal of its: growth alone.
        let quest = v.quest.as_ref().filter(|q| q.act.is_none_or(|a| a <= self.acts));
        if let Some((q, e)) = quest.and_then(|q| c.events.iter().find(|e| e.id.as_str() == &*q.id).map(|e| (q, e))) {
            text = q.id.to_string();
            match &e.condition {
                Condition::BuildingOwned { building, count } => needs.push(Need::Build(building.clone(), *count)),
                Condition::ResearchCompleted { research } => needs.push(Need::Research(research.clone())),
                Condition::LaunchCargo { resource, .. } | Condition::LaunchFull { resource } => {
                    needs.push(Need::Export(Some(resource.clone())))
                }
                Condition::TradeCredits { .. }
                | Condition::LaunchCredits { .. }
                | Condition::ShipmentCompleted { .. } => needs.push(Need::Export(None)),
                // The rank is the author's to fund; the planner's part is what opens Fund,
                // and the processors and credits its steps take.
                Condition::IdeologyRankAny { .. } | Condition::IdeologyRank { .. } => {
                    if let Some(f) = &cx.e.fund {
                        let axis = dir.commit.as_deref();
                        let fund = c.commands.iter().find(
                            |x| matches!(&x.effect, Some(CommandEffect::Fund { axis: a }) if Some(a.as_str()) == axis),
                        );
                        if let Some(Requirement::Research { research }) = fund.map(|f| &f.requires) {
                            needs.push(Need::Research(research.clone()));
                        }
                        if f.need > Fx::ZERO {
                            needs.push(Need::Basket(vec![(SCORE.to_string(), f.need, None)]));
                        }
                    }
                }
                Condition::ProjectCompleted { project: id } => needs.extend(project(id)),
                _ => {}
            }
        }
        // The run's strategy (the engine's choice): the good's pad, maker and Promote on
        // the critical path, after what the quest can't move without.
        let mut line: Vec<Need> = Vec::new();
        if let Some(g) = self.policy.export.as_ref().filter(|g| cx.m.res.iter().any(|r| r == *g)) {
            text = format!("{text} [{}]", self.policy.label());
            line.push(Need::Export(Some(g.clone())));
            line.extend(Self::promote_path(g).into_iter().map(Need::Research));
        }
        if self.policy.first {
            let at = needs.iter().position(|n| matches!(n, Need::Basket(_))).unwrap_or(needs.len());
            needs.splice(at..at, line.drain(..));
        }
        for id in &dir.side_by_side {
            if let Some(Need::Basket(b)) = project(id) {
                text = format!("{text} +{id}");
                needs.push(Need::Project(id.clone(), b));
            }
        }
        needs.append(&mut line);
        // The author's boredom tool: the research that opens it, then a maker of each
        // thing a step of it spends (content: Dream's Helium-3), so the tool can run.
        if let Some(r) = dir.tool_research() {
            needs.push(Need::Research(r.to_string()));
        }
        if let Some(cmd) = dir.tool_command().and_then(|id| v.commands.iter().find(|c| c.id == id && c.unlocked)) {
            for res in cmd.costs.keys().filter(|r| *r != "energy" && *r != "credits") {
                needs.push(Need::Make(res.clone()));
            }
        }
        (text, needs)
    }

    /// Days to pay a basket in at `flow`'s rates from the stock on hand: the slowest
    /// part. A part nothing makes counts [`NEVER`].
    pub(super) fn basket_days(cx: &Cx, basket: &Basket, fl: &Flow) -> Fx {
        let mut worst = Fx::ZERO;
        for (res, need, most) in basket {
            let i = cx.m.idx(res);
            let rate = if i == cx.e.credits {
                fl.credits
            } else if res == SCORE {
                fl.score
            } else {
                fl.made[i]
            };
            let short = (*need - cx.st[i].max(Fx::ZERO)).max(Fx::ZERO);
            let mut d = if short <= Fx::ZERO {
                Fx::ZERO
            } else if rate > Fx::ZERO {
                short / rate
            } else {
                Fx::from_int(NEVER)
            };
            if let Some(m) = most.filter(|m| *m > Fx::ZERO) {
                d = d.max(*need / m);
            }
            worst = worst.max(d);
        }
        worst.min(Fx::from_int(NEVER))
    }

    /// The first unmet step toward a building: itself, or the research that opens it.
    pub(super) fn toward(cx: &Cx, id: &str) -> Option<Vec<Item>> {
        let r = cx.m.recipe(id).map(|j| &cx.m.recipes[j])?;
        (r.open || r.needs.is_some()).then(|| Self::chain(cx, vec![id.to_string()], 1))
    }

    /// The critical path: a step the goal can't move without (`must`), the chain that
    /// cuts the goal's days most (`better`, with the days cut), and the research waiting
    /// on science. Sets the days the goal takes as things stand.
    pub(super) fn critical(&mut self, cx: &Cx, needs: &[Need], evals: &[(Vec<Item>, Eval)]) -> Critical {
        let v = cx.v;
        let mut must: Option<Vec<Item>> = None;
        let mut better: Option<(Vec<Item>, Fx)> = None;
        let mut waiting: Option<String> = None;
        let mut goal_days = Fx::ZERO;
        let never = Fx::from_int(NEVER);
        let owned = |id: &str| v.buildings.iter().find(|b| b.id == id).map_or(0, |b| b.owned);
        // The side-by-side projects are one basket (their credits come from one income),
        // the last in the plan's order dropped while the rest is out of the run's reach.
        let mut projects: Vec<(&String, &Basket)> =
            needs.iter().filter_map(|n| if let Need::Project(id, b) = n { Some((id, b)) } else { None }).collect();
        let merged = |ps: &[(&String, &Basket)]| -> Basket {
            let mut all: BTreeMap<String, (Fx, Option<Fx>)> = BTreeMap::new();
            for (_, b) in ps {
                for (res, need, most) in b.iter() {
                    let e = all.entry(res.clone()).or_insert((Fx::ZERO, Some(Fx::ZERO)));
                    e.0 += *need;
                    e.1 = e.1.zip(*most).map(|(a, b)| a + b);
                }
            }
            all.into_iter().map(|(res, (need, most))| (res, need, most)).collect()
        };
        self.dropped.clear();
        // The quest's own basket comes first: while its days plus `margin` don't fit the
        // run, the plan's projects are dropped too (a run 2 that paid Lunar Cartography
        // beside Fund ended at 30% of its rank).
        let quest_days = needs
            .iter()
            .filter_map(|n| if let Need::Basket(b) = n { Some(Self::basket_days(cx, b, &cx.goal0)) } else { None })
            .fold(Fx::ZERO, Fx::max);
        // Far out of the run's reach: what it asks of the things already coming in takes
        // over twice the run's days left (Matt's ruling, 197: such a run plays for the
        // most paid in by its end). No chain is bought for it, to open a part nothing
        // makes or to cut its days, and it presses nothing; growth decides, and the
        // projects take what growth leaves.
        let coming = |b: &Basket| -> Basket {
            let rate = |res: &str| {
                let i = cx.m.idx(res);
                if i == cx.e.credits {
                    cx.goal0.credits
                } else if res == SCORE {
                    cx.goal0.score
                } else {
                    cx.goal0.made[i]
                }
            };
            b.iter().filter(|x| rate(&x.0) > Fx::ZERO).cloned().collect()
        };
        let reach = needs
            .iter()
            .filter_map(
                |n| if let Need::Basket(b) = n { Some(Self::basket_days(cx, &coming(b), &cx.goal0)) } else { None },
            )
            .fold(Fx::ZERO, Fx::max);
        self.hopeless = reach > cx.left.mul_int(2) || !self.paying(cx.v);
        if quest_days > Fx::ZERO && quest_days + Fx::from_int(self.margin) >= cx.left {
            self.dropped.extend(projects.drain(..).map(|(id, _)| id.clone()));
        }
        while projects.len() > 1 && Self::basket_days(cx, &merged(&projects), &cx.goal0) >= cx.left {
            if let Some((id, _)) = projects.pop() {
                self.dropped.push(id.clone());
            }
        }
        let side = merged(&projects);
        let mut side_done = false;
        for need in needs {
            let mut basket: Basket = Vec::new();
            match need {
                Need::Project(..) => {
                    if !side_done {
                        basket = side.clone();
                        side_done = true;
                    }
                }
                Need::Build(id, count) => {
                    if owned(id) < *count && must.is_none() {
                        must = Self::toward(cx, id);
                    }
                }
                Need::Export(good) => {
                    if owned(roles::pad()) == 0 {
                        // The pad with the good's maker, so what the pad's price asks for
                        // is made on the way.
                        let mk = good.as_ref().and_then(|g| Self::maker(cx, cx.m.idx(g))).filter(|mk| owned(mk) == 0);
                        if must.is_none() {
                            must =
                                Some(Self::chain(cx, std::iter::once(roles::pad().to_string()).chain(mk).collect(), 1));
                        }
                    } else if let Some(g) = good {
                        let i = cx.m.idx(g);
                        if cx.flow0.made[i] <= Fx::ZERO && must.is_none() {
                            must = Self::maker(cx, i).and_then(|mk| Self::toward(cx, &mk));
                        }
                    }
                }
                Need::Make(res) => {
                    let i = cx.m.idx(res);
                    if cx.flow0.made[i] <= Fx::ZERO
                        && !v.buildings.iter().any(|b| b.owned > 0 && b.produces.contains_key(res.as_str()))
                        && must.is_none()
                        && better.is_none()
                    {
                        must = Self::maker(cx, i).and_then(|mk| Self::toward(cx, &mk));
                    }
                }
                Need::Research(id) => {
                    let Some(r) = v.research.iter().find(|r| r.id == id.as_str() && r.visible && !r.done) else {
                        continue;
                    };
                    if waiting.is_none() {
                        waiting = Some(id.clone());
                    }
                    let short = (r.cost - amount(v, "science")).max(Fx::ZERO);
                    let price = cx.e.buy.get(&cx.e.science).map(|b| b.0);
                    let cheap = price.is_some_and(|p| short * p <= Fx::from_int(self.sci_buy));
                    if short > Fx::ZERO && !cheap {
                        basket.push(("science".to_string(), r.cost, None));
                    }
                }
                Need::Basket(b) => basket = b.clone(),
            }
            if basket.is_empty() {
                continue;
            }
            let days = Self::basket_days(cx, &basket, &cx.goal0);
            goal_days = goal_days.max(days);
            // The needs are in order (what opens the goal before the goal's own basket):
            // once one has a step worth buying, the later ones wait their turn.
            if must.is_some() || better.is_some() || (self.hopeless && matches!(need, Need::Basket(_))) {
                continue;
            }
            // Every chain the model proposes, by the days it cuts from this basket. The
            // run's days left count too (191): a chain whose steps add boredom shortens
            // the run, so it is better only when the basket still fits the run it
            // leaves, or, where it doesn't fit now, when more of it would be paid.
            let mut opens: Option<(Fx, &Vec<Item>)> = None;
            let left_now = Self::days_left(cx.s, cx.v, cx.goal0.bored);
            for (chain, ev) in evals {
                let after = Self::basket_days(cx, &basket, &ev.goal);
                let total = after + ev.days;
                if days >= never {
                    if total < never
                        && opens.as_ref().is_none_or(|o| total < o.0 || (total == o.0 && chain.len() < o.1.len()))
                    {
                        opens = Some((total, chain));
                    }
                } else if total + Fx::ONE < days && better.as_ref().is_none_or(|b| days - total > b.1) {
                    let left_then = (Self::days_left(cx.s, cx.v, ev.goal.bored) - ev.days).max(Fx::ZERO);
                    let helps = if days <= left_now {
                        after <= left_then
                    } else {
                        after <= left_then || left_then * days > left_now * after
                    };
                    if helps {
                        better = Some((chain.clone(), days - total));
                    }
                }
            }
            if let Some((_, chain)) = opens {
                must = Some(chain.clone());
            }
        }
        self.goal_days = goal_days;
        Critical { must, better, waiting }
    }
}
