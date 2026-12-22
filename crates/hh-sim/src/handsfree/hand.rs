//! The hand of a hands-free career (split from `handsfree.rs`, 397): the hand-over at Act 2's
//! first run, the start's unlocks, and the few actions a player takes by hand each run.

use super::*;

/// The hand-over at Act 2's first run (the watch's, before that run's first tick): the set
/// into the library (any earlier slots cleared, as a player tidying it), each `@cortex` list a
/// talent setup of its program's name (360), and the start's unlocks owned ([`grant_without`]).
/// Returns what it granted. A set the game would refuse (a name too long, a program badly formed:
/// an `else` out of place, too many lines) is an error here, not a panic mid-career.
pub(super) fn hand_over(
    r: &Rules,
    g: &mut hh_core::GameState,
    set: &Set,
    old_start: bool,
    without: &[&str],
) -> Result<Vec<&'static str>, String> {
    let pr = r.view(g);
    // 328: the set's variables into the table first (a player filling the Variables panel),
    // refused as the game refuses them (a bad name, a full table).
    for p in &set.programs {
        for (n, v) in &p.variables {
            prog::variables::set_variable(r, g, n, *v).map_err(|e| format!("{}: {e}", p.name))?;
        }
    }
    for p in &set.programs {
        if p.name.chars().count() > pr.loadout_name_max {
            return Err(format!("{}: a program name is at most {} characters", p.name, pr.loadout_name_max));
        }
        prog::set_program(r, &mut g.clone(), 0, &p.entries).map_err(|e| format!("{}: {e}", p.name))?;
    }
    g.career.library = set
        .programs
        .iter()
        .map(|p| Loadout {
            name: p.name.clone(),
            entries: p.entries.clone(),
            cortex: None,
            variables: prog::variables::named_in(g, &p.entries),
        })
        .collect();
    // 360: each program's `@cortex` list a talent setup of its name, in the Talents library.
    g.career.talents = set
        .programs
        .iter()
        .filter_map(|p| {
            let order = p.cortex.as_ref()?;
            Some(TalentSetup {
                name: p.name.clone(),
                setup: CortexSetup { order: order.clone(), ..Default::default() },
            })
        })
        .collect();
    Ok(grant_without(g, old_start, without))
}

/// The start's unlocks, each granted where the career lacks it; returns those granted.
/// 296's start (the default): every programming unlock (Process Telemetry's readings and
/// Bootstrap's lines too) and Artificial Cognition's permanent one (Introspect, the Cortex
/// and its free point). Its timeline project stays unbuilt. The old start (294's): only
/// Programming and Conditional Logic, the rest earned.
pub(super) fn grant(g: &mut hh_core::GameState, old_start: bool) -> Vec<&'static str> {
    grant_without(g, old_start, &[])
}

/// [`grant`] less the flags in `without` (`--without`, an ablation read: the parts of the
/// head start one at a time).
pub(super) fn grant_without(g: &mut hh_core::GameState, old_start: bool, without: &[&str]) -> Vec<&'static str> {
    let flags: &[&'static str] = if old_start {
        &["programming", prog::LOGIC_FLAG, prog::IF_FLAG]
    } else {
        &[
            "programming",
            prog::LOGIC_FLAG,
            prog::IF_FLAG,
            hh_core::modules::research::PROGRAM_READINGS_FLAG,
            prog::BOOTSTRAP_FLAG,
            hh_core::modules::cortex::UNLOCK_FLAG,
            // 328: the Fringe Institute's, below Bootstrap on its track.
            prog::variables::VARIABLES_FLAG,
        ]
    };
    let mut granted = Vec::new();
    for &f in flags.iter().filter(|f| !without.contains(f)) {
        if !hh_core::modules::career::flag_set(g, f) {
            g.career.flags.insert(f.to_string());
            granted.push(f);
        }
    }
    granted
}

/// Act 2's first run: Act 1 is over and a run has started since.
pub(super) fn act2(g: &hh_core::GameState) -> bool {
    !hh_core::modules::career::act1(g) && g.career.retirements >= 1
}

/// A clause as Bootstrap would read it: the timeline, run and run day and `%` open (the
/// ruling's "branches reading the timeline, run or run day"). None: something else still locks
/// it (a reading Process Telemetry opens, say), and the game skips the line. An open reading
/// that reads nothing (no timeline yet, a resource with no cap) is a false clause, as in game.
pub(super) fn clause_open(r: &Rules, g: &hh_core::GameState, c: &Clause) -> Option<bool> {
    let telemetry = hh_core::modules::research::opens_program_readings(g);
    let v = match c.reading {
        Reading::RunNumber => Some(Fx::from_int(i64::from(g.career.run_number))),
        Reading::Timeline => g.saga.timeline.as_ref().map(|t| Fx::from_int(i64::from(t.number))),
        Reading::RunDay => Some(Fx::from_int(g.run.day as i64)),
        _ if c.reading.researched() && !telemetry => return None,
        _ => prog::reading(r, g, &c.reading),
    };
    let Some(v) = v else { return Some(false) };
    let v = match prog::modulus(g, c) {
        Some(m) if m > 0 => Fx::from_int(v.floor_int().rem_euclid(i64::from(m))),
        _ => v,
    };
    let value = c.var.as_deref().map_or(c.value, |n| prog::variables::value(g, n));
    Some(c.cmp.test(v, value))
}

/// None: the condition is locked for a reason Bootstrap doesn't lift.
pub(super) fn holds_open(r: &Rules, g: &hh_core::GameState, c: &Condition) -> Option<bool> {
    // A locked clause locks the whole line, whatever the other reads.
    let first = clause_open(r, g, &c.first)?;
    let Some(j) = &c.rest else { return Some(first) };
    let second = clause_open(r, g, &j.clause)?;
    Some(if j.join == Join::And { first && second } else { first || second })
}

pub(super) fn bootstrap_verb(op: &Op) -> bool {
    matches!(op, Op::Act { verb: Verb::Focus | Verb::Pick | Verb::SendScience, .. })
}

/// The action a line would take now, as Bootstrap's program would run it (none: done, or
/// nothing the hand does).
pub(super) fn hand_action(r: &Rules, g: &hh_core::GameState, tab: u32, op: &Op) -> Option<Action> {
    let Op::Act { verb, target, tab: to, amount } = op else { return None };
    let target = target.as_deref();
    match verb {
        Verb::Focus => {
            // 420: one track or several.
            let named: Vec<&str> = hh_core::modules::earth_tech::focus_tracks(target?).collect();
            let c = hh_core::content::content();
            let open: Vec<_> =
                c.earth_tech_tracks.iter().filter(|x| hh_core::modules::earth_tech::track_open(r, g, x)).collect();
            // A track not open yet: the game refuses the line and changes nothing.
            if !named.iter().all(|t| open.iter().any(|x| x.id == *t)) {
                return None;
            }
            // One tick at a time: the next look sees the rest.
            open.into_iter().find_map(|x| {
                let want = named.contains(&x.id.as_str());
                (g.saga.earth_tech.ticked.contains(&x.id) != want)
                    .then(|| Action::SetEarthTechTrack { track: x.id.clone(), on: want })
            })
        }
        Verb::Pick => {
            let part = target?;
            let c = hh_core::content::content();
            let row = c
                .earth_tech
                .iter()
                .find(|u| u.parts.iter().flatten().any(|p| p.id == part || p.name.eq_ignore_ascii_case(part)))?;
            if !hh_core::modules::earth_tech::waiting(g, row) {
                return None;
            }
            let p = row.parts.iter().flatten().find(|p| p.id == part || p.name.eq_ignore_ascii_case(part))?;
            Some(Action::EarthTechPick { upgrade: row.id.clone(), part: p.id.clone() })
        }
        Verb::SendScience => {
            let Some(Amount::N(n)) = amount else { return None };
            (hh_core::modules::earth_tech::active(g) && g.saga.earth_tech.funnel != *n)
                .then_some(Action::SetEarthTechFunnel { percent: *n })
        }
        Verb::LoadProgram => {
            let at = prog::loadout_named(g, target)?;
            let program = to.map_or(tab, |t| t.at(tab));
            (!prog::holds_loadout(g, at, program)).then_some(Action::LoadLoadout { loadout: at, program })
        }
        // 410: no hand action for inline lines. A hand can only type them in (`set_program`),
        // which leaves the tab unsaved where the line's load marks it saved, so a later `load`
        // into that tab would be held back for good; the line runs once the game opens it.
        Verb::LoadInline => None,
        Verb::AssignProcessors => {
            let program = to.map_or(tab, |t| t.at(tab));
            let have = g.run.programs.get(program as usize)?.processors;
            // 360: up to N, with spare processors only, as the game runs the line.
            let spare = have + prog::free(g);
            let want = match amount {
                Some(Amount::N(n)) => (*n).min(spare),
                _ => spare,
            };
            (want != have).then_some(Action::SetProcessors { program, processors: want })
        }
        Verb::Research => {
            let mut id = target?;
            // `research cheapest`: the cheapest on sale, as the interpreter resolves it.
            if id == hh_core::modules::programs::CHEAPEST {
                id = hh_core::modules::research::cheapest(r, g)?.id.as_str();
            }
            (!g.run.research.contains(id)).then(|| Action::Research { research: id.to_string() })
        }
        Verb::Retire => Some(Action::Retire),
        _ => None,
    }
}

/// The actions the hand takes this look: per tab with a processor (a tab without one runs
/// nothing), in line order, each Bootstrap verb whose block runs now and every hand line of a
/// Bootstrap-locked `if` (or its `else`) that holds. An `if` something else locks skips both
/// bodies, as the game does.
pub(super) fn hand_actions(r: &Rules, g: &hh_core::GameState) -> Vec<Action> {
    let mut out = Vec::new();
    for (tab, p) in g.run.programs.iter().enumerate().filter(|(_, p)| p.processors > 0) {
        let tab = tab as u32;
        // The open blocks, outermost first (311: they nest): each one's depth, whether the
        // blocks around it run, whether its condition holds, whether the game locks it (so
        // the hand plays all its lines), and whether its `else` is skipped too.
        struct Open {
            depth: u8,
            outer: bool,
            holds: bool,
            locked: bool,
            skip: bool,
            /// (438) A branch of this chain held: no later one runs.
            taken: bool,
        }
        let mut open: Vec<Open> = Vec::new();
        for e in &p.entries {
            // An `else` (438: an `else if`) keeps its own block open; any other line closes
            // those at its depth.
            let keep = matches!(e.op, Op::Else {} | Op::ElseIf { .. });
            open.retain(|b| b.depth < e.depth || (keep && b.depth == e.depth));
            let (outer, outer_locked) = open.last().map_or((true, false), |b| (b.outer && b.holds, b.locked));
            match &e.op {
                // 374: an `until done` the hand plays is played once, as a true `if`; locked
                // (before Conditional Logic), its body is skipped, as in the game.
                Op::UntilDone {} => {
                    let holds = prog::locked(r, g, e).is_none();
                    open.push(Open { depth: e.depth, outer, holds, locked: outer_locked, skip: !holds, taken: holds });
                    continue;
                }
                // 311: a `while` the hand plays is played once, as an `if`.
                Op::If { when } | Op::While { when } => {
                    let lock = prog::locked(r, g, e);
                    open.push(match holds_open(r, g, when) {
                        // 328: an `if` locked for a reason Bootstrap doesn't lift (a variable
                        // before its unlock) skips both bodies, as in the game.
                        Some(_) if lock.as_deref().is_some_and(|w| w != prog::BOOTSTRAP_LOCKED) => {
                            Open { depth: e.depth, outer, holds: false, locked: false, skip: true, taken: false }
                        }
                        Some(h) => Open {
                            depth: e.depth,
                            outer,
                            holds: h,
                            locked: outer_locked || lock.is_some(),
                            skip: false,
                            taken: h,
                        },
                        None => Open { depth: e.depth, outer, holds: false, locked: false, skip: true, taken: false },
                    });
                    continue;
                }
                // 438: an `else if` is its chain's next branch: it holds when none above it
                // did and its own condition does; one the hand can't read, or locked for a
                // reason Bootstrap doesn't lift, takes the rest of the chain with it.
                Op::ElseIf { when } => {
                    let lock = prog::locked(r, g, e);
                    let lifted = lock.as_deref().is_none_or(|w| w == prog::BOOTSTRAP_LOCKED);
                    let held = holds_open(r, g, when).filter(|_| lifted);
                    if let Some(b) = open.last_mut().filter(|b| b.depth == e.depth) {
                        match held {
                            _ if b.skip => {}
                            Some(h) => {
                                b.holds = !b.taken && h;
                                b.taken |= h;
                                b.locked |= lock.is_some();
                            }
                            None => {
                                b.holds = false;
                                b.skip = true;
                            }
                        }
                    }
                    continue;
                }
                Op::Else {} => {
                    if let Some(b) = open.last_mut().filter(|b| b.depth == e.depth) {
                        b.holds = !b.taken && !b.skip;
                    }
                    continue;
                }
                _ => {}
            }
            let (runs, locked) = (outer, outer_locked);
            // A line locked on its own for another reason (`research cheapest` before
            // Telemetry, say) stays undone: Bootstrap wouldn't lift that.
            let own = prog::locked(r, g, e);
            let lifted = own.as_deref().is_none_or(|why| why == prog::BOOTSTRAP_LOCKED);
            if runs && lifted && (locked || bootstrap_verb(&e.op)) {
                out.extend(hand_action(r, g, tab, &e.op));
            }
        }
    }
    out
}
