//! Saved talent setups (360; docs/rules/cortex.md): saved, renamed, deleted, imported and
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
    let slot = slot.or_else(|| setup_named(g, Some(&name)));
    match slot {
        None => g.career.talents.push(TalentSetup { name, setup }),
        Some(i) => *saved_mut(g, i)? = TalentSetup { name, setup },
    }
    Ok(())
}

pub fn rename_setup(r: &Rules, g: &mut GameState, at: u32, name: &str) -> Result<(), String> {
    let name = setup_name(r, name)?;
    saved_mut(g, at)?.name = name;
    Ok(())
}

/// Removes a saved setup; later ones move up. A plan loaded from it goes on (it is the
/// career's own list since the load).
pub fn delete_setup(g: &mut GameState, at: u32) -> Result<(), String> {
    saved_mut(g, at)?;
    g.career.talents.remove(at as usize);
    Ok(())
}

/// The first saved talent setup named `name` (360: `load talents "<name>"`).
pub fn setup_named(g: &GameState, name: Option<&str>) -> Option<u32> {
    let name = name?.trim();
    g.career.talents.iter().position(|t| t.name == name).map(|i| i as u32)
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
/// done): its list is the auto-spending's.
pub fn following(g: &GameState, at: u32) -> bool {
    match (g.career.talents.get(at as usize), &g.career.cortex_auto) {
        (Some(saved), Some(list)) => *list == saved.setup.order,
        _ => false,
    }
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
    let saved = &g.career.talents[at as usize].setup;
    g.career.cortex_auto = Some(saved.order.clone());
    g.career.cortex_plan = Some(CortexSetup::default());
    g.career.cortex_plan_waits = false;
    promote(r, g);
    settle(g);
    Ok(())
}
