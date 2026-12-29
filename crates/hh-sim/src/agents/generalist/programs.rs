//! The program lines the generalist writes and the processors on each tab
//! (docs/generalist-programs.md).

use std::collections::BTreeSet;

use super::*;

/// Days of the science command a line runs at most (498; strategy).
const THEORIZE_DAYS: u32 = 6;
/// Days a buy line runs at most before the program comes round to the pads again, and the
/// science line's (484; strategy). A line of 155 days once kept a pad empty for half a year.
const LINE_DAYS: u32 = 8;
/// Days a pass of the grid's tab lasts.
const GRID_PASS: i64 = 10;
const SCIENCE_DAYS: u32 = 3;
/// The science line's days while the run saves for research (498; strategy).
const SAVED_DAYS: u32 = 15;

impl Generalist {
    /// Whether the main program buys science for the next research, of science `cost`:
    /// never while a rank is funded (Fund's credits come first); else when it is the
    /// objective's, when it is cheap ([`research_first`]), or when what is short costs at most
    /// a quarter of the credits on hand.
    pub(super) fn buys_science_for(&self, v: &View, aim: &Aim, cost: Fx) -> bool {
        if *aim == Aim::Rank && command_unlocked(v, roles::fund(self.axis)) && !self.wants_research(v) {
            return false;
        }
        // (484: before the first launch only what costs next to nothing, a blueprint's.)
        if self.opening(v) && cost > Fx::from_int(self.opening_science) {
            return false;
        }
        let focus = self.focus(v);
        self.next_research(v).is_some_and(|(id, _)| Some(id) == focus)
            || self.research_first(v).is_some()
            || (cost - amount(v, "science")).mul_int(4) * science_price(v) <= amount(v, "credits")
    }

    /// A Fund line of `count` days; with `rank_line` (433), for a rank the run itself plays to
    /// ([`Self::rank_goal`]: Act 2's `act2_rank`, or `alert`'s rank), `fund <axis> up to rank K`: Fund stops at
    /// the rank between looks, where the plain line funded on until the next look.
    pub(super) fn fund_line(&self, fund: &str, count: u32) -> Entry {
        Entry::new(Op::Command {
            command: fund.to_string(),
            target: None,
            count,
            up_to_rank: self.rank_goal,
            above: None,
        })
    }

    /// Of a pass's `full` days of the credit command on `seats` processors, those the energy
    /// left by the buildings, the loads and the launches feeds (484); all of them while the
    /// store is over three quarters full.
    pub(super) fn fed_days(&self, v: &View, full: u32, seats: i64) -> u32 {
        let each = step_energy(v).mul_int(seats);
        let stored = amount(v, "energy").mul_int(4) >= cap(v, "energy").unwrap_or(Fx::ZERO).mul_int(3);
        if each <= Fx::ZERO || stored {
            return full;
        }
        let spare = self.spare_after_sales(v).max(Fx::ZERO);
        let fed = (spare.mul_int(i64::from(full)) / each).floor_int().clamp(0, i64::from(full));
        u32::try_from(fed).unwrap_or(full)
    }

    /// Writes the main program and, for a rank, the Fund program; seats processors.
    pub(super) fn programs(&self, p: &mut Player, aim: &Aim, target: Option<&str>) {
        let v = p.view();
        let hold = (self.energy_hold && Self::act2(v) && energy_short(v, target))
            || crate::agents::launch_waits_on_energy(v)
            || self.launch_due(v);
        let held = held_credits(v, target) + self.fuel_due(v);
        // Seats first (430): a line runs once per processor on its tab each day and its count
        // is days, so the main program's counts are sized to the processors it will have.
        let fund = roles::fund(self.axis);
        // Fund takes its share of the processors; with one processor only the excess past
        // the target's own credits (so the one processor still earns toward a second).
        // (Saving for a processor pauses it: the rank's engine first.)
        let saving = target.is_some_and(grants) && amount(v, "credits") <= held;
        // (Nor while the table's project is open: it comes first, but for `alert`'s rank.)
        // (Nor under `energy_hold`: Fund eats 2 energy a step.)
        let funding = (*aim == Aim::Rank || self.alerting.is_some())
            && command_unlocked(v, fund)
            && !saving
            && !hold
            && (!self.growing || self.alerting.is_some())
            && !self.broke(v)
            && (self.first_project(v).is_none() || self.alerting.is_some())
            && (v.processors >= 2 || amount(v, "credits") > held);
        let total = v.processors;
        let on_fund = if funding && total >= 2 {
            (i64::from(total) * self.fund_share / 100).clamp(1, i64::from(total) - 1) as u32
        } else {
            0
        };
        // The axis's tool command (245), on seats past one for main and Fund's.
        let on_tool = self.tool_seats(v, aim, total.saturating_sub(on_fund + 1));
        // `grow` (484): one seat promotes the goods shipped, turn by turn, all day.
        let promoted: Vec<Entry> = if self.styled == COMMANDS {
            credit_command(v).map(|c| Entry::command(c, 1)).into_iter().collect()
        } else if self.grows(v) && self.promote && !hold && total > on_fund + on_tool + 1 {
            Self::shipped(v)
                .into_iter()
                .map(roles::promote)
                .filter(|c| !c.is_empty() && command_unlocked(v, c))
                .map(|c| Entry::command(c, 1))
                .collect()
        } else {
            Vec::new()
        };
        let mut promoted = promoted;
        // (The Loads read's tab works the pads whether or not anything is promoted.)
        let docks = self.styled == LOADS && !hold && total > on_fund + on_tool + 1;
        if docks || (self.quay > 0 && self.styled != COMMANDS && !promoted.is_empty()) {
            // (519: the pads' work between the main tab's passes, which last weeks.)
            let kept = self.kept_goods(v, target);
            promoted.push(Entry::command(roles::launch(), 1));
            if kept.is_empty() {
                promoted.push(Entry::command(roles::load(), 1));
            } else {
                // (The goods not kept off the pads, each by name.)
                let goods: BTreeSet<&str> =
                    v.pads.iter().filter(|x| x.active).filter_map(|x| x.good.as_deref()).collect();
                promoted.extend(
                    goods.into_iter().filter(|g| !kept.contains(g)).map(|g| Entry::targeted(roles::load(), g, 1)),
                );
            }
        }
        let quay = match self.styled {
            COMMANDS => total * 2 / 3,
            LOADS => self.quay.max(total / 2),
            _ => self.quay.max(1),
        };
        let on_market = u32::from(!promoted.is_empty()) * quay.min(total.saturating_sub(on_fund + on_tool + 1));
        let (on_grid, grid) = self.grid_tab(v, total.saturating_sub(on_fund + on_tool + on_market + 1));
        // Main's processors (at least one: a line's days are counted as if it had one).
        let per_day = i64::from(total.saturating_sub(on_fund + on_tool + on_market + on_grid).max(1));
        let days = |units: i64| days_of(units, per_day);
        let mut lines = self.pad_lines(v, target, hold, held, per_day);
        lines.extend(self.buy_lines(v, aim, target, hold, held, per_day));
        // The credit command's days (430): `EARN_COUNT` runs' worth on main's processors, so a
        // pass lasts about as many days whatever the processors.
        let full = days(i64::from(EARN_COUNT));
        // (498: the science command in the credit command's place while research worth buying lacks
        // science: a step of it saves what the science would cost.)
        let makes =
            science_command(v).filter(|_| self.by_return(v) && !self.broke(v) && self.science_wanted(v) > Fx::ZERO);
        // (498: with the energy out and the project's credits paid, a step that eats energy waits.)
        let out = self.starved(v, aim).is_some();
        let pick = if hold || out { earner_at(v, true) } else { makes.or_else(|| earner(v)) };
        // `grow` (484): the steps the buildings' energy can't feed rest, so the makers run.
        let earn = if self.grows(v) && !hold { self.fed_days(v, full, per_day) } else { full };
        if let Some(e) = pick.filter(|_| earn > 0) {
            lines.push(Entry::command(e, earn));
        }
        if let Some(e) = earner_at(v, true).filter(|_| earn < full) {
            lines.push(Entry::command(e, full - earn));
        }
        // The table's Introspect share against the earner's days (rounded down, at least one).
        let introspect = cases::introspect().map(|(c, s)| (c, if self.introspect > 0 { self.introspect } else { s }));
        // (Not under `energy_hold`: 2 energy a step.)
        if let Some((cmd, share)) =
            introspect.filter(|(c, _)| !hold && self.styled == 0 && !self.broke(v) && command_unlocked(v, c))
        {
            let n = (i64::from(earn) * share / (100 - share).max(1)).max(1) as u32;
            lines.push(Entry::command(cmd, n));
        }
        // One processor: Fund shares the main program, at `fund_share` of its earning steps.
        if funding && total < 2 {
            let n = (i64::from(EARN_COUNT) * self.fund_share / (100 - self.fund_share).max(1)).max(1) as u32;
            lines.push(self.fund_line(fund, n));
        }
        self.write_lines(p, MAIN, lines);
        self.write_lines(p, GRID, grid);
        let v = p.view();
        let fund_lines = if on_fund > 0 { vec![self.fund_line(fund, 1)] } else { Vec::new() };
        if v.programs.get(FUND as usize).is_some_and(|x| x.entries != fund_lines) {
            p.put_program(FUND, fund_lines, None);
        }
        let v = p.view();
        let tool_lines = match self.boredom_tool(v) {
            Some(t) if on_tool > 0 => vec![Entry::command(t, 1)],
            _ => Vec::new(),
        };
        if v.programs.get(TOOL as usize).is_some_and(|x| x.entries != tool_lines) {
            p.put_program(TOOL, tool_lines, None);
        }
        if p.view().programs.get(MARKET as usize).is_some_and(|x| x.entries != promoted) {
            p.put_program(MARKET, promoted, None);
        }
        self.seat(p, total, on_fund, on_tool, on_market, on_grid);
    }

    /// The grid's tab (519) and its processors, at most `spare`: the power [`Self::energy_plan`] buys, over
    /// [`GRID_PASS`] days; what is left of them earns.
    fn grid_tab(&self, v: &View, spare: u32) -> (u32, Vec<Entry>) {
        let per_step = self.grid(v).map(|g| g.made).filter(|_| self.bought > Fx::ZERO && spare > 0);
        let (Some(made), Some(cmd)) = (per_step, roles::power()) else { return (0, Vec::new()) };
        let buys = (self.bought.mul_int(GRID_PASS) / made).ceil_int().max(1);
        let seats = ((buys + GRID_PASS - 1) / GRID_PASS).clamp(1, i64::from(spare));
        let mut lines = vec![Entry::command(cmd, days_of(buys, seats))];
        let rest = GRID_PASS - (buys + seats - 1) / seats;
        if let Some(e) = earner_at(v, true).filter(|_| rest > 0) {
            lines.push(Entry::command(e, rest as u32));
        }
        (seats as u32, lines)
    }

    /// The main tab's first lines: energy bought, loads with a launch on each side.
    fn pad_lines(&self, v: &View, target: Option<&str>, hold: bool, held: Fx, per_day: i64) -> Vec<Entry> {
        let mut lines: Vec<Entry> = Vec::new();
        let days = |units: i64| days_of(units, per_day);
        // Use what it makes: as many loads as the goods on hand fill the pads' room, then a
        // launch. (403: a returning pad's room counts too: the program stands until the next
        // look, up to `max_gap` days, and a Load with no pad to take cargo is done for a step.)
        // (513: one Load places its cargo once, whatever pads there are: each good's room on all
        // its pads together, or what is on hand of it, over a Load.)
        let mut rooms: BTreeMap<&str, Fx> = BTreeMap::new();
        for (x, g) in v.pads.iter().filter(|x| x.active).filter_map(|x| x.good.as_deref().map(|g| (x, g))) {
            *rooms.entry(g).or_default() += (x.capacity - x.cargo).max(Fx::ZERO);
        }
        let per_load = v.pads.iter().map(|x| x.load).max().filter(|l| *l > Fx::ZERO).unwrap_or(Fx::ONE);
        let loads_of = |g: &str, room: Fx| (room.min(amount(v, g)) / per_load).ceil_int();
        let loads: i64 = rooms.iter().map(|(g, room)| loads_of(g, *room)).sum();
        // `energy_hold` (335): in Act 2, while the target costs more energy than is on hand,
        // the main program's and Fund's energy-eating lines pause but the fuel's and the
        // target's own buys (loads here; buys, Introspect, the credit command and Fund below;
        // the boredom tool's seat runs on), so the energy gathers for it. Loads (2 energy each, up to `MAX_LOADS` a
        // cycle) held it at 0 too. (405) Any act, while a pad's launch waits on the energy it
        // draws (`launch_waits_on_energy`): the same pause, so the launch's energy gathers.
        // (406) A launch before the loads too: a pad filled last cycle launches on the energy
        // the day starts with, before the loads (2 energy each) spend it under the 50 a launch
        // draws (405); the launch after them sends a pad this cycle's loads filled. With no pad
        // ready a launch line is done for a step.
        let launch = v.pads.iter().any(|x| x.active) && command_unlocked(v, roles::launch());
        let load = loads > 0 && !hold && command_unlocked(v, roles::load());
        // (484: energy bought first, what the store has room for, while credits pass what is held.)
        // (One more where most of it fits: 513. Since 525 it pays only for the part that does.)
        if let Some(cmd) = roles::power().filter(|c| self.grows(v) && command_unlocked(v, c)) {
            let made = v.commands.iter().find(|c| c.id == cmd).and_then(|c| c.produces.get("energy").copied());
            let room = (cap(v, "energy").unwrap_or(Fx::ZERO) - amount(v, "energy")).max(Fx::ZERO);
            let n = made.filter(|m| *m > Fx::ZERO).map_or(0, |m| ((room + m / Fx::from_int(2)) / m).floor_int());
            if n > 0 && amount(v, "credits") > held {
                lines.push(Entry::command(cmd, days(n)));
            }
        }
        if launch && load && self.launch_first {
            lines.push(Entry::command(roles::launch(), 1));
        }
        // (484: a good the next building waits on isn't loaded while it is soon made.)
        let kept = if self.grows(v) { self.kept_goods(v, target) } else { Vec::new() };
        if load && kept.is_empty() {
            lines.push(Entry::command(roles::load(), days(loads.min(MAX_LOADS))));
        } else if load {
            for (g, room) in rooms.iter().filter(|(g, _)| !kept.contains(g)) {
                let n = loads_of(g, *room);
                if n > 0 {
                    lines.push(Entry::targeted(roles::load(), g, days(n.min(MAX_LOADS))));
                }
            }
        }
        if launch {
            lines.push(Entry::command(roles::launch(), 1));
        }
        // Promote each good shipped every cycle (310), once for each pad carrying it: every
        // launch lowers its good's demand level, so more pads need more Promotes. Act 1 too,
        // once Trade Promotion is had (its research and the engines wait for Act 2). (Not under
        // `energy_hold`: 2 energy a step.)
        if self.promote && !hold && !self.grows(v) {
            for good in Self::shipped(v) {
                let cmd = roles::promote(good);
                let pads = v.pads.iter().filter(|x| x.active && x.good.as_deref() == Some(good)).count();
                if !cmd.is_empty() && command_unlocked(v, cmd) {
                    lines.push(Entry::command(cmd, u32::try_from(pads.max(1)).unwrap_or(1)));
                }
            }
        }
        lines
    }

    /// The main tab's buys: what the target, the makers, the pads, the ships and the research are short of.
    fn buy_lines(&self, v: &View, aim: &Aim, target: Option<&str>, hold: bool, held: Fx, per_day: i64) -> Vec<Entry> {
        let mut lines: Vec<Entry> = Vec::new();
        let days = |units: i64| days_of(units, per_day);
        // What is short, by how much: each bought in one line of that many steps.
        let mut short: BTreeMap<&'static str, Fx> = BTreeMap::new();
        let mut want = |res: &str, need: Fx| {
            let gap = need - amount(v, res);
            if gap > Fx::ZERO {
                let e = short.entry(intern(res)).or_default();
                *e = (*e).max(gap);
            }
        };
        // The target's materials.
        if let Some(b) = target.and_then(|t| v.building(t)) {
            for (res, need) in &b.cost {
                if res != "credits" {
                    want(res, *need);
                }
            }
        }
        // Inputs owned buildings eat that nothing makes and no building it could buy
        // would (ten days' worth), and the table's stocks.
        for b in v.buildings.iter().filter(|b| b.owned > 0) {
            for (res, x) in b.upkeep {
                if res != "energy" && !owns_maker(v, res) && chain_maker(v, res).is_none() {
                    want(res, x.mul_int(i64::from(b.owned) * 10));
                }
            }
        }
        // An input made short of its use and cheaper bought than made (272): the shortfall
        // over the next days.
        // (Not the Mass Driver's cargo: bought dear to sell cheap.)
        let carried = v.mass_driver.as_ref().and_then(|d| d.good.as_deref().map(|g| (g, d.per_day)));
        for (res, (supply, used)) in flows(v) {
            let used = match carried {
                Some((g, n)) if g == res => used - n,
                _ => used,
            };
            if res != "energy" && used > supply && buy_instead(v, res) {
                want(res, (used - supply).mul_int(BUY_COVER_DAYS));
            }
        }
        for (res, n) in cases::stocks().filter(|_| !self.grows(v)) {
            let asked = v.buildings.iter().any(|b| b.unlocked && b.cost.contains_key(res));
            if asked && !owns_maker(v, res) {
                want(res, Fx::from_int(n));
            }
        }
        // The pads' fuel, when a pad half full or more waits on it (`shipper`, 335: in Act 2
        // whenever an active pad holds cargo, as the hands-free set's shipper keeps a launch's
        // propellant on hand once a pad is built).
        let fuel = FUEL;
        let half = |x: &&hh_core::view::PadView| {
            x.cargo.mul_int(2) >= x.capacity
                || (self.shipper && Self::act2(v) && x.cargo > Fx::ZERO && !self.opening(v))
        };
        // (`fuel_line`, 340: in Act 2 the first active pad's, cargo or none, as the hands-free
        // set's shipper keeps a launch's propellant once a pad is built.)
        let waiting =
            v.pads.iter().find(|x| x.active && (half(x) || (self.fuel_line && Self::act2(v) && !self.opening(v))));
        if let Some(x) = waiting {
            // (484: a launch's for every active pad, and the Fuel Cells'.)
            want(fuel, if self.grows(v) { self.fuel_stock(v) } else { x.fuel });
        }
        // (484) While credits pile up, what the funded projects take of what can be bought,
        // for the days to the next look.
        // (498: and those of a ship whose credits are all paid, while any are spare: it waits on nothing
        // else. Bought only while its credits were still being paid, a Cutter's propellant came at one a
        // day for years with 100,000 credits on hand.)
        let (rich, spare) = (self.rich(v), self.idle_credits(v, target) > Fx::ZERO);
        let paid = |x: &hh_core::view::ProjectView| {
            let picked = self.judged.iter().any(|j| j.id == x.id);
            self.ship_goods && (self.fleet.contains(&x.id) || picked) && spare && owed(x, "credits") <= Fx::ZERO
        };
        let paying = |x: &hh_core::view::ProjectView| x.rates.get("credits").is_some_and(|r| *r > Fx::ZERO);
        if rich || self.ship_goods {
            for x in &v.projects {
                let all = (rich && paying(x)) || paid(x);
                let due = |r: &str| r != "credits" && (all || (spare && self.lags(x, r)));
                for (res, need) in x.costs.iter().filter(|(r, _)| due(r)) {
                    let owed = (*need - x.progress.get(res).copied().unwrap_or(Fx::ZERO)).max(Fx::ZERO);
                    let most = x.max_rates.get(res).copied().unwrap_or(Fx::ZERO).mul_int(self.gap.max(1) as i64);
                    if owed > Fx::ZERO && !roles::buy(res).is_empty() {
                        want(res, amount(v, res) + owed.min(most));
                    }
                }
            }
        }
        // Science for the cheapest research waiting on it.
        // (Cheap research always; dearer only when what is short costs at most a quarter of
        // the credits on hand.)
        // (None bought for research while a rank is being funded: Fund's credits come first.
        // The idle-credits send below is not research's and still runs.)
        if let Some(c) = self.next_research(v).map(|x| x.1).filter(|c| self.buys_science_for(v, aim, *c)) {
            want("science", c);
        }
        // Bought while credits cover the shortfall, within the store's cap.
        // (From what is past the target's own credits.)
        // Idle credits to Earth (272): with the whole funnel to Earth Tech, science bought
        // from credits past twice the target's and a reserve goes to the ticked tracks
        // (Fringe's rows cut the swarm's intel), half the idle a look, at most `MAX_SEND`.
        // (The line's steps crowd the earner's while it runs; capping it at 20 read worse,
        // 272: Earth Tech's rows pay more than the credits lost.)
        // (`idle_ships`, 330: not while a Ships-group class is open. The credits stay on hand,
        // feeding the ship's capped credits a day between looks and the next run's growth. Sending
        // only past a funded ship's cap, the diff review's reading, never held any: a funded
        // ship sits at its cap whenever a look's excess tops a gap's cap a day, and 330's
        // fresh read then played as main to the byte.)
        // (`ship_day`, 340: late in a run the sends resume past the reserve, which holds the
        // ship's cap for the gap and more.)
        let held_back = self.idle_ships && ships_open(v) && !self.late;
        let sending = self.et && !held_back && v.earth_tech.as_ref().is_some_and(|e| e.funnel == 100);
        let idle = amount(v, "credits") - held.mul_int(2) - Fx::from_int(self.idle_reserve);
        if sending && idle > Fx::ZERO {
            let n = (idle / Fx::from_int(2)).floor_int() / science_price(v).floor_int().max(1);
            if n > 0 {
                want("science", amount(v, "science") + Fx::from_int(n.min(MAX_SEND)));
            }
        }
        let mut credits = amount(v, "credits");
        // A waiting pad's fuel first (249: it pays a launch, many times its price; behind a
        // Storage Depot's regolith, which the refineries ate as fast as it was bought, run 6
        // of seed 0 never launched again and went stale with no research), then the target's
        // own materials, science last.
        let first = |r: &str| target.and_then(|t| v.building(t)).is_some_and(|b| b.cost.contains_key(r));
        let mut short: Vec<(&str, Fx)> = short.into_iter().collect();
        short.sort_by_key(|(r, _)| (!(waiting.is_some() && *r == fuel), !first(r), *r == "science"));
        // (`energy_hold`: a buy step eats 1 energy; only the pads' fuel and the target's own
        // materials are bought.)
        if hold {
            short.retain(|(r, _)| *r == fuel || first(r));
        }
        for (res, gap) in short {
            let cmd = roles::buy(res);
            if cmd.is_empty() || !command_unlocked(v, cmd) {
                continue;
            }
            let room = cap(v, res).map_or(gap, |c| gap.min(c - amount(v, res)));
            // Science is bought only from what is past the target's own credits.
            let budget = if res == "science" { credits - held } else { credits };
            // (`fuel_line`, 340: the pads' fuel line whatever the look's credits: the line
            // buys as credits come in, ahead of the day's project drain.)
            let budget = if self.fuel_line && Self::act2(v) && res == fuel { room * unit_price(res) } else { budget };
            let unit = if res == "science" { science_price(v) } else { unit_price(res) };
            // (498: made by the science command while it is open; bought too only once credits pile up.)
            if res == "science" && self.by_return(v) {
                if let Some(make) = science_command(v) {
                    let runs = (room / science_made(v, make)).ceil_int();
                    lines.push(Entry::command(make, days(runs).min(THEORIZE_DAYS)));
                    if !self.rich(v) {
                        continue;
                    }
                }
            }
            let n = room.ceil_int().min(budget.floor_int() / unit.floor_int().max(1));
            // (430) Science in whole days only, rounded down: a day's runs are one per
            // processor, and a day rounded up would buy the rest from the target's credits.
            // (537: but one day at least when the credits cover it: 2 science short on 4 processors
            // rounded down to nothing, and whole timelines went by without the first blueprints.)
            let least = if n > 0 && budget >= unit.mul_int(per_day) { per_day } else { 0 };
            let n = if res == "science" { (n / per_day * per_day).max(least) } else { n };
            if n > 0 {
                credits -= unit.mul_int(n);
                let most = match res {
                    _ if !self.grows(v) => u32::MAX,
                    "science" if self.research_credits(v) > Fx::ZERO => SAVED_DAYS,
                    "science" => SCIENCE_DAYS,
                    _ => LINE_DAYS,
                };
                lines.push(Entry::command(cmd, days(n).min(most)));
            }
        }
        lines
    }

    /// Puts `lines` on the `slot` tab.
    fn write_lines(&self, p: &mut Player, slot: u32, lines: Vec<Entry>) {
        let v = p.view();
        // (430) Edited in place while looks come sooner than a pass ends (the last gap between
        // looks shorter than the new lines' counts, a line's count being its days): the pointer
        // stays on its line (and its days done), so the lines below it still run and every
        // look's counts take. Otherwise rewritten, the pointer back at the top, when its
        // commands change, or for new counts once the pointer is on its last line (a rewrite
        // at every look would run only the first lines).
        let pass: u64 = lines.iter().map(|l| u64::from(l.count())).sum();
        if let Some(x) = v.programs.get(slot as usize).filter(|x| x.entries != lines) {
            if self.gap < pass && !x.entries.is_empty() {
                // Each new line from the first unused old line running the same command.
                let mut used = vec![false; x.entries.len()];
                let from: Vec<Option<u32>> = lines
                    .iter()
                    .map(|l| {
                        let k = (0..x.entries.len()).find(|&k| {
                            !used[k] && l.command_id().is_some() && x.entries[k].command_id() == l.command_id()
                        })?;
                        used[k] = true;
                        u32::try_from(k).ok()
                    })
                    .collect();
                if p.apply(&Action::EditProgram { program: slot, entries: lines.clone(), from }).is_err() {
                    p.put_program(slot, lines, None);
                }
            } else {
                let cmds = |e: &[Entry]| e.iter().map(|x| x.command_id().map(str::to_string)).collect::<Vec<_>>();
                if cmds(&x.entries) != cmds(&lines) || x.entry as usize + 1 >= x.entries.len() {
                    p.put_program(slot, lines, None);
                }
            }
        }
    }

    /// Seats the processors: `total` in all, those of Fund's, the tool's and the market's tabs, the
    /// rest on main.
    fn seat(&self, p: &mut Player, total: u32, on_fund: u32, on_tool: u32, on_market: u32, on_grid: u32) {
        // Seats: Fund's and the tool's first down, then main takes the rest, then theirs up.
        // (Seats are read from the state, as the view shows them: under `one_view` the view
        // kept is from before the seats set here.)
        let now = |p: &Player, prog: u32| p.state().run.programs.get(prog as usize).map(|x| x.processors);
        let seats = |p: &mut Player, prog: u32, n: u32| {
            if now(p, prog).is_some_and(|x| x != n) {
                let _ = p.apply(&Action::SetProcessors { program: prog, processors: n });
            }
        };
        let (fund_now, tool_now) = (now(p, FUND).unwrap_or(0), now(p, TOOL).unwrap_or(0));
        if fund_now > on_fund {
            seats(p, FUND, on_fund);
        }
        if tool_now > on_tool {
            seats(p, TOOL, on_tool);
        }
        if now(p, MARKET).unwrap_or(0) > on_market {
            seats(p, MARKET, on_market);
        }
        if now(p, GRID).unwrap_or(0) > on_grid {
            seats(p, GRID, on_grid);
        }
        seats(p, MAIN, total - on_fund - on_tool - on_market - on_grid);
        seats(p, GRID, on_grid);
        seats(p, MARKET, on_market);
        seats(p, FUND, on_fund);
        seats(p, TOOL, on_tool);
        // Any other program's seats come back to main.
        let others: Vec<u32> = p
            .state()
            .run
            .programs
            .iter()
            .enumerate()
            .filter(|(i, x)| ![MAIN, FUND, TOOL, MARKET, GRID].contains(&(*i as u32)) && x.processors > 0)
            .map(|(i, _)| i as u32)
            .collect();
        for i in others {
            seats(p, i, 0);
        }
        if let Some(main) = now(p, MAIN) {
            let free = hh_core::modules::programs::free(p.state());
            if free > 0 {
                seats(p, MAIN, main + free);
            }
        }
    }
}

/// A count in units (loads, a buy's units) as days on `per_day` processors, rounded up
/// (so a buy line can run up to one day's runs past its units; science is cut to whole
/// days first, below).
fn days_of(units: i64, per_day: i64) -> u32 {
    u32::try_from((units + per_day - 1) / per_day).unwrap_or(u32::MAX).max(1)
}
