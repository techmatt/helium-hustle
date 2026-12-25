//! The planner's chains (docs/planner.md, *Growth*): what a purchase costs and how long
//! it waits on the model ([`Brain::pay`]), a chain bought on the model and what it then
//! earns ([`Brain::eval`]), a chain built from its picks with the makers and power it
//! needs ([`Brain::chain`], [`Brain::order`]), and every chain the model proposes at a
//! look ([`Brain::candidates`]).

use super::*;

impl Brain {
    /// Pays for `item` on the model: the days waited and its cost in credits (inputs
    /// bought at their command's price, stock used at its export value). None when a
    /// part of its price can be neither bought nor made.
    pub(super) fn pay(cx: &Cx, sim: &mut Sim, item: &Item, fl: &Flow) -> Option<(Fx, Fx)> {
        let cost = sim.cost(item);
        if cost.is_empty() || sim.over_cap(&cost).is_some() {
            return None;
        }
        let e = &cx.e;
        // The wait: each part made faster than the credits to buy it come in is waited
        // for, the rest bought; then the credits for it all.
        let (mut cr, mut wait) = (Fx::ZERO, Fx::ZERO);
        let mut bought: Vec<usize> = Vec::new();
        for &(i, x) in &cost {
            if i == e.credits {
                cr += x;
                continue;
            }
            let missing = (x - sim.st[i].max(Fx::ZERO)).max(Fx::ZERO);
            if missing <= Fx::ZERO {
                continue;
            }
            let rate = fl.made[i];
            match e.buy.get(&i) {
                Some((price, _))
                    if rate > Fx::ZERO
                        && (fl.credits <= Fx::ZERO || missing / rate <= missing * *price / fl.credits) =>
                {
                    wait = wait.max(missing / rate)
                }
                Some((price, _)) => {
                    cr += missing * *price;
                    bought.push(i);
                }
                None if rate > Fx::ZERO => wait = wait.max(missing / rate),
                None => return None,
            }
        }
        let short = (cr - sim.st[e.credits].max(Fx::ZERO)).max(Fx::ZERO);
        if short > Fx::ZERO {
            if fl.credits <= Fx::ZERO {
                return None;
            }
            wait = wait.max(short / fl.credits);
        }
        // What is made over the wait piles up (to its cap) for the pieces after this one.
        if wait > Fx::ZERO {
            for i in 0..sim.st.len() {
                let rate = if i == e.credits { fl.credits } else { fl.made[i] };
                if rate > Fx::ZERO && !cx.m.res[i].starts_with('~') {
                    let x = sim.st[i] + rate * wait;
                    sim.st[i] = sim.caps[i].map_or(x, |c| x.min(c.max(sim.st[i])));
                }
            }
        }
        // Stock used counts at its export value.
        let mut eq = Fx::ZERO;
        for &(i, x) in &cost {
            if i == e.credits {
                continue;
            }
            let used = if bought.contains(&i) { sim.st[i].max(Fx::ZERO).min(x) } else { x };
            eq += used * e.goods.iter().find(|g| g.0 == i).map_or(Fx::ZERO, |g| g.1);
            sim.st[i] = (sim.st[i] - used).max(Fx::ZERO);
        }
        sim.st[e.credits] = (sim.st[e.credits] - cr).max(Fx::ZERO);
        sim.take(item);
        Some((wait, cr + eq))
    }

    /// Energy a day the buildings `n` make less what they, the processors' steps (at the
    /// filler's energy) and the boredom tool's side processors would use running in full. Below zero the engine starves
    /// whole buildings in its own order (the labs first, in one read), where the model's
    /// solve slows them all alike: so no chain may take it lower ([`Brain::eval`]).
    pub(super) fn energy_spare(cx: &Cx, n: &Counts) -> Fx {
        let e = cx.e.energy;
        let mut spare = Fx::ZERO;
        for (j, r) in cx.m.recipes.iter().enumerate().filter(|(_, r)| r.kind == Kind::Building) {
            spare += r.outs.iter().filter(|o| o.0 == e).map(|o| o.1).sum::<Fx>() * n[j];
            spare -= r.ins.iter().filter(|i| i.0 == e).map(|i| i.1).sum::<Fx>() * n[j];
        }
        spare - cx.e.step_energy(&cx.m, n).mul_int(cx.m.processors(n)) - cx.e.tool_energy(cx.side)
    }

    /// A chain bought in order on the model: the days to afford it, its cost, and the
    /// flow once it stands.
    pub(super) fn eval(cx: &Cx, chain: &[Item]) -> Option<Eval> {
        Self::eval_why(cx, chain).ok()
    }

    /// [`Brain::eval`], or why the chain can't be bought (for `PLANNER_DEBUG`).
    pub(super) fn eval_why(cx: &Cx, chain: &[Item]) -> Result<Eval, String> {
        let mut sim = Sim::new(cx.v, &cx.m, &cx.n0, &cx.st);
        let mut fl = cx.flow0.clone();
        let (mut days, mut cost) = (Fx::ZERO, Fx::ZERO);
        let mut done: Vec<String> = Vec::new();
        for it in chain {
            let (d, c) = Self::pay(cx, &mut sim, it, &fl).ok_or_else(|| {
                let parts: Vec<String> = sim
                    .cost(it)
                    .iter()
                    .map(|&(i, x)| {
                        format!(
                            "{} {} (held {}, cap {:?}, made {}/100 a day)",
                            cx.m.res[i],
                            x.floor_int(),
                            sim.st[i].floor_int(),
                            sim.caps[i].map(Fx::floor_int),
                            fl.made[i].mul_int(100).floor_int()
                        )
                    })
                    .collect();
                format!(
                    "no way to pay for {}: {}; credits {}/100 a day",
                    it.id(),
                    parts.join(", "),
                    fl.credits.mul_int(100).floor_int()
                )
            })?;
            days += d;
            cost += c;
            if let Item::Research(id) = it {
                done.push(id.clone());
            }
            fl = cx.e.flow(&sim.m, &sim.n, cx.side, false, &done);
        }
        if cx.feasible && Self::energy_spare(cx, &sim.n) < Self::energy_spare(cx, &cx.n0).min(Fx::ZERO) {
            return Err(format!(
                "energy spare {} after it, {} now",
                Self::energy_spare(cx, &sim.n).floor_int(),
                Self::energy_spare(cx, &cx.n0).floor_int()
            ));
        }
        let goal = cx.e.flow(&sim.m, &sim.n, cx.side, true, &done);
        // The gain a day, over the run's days left as they stand: a chain whose steps add
        // boredom (a Data Center's Sell Cloud Compute, 191) shortens the run, and what the
        // run then earns in all is what counts.
        // So does a chain that raises boredom's cap (197): it lengthens the run.
        let cap_add: Fx = match cx.m.res.iter().position(|r| r == "boredom") {
            Some(b) => cx
                .m
                .recipes
                .iter()
                .enumerate()
                .map(|(j, r)| {
                    r.stores.iter().filter(|x| x.0 == b).map(|x| x.1).sum::<Fx>() * (sim.n[j] - cx.n0[j]).max(Fx::ZERO)
                })
                .sum(),
            None => Fx::ZERO,
        };
        // And one whose buildings cut boredom each day (361: the Dome's daily cut).
        let cut_add: Fx = cx
            .m
            .recipes
            .iter()
            .enumerate()
            .map(|(j, r)| crate::agents::generalist::daily_relief(cx.v, &r.id) * (sim.n[j] - cx.n0[j]).max(Fx::ZERO))
            .sum();
        let same = (fl.bored == cx.flow0.bored && cap_add <= Fx::ZERO && cut_add <= Fx::ZERO) || cx.left <= Fx::ZERO;
        let left = if same { cx.left } else { Self::days_left_capped(cx.s, cx.v, fl.bored, cap_add, cut_add) };
        let gain = if same {
            fl.credits - cx.flow0.credits
        } else {
            (fl.credits * left - cx.flow0.credits * cx.left) / cx.left
        };
        Ok(Eval { days, cost, goal, gain, left, st: sim.st })
    }

    /// The buildable building that makes the most of resource `i` for its price.
    pub(super) fn maker(cx: &Cx, i: usize) -> Option<String> {
        cx.m.recipes
            .iter()
            .filter(|r| r.kind == Kind::Building && (r.open || r.needs.is_some()))
            .filter_map(|r| r.outs.iter().find(|o| o.0 == i && o.1 > Fx::ZERO).map(|o| (o.1, r)))
            .max_by_key(|(out, r)| {
                let price =
                    cx.v.buildings
                        .iter()
                        .find(|b| b.id == r.id.as_str())
                        .map_or(Fx::ONE, |b| b.cost.values().copied().sum::<Fx>().max(Fx::ONE));
                *out * Fx::from_int(1000) / price
            })
            .map(|(_, r)| r.id.clone())
    }

    /// `picks` with the makers of what they would run short of (a flow over-asked, or a
    /// price part nothing makes and no command buys; `make` 1: or a command buys but a
    /// maker can be built now; `make` 2: or its makers are slow), then in buying order: makers first,
    /// each building's research before it, storage before a price past its cap, power
    /// just before the piece that needs it ([`Brain::order`]).
    pub(super) fn chain(cx: &Cx, mut picks: Vec<String>, make: u8) -> Vec<Item> {
        for _ in 0..10 {
            let mut n = cx.n0.clone();
            for id in &picks {
                if let Some(j) = cx.m.recipe(id) {
                    n[j] += Fx::ONE;
                }
            }
            // What stands, not what is on hand: a full battery hid an energy shortfall.
            let rates = cx.m.solve(&n);
            let mut short = cx.m.shortest(&n);
            // Energy for the steps too (the filler's, a step).
            let step_energy = cx.e.step_energy(&cx.m, &n).mul_int(cx.m.processors(&n));
            if short.is_none() && rates[cx.e.energy] < step_energy {
                short = Some(cx.e.energy);
            }
            // Fuel for what the pads would launch: made, not bought.
            if make > 0 && short.is_none() && cx.m.recipe(roles::pad()).is_some_and(|j| n[j] > Fx::ZERO) {
                let sold: Fx =
                    cx.e.goods
                        .iter()
                        .filter(|g| g.0 != cx.e.fuel)
                        .map(|g| rates[g.0].max(Fx::ZERO).min(cx.e.sell_rate))
                        .sum();
                if rates[cx.e.fuel] < sold * cx.e.fuel_per_pad / cx.e.pad_cap {
                    short = Some(cx.e.fuel);
                }
            }
            // What the spare steps' command spends, for every processor that would run
            // it (197): made, as a building's inputs are.
            if make > 0 && short.is_none() {
                let steps = Fx::from_int(cx.m.processors(&n) - cx.side);
                if let Some(e) = cx.e.earners.iter().find(|e| cx.m.runs(e.j, &n)) {
                    short = e.ins.iter().find(|x| rates[x.0] < x.1 * steps).map(|x| x.0);
                }
            }
            // A price part nothing makes: its maker, when no command buys it; with `make`,
            // also when one does and the maker can be built now (behind research, the part
            // is bought: the first panel's titanium).
            let mut mk = short.and_then(|i| Self::maker(cx, i));
            if short.is_none() {
                'parts: for id in &picks {
                    let Some(bv) = cx.v.buildings.iter().find(|b| b.id == id.as_str()) else { continue };
                    for (res, x) in &bv.cost {
                        let i = cx.m.idx(res);
                        // Made already: enough, unless (`make` 2) what is made takes
                        // over `SLOW_DAYS` to cover the part (one Smelter's titanium for
                        // a chain of panels): then another maker.
                        let short = *x - cx.st[i];
                        let slow = make > 1 && rates[i] > Fx::ZERO && short / rates[i] > Fx::from_int(SLOW_DAYS);
                        if short <= Fx::ZERO || cx.m.stock_only[i] || (rates[i] > Fx::ZERO && !slow) {
                            continue;
                        }
                        let bridged = cx.e.buy.contains_key(&i);
                        let Some(m) = Self::maker(cx, i) else { continue };
                        let open = cx.m.recipe(&m).is_some_and(|j| cx.m.recipes[j].open);
                        if !bridged || (make > 0 && open) {
                            mk = Some(m);
                            break 'parts;
                        }
                    }
                }
            }
            let Some(mk) = mk else { break };
            picks.push(mk);
        }
        Self::order(cx, &picks)
    }

    pub(super) fn order(cx: &Cx, picks: &[String]) -> Vec<Item> {
        let mut out: Vec<Item> = Vec::new();
        let mut sim = Sim::new(cx.v, &cx.m, &cx.n0, &cx.st);
        // One piece: its research, storage for a price past its cap, then itself.
        let emit = |id: &String, sim: &mut Sim, out: &mut Vec<Item>| {
            if let Some(r) = cx.m.recipe(id).and_then(|j| cx.m.recipes[j].needs.clone()) {
                // The building that shows the research comes before it.
                if let Some(j) =
                    cx.m.reveal
                        .get(&r)
                        .filter(|b| !picks.contains(b))
                        .and_then(|b| cx.m.recipe(b))
                        .filter(|&j| sim.n[j] <= Fx::ZERO)
                {
                    // (With its own research first, where it is still locked.)
                    if let Some(first) =
                        cx.m.recipes[j].needs.clone().map(Item::Research).filter(|it| !out.contains(it))
                    {
                        sim.take(&first);
                        out.push(first);
                    }
                    let it = Item::Build(cx.m.recipes[j].id.clone());
                    sim.take(&it);
                    out.push(it);
                }
                let it = Item::Research(r);
                if !out.contains(&it) {
                    sim.take(&it);
                    out.push(it);
                }
            }
            for _ in 0..3 {
                let cost = sim.cost(&Item::Build(id.clone()));
                let Some(i) = sim.over_cap(&cost) else { break };
                let Some(store) =
                    cx.m.recipes
                        .iter()
                        .find(|r| r.kind == Kind::Building && r.open && r.stores.iter().any(|x| x.0 == i))
                else {
                    break;
                };
                let it = Item::Build(store.id.clone());
                sim.take(&it);
                out.push(it);
            }
            let it = Item::Build(id.clone());
            sim.take(&it);
            out.push(it);
        };
        // Power comes just before the piece that would take the energy spare below zero,
        // not at the chain's head: a third Solar Panel bought (its titanium too) before
        // the Blueprints that open the Smelter cost a first run a hundred days.
        let makes_energy = |id: &String| {
            cx.m.recipe(id).is_some_and(|j| cx.m.recipes[j].outs.iter().any(|o| o.0 == cx.e.energy && o.1 > Fx::ZERO))
        };
        let makes_energy = |id: &String| cx.late_power && makes_energy(id);
        let mut power: Vec<&String> = picks.iter().filter(|id| makes_energy(id)).collect();
        for id in picks.iter().rev().filter(|id| !makes_energy(id)) {
            while !power.is_empty() {
                let mut n = sim.n.clone();
                if let Some(j) = cx.m.recipe(id) {
                    n[j] += Fx::ONE;
                }
                if Self::energy_spare(cx, &n) >= Fx::ZERO {
                    break;
                }
                if let Some(p) = power.pop() {
                    emit(p, &mut sim, &mut out);
                }
            }
            emit(id, &mut sim, &mut out);
        }
        for p in power {
            emit(p, &mut sim, &mut out);
        }
        // A research not shown yet, and what it opens, come after the first copy of the
        // building that shows it (where the chain buys that building at all).
        for (r, b) in &cx.m.reveal {
            let Some(at) = out.iter().position(|x| matches!(x, Item::Build(id) if id == b)) else { continue };
            if cx.m.recipe(b).is_some_and(|j| cx.n0[j] > Fx::ZERO) {
                continue;
            }
            let waits = |x: &Item| match x {
                Item::Research(id) => id == r,
                Item::Build(id) => cx.m.recipe(id).is_some_and(|j| cx.m.recipes[j].needs.as_ref() == Some(r)),
            };
            let moved: Vec<Item> = out[..at].iter().filter(|x| waits(x)).cloned().collect();
            if moved.is_empty() {
                continue;
            }
            let mut next: Vec<Item> = out[..at].iter().filter(|x| !waits(x)).cloned().collect();
            next.push(out[at].clone());
            next.extend(moved);
            next.extend(out[at + 1..].iter().cloned());
            out = next;
        }
        out
    }

    /// The chains the model proposes, each bought on the model: every buildable building
    /// alone, with the makers of what it would run short of (inputs bought, made, or made
    /// faster), twice, and (a good's maker) with a pad to sell from; each research that
    /// opens or scales a recipe.
    pub(super) fn candidates(cx: &Cx) -> Vec<(Vec<Item>, Eval)> {
        let mut chains: Vec<Vec<Item>> = Vec::new();
        // (With the boredom tool off the author buys no tool building: a chain holding
        // one would hold the run's credits for a purchase that never comes. 197: a
        // tools-off run paid 3% of its goal that way.)
        let off: Vec<&str> = if cx.no_tool { roles::tool_buildings() } else { Vec::new() };
        let buildable: Vec<&crate::agents::planner::model::Recipe> =
            cx.m.recipes
                .iter()
                .filter(|r| r.kind == Kind::Building && (r.open || r.needs.is_some()) && !off.contains(&r.id.as_str()))
                .collect();
        let pad = buildable.iter().any(|r| r.id == roles::pad());
        for r in &buildable {
            let id = r.id.clone();
            chains.push(Self::order(cx, std::slice::from_ref(&id)));
            for make in if cx.slow_makers { vec![0u8, 1, 2] } else { vec![0u8, 1] } {
                chains.push(Self::chain(cx, vec![id.clone()], make));
                chains.push(Self::chain(cx, vec![id.clone(), id.clone()], make));
                if pad && r.outs.iter().any(|o| cx.e.goods.iter().any(|g| g.0 == o.0)) {
                    chains.push(Self::chain(cx, vec![roles::pad().to_string(), id.clone()], make));
                }
            }
        }
        for r in cx.v.research.iter().filter(|r| r.visible && !r.done && !roles::only_a_flag(r.id)) {
            let opens = cx.m.recipes.iter().any(|x| x.needs.as_deref() == Some(&*r.id));
            let scales = content().research.iter().any(|x| {
                x.id.as_str() == &*r.id
                    && matches!(
                        x.effect,
                        Some(
                            hh_core::content::ResearchEffect::Modifier { .. }
                                | hh_core::content::ResearchEffect::BuildingOutputAdd { .. }
                                | hh_core::content::ResearchEffect::BuildingScale { .. }
                        )
                    )
            });
            if opens || scales {
                chains.push(vec![Item::Research(r.id.to_string())]);
            }
        }
        // A credit command as a line (197): the research that opens it, makers of what
        // its steps spend for every processor that would run it, a lab when that research
        // has no science coming, and up to the strategy's `procs` more processors.
        let processor = buildable.iter().filter(|r| r.grant > Fx::ZERO).map(|r| r.id.clone()).next();
        let procs_now = cx.m.processors(&cx.n0) - cx.side;
        for e in &cx.e.earners {
            let r = &cx.m.recipes[e.j];
            if !(r.open || r.needs.is_some()) || (r.open && e.ins.is_empty()) {
                continue;
            }
            // Each with one more lab too, where its research is short of science (the
            // science comes sooner: the model weighs the lab's price against the days).
            let short = r
                .needs
                .as_ref()
                .is_some_and(|id| cx.v.research.iter().any(|x| x.id == id.as_str() && x.cost > cx.st[cx.e.science]));
            for (extra, more_science) in (0..=cx.procs).flat_map(|x| [(x, false), (x, true)]) {
                if (extra > 0 && processor.is_none()) || (more_science && !short) {
                    continue;
                }
                let steps = Fx::from_int(procs_now + extra as i64);
                let mut picks: Vec<String> = Vec::new();
                for &(i, a) in &e.ins {
                    let need = a * steps - cx.flow0.made[i].max(Fx::ZERO);
                    let Some(mk) = Self::maker(cx, i) else { continue };
                    let out =
                        cx.m.recipe(&mk)
                            .and_then(|j| cx.m.recipes[j].outs.iter().find(|o| o.0 == i))
                            .map_or(Fx::ONE, |o| o.1);
                    if need > Fx::ZERO && out > Fx::ZERO {
                        let k = (need / out).ceil_int().clamp(1, 8);
                        picks.extend(std::iter::repeat_n(mk, k as usize));
                    }
                }
                if let Some(p) = &processor {
                    picks.extend(std::iter::repeat_n(p.clone(), extra));
                }
                // Before the research: the building that shows it, and a lab when its
                // science is neither on hand nor coming.
                let mut first: Vec<String> = Vec::new();
                if let Some(id) = &r.needs {
                    first.extend(
                        cx.m.reveal.get(id).filter(|b| cx.m.recipe(b).is_some_and(|j| cx.n0[j] <= Fx::ZERO)).cloned(),
                    );
                    if short && cx.flow0.made[cx.e.science] <= Fx::ZERO {
                        first.extend(Self::maker(cx, cx.e.science).filter(|mk| !first.contains(mk)));
                    }
                    if more_science {
                        first.extend(Self::maker(cx, cx.e.science));
                    }
                }
                picks.extend(first.iter().cloned());
                if picks.is_empty() && r.needs.is_none() {
                    continue;
                }
                let mut chain = if picks.is_empty() { Vec::new() } else { Self::chain(cx, picks, 1) };
                if let Some(id) = &r.needs {
                    let it = Item::Research(id.clone());
                    // After what shows it and makes its science, ahead of the rest.
                    let at = chain
                        .iter()
                        .rposition(|x| matches!(x, Item::Build(b) if first.contains(b)))
                        .map_or(0, |p| p + 1);
                    if !chain.contains(&it) {
                        chain.insert(at, it);
                    }
                }
                chains.push(chain);
            }
        }
        // The research that opens Promote for a good the pads may carry.
        for needs in cx.e.promote.values().filter(|n| !n.is_empty()) {
            chains.push(needs.iter().map(|r| Item::Research(r.clone())).collect());
        }
        chains.sort();
        chains.dedup();
        // `PLANNER_DEBUG=<n>+` prints the first look at or after that run and day.
        static FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
        let at = u64::from(cx.v.run) * 100_000 + cx.v.day;
        let debug = std::env::var("PLANNER_DEBUG").is_ok_and(|d| match d.strip_suffix('+').map(str::parse::<u64>) {
            Some(Ok(d)) => at >= d && FIRST.swap(false, std::sync::atomic::Ordering::Relaxed),
            Some(Err(_)) => false,
            None => d.parse::<u64>().is_ok_and(|d| d == cx.v.tick || d == at),
        });
        if debug {
            eprintln!("planner look, run {} day {}", cx.v.run, cx.v.day);
        }
        let mut out = Vec::new();
        if debug {
            for e in &cx.e.earners {
                let r = &cx.m.recipes[e.j];
                eprintln!(
                    "  earner {} {} credits a step, energy {}, boredom {}, open {}, needs {:?}, reveal {:?}",
                    r.id,
                    e.credits.floor_int(),
                    e.energy.floor_int(),
                    e.bored.mul_int(100).floor_int(),
                    r.open,
                    r.needs,
                    r.needs.as_ref().and_then(|n| cx.m.reveal.get(n))
                );
            }
        }
        for chain in chains {
            let ev = match Self::eval_why(cx, &chain) {
                Ok(ev) => ev,
                Err(why) => {
                    if debug {
                        eprintln!("  cand out ({why}): {:?}", chain.iter().map(Item::id).collect::<Vec<_>>());
                    }
                    continue;
                }
            };
            if debug {
                let gain = ev.gain;
                eprintln!(
                    "  cand wait {:>5} cost {:>6} gain {:>4}.{:02} score {} {:?}",
                    ev.days.floor_int(),
                    ev.cost.floor_int(),
                    gain.floor_int(),
                    (gain.mul_int(100).floor_int()).rem_euclid(100),
                    ev.goal.score.mul_int(100).floor_int(),
                    chain.iter().map(Item::id).collect::<Vec<_>>()
                );
            }
            out.push((chain, ev));
        }
        out
    }
}
