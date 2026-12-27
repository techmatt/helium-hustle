//! The hand of a hands-free career (split from `handsfree.rs`, 397): the hand-over at Act 2's
//! first run, the start's unlocks, and the few actions a player takes by hand each run.

use super::*;

/// The hand-over at Act 2's first run (the watch's, before that run's first tick): the set
/// into the library (any earlier slots cleared, as a player tidying it), each `@cortex` list a
/// talent setup of its program's name (360), and the start's unlocks owned ([`grant_without`]).
/// Returns what it granted. A set the game would refuse (a name too long, a program badly formed:
/// an `else` out of place, too many lines), or a line it would keep as text and never run, is an
/// error here, not a panic mid-career; (524) so is one the startup program's own loads leave with a
/// variable no program declares any more ([`stranded`]).
pub(super) fn hand_over(
    r: &Rules,
    g: &mut hh_core::GameState,
    set: &Set,
    old_start: bool,
    without: &[&str],
) -> Result<Vec<&'static str>, String> {
    let pr = r.view(g);
    g.career.library = set.programs.iter().map(|p| Loadout::new(p.name.clone(), p.entries.clone())).collect();
    prog::variables::refresh(r, g);
    // 524: each program is read with the variables of all that the startup one loads.
    let mut started = g.clone();
    prog::load_loadout(r, &mut started, 0, 0).map_err(|e| format!("{}: {e}", set.programs[0].name))?;
    for p in &set.programs {
        if p.name.chars().count() > pr.loadout_name_max {
            return Err(format!("{}: a program name is at most {} characters", p.name, pr.loadout_name_max));
        }
        let mut h = started.clone();
        let tab = h.run.programs.len() as u32 - 1;
        prog::set_program(r, &mut h, tab, &p.entries).map_err(|e| format!("{}: {e}", p.name))?;
        let text = |e: &Entry| matches!(e.op, Op::Unparsed { .. });
        if let Some(i) = h.run.programs[tab as usize].entries.iter().position(text) {
            let line = hh_core::program_text::to_text(&p.entries[i..=i]);
            let why = prog::check_line(r, &h, &p.entries[i], &prog::blocks(&p.entries)[i]).err();
            let why = why.or_else(|| prog::lists::Lists::of(&p.entries).error(&h, i, &p.entries[i]));
            return Err(format!("{}: {}: {}", p.name, line.trim(), why.unwrap_or_default()));
        }
    }
    if let Some(why) = stranded(r, started, set)? {
        return Err(why);
    }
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

/// (524) The first line that stops reading as the startup program's own `load "<program>"` lines run
/// in turn on `g` (it in Program A): a program it loads over its own tab must declare the variables it
/// takes from it. What the loaded programs load isn't followed.
fn stranded(r: &Rules, mut g: hh_core::GameState, set: &Set) -> Result<Option<String>, String> {
    for e in &set.programs[0].entries {
        let Op::Act { verb: Verb::LoadProgram, target: Some(name), tab: Some(tab), .. } = &e.op else { continue };
        let Some(i) = set.programs.iter().position(|p| p.name == *name) else { continue };
        prog::load_loadout(r, &mut g, i as u32, tab.at(0)).map_err(|e| format!("{name}: {e}"))?;
        let mut lines = g.run.programs.iter().flat_map(|p| &p.entries);
        if let Some(red) = lines.find(|e| matches!(e.op, Op::Unparsed { .. })) {
            let line = hh_core::program_text::to_text(std::slice::from_ref(red));
            let line = line.trim().trim_end_matches(':');
            return Ok(Some(format!("{line}: doesn't read once {} has loaded {name}", set.programs[0].name)));
        }
    }
    Ok(None)
}

/// The start's unlocks, each granted where the career lacks it; returns those granted.
/// 296's start (the default): every programming unlock (the three researches' and program
/// logic) and Artificial Cognition's permanent one (Introspect, the Cortex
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
        &["programming", prog::LOGIC_FLAG, prog::IF_FLAG, prog::META_FLAG, hh_core::modules::cortex::UNLOCK_FLAG]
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

/// `lock` is one Metaprogramming lifts, so the hand plays the line.
fn lifted(lock: &Option<String>) -> bool {
    lock.as_deref() == Some(prog::META_LOCKED)
}

/// (509) A several-tab `assign processors` line's changes, all in one look as the game makes them
/// in one day: the cuts first, so each raise finds its processors free.
fn share_actions(g: &hh_core::GameState, shares: &[hh_core::state::Share], tab: u32) -> Vec<Action> {
    let Ok((out, _)) = prog::shared_out(g, shares, tab) else { return Vec::new() };
    let have = |t: u32| g.run.programs[t as usize].processors;
    let (cuts, raises): (Vec<_>, Vec<_>) =
        out.into_iter().filter(|&(t, n)| n != have(t)).partition(|&(t, n)| n < have(t));
    cuts.into_iter().chain(raises).map(|(program, processors)| Action::SetProcessors { program, processors }).collect()
}

/// The action a line would take now, as Metaprogramming's program would run it (none: done, or
/// nothing the hand does).
pub(super) fn hand_action(r: &Rules, g: &hh_core::GameState, tab: u32, op: &Op) -> Option<Action> {
    let Op::Act { verb, target, tab: to, amount, .. } = op else { return None };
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
            (!prog::holds_loadout(r, g, at, program)).then_some(Action::LoadLoadout { loadout: at, program })
        }
        Verb::LoadTalents => {
            let at = hh_core::modules::cortex::setup_named(g, target)?;
            (hh_core::modules::cortex::load_blocker(g, at).is_none() && !hh_core::modules::cortex::following(g, at))
                .then_some(Action::LoadTalents { setup: at })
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
                id = hh_core::modules::research::cheapest(r, g, prog::below(*amount))?.id.as_str();
            }
            (!g.run.research.contains(id)).then(|| Action::Research { research: id.to_string() })
        }
        Verb::Retire => Some(Action::Retire),
        _ => None,
    }
}

/// The actions the hand takes this look: per tab with a processor (a tab without one runs
/// nothing), in line order, each line Metaprogramming locks whose block runs now and every hand line of a
/// Metaprogramming-locked `if` (or its `else`) that holds. An `if` something else locks skips both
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
                    // 328: an `if` locked for a reason Metaprogramming doesn't lift (a panel
                    // not open) skips both bodies, as in the game.
                    open.push(if lock.is_some() && !lifted(&lock) {
                        Open { depth: e.depth, outer, holds: false, locked: false, skip: true, taken: false }
                    } else {
                        let h = prog::holds(r, g, when);
                        let locked = outer_locked || lock.is_some();
                        Open { depth: e.depth, outer, holds: h, locked, skip: false, taken: h }
                    });
                    continue;
                }
                // 438: an `else if` is its chain's next branch: it holds when none above it
                // did and its own condition does; one locked for a reason
                // Metaprogramming doesn't lift takes the rest of the chain with it.
                Op::ElseIf { when } => {
                    let lock = prog::locked(r, g, e);
                    let held = (lock.is_none() || lifted(&lock)).then(|| prog::holds(r, g, when));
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
            // A line locked on its own for another reason (a building not unlocked, say) stays
            // undone: Metaprogramming wouldn't lift that.
            let own = prog::locked(r, g, e);
            if runs && (lifted(&own) || (locked && own.is_none())) {
                // 328: a variable standing for the line's number, at its value now.
                let op = prog::resolved(r, g, e);
                match &*op {
                    Op::Assign { shares } => out.extend(share_actions(g, shares, tab)),
                    op => out.extend(hand_action(r, g, tab, op)),
                }
            }
        }
    }
    out
}
