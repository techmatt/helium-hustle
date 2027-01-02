//! The day's drain: what every project asks of the stock, the even share when it is short, the excess taken,
//! and completion. Split from `projects.rs`, whose names it shares.

use super::*;
use crate::modules::reserves;

/// One project's claim on a resource: the most it may take of it today (its rate) and all it
/// still owes. It asks for the smaller.
struct Ask {
    project: &'static Project,
    rate: Fx,
    owed: Fx,
}

impl Ask {
    fn ask(&self) -> Fx {
        self.rate.min(self.owed)
    }
}

/// What `asks` ask for in all.
fn asked(asks: &[Ask]) -> Fx {
    asks.iter().fold(Fx::ZERO, |s, a| s.saturating_add(a.ask()))
}

/// (504, Matt; 516) What each of `asks` gets of `stock`, and the share of its rate that is when
/// the stock is short (`None`: all it asked for). A short stock pays every project the same share
/// of its rate, at most what it still owes: one that owes less is paid off, and what it leaves is
/// shared among the rest by the same rule. (Shared by what is asked, a project's last days would
/// each pay the same part of a shrinking remainder, and never end.) No project comes before
/// another. Shares round down; the steps that leaves go first to lines otherwise one step short
/// of paid (from the largest take once they run out), then one each in the order given, which
/// callers make the projects' ids. Never over `stock`, and under it only by steps that would
/// leave a line one short.
fn share(asks: &[Ask], stock: Fx) -> (Vec<Fx>, Option<Fx>) {
    let stock = stock.max(Fx::ZERO);
    if asked(asks) <= stock {
        return (asks.iter().map(Ask::ask).collect(), None);
    }
    // Paid off, those that owe no more than their share: each raises the rest's share, so until
    // a pass finds none.
    let mut paid_off = vec![false; asks.len()];
    let (left, rates) = loop {
        let (mut left, mut rates) = (stock, Fx::ZERO);
        for (a, done) in asks.iter().zip(&paid_off) {
            if *done {
                left -= a.owed;
            } else {
                rates = rates.saturating_add(a.rate);
            }
        }
        let mut found = false;
        for (a, done) in asks.iter().zip(&mut paid_off) {
            if !*done && a.owed <= a.rate.mul_ratio(left.steps(), rates.steps()) {
                *done = true;
                found = true;
            }
        }
        if !found {
            break (left, rates);
        }
    };
    let part = |a: &Ask| a.rate.mul_ratio(left.steps(), rates.steps());
    let mut out: Vec<Fx> = asks.iter().zip(&paid_off).map(|(a, done)| if *done { a.owed } else { part(a) }).collect();
    let mut left_over = out.iter().fold(stock, |s, x| s - *x);
    for i in 0..asks.len() {
        if asks[i].owed - out[i] != Fx::EPSILON {
            continue;
        }
        if left_over > Fx::ZERO {
            left_over -= Fx::EPSILON;
        } else {
            let spare = |j: &usize| out[*j] > Fx::ZERO && asks[*j].owed - out[*j] > Fx::EPSILON;
            let Some(j) = (0..asks.len()).filter(spare).max_by_key(|j| out[*j]) else { break };
            out[j] -= Fx::EPSILON;
        }
        out[i] += Fx::EPSILON;
    }
    let two = Fx::EPSILON + Fx::EPSILON;
    for (a, x) in asks.iter().zip(&mut out) {
        if left_over > Fx::ZERO && *x < a.ask() && a.owed - *x > two {
            *x += Fx::EPSILON;
            left_over -= Fx::EPSILON;
        }
    }
    (out, Some(left / rates))
}

/// Each day (after programs): every funded, unlocked project asks for its rate of each
/// resource, at most what it still owes; a stock that can't cover all it is asked for is
/// shared by those rates ([`share`]). (663) The stock it may take is what is over the resource's reserve.
/// Then each whose every cost is met completes. (425) So does an unlocked
/// one with progress and no rate set: a new run (rates are the run's) or a cost that fell
/// under what is paid (a talent's contribution factor) can leave every line paid with nothing
/// to drain. What is open and owed is read before anything is taken, and what is paid up
/// before anything completes (504).
pub fn drain(r: &Rules, g: &mut GameState) {
    g.run.project_short.clear();
    g.run.project_share.clear();
    g.run.project_held.clear();
    let begun = |p: &Project| g.run.project_rates.contains_key(&p.id) || progress(g, p).is_some_and(|m| !m.is_empty());
    let open: Vec<&'static Project> = by_id().iter().copied().filter(|p| begun(p) && unlocked(r, g, p)).collect();
    let mut asks: BTreeMap<String, Vec<Ask>> = BTreeMap::new();
    for &project in &open {
        for (res, &rate) in g.run.project_rates.get(&project.id).into_iter().flatten() {
            let owed = cost(r, g, project, res) - paid(g, project, res);
            if rate.min(owed) > Fx::ZERO {
                asks.entry(res.clone()).or_default().push(Ask { project, rate, owed });
            }
        }
    }
    let mut took: BTreeMap<String, BTreeMap<String, Fx>> = BTreeMap::new();
    for (res, asks) in asks {
        let (stock, spare) = (g.amount(&res).max(Fx::ZERO), reserves::spare(r, g, &res));
        let (takes, part) = share(&asks, spare);
        if let Some(part) = part {
            // Funding the whole stock couldn't cover counts as unmet demand (the day's rate), but not
            // what a reserve alone holds back (663).
            g.unmet(&res, (asked(&asks) - stock).max(Fx::ZERO));
            g.run.project_share.insert(res.clone(), part);
            // The reserve is why only where it kept back some of what the stock could have given.
            if spare < asked(&asks).min(stock) {
                g.run.project_held.insert(res.clone());
            }
        }
        for (a, take) in asks.iter().zip(takes) {
            if take < a.ask() {
                g.run.project_short.entry(a.project.id.clone()).or_default().insert(res.clone(), take);
            }
            if take > Fx::ZERO {
                pay_in(g, a.project, &res, take);
                took.entry(a.project.id.clone()).or_default().insert(res.clone(), take);
            }
        }
    }
    for p in finish_paid(r, g, &open) {
        if let Some(m) = took.remove(&p.id) {
            g.run.today.project_took.insert(p.id.clone(), m);
        }
    }
}

/// Each of `projects` whose progress meets every cost completes: which do is read before the
/// first one completes, so none changes another's. Gives those that did.
fn finish_paid(r: &Rules, g: &mut GameState, projects: &[&'static Project]) -> Vec<&'static Project> {
    let done: Vec<&'static Project> =
        projects.iter().copied().filter(|p| p.costs.keys().all(|res| funded(r, g, p, res))).collect();
    for p in &done {
        complete(r, g, p);
    }
    done
}

/// `take` of `res` paid into `p`: consumed under `projects` and added to its progress.
fn pay_in(g: &mut GameState, p: &Project, res: &str, take: Fx) {
    g.consume("projects", res, take);
    if progress(g, p).is_none_or(|m| m.is_empty()) {
        g.run.stats.projects_begun.insert(p.id.clone());
    }
    let book = book_mut(g, p.scope);
    *book.progress.entry(p.id.clone()).or_default().entry(res.to_string()).or_insert(Fx::ZERO) += take;
}

/// (299) At the day's clamp, with "Send excess production to projects" on: what the clamp
/// would cut of each resource (`over`: the stock past `keep`, `economy::kept` read before
/// any take) goes to open projects that still owe it, each asking for what it may still take
/// today: its most a day less what its set rate took (the actual rate; 516: or, completed by
/// today's drain, all that drain took), at most what it owes.
/// The funded ones (any rate set, on whatever resource) come first, and only what is past all
/// they ask for goes on to the rest (506, Matt); too little for either group is shared in it as
/// the drain shares a short stock ([`share`]). Never below `keep`, so never below the cap;
/// credits and science have no cap and get none. No reserve holds it back (663, Matt): it would be lost. A project paid in full completes here.
/// Nor does what a completed project sells (613: the Power Export Treaty's energy), sold before this.
/// Returns what was taken of each resource.
pub fn fund_excess(r: &Rules, g: &mut GameState, over: &BTreeMap<String, Fx>) -> BTreeMap<String, Fx> {
    g.run.project_excess.clear();
    let mut taken: BTreeMap<String, Fx> = BTreeMap::new();
    if g.career.excess_off || over.values().all(|v| *v <= Fx::ZERO) {
        return taken;
    }
    let excess = |res: &str| over.get(res).copied().unwrap_or(Fx::ZERO);
    // A project that costs none of today's excess is passed over before its unlock (a
    // condition, the dear part) is read (305).
    let open: Vec<&'static Project> = by_id()
        .iter()
        .copied()
        .filter(|p| p.costs.keys().any(|res| excess(res) > Fx::ZERO) && unlocked(r, g, p))
        .collect();
    let mut asks: BTreeMap<&'static str, Vec<Ask>> = BTreeMap::new();
    for &project in &open {
        for res in project.costs.keys().filter(|res| excess(res) > Fx::ZERO) {
            let owed = cost(r, g, project, res) - paid(g, project, res);
            let took = g.run.today.project_took.get(&project.id).and_then(|m| m.get(res)).copied();
            let used = actual_rate(g, project, res).max(took.unwrap_or(Fx::ZERO));
            let rate = max_rate(r, g, project, res) - used;
            if rate.min(owed) > Fx::ZERO {
                asks.entry(res).or_default().push(Ask { project, rate, owed });
            }
        }
    }
    for (res, asks) in asks {
        let (funded, rest): (Vec<Ask>, Vec<Ask>) =
            asks.into_iter().partition(|a| g.run.project_rates.contains_key(&a.project.id));
        // Less all they ask for, not all they took: a step `share` leaves over isn't passed on.
        let left = excess(res) - asked(&funded);
        for (group, stock) in [(funded, excess(res)), (rest, left)] {
            for (a, take) in group.iter().zip(share(&group, stock).0) {
                if take > Fx::ZERO {
                    pay_in(g, a.project, res, take);
                    g.run.project_excess.entry(a.project.id.clone()).or_default().insert(res.to_string(), take);
                    *taken.entry(res.to_string()).or_insert(Fx::ZERO) += take;
                }
            }
        }
    }
    let fed: Vec<&'static Project> = open.into_iter().filter(|p| g.run.project_excess.contains_key(&p.id)).collect();
    finish_paid(r, g, &fed);
    taken
}

/// One more completion: the count rises, progress starts over, a project done
/// for good drops its rates (a repeatable one keeps them, but 466 for those a `fund ... up to
/// N` line set, which end with the N-th; one at the most a day goes up with it, [`raise_kept`]),
/// and its starting research counts as bought at once.
fn complete(r: &Rules, g: &mut GameState, p: &Project) {
    let at_most = rates_at_most(r, g, p);
    let book = book_mut(g, p.scope);
    *book.completions.entry(p.id.clone()).or_insert(0) += 1;
    book.progress.remove(&p.id);
    if g.run.stats.projects_begun.remove(&p.id) {
        g.run.stats.projects_done.insert(p.id.clone());
    }
    if p.repeat.is_none() {
        end_rates(g, &p.id);
    } else {
        end_until(g, &p.id, completions(g, p));
        raise_kept(r, g, p, &at_most);
    }
    grant_starting_research(g);
    let joined = grant_ships(r, g, p);
    grant_land(g, p);
    grant_fixed(r, g, p);
    g.note("project", &p.id);
    if let Some(e) = std::sync::Arc::make_mut(&mut g.career.log).last_mut() {
        e.joined = joined;
    }
}
