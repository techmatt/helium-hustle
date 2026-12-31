//! Saved talent setups (360; docs/rules/cortex-setups.md): saved, renamed, deleted, imported and
//! loaded, a load filling in order as points come.

use super::*;

/// A talent setup's name as kept (360): as a saved program's (trimmed, not empty, at most
/// `loadout_name_max` characters).
fn setup_name(r: &Rules, name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A talent setup needs a name".to_string());
    }
    let max = r.p.programs.loadout_name_max;
    if name.chars().count() > max {
        return Err(format!("A talent setup's name is at most {max} characters"));
    }
    Ok(name.to_string())
}

fn saved_mut(g: &mut GameState, at: u32) -> Result<&mut TalentSetup, String> {
    let n = g.career.talents.len();
    g.career.talents.get_mut(at as usize).ok_or_else(|| format!("Talent setup {}: there are {n}", at + 1))
}

/// Saves the build into the Talents library (360): a new setup (`slot` `None`; the library
/// has no cap) or over setup `slot`, named `name`: [`saved_setup`].
/// (432) With `plan`, the planner's plan is saved instead, the build untouched: it must be
/// a legal tree in its own order ([`plan_checked`]), of any size.
pub fn save_setup(
    r: &Rules,
    g: &mut GameState,
    slot: Option<u32>,
    name: &str,
    plan: Option<&CortexSetup>,
) -> Result<(), String> {
    open_check(g)?;
    let name = setup_name(r, name)?;
    let setup = match plan {
        Some(p) => plan_checked(p)?,
        None => saved_setup(g),
    };
    // 389: a new save under a name the library holds replaces the first setup of that name.
    let slot = slot.or_else(|| g.career.talents.iter().position(|t| t.name == name).map(|i| i as u32));
    match slot {
        None => g.career.talents.push(TalentSetup { name, setup }),
        Some(i) => *saved_mut(g, i)? = TalentSetup { name, setup },
    }
    Ok(())
}

/// Renames a saved setup, (620) and the `load talents` lines that load it (`programs::Rename`). A name another
/// one has is refused.
pub fn rename_setup(r: &Rules, g: &mut GameState, at: u32, name: &str) -> Result<(), String> {
    let name = setup_name(r, name)?;
    let old = saved_mut(g, at)?.name.clone();
    if name == old {
        return Ok(());
    }
    let rename = crate::modules::programs::Rename::of(g, crate::state::Verb::LoadTalents, at, &name)?;
    saved_mut(g, at)?.name.clone_from(&name);
    rename.lines(g);
    // (598) The plan loaded from it goes by its new name.
    if g.career.cortex_auto_name.as_ref() == Some(&old) {
        g.career.cortex_auto_name = Some(name);
    }
    Ok(())
}

/// Removes a saved setup; later ones move up. A plan loaded from it goes on (it is the
/// career's own list since the load).
pub fn delete_setup(g: &mut GameState, at: u32) -> Result<(), String> {
    saved_mut(g, at)?;
    g.career.talents.remove(at as usize);
    Ok(())
}

/// The saved talent setup a `load talents "<name>"` line's `name` means (360, `variables::name_among`).
pub fn setup_named(g: &GameState, name: Option<&str>) -> Option<u32> {
    crate::modules::programs::variables::name_among(g.career.talents.iter().map(|t| t.name.as_str()), name?.trim())
}

/// Replaces the whole Talents library with `talents` (360: the web client's copy kept
/// outside the save, as the program library's, 344). Each name is checked as a save's.
pub fn import_setups(r: &Rules, g: &mut GameState, talents: &[TalentSetup]) -> Result<(), String> {
    let mut kept = Vec::with_capacity(talents.len());
    for t in talents {
        kept.push(TalentSetup { name: setup_name(r, &t.name)?, setup: t.setup.clone() });
    }
    g.career.talents = kept;
    Ok(())
}

/// Why saved setup `at` can't be loaded now, if it can't: the Cortex not open, or no such
/// setup. Too few points or Axioms never refuse it (290).
pub fn load_blocker(g: &GameState, at: u32) -> Option<String> {
    if let Err(e) = open_check(g) {
        return Some(e);
    }
    g.career.talents.get(at as usize).is_none().then(|| format!("Talent setup {}: no such setup", at + 1))
}

/// Saved setup `at` is already the plan being followed (293: `load talents` is then
/// done): its list is the auto-spending's, a half the player picked standing for the entry that
/// named none (598).
pub fn following(g: &GameState, at: u32) -> bool {
    match (g.career.talents.get(at as usize), &g.career.cortex_auto) {
        (Some(saved), Some(list)) => {
            let picked = |e: &str, now: &str| {
                entry_node(now) == entry_node(e)
                    && content().cortex.node(entry_node(e)).is_some_and(|n| names_no_part(n, e))
            };
            let saved = &saved.setup.order;
            list.len() == saved.len() && saved.iter().zip(list).all(|(e, now)| e == now || picked(e, now))
        }
        _ => false,
    }
}

/// Why the loaded plan spends none of the points free in the build (598).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlanWait {
    /// Every talent and Theorem it lists is in the build.
    Complete,
    /// It waits for the player to pick a half of a "Pick one" (its `choose`).
    Choose { what: &'static str },
    /// It waits for a talent it doesn't list, the nearest the player can take toward its next: its name
    /// and effect.
    Take { talent: String },
    /// Only Theorems are left, and their Axioms aren't free.
    Axioms { theorem: String },
}

/// [`PlanWait`] of the loaded list, with a point free in the build and nothing it can take;
/// none otherwise.
pub fn plan_wait(r: &Rules, g: &GameState) -> Option<PlanWait> {
    let list = g.career.cortex_auto.as_ref()?;
    let build = target(g);
    if free_points(r, g) == 0 || next_take(g, list, build).is_some() {
        return None;
    }
    let c = &content().cortex;
    let left = unmet(list, build);
    let nodes: Vec<&'static CortexNode> = left.iter().filter_map(|e| c.node(entry_node(e))).collect();
    // A talent the list holds but can't take as written comes first, then the way to one shut.
    let unpicked = nodes.iter().find(|n| opens(build, n));
    let Some(n) = unpicked.copied().or_else(|| nodes.iter().find_map(|n| way_to(build, n))) else {
        return Some(match left.first() {
            Some(t) => PlanWait::Axioms { theorem: talent_name(t) },
            None => PlanWait::Complete,
        });
    };
    Some(match &n.choose {
        Some(what) => PlanWait::Choose { what },
        None => PlanWait::Take { talent: super::talent_and_effect(&n.id) },
    })
}

/// The nearest talent to `to` along the lines that is open in `setup` and not at full rank.
fn way_to(setup: &CortexSetup, to: &'static CortexNode) -> Option<&'static CortexNode> {
    let mut seen = BTreeSet::from([to.id.as_str()]);
    let mut ring = vec![to];
    while !ring.is_empty() {
        if let Some(n) = ring.iter().find(|n| opens(setup, n) && !full_in(setup, n)) {
            return Some(n);
        }
        ring = ring
            .iter()
            .flat_map(|n| n.near.iter())
            .filter(|id| seen.insert(id.as_str()))
            .filter_map(|id| content().cortex.node(id))
            .collect();
    }
    None
}

/// The loaded plan's name (598): the one it was loaded by, or for a list loaded before 598, that of
/// the saved setup with the same order.
pub fn plan_name(g: &GameState) -> Option<&str> {
    let at = |i: usize| following(g, i as u32).then(|| g.career.talents[i].name.as_str());
    g.career.cortex_auto_name.as_deref().or_else(|| (0..g.career.talents.len()).find_map(at))
}

/// The entries a saved setup lists (290): its talent ranks and Theorems, in its order.
pub fn listed(setup: &CortexSetup) -> u32 {
    setup.order.len() as u32
}

/// Loads a saved talent setup (290; 360: from the Talents library): a free respec into it.
/// Its ordered list becomes the plan (`cortex_auto`)
/// and the build is filled from it with the points earned, in order ([`fill`]). What the
/// active setup holds now and can take now does; a removal still waits for the retirement,
/// so a different build fills open slots now and swaps the rest then. From then on each
/// new point or Axiom goes to the list's first entry the build can take.
pub fn load_setup(r: &Rules, g: &mut GameState, at: u32) -> Result<(), String> {
    if let Some(e) = load_blocker(g, at) {
        return Err(e);
    }
    let saved = &g.career.talents[at as usize];
    g.career.cortex_auto_name = Some(saved.name.clone());
    g.career.cortex_auto = Some(saved.setup.order.clone());
    g.career.cortex_plan = Some(CortexSetup::default());
    g.career.cortex_plan_waits = false;
    promote(r, g);
    settle(g);
    Ok(())
}
