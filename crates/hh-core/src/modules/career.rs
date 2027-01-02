//! **career**: runs and retirement. What persists, what resets, how a run
//! starts, and the career bonuses earned from personal bests
//! (docs/rules/career.md).

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::content;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, Run, VarLife};

use super::economy::CREDITS;

pub mod starts;
use starts::{Ledger, Origin};

pub const RETIREMENT_PANEL: &str = "retirement";

pub static DEF: ModuleDef = ModuleDef {
    id: "career",
    variants: &[VariantDef {
        name: "arc1",
        params: &[
            param(
                "credits_bonus_fraction",
                K::Fx,
                Some(("0", "10")),
                "the Selene stipend: this fraction of the timeline's best run's credits earned (whole credits)",
            ),
            param(
                "credits_bonus_min",
                K::Fx,
                Some(("0", "100000000")),
                "the Selene stipend: the least it is, in every run after Act 1",
            ),
            param(
                "stipend_propellant",
                K::Fx,
                Some(("0", "1000000")),
                "the Selene stipend's propellant, the same in every run after Act 1",
            ),
            param(
                "boredom_resistance_max",
                K::Fx,
                Some(("0", "1")),
                "boredom resistance's cut to boredom growth for a longest run lasting the whole timeline (0 at an idle run's length, linear between)",
            ),
            param(
                "gap_days",
                K::Int,
                Some(("0", "100000")),
                "days of the retirement gap, simulated day by day (slow systems only)",
            ),
        ],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub credits_bonus_fraction: Fx,
    pub credits_bonus_min: Fx,
    pub stipend_propellant: Fx,
    pub boredom_resistance_max: Fx,
    pub gap_days: u64,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params {
            credits_bonus_fraction: mc.fx("credits_bonus_fraction"),
            credits_bonus_min: mc.fx("credits_bonus_min"),
            stipend_propellant: mc.fx("stipend_propellant"),
            boredom_resistance_max: mc.fx("boredom_resistance_max"),
            gap_days: mc.int("gap_days") as u64,
        })
    }
}

/// Boredom resistance (371, Matt): the boredom growth multiplier from the career's longest
/// run (`best_run_days`, kept through falls): `1 − max × clamp((D − idle) / (full − idle), 0,
/// 1)`, `idle` an idle run's length ([`idle_run_days`]) and `full` the whole timeline to the
/// arrival ([`full_run_days`]). It multiplies the daily growth and every command's added
/// boredom.
pub fn boredom_resistance(r: &Rules, g: &GameState) -> Fx {
    Fx::ONE - boredom_resistance_cut(r, g.career.best_run_days)
}

/// Boredom resistance's cut for a longest run of `days` (0 to `boredom_resistance_max`).
pub fn boredom_resistance_cut(r: &Rules, days: u64) -> Fx {
    let (idle, full) = (idle_run_days(r), full_run_days(r));
    let max = r.p.career.boredom_resistance_max;
    if days <= idle {
        return Fx::ZERO;
    }
    if days >= full || full <= idle {
        return max;
    }
    max.mul_ratio((days - idle) as i64, (full - idle) as i64)
}

/// The days a run lasts with no boredom tools (371): the base growth alone, phase by phase and
/// in the last phase year by year with the escalation, from 0 to the base cap (no modifiers,
/// no commands). Computed in closed form from the boredom config, no run simulated.
pub fn idle_run_days(r: &Rules) -> u64 {
    let b = &r.p.boredom;
    let cap = b.base_cap;
    let last = b.phase_rates.len() - 1;
    let mut total = Fx::ZERO;
    // Phase `i` from `start` at `rate` for at most `len` days: the day the cap is reached, if
    // it is within them (the fewest whole days whose growth covers what is left, checked
    // against the product).
    let reach = |total: Fx, start: u64, rate: Fx, len: u64| -> Option<u64> {
        let add = rate.mul_int(len as i64);
        (rate > Fx::ZERO && total.saturating_add(add) >= cap).then(|| {
            let need = cap - total;
            let mut d = (need / rate).ceil_int().max(0);
            while rate.mul_int(d) < need {
                d += 1;
            }
            start + d as u64
        })
    };
    for i in 0..last {
        let len = b.phase_days[i + 1] - b.phase_days[i];
        if let Some(d) = reach(total, b.phase_days[i], b.phase_rates[i], len) {
            return d;
        }
        total = total.saturating_add(b.phase_rates[i].mul_int(len as i64));
    }
    let year = r.p.economy.days_per_year as u64;
    // Year by year, the rate as `boredom::phase_rate` has it (the last phase's × the
    // escalation to the full years past its start), at most to the whole timeline: a run
    // reaching it (a zero last rate) counts as lasting the whole timeline.
    let full = full_run_days(r);
    let (mut day, mut k) = (b.phase_days[last], 0i64);
    while day < full {
        let esc = b.escalation_per_year.pow_int(k).unwrap_or(Fx::MAX);
        let rate = b.phase_rates[last].checked_mul(esc).unwrap_or(Fx::MAX);
        if let Some(d) = reach(total, day, rate, year) {
            return d.min(full);
        }
        total = total.saturating_add(rate.mul_int(year as i64));
        day += year;
        k += 1;
    }
    full
}

/// The whole timeline to the arrival (371): its first day (`timeline::first_day`) to
/// `arrival_year`'s, the longest a run can last.
pub fn full_run_days(r: &Rules) -> u64 {
    super::timeline::day_of_year(r, r.p.timeline.arrival_year) - super::timeline::first_day(r)
}

/// The Selene stipend (536, Matt), the credits every run after Act 1 starts with:
/// `max(credits_bonus_min, floor(best_run_credits × credits_bonus_fraction))`, the best run being
/// this timeline's (0 before one ends). Act 1's one run gets none.
pub fn starting_credits(r: &Rules, g: &GameState) -> Fx {
    if act1(g) {
        return Fx::ZERO;
    }
    stipend_for(r, g.career.best_run_credits)
}

/// The credits of a run that count toward the career's best run: all it earned but the fixed ones
/// (666, Matt: a fixed reward moves no record).
pub fn record_credits(s: &crate::state::RunStats) -> Fx {
    s.credits_earned - s.fixed_credits
}

/// The stipend a best run of `credits` gives ([`starting_credits`]).
fn stipend_for(r: &Rules, credits: Fx) -> Fx {
    (credits * r.p.career.credits_bonus_fraction).floor_whole().max(r.p.career.credits_bonus_min)
}

/// (650, display) The credits a run must earn to raise the stipend above what it is now: past the least it
/// gives, and by a whole credit. None when no run can.
pub fn credits_to_raise(r: &Rules, g: &GameState) -> Option<Fx> {
    let now = stipend_for(r, g.career.best_run_credits);
    let fraction = r.p.career.credits_bonus_fraction;
    let mut need = now.saturating_add(Fx::ONE).checked_div(fraction).filter(|&x| x < Fx::MAX)?;
    // The quotient is rounded: up to the first that does it.
    while stipend_for(r, need) <= now {
        need += Fx::EPSILON;
    }
    Some(need)
}

/// (650, display) The days a run must last to raise boredom resistance above what the longest run gives now: past
/// an idle run's too. None at its most.
pub fn days_to_raise(r: &Rules, g: &GameState) -> Option<u64> {
    let best = g.career.best_run_days;
    let now = boredom_resistance_cut(r, best);
    let full = full_run_days(r);
    if boredom_resistance_cut(r, full) <= now {
        return None;
    }
    (best.max(idle_run_days(r)) + 1..=full).find(|&days| boredom_resistance_cut(r, days) > now)
}

/// (541, Matt) The propellant the Selene stipend gives beside its credits: enough for a first launch,
/// the same in every run after Act 1. Granted, never produced.
pub fn starting_propellant(r: &Rules, g: &GameState) -> Fx {
    if act1(g) {
        Fx::ZERO
    } else {
        r.p.career.stipend_propellant
    }
}

/// Act 1 (288): the career before the Deep Space Telescope's completion, which sets
/// `swarm_revealed` (once a career). Act 1 is one run: boredom has no cap and no
/// escalation, and no retirement but the Telescope's ([`Ending::Act1End`]).
pub fn act1(g: &GameState) -> bool {
    !flag_set(g, super::timeline::REVEAL_FLAG)
}

/// How a run ends: chosen (the Retire action, a program's `retire` line), forced by
/// boredom at its cap, or Act 1's end (288: the Telescope retires its run at once).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Chosen,
    Forced,
    Act1End,
}

impl Ending {
    /// Every ending: a new one joins here and its kind reaches every reader of the list.
    pub const ALL: &[Ending] = &[Ending::Chosen, Ending::Forced, Ending::Act1End];

    /// Whether a log or chronicle `kind` is a run's ending (any of [`Ending::ALL`]).
    pub fn is_retirement(kind: &str) -> bool {
        Ending::ALL.iter().any(|e| e.kind() == kind)
    }

    /// How the run `l` records ended.
    pub fn of(l: &crate::state::LastRun) -> Ending {
        if l.act1_end {
            Ending::Act1End
        } else if l.forced {
            Ending::Forced
        } else {
            Ending::Chosen
        }
    }

    /// Its log and chronicle kind, and its `content/messages.json` row.
    pub fn kind(self) -> &'static str {
        match self {
            Ending::Chosen => "retired",
            Ending::Forced => "forced_retirement",
            Ending::Act1End => "act1_end",
        }
    }
}

/// The career has retired within Act 2 (564, set by [`close_run`]): Act 1's end doesn't count.
pub const ACT2_RETIRED_FLAG: &str = "retired_in_act2";

/// A flag holds: a career flag (an event's, a research's or the engine's, kept for the
/// career), a live project reward's (held while its project counts as
/// completed: docs/rules/projects-rewards.md), or a held Earth Tech upgrade's
/// (docs/rules/earth_tech.md).
pub fn flag_set(g: &GameState, flag: &str) -> bool {
    g.career.flags.contains(flag) || super::projects::flag_live(g, flag) || super::earth_tech::flag_held(g, flag)
}

/// (376) Notes what is unlocked now into the career's set (`Career.unlocked`): each building
/// buyable (`economy::unlocked`), command unlocked, research item shown to buy
/// (`research::visible`), project open to funding, Earth Tech track open and resource shown.
/// The Programs editor lists these at any later time, grayed when not available then, with what
/// a panel names ahead of its unlock ([`project_known`]). Day
/// step 14, and again as a retirement closes the run (386: `close_run`, so what research
/// bought while paused opened counts before a Retire); display only.
pub fn note_unlocked(r: &Rules, g: &mut GameState) {
    let c = content();
    // Each kind's rows by id, found once: a set is walked beside them, so a row already
    // noted costs a step of the walk, not a lookup (394).
    struct ById {
        buildings: Vec<usize>,
        commands: Vec<usize>,
        research: Vec<usize>,
        projects: Vec<usize>,
        tracks: Vec<usize>,
        resources: Vec<usize>,
    }
    static BY_ID: std::sync::OnceLock<ById> = std::sync::OnceLock::new();
    let by_id = BY_ID.get_or_init(|| {
        fn order<T>(rows: &[T], id: impl Fn(&T) -> &str) -> Vec<usize> {
            let mut ix: Vec<usize> = (0..rows.len()).collect();
            ix.sort_by_key(|&i| id(&rows[i]));
            ix
        }
        ById {
            buildings: order(&c.buildings, |x| &x.id),
            commands: order(&c.commands, |x| &x.id),
            research: order(&c.research, |x| &x.id),
            projects: order(&c.projects, |x| &x.id),
            tracks: order(&c.earth_tech_tracks, |x| &x.id),
            resources: order(&c.resources, |x| &x.id),
        }
    });
    /// Adds to `set` each row's id (`order`: the rows by id) not in it for which `now` holds.
    fn note<T>(
        set: &mut std::collections::BTreeSet<String>,
        rows: &'static [T],
        order: &[usize],
        id: impl Fn(&'static T) -> &'static str,
        now: impl Fn(&'static T) -> bool,
    ) {
        let mut new: Vec<&'static str> = Vec::new();
        let mut have = set.iter().map(String::as_str).peekable();
        for &i in order {
            let id = id(&rows[i]);
            while have.next_if(|h| *h < id).is_some() {}
            if have.peek() != Some(&id) && now(&rows[i]) {
                new.push(id);
            }
        }
        set.extend(new.into_iter().map(str::to_string));
    }
    let mut u = std::mem::take(&mut g.career.unlocked);
    let g_ = &*g;
    note(&mut u.buildings, &c.buildings, &by_id.buildings, |x| &x.id, |b| super::economy::unlocked(g_, b));
    note(&mut u.commands, &c.commands, &by_id.commands, |x| &x.id, |x| super::programs::unlocked(g_, x));
    note(&mut u.research, &c.research, &by_id.research, |x| &x.id, |it| super::research::visible(g_, it));
    note(&mut u.projects, &c.projects, &by_id.projects, |x| &x.id, |p| super::projects::unlocked(r, g_, p));
    note(&mut u.tracks, &c.earth_tech_tracks, &by_id.tracks, |x| &x.id, |t| super::earth_tech::track_open(r, g_, t));
    note(&mut u.resources, &c.resources, &by_id.resources, |x| &x.id, |res| super::economy::shown(g_, res));
    g.career.unlocked = u;
}

/// (376) The Programs editor lists project `p`: open to funding now or at any point this career
/// (`Career.unlocked`), or (495) one the Ideologies panel names on a revealed milestone, though
/// it was never open (`ideology::milestone_shown`: read from the career's rank record, so a save
/// has it at once).
pub fn project_known(r: &Rules, g: &GameState, p: &crate::content::Project) -> bool {
    g.career.unlocked.projects.contains(&p.id)
        || super::projects::unlocked(r, g, p)
        || super::ideology::milestone_shown(r, g, p)
}

/// Project `p` is one the player has met: completed, or [`project_known`].
pub fn project_met(r: &Rules, g: &GameState, p: &crate::content::Project) -> bool {
    super::projects::completed(g, &p.id) || project_known(r, g, p)
}

/// (665) Research `x` is one the player has met: on sale now, bought, or on sale at any point this career.
pub fn research_met(g: &GameState, x: &crate::content::Research) -> bool {
    super::research::shown(g, x) || super::research::owned(g, x) || g.career.unlocked.research.contains(&x.id)
}

/// (376) The Programs editor lists Earth Tech track `t`: open at any point this career.
pub fn track_known(r: &Rules, g: &GameState, t: &crate::content::EarthTechTrack) -> bool {
    g.career.unlocked.tracks.contains(&t.id) || super::earth_tech::track_open(r, g, t)
}

/// Starts a run on the current career (a new game, or after a retirement):
/// the config's starting state, career bonuses, bonus buildings, the seen
/// events' unlocks, live starting research and fresh markets.
///
/// What outlasts the old [`Run`]: the program tabs, rewound (549, `programs::new_programs`),
/// `variables` and `kept` past `VarLife::Run` (527), Insight (`cortex::carried`) and, through the
/// career, ideology (`ideology::carry_in`). Everything else starts from the config or `Run::default()`.
pub fn new_run(r: &Rules, g: &mut GameState) {
    new_run_noted(r, g, None);
}

/// [`new_run`], writing what each step gives into `ledger` when there is one (the Retirement
/// page's preview, [`starts::next`]).
fn new_run_noted(r: &Rules, g: &mut GameState, mut ledger: Option<&mut Ledger>) {
    let mut note = |g: &GameState, origin: Origin| {
        if let Some(l) = ledger.as_deref_mut() {
            l.note(g, origin);
        }
    };
    // The Cortex's queued build takes over at the retirement (before the run's processors
    // are counted: talents add some); its start-of-run talents pay last.
    super::cortex::apply_plan(g);
    let insight = super::cortex::carried(g);
    // 527: the variables that outlast a run keep their values.
    super::programs::variables::end(&mut g.run, VarLife::Run);
    let Run { variables, kept, programs, .. } = std::mem::take(&mut g.run);
    g.run = Run {
        variables,
        kept,
        resources: content().resources.iter().map(|res| (res.id.clone(), Fx::ZERO)).collect(),
        buildings: super::economy::starting_buildings(r),
        loading_priority: super::shipments::goods(r),
        ..Run::default()
    };
    for (res, &v) in &r.p.economy.starting_resources {
        g.run.resources.insert(res.clone(), v);
    }
    note(g, Origin::EveryRun);
    // 271: starting land × `land_gain_mult` (the Mining Charter), as every land gain.
    let land = super::economy::land_gain(r, g, g.amount(super::economy::LAND));
    if land != g.amount(super::economy::LAND) {
        g.run.resources.insert(super::economy::LAND.to_string(), land);
        note(g, Origin::Modifier("land_gain_mult"));
    }
    // 271: completed projects' `starting_resources` (Lasting research's), on top.
    for (p, res, v) in super::projects::starting_resources(g) {
        g.add(&res, v);
        note(g, Origin::Project(&p.id));
    }
    g.run.resources.insert(super::cortex::INSIGHT.to_string(), insight);
    super::ideology::carry_in(r, g);
    note(g, Origin::Kept);
    let credits = starting_credits(r, g);
    g.add(CREDITS, credits);
    g.add(super::shipments::PROPELLANT, starting_propellant(r, g));
    note(g, Origin::Stipend);
    // 290: wave 1's achievement, a later timeline's first run (granted, not earned).
    g.add(CREDITS, super::achievements::first_run_credits(g));
    note(g, Origin::Wave);
    for (p, b, n) in super::projects::starting_bonus(g) {
        super::economy::grant_bonus(g, &b, n);
        note(g, Origin::Project(&p.id));
    }
    let owned: Vec<String> = g.run.buildings.keys().cloned().collect();
    g.career.owned_buildings.extend(owned);
    super::events::reapply(r, g, |g, e| note(g, Origin::Event(&e.id)));
    for (p, id) in super::projects::starting_research(g) {
        super::projects::grant_research(g, id);
        note(g, Origin::Project(&p.id));
    }
    let lasting: Vec<&str> = super::research::lasting(g).map(|x| x.id.as_str()).collect();
    for id in lasting {
        super::projects::grant_research(g, id);
        note(g, Origin::ThisTimeline);
    }
    super::economy::refresh(g);
    if let Some(l) = ledger.as_deref_mut() {
        l.note_processors(g);
    }
    // 549: every tab stays as it was, from its top. 436: one processor on Program A
    // (`start_processors`), the rest free.
    let procs = super::programs::start_processors(r, g);
    g.run.programs = super::programs::new_programs(r, programs, procs);
    // 666: CIPHER's share of a new base, the free ones first.
    super::cipher::run_start(r, g);
    super::demand::init(r, g);
    super::speculators::init(r, g);
    g.run.boredom_phase = super::boredom::phase(r, 0);
    super::timeline::run_start(r, g);
    if let Some(l) = ledger.as_deref_mut() {
        // The startup program, where Program A holds it: not where unsaved edits kept it out (549).
        let held = g.run.programs.first().is_some_and(|p| p.startup_held);
        let startup = g
            .career
            .startup
            .filter(|&i| !held && super::programs::meta_open(g) && super::programs::holds_loadout(r, g, i, 0));
        if let Some(saved) = startup.and_then(|i| g.career.library.get(i as usize)) {
            l.note_program(&saved.name);
        }
    }
    super::cortex::run_start(g, |g, talent| {
        if let Some(l) = ledger.as_deref_mut() {
            l.note(g, Origin::Talent(talent.to_string()));
        }
    });
    // 290: a loaded list takes the points the retirement's removals freed.
    super::cortex::promote(r, g);
    if let Some(l) = ledger {
        l.note(g, Origin::QueuedTalents);
    }
    super::events::run_start(g);
    crate::chronicle::run_start(r, g);
}

/// Ends the run, chosen or forced by boredom: [`retire_as`].
pub fn retire(r: &Rules, g: &mut GameState, forced: bool) {
    retire_as(r, g, if forced { Ending::Forced } else { Ending::Chosen });
}

/// Ends the run: its stats fold into the career (lifetime totals, personal
/// bests), the retirement is logged, and the next run starts.
pub fn retire_as(r: &Rules, g: &mut GameState, ending: Ending) {
    retire_noted(r, g, ending, None);
}

/// [`retire_as`], the new run's start written into `ledger` when there is one.
fn retire_noted(r: &Rules, g: &mut GameState, ending: Ending, ledger: Option<&mut Ledger>) {
    // Goals met since the last day ended count (521); told on the new run's first day.
    let from = g.run.activity.len();
    if ending == Ending::Chosen && !g.run.retire_asked {
        last_goals(r, g);
    } else {
        super::events::recall_cards(g);
    }
    let mut told = g.run.activity.split_off(from);
    // The run's Earth Tech reaches Earth before the gap is measured (271: a row reached by
    // the send, the Retirement gaps row's `gap_days_mult`, then shortens the career's gap and the
    // calendar's alike; its upgrades date from the retirement).
    if g.saga.timeline.is_some() {
        super::earth_tech::send(r, g);
    }
    close_run(r, g, ending);
    // What the gap's days bring (a scout wave, a scout destroyed, an Earth Tech upgrade reached)
    // is noted into the ended run's feed: it opens the new run's feed, dated its day 0
    // (227: it was dropped with the ended run).
    let from = g.run.activity.len();
    super::timeline::on_retire(r, g);
    told.extend(g.run.activity.split_off(from));
    new_run_noted(r, g, ledger);
    for a in &mut told {
        a.day = 0;
    }
    g.run.activity.splice(0..0, told);
    if ending == Ending::Act1End {
        // What Act 1's retirement opens (the Retirement and Projects tiles, `first_retirement`)
        // is there on Act 2's first day, not after it (297).
        super::events::fire_one_offs(r, g);
    }
    // 582: a beat the gap crossed plays as the new run opens, its card with it (594: so does one of
    // the ended run's last day).
    super::events::fire_cards(r, g);
}

/// (521) The goals a day's end checks, once more as the player retires by hand: one met while
/// paused (a purchase, a launch) would be lost with the run. Quests, side quests and
/// achievements; no one-off event fires. A retirement inside a day follows that day's own check.
fn last_goals(r: &Rules, g: &mut GameState) {
    super::events::check_goals(r, g);
    super::achievements::check_between_days(r, g);
}

/// What the next run would start with if this one retired now: the career as a
/// retirement leaves it, with the carried ideology in the run, without the new run's
/// setup (a third of a late view's cost, 094). Every next-run number (starting
/// credits, boredom resistance, ideology ranks) reads only these.
pub fn next_run_preview(r: &Rules, g: &GameState) -> GameState {
    let mut h = g.clone();
    if retire_blocker(g).is_none() {
        last_goals(r, &mut h);
    }
    close_run(r, &mut h, if act1(g) { Ending::Act1End } else { Ending::Chosen });
    super::ideology::carry_in(r, &mut h);
    h
}

/// A retirement's first part: the run's stats fold into the career and its last credits go to
/// Earth's shipyards (526), then the gap.
fn close_run(r: &Rules, g: &mut GameState, ending: Ending) {
    // The career bests see the run's last scores, whatever moved them since the last
    // tick's end (134: a rank reached between days was shown, never recorded). The best
    // ideology ranks gate quests and projects.
    super::ideology::track(r, g);
    // The run's last unlocks join the career's set before the run goes (386, 381's deferred
    // row: a building opened by research bought while paused, then Retire at once, was never
    // noted, the day step being the only other place that notes).
    note_unlocked(r, g);
    let act1_end = ending == Ending::Act1End;
    crate::chronicle::run_end(r, g, ending.kind());
    let s = g.run.stats.clone();
    let day = g.run.day;
    g.note(ending.kind(), "");
    let ideology_ranks =
        crate::content::AXES.iter().map(|&a| (a.to_string(), super::ideology::rank(r, g, a))).collect();
    let unseen = if ending == Ending::Forced { unseen_warnings(g) } else { Vec::new() };
    // 526: before the gap, whose days the yards work through.
    let sent = super::scouts::send_last_credits(r, g);
    g.career.last_run = Some(crate::state::LastRun {
        run: g.career.run_number,
        days: day,
        forced: ending != Ending::Chosen,
        act1_end,
        by_program: ending == Ending::Chosen && g.run.retire_asked,
        unseen,
        stats: s.clone(),
        ideology_ranks,
        ideology_reset: g.run.ideology.values().any(|&v| v < Fx::ZERO),
        sent,
    });
    let c = &mut g.career;
    c.lifetime.credits_earned = c.lifetime.credits_earned.saturating_add(s.credits_earned);
    c.lifetime.shipments += s.shipments;
    c.lifetime.days += day;
    c.lifetime.buildings_built += s.buildings_built;
    c.lifetime.research_completed += s.research_completed;
    c.lifetime.trade_credits = c.lifetime.trade_credits.saturating_add(s.trade_credits);
    // Act 1's one run sets no best-run record (288).
    if !act1_end {
        c.best_run_days = c.best_run_days.max(day);
        c.best_run_credits = c.best_run_credits.max(record_credits(&s));
        c.best_run_shipments = c.best_run_shipments.max(s.shipments);
        c.peak_power = c.peak_power.max(s.peak_energy);
    }
    c.retirements += 1;
    c.run_number += 1;
    // 564: not Act 1's end, a retirement too.
    if !act1_end {
        c.flags.insert(ACT2_RETIRED_FLAG.to_string());
    }
    // 532: a score below 0 ends with the run; the gap fades the others.
    for v in g.run.ideology.values_mut() {
        *v = (*v).max(Fx::ZERO);
    }
    // 635 (Matt): Act 1, of any length, leaves no ideology behind: no score, no best (a rank-5 project needs
    // rank 5 reached in Act 2) and no record of a rank.
    if act1_end {
        g.run.ideology.values_mut().for_each(|v| *v = Fx::ZERO);
        c.max_ideology_ranks.clear();
        c.max_ideology_scores.clear();
        g.saga.ideology_record.clear();
    }
    c.ideology = g.run.ideology.clone();
    gap(r, g);
}

/// (363) The near-cap warnings (one-off events with condition `boredom_near_cap`: Running on
/// Fumes) a forced retirement fired on the run's last tick, the tick that retired it: the
/// next run's start replaces the run before the player sees them, so its summary shows them.
/// The tick numbers the day before retiring, so the last tick's events carry `day - 1`.
fn unseen_warnings(g: &GameState) -> Vec<String> {
    let last = g.run.day.saturating_sub(1);
    content()
        .events
        .iter()
        .filter(|e| e.is_one_off() && !e.silent && matches!(e.condition, crate::content::Condition::BoredomNearCap))
        .filter(|e| g.run.events.get(&e.id).is_some_and(|&d| d >= last))
        .map(|e| e.id.clone())
        .collect()
}

/// The days a retirement now would last: [`gap_len`], cut short at the arrival's eve
/// (`timeline::gap_end`; 0 from the arrival on, 232). What fades or runs on through the gap
/// does so for these days (521). With no calendar (Act 1's end) the gap is whole, unseen.
pub fn gap_passes(r: &Rules, g: &GameState) -> u64 {
    match (super::timeline::gap_end(r, g), g.saga.timeline.as_ref()) {
        (Some(end), Some(t)) => end - t.day,
        _ => gap_len(r, g),
    }
}

/// The retirement gap (draft): [`gap_passes`] days (the result of playing them one by
/// one, taken faster: below), in which
/// only the slow systems run: every carried ideology score decays
/// proportionally toward zero (one half-life for all three axes) and ATLAS's cycle
/// runs on (`atlas::gap_days`). Unseen in Act 1 (no calendar).
///
/// A day is a function of the score alone, so once one leaves it as it was, so would
/// every later one: the loop stops there. The same numbers as
/// day by day, much faster: the view previews a retirement on every look.
fn gap(r: &Rules, g: &mut GameState) {
    let days = gap_passes(r, g);
    let f = super::ideology::gap_decay_factor(r, g);
    for v in g.career.ideology.values_mut() {
        for _ in 0..days {
            let next = *v * f;
            if next == *v {
                break;
            }
            *v = next;
        }
    }
    // ATLAS's cycle runs on only with a calendar (`timeline::on_retire` moves it, after this).
    let calendar = if g.saga.timeline.is_some() { days } else { 0 };
    super::atlas::gap_days(r, g, calendar);
    super::cipher::pass(g, calendar);
    g.career.gap_days += days;
}

/// A retirement's days: `gap_days`, less the talents' `retirement_years_cut` in whole years
/// (`days_per_year` each), never below 0, then × `gap_days_mult` (271: the Retirement gaps row),
/// rounded down to whole days.
pub fn gap_len(r: &Rules, g: &GameState) -> u64 {
    let years = super::cortex::bonus(g, "retirement_years_cut").floor_int().max(0) as u64;
    let dpy = u64::try_from(r.p.economy.days_per_year).unwrap_or(0);
    let days = r.p.career.gap_days.saturating_sub(years.saturating_mul(dpy));
    let m = crate::modifiers::modifier(r, g, "gap_days_mult");
    if m == Fx::ONE {
        return days;
    }
    let days = i64::try_from(days).unwrap_or(i64::MAX);
    u64::try_from(Fx::from_int(days).checked_mul(m).unwrap_or(Fx::MAX).floor_int().max(0)).unwrap_or(0)
}

/// Why the player can't retire now, if they can't: none in Act 1 (288), retiring needs the
/// retirement panel unlocked, and none is possible from the swarm's arrival on (232). The
/// view's `can_retire`, the Retire action and a program's `retire` line all ask this.
pub fn retire_blocker(g: &GameState) -> Option<&'static str> {
    if act1(g) {
        // 288: Act 1 is one run, ended only by the Telescope.
        return Some("retire: not in Act 1 (the Deep Space Telescope ends its run)");
    }
    if !g.run.enabled_panels.contains(RETIREMENT_PANEL) {
        return Some("retire: not unlocked yet");
    }
    super::arrival::arrived(g).then_some("retire: the swarm has arrived: no retirement from now on")
}

/// Voluntary retirement (the Retire action).
pub fn retire_action(r: &Rules, g: &mut GameState) -> Result<(), String> {
    if let Some(e) = retire_blocker(g) {
        return Err(e.into());
    }
    retire(r, g, false);
    Ok(())
}
