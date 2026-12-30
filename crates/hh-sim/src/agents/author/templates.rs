//! The author's program templates (docs/author.md):
//! the main program's hand plan and standing cycle, the side programs, the
//! condition programs it saves by name (`ship`, `dream watch`, `build order`,
//! `fund`, `market`)
//! and the line builders they share. Free functions of the view: the
//! author's state and choices stay in `author.rs`.

use super::*;

/// The main program while looks come often (`gap <= hand_gap`): a plan for the
/// next gap, what is due now, then `fill` days of the filler to the next look.
/// `load_pads` and each bridge buy are capped at `loads` (the knob).
/// (430) The tab runs each line once per processor (`procs`) a day: a count of units
/// (propellant, loads, a bridge's input) is days, that over `procs` rounded up; `launch_pads`
/// takes a whole day of the tab, so it is written only when a pad is full.
#[allow(clippy::too_many_arguments)]
pub(super) fn hand_plan(
    v: &View,
    pads: &[&PadView],
    target: Option<&str>,
    filler: &str,
    fill: u32,
    wait_demand: bool,
    loads: u32,
    procs: u32,
) -> Vec<Entry> {
    let days = |n: i64| super::days(n, procs);
    let e = Entry::command;
    let mut lines = Vec::new();
    let mut later = None;
    let credits = amount(v, "credits");
    let keep = target.map_or(Fx::ZERO, |t| price(v, t, "credits"));
    if let Some(pad) = pads.first() {
        let full = pad.cargo >= pad.capacity;
        // A No-cargo pad reads as a good with no stock and no market.
        let good = pad.good.as_deref().unwrap_or_default();
        // Launch into good demand: HIGH or better, or MEDIUM once
        // the good piles at its cap (waiting would waste it).
        let tier = v.markets.iter().find(|m| m.good == good).map_or("", |m| m.tier);
        let piled = at_cap(v, good);
        let good_demand = match tier {
            "HIGH" | "VERY HIGH" => true,
            "MEDIUM" => piled || !wait_demand,
            _ => !wait_demand,
        };
        if full && pad.can_launch && good_demand {
            lines.push(e(roles::launch(), 1));
        }
        let short = (pad.fuel - amount(v, FUEL_RES)).ceil_int();
        let fuel_cost = command_cost(v, roles::buy(FUEL_RES), "credits");
        // Strategy: fuel once the pad is within 25 cargo of full.
        let near = pad.cargo + Fx::from_int(25) >= pad.capacity;
        if near && short > 0 && fuel_cost > Fx::ZERO {
            let n = short.min((credits / fuel_cost).floor_int());
            if n > 0 {
                lines.push(e(roles::buy(FUEL_RES), days(n)));
            }
        }
        // Loads worth running (a partial load still counts, and so does a
        // fraction of stock or room).
        let per = pad.load.floor_int().max(1);
        let stock = (amount(v, good).ceil_int() + per - 1) / per;
        let room = ((pad.capacity - pad.cargo).ceil_int() + per - 1) / per;
        // (430) Not while every pad is returning: each of the line's days would find no pad
        // to load and still take the whole tab. Then the loads follow the bridges, after the
        // filler for the soonest pad's return less the days the lines ahead take (when it is
        // back before the filler would end).
        let back = pads.iter().filter(|p| p.cargo < p.capacity).map(|p| p.cooldown).min();
        if !full && stock > 0 && room > 0 {
            let load = e(roles::load(), days(stock.min(room).min(i64::from(loads))));
            match back {
                Some(0) => lines.push(load),
                Some(c) if c < fill => later = Some((c, load)),
                _ => {}
            }
        }
    }
    if let Some(b) = target.and_then(|t| v.building(t)) {
        let mut spare = credits - keep;
        for (res, cmd) in roles::input_bridges() {
            let need = b.cost.get(res).copied().unwrap_or(Fx::ZERO) - amount(v, res);
            let each = command_cost(v, cmd, "credits");
            if need > Fx::ZERO && each > Fx::ZERO && command_unlocked(v, cmd) {
                let n = need.floor_int().saturating_add(1).min((spare / each).floor_int());
                if n > 0 {
                    lines.push(e(cmd, days(n)));
                    spare -= each.mul_int(n);
                }
            }
        }
    }
    if let Some((c, load)) = later {
        let ahead = lines.iter().map(Entry::count).fold(0u32, u32::saturating_add);
        let wait = c.saturating_sub(ahead);
        if wait > 0 {
            lines.push(e(filler, wait));
        }
        lines.push(load);
    }
    lines.push(e(filler, fill));
    lines
}

/// The main program for longer gaps: a standing cycle that ships and earns
/// unattended. It earns before it spends, so a cycle started broke still pays
/// its way. (430) Its unit counts are days on `procs` processors, as the hand plan's;
/// the filler's `loads` is days.
pub(super) fn standing_cycle(
    v: &View,
    pads: &[&PadView],
    target: Option<&str>,
    filler: &str,
    loads: u32,
    gap: u64,
    procs: u32,
) -> Vec<Entry> {
    let e = Entry::command;
    let days = |n: i64| super::days(n, procs);
    let mut lines = Vec::new();
    let shipping = pads.first().filter(|_| command_unlocked(v, roles::load()));
    if shipping.is_some() {
        lines.push(e(roles::load(), days(i64::from(loads))));
        lines.push(e(roles::launch(), 1));
    }
    lines.push(e(filler, loads));
    if let Some(pad) = shipping {
        lines.push(e(roles::buy(FUEL_RES), days(pad.fuel.floor_int())));
    }
    // Bridges for what the target lacks past what its makers make before the
    // next look (154: a look leaves no input for the next one), `loads` capping
    // the overbuy a cycle.
    // Not held to the credits past the price at the look, as the hand plan's
    // are: the cycle buys from what it earns during the gap (capped that way, Full
    // Load came a look later under `loads` 30-60 on seeds 0, 100-103; 154).
    if let Some(b) = target.and_then(|t| v.building(t)) {
        for (res, cmd) in roles::input_bridges() {
            let rate = if made(v, res) { rate(v, res).max(Fx::ZERO) } else { Fx::ZERO };
            let need = b.cost.get(res).copied().unwrap_or(Fx::ZERO) - amount(v, res) - rate.mul_int(gap as i64);
            if need > Fx::ZERO && command_unlocked(v, cmd) {
                lines.push(e(cmd, days(need.floor_int().saturating_add(1).min(i64::from(loads)))));
            }
        }
    }
    lines
}

/// Processors on the boredom tool `tool` (Dream, Theorize) while holding boredom down
/// (`sustain`): enough to outpace growth and a command's boredom a processor once boredom
/// passes a third of its cap; one more past two thirds.
pub(super) fn sustain_dreamers(v: &View, total: u32, tool: &str) -> u32 {
    let two = v.boredom.cap.is_some_and(|c| v.boredom.amount.mul_int(3) >= c.mul_int(2));
    // An allowance of 0.2 boredom a processor a tick (mirrors no one value:
    // set at twice Cloud Compute's 0.1 before rules 56, now below its 0.5
    // (content/commands.json); player strategy, kept through 164's re-search).
    let cmds = Fx::from_int(i64::from(total)).mul_ratio(1, 5);
    // Over the tool's relief a step as the view gives it (Theorize's small cut takes
    // many processors where Dream's takes few).
    let relief =
        v.commands.iter().find(|c| c.id == tool).map_or(Fx::ZERO, |c| -c.boredom).max(Fx::ONE.mul_ratio(1, 10));
    // Saturating (345, as 319's `days_left_capped`): escalation saturates at `Fx::MAX` deep
    // into a long run.
    let steps = v.boredom.rate.saturating_add(cmds).checked_div(relief).unwrap_or(Fx::MAX);
    u32::try_from(steps.floor_int()).unwrap_or(u32::MAX).saturating_add(1 + u32::from(two))
}

/// The author's own axis to fund: the first in [`AXES`] whose rank project
/// ([`roles::rank_project`]) isn't done.
pub(super) fn own_axis(v: &View) -> Option<&'static str> {
    AXES.iter()
        .copied()
        .find(|a| !roles::rank_project(a).is_some_and(|proj| v.projects.iter().any(|p| p.id == proj && p.completed)))
}

/// The market program: promote what ships (empty when no Promote is unlocked).
pub(super) fn market_program(v: &View, pads: &[&PadView], promote: bool) -> Vec<Entry> {
    let e = Entry::command;
    let mut lines = Vec::new();
    for pad in pads.iter().filter(|_| promote) {
        let Some(good) = &pad.good else { continue };
        let cmd = roles::promote(good);
        if command_unlocked(v, cmd) && !lines.iter().any(|l: &Entry| l.command_id() == Some(cmd)) {
            lines.push(e(cmd, 1));
        }
    }
    lines
}

/// The construction program for `b`: land when it is short of it and the
/// credits are there, then one more `b` once its credits and its scarcest
/// other input are in stock, then a filler line for the days neither holds.
pub(super) fn construction(v: &View, b: &hh_core::view::BuildingView, filler: &str) -> Vec<Entry> {
    let mut lines = Vec::new();
    let land = Fx::from_int(i64::from(b.land));
    if amount(v, "land") < land {
        let short = Clause::new(Reading::FreeLand, Cmp::Lt, land);
        lines.push(when(short, Some(stock_at_least(v, "credits", v.land_price))));
        lines.push(Entry::new(Op::BuyLand { up_to: None }).indent());
    }
    let credits = credits_price(b);
    // The other input furthest from its price (as a share of it).
    let other = b.cost.iter().filter(|(res, _)| res.as_str() != "credits").min_by_key(|(res, &need)| {
        if need > Fx::ZERO {
            (amount(v, res) / need).steps()
        } else {
            i64::MAX
        }
    });
    let rest = other.map(|(res, &need)| stock_at_least(v, res, need));
    lines.push(when(stock_at_least(v, "credits", credits), rest));
    lines.push(Entry::new(Op::Build { building: b.id.to_string(), up_to: Some(b.owned + 1) }).indent());
    lines.push(Entry::command(filler, 1));
    lines
}

/// Whether the target is short of an input a `buy_*` command brings, with
/// credits past its price for at least one (what a hand plan would buy).
pub(super) fn bridge_due(v: &View, target: Option<&str>) -> bool {
    let Some(b) = target.and_then(|t| v.building(t)) else { return false };
    let spare = amount(v, "credits") - credits_price(b);
    roles::input_bridges().iter().any(|&(res, cmd)| {
        let each = command_cost(v, cmd, "credits");
        b.cost.get(res).is_some_and(|&need| need > amount(v, res))
            && command_unlocked(v, cmd)
            && each > Fx::ZERO
            && spare >= each
    })
}

/// An input a purchase bought with `buy_*`, how much of it its price asked,
/// and the credits that buy one past its credits price.
pub(super) type Bridge = (String, Fx, Fx);

pub(super) fn clause(reading: Reading, cmp: Cmp, value: i64) -> Clause {
    Clause::new(reading, cmp, Fx::from_int(value))
}

/// The reading for a resource stock: its fill percent when capped, else its
/// amount (one reading per thing).
fn stock_reading(v: &View, resource: &str) -> Reading {
    if cap(v, resource).is_some() {
        Reading::Percent { resource: resource.to_string() }
    } else {
        Reading::Amount { resource: resource.to_string() }
    }
}

/// `need` in the stock reading's unit: a percent of the cap now when capped,
/// rounded as the reading rounds (`need / cap`, then × 100), so `need` held
/// reads exactly this. A cap that moves after the program is written moves
/// what the percent asks for.
fn stock_value(v: &View, resource: &str, need: Fx) -> Fx {
    match cap(v, resource).filter(|c| *c > Fx::ZERO) {
        Some(c) => need / c * Fx::from_int(100),
        None => need,
    }
}

/// `<resource> > <need less a hair>`: at least `need` (one `Fx` step under
/// it, as `>` is strict).
pub(super) fn stock_at_least(v: &View, resource: &str, need: Fx) -> Clause {
    Clause::new(stock_reading(v, resource), Cmp::Gt, stock_value(v, resource, need) - Fx::EPSILON)
}

/// `<resource> < <need>`.
pub(super) fn stock_below(v: &View, resource: &str, need: Fx) -> Clause {
    Clause::new(stock_reading(v, resource), Cmp::Lt, stock_value(v, resource, need))
}

/// An `act` line.
pub(super) fn act(verb: Verb, target: Option<&str>, amount: Option<Amount>) -> Entry {
    Entry::new(Op::act(verb, target, None, amount))
}

/// (393) A pad command's line on every pad: Launch Pads (`launch`) or Load Pads.
pub(super) fn pad_line(launch: bool) -> Entry {
    Entry::command(if launch { roles::launch() } else { roles::load() }, 1)
}

/// `if a [and b]`.
pub(super) fn when(first: Clause, and: Option<Clause>) -> Entry {
    let rest = and.map(|clause| Joined { join: Join::And, clause });
    Entry::new(Op::If { when: Condition { first, rest } })
}

/// The main program with conditions, written from the view: its numbers are
/// percents of the caps now and its pad lines read the pads now, so the text
/// changes (and is rewritten) when a cap or the pad count does, or a good goes between
/// one pad and several. Every `if`
/// costs its tab a day (rev 19), so it guards only what a bare line would waste:
/// with no pad it is the filler alone. Once a pad stands, fuel while
/// propellant is under a launch's worth and a pad holds cargo or is returning
/// (fewer than all idle; 403: a returning pad is not idle, so the fuel comes
/// during its return, ready for its next launch); `launch pads` bare (done when none is full: the day a guard
/// would take); `ship_loads` loads once He-3 holds that many
/// (at most its cap now): one `if` a batch, not one a load. With two pads or
/// more, `set pads he3 1` bare (done while one carries it) and an idle
/// pad pointed at a good (dearest first, He-3 aside) at its cap while two are
/// idle (it may take the He-3 pad, which the He-3 line then takes back). (569) A `set pads` line's
/// count is exact, so a good on more than one pad now, as the hand sets spare pads, has no line: it
/// would clear the others. While He-3 has none, the other goods' lines may take its last pad: the
/// next look, finding it on one pad or none, writes its line again. Then
/// the filler × `fill` (days). (430) Each line runs once per processor (`procs`) a day and
/// every `if` costs the tab a day: the batch is that many loads in `load pads` lines of
/// `procs` loads each, rounded up.
pub(super) fn ship_cycle(
    v: &View,
    dearest: &[String],
    filler: &str,
    ship_loads: i64,
    fill: u32,
    procs: u32,
) -> Vec<Entry> {
    let e = Entry::command;
    let pct = |res: &str, cmp, v| clause(Reading::Percent { resource: res.to_string() }, cmp, v);
    let idle = |cmp, n: i64| clause(Reading::IdlePads, cmp, n);
    let mut lines = Vec::new();
    let pads = v.pads.len() as i64;
    if let Some(pad) = v.pads.first() {
        let load = pad.load.floor_int().max(1);
        let batch = cap(v, "he3").map_or(Fx::from_int(load * ship_loads), |c| c.min(Fx::from_int(load * ship_loads)));
        let loads = (batch.floor_int() / load).max(1);
        lines.extend([
            when(stock_below(v, FUEL_RES, pad.fuel), Some(idle(Cmp::Lt, pads))),
            e(roles::buy(FUEL_RES), 1).indent(),
            pad_line(true),
            when(stock_at_least(v, "he3", Fx::from_int(load * loads)), None),
        ]);
        // With no pad to take cargo (full, or returning from a launch) the line is done, a
        // day and no energy.
        lines.extend((0..super::days(loads, procs)).map(|_| pad_line(false).indent()));
    }
    if pads > 1 {
        // 569: a line would take the pads past its one off the good.
        let several = |good: &str| v.pads.iter().filter(|p| p.good.as_deref() == Some(good)).count() > 1;
        // He-3 on one pad or none: one switches back, an idle one first (done when one carries it).
        if !several("he3") {
            lines.push(act(Verb::SetPads, Some("he3"), Some(Amount::N(1))));
        }
        for good in dearest.iter().map(String::as_str).filter(|&g| g != "he3" && !several(g)) {
            lines.push(when(pct(good, Cmp::Gt, 99), Some(idle(Cmp::Gt, 1))));
            lines.push(act(Verb::SetPads, Some(good), Some(Amount::N(1))).indent());
        }
    }
    lines.push(e(filler, fill));
    lines
}

/// The Dream watch: dream at `dream_at`% of boredom's cap or more, else the
/// filler × `fill`.
pub(super) fn dream_watch(dream_at: i64, filler: &str, fill: u32) -> Vec<Entry> {
    let at = Clause::new(
        Reading::Percent { resource: "boredom".to_string() },
        Cmp::Gt,
        Fx::from_int(dream_at) - Fx::EPSILON,
    );
    vec![when(at, None), Entry::command(roles::dream(), 1).indent(), Entry::command(filler, fill)]
}

/// The most lines the author writes in one build order program: its own number, whatever a
/// program may hold (492).
const ORDER_LINES: usize = 128;

/// The build order program from a run's purchases (`order`, in the order
/// seen): land while free land is under the most a listed building needs,
/// then each building in the order first bought as `build X up to N` (every
/// purchase of it merged), bare: short of credits it fails in one day, the
/// day a credits guard would take (rev 19), so a guard would only add one.
/// (One processor: on more, each line would repeat.)
/// With no count reading, the steps are not gated on the one before: each
/// tries every loop it can pay for (done once N are owned), so the cheaper
/// steps fill first. A step whose price had an input
/// nothing made then (bought with `buy_*` in that run) is led by `if` the
/// input is under what that price asked `and` the credits cover that price
/// and the buy: buy one (as the hand plan buys inputs only from credits past
/// the target's price). At most [`ORDER_LINES`] lines: the author buys the
/// rest at its looks.
/// Returns the lines and how many of `order`'s purchases they cover.
pub(super) fn build_order_program(v: &View, order: &[(String, u32, Vec<Bridge>)], filler: &str) -> (Vec<Entry>, usize) {
    let mut lines = Vec::new();
    let land = order.iter().filter_map(|(id, _, _)| v.building(id).map(|b| b.land)).max().unwrap_or(0);
    if land > 0 {
        // A short `buy land` fails, a step: no credits clause, as the land
        // price moves with every purchase.
        lines.push(when(clause(Reading::FreeLand, Cmp::Lt, i64::from(land)), None));
        lines.push(Entry::new(Op::BuyLand { up_to: None }).indent());
    }
    // Every purchase of a building merges into one `up to` line, at its first
    // place (each input at the most any of its purchases asked), and counts
    // the purchases merged: with no count reading the steps can't wait on
    // each other, so one line a building keeps the loop short.
    let mut steps: Vec<(&str, u32, Vec<Bridge>, usize)> = Vec::new();
    for (id, c, bridged) in order {
        match steps.iter_mut().find(|s| s.0 == id) {
            Some(last) => {
                last.1 = last.1.max(*c);
                last.3 += 1;
                for (r, n, rich) in bridged {
                    match last.2.iter_mut().find(|x| x.0 == *r) {
                        Some(x) => {
                            x.1 = x.1.max(*n);
                            x.2 = x.2.max(*rich);
                        }
                        None => last.2.push((r.clone(), *n, *rich)),
                    }
                }
            }
            _ => steps.push((id, *c, bridged.clone(), 1)),
        }
    }
    let mut covered = 0;
    for (id, c, bridged, merged) in steps {
        let lines_needed = 2 * bridged.len() + 1;
        // Room for the step and the filler line.
        if lines.len() + lines_needed + 1 > ORDER_LINES {
            break;
        }
        // Its inputs first: one bought a loop while the stock is under what
        // the price asked and the credits cover the price and the buy.
        // A price over the cap asks a percent over 100, which a fill reading
        // never reaches: that clause always holds, so it is left out.
        for (r, need, rich) in bridged {
            let low = stock_below(v, &r, need);
            let credits = stock_at_least(v, "credits", rich);
            let always = matches!(low.reading, Reading::Percent { .. }) && low.value > Fx::from_int(100);
            lines.push(if always { when(credits, None) } else { when(low, Some(credits)) });
            lines.push(Entry::command(roles::buy(&r), 1).indent());
        }
        // Bare (rev 19): short, it fails in one step, as a false credits
        // guard would take one; affordable or finished, it saves the guard's.
        lines.push(Entry::new(Op::Build { building: id.to_string(), up_to: Some(c) }));
        covered += merged;
    }
    lines.push(Entry::command(filler, 1));
    (lines, covered)
}
