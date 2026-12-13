//! The loadout library (the career's saved programs): save, load, rename, delete.

use crate::rules::Rules;
use crate::state::{slot_letter, GameState, Loadout};

/// A loadout name as kept: trimmed, not empty, at most `loadout_name_max`
/// characters.
fn loadout_name(r: &Rules, name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A loadout needs a name".to_string());
    }
    let max = r.p.programs.loadout_name_max;
    if name.chars().count() > max {
        return Err(format!("A loadout name is at most {max} characters"));
    }
    Ok(name.to_string())
}

fn loadout_mut(g: &mut GameState, loadout: u32) -> Result<&mut Loadout, String> {
    let n = g.career.library.len();
    g.career.library.get_mut(loadout as usize).ok_or_else(|| format!("Loadout {}: there are {n}", loadout + 1))
}

/// Saves a program's lines to the library: a new slot (`slot` `None`, while
/// fewer than `library_slots` are held) or over an existing one.
pub fn save_loadout(r: &Rules, g: &mut GameState, program: u32, slot: Option<u32>, name: &str) -> Result<(), String> {
    let name = loadout_name(r, name)?;
    let entries = g
        .run
        .programs
        .get(program as usize)
        .map(|p| p.entries.clone())
        .ok_or_else(|| format!("Program {}: there are {}", slot_letter(program), g.run.programs.len()))?;
    if entries.is_empty() {
        return Err(format!("Program {}: nothing to save", slot_letter(program)));
    }
    let variables = super::variables::named_in(g, &entries);
    match slot {
        None => {
            if g.career.library.len() >= r.p.programs.library_slots {
                return Err(format!("The library is full ({} loadouts)", r.p.programs.library_slots));
            }
            g.career.library.push(Loadout { name, entries, cortex: None, variables });
        }
        // Saving over a slot keeps its Cortex setup (`save_cortex` writes that).
        Some(i) => {
            let l = loadout_mut(g, i)?;
            l.name = name;
            l.entries = entries;
            l.variables = variables;
        }
    }
    Ok(())
}

/// Replaces a program's lines with a loadout's ([`super::set_program`]: what this run
/// hasn't unlocked yet loads, and is passed over free when run). Its variables the table
/// lacks join it first (328).
pub fn load_loadout(r: &Rules, g: &mut GameState, loadout: u32, program: u32) -> Result<(), String> {
    let l = loadout_mut(g, loadout)?.clone();
    super::variables::adopt(g, &l);
    super::set_program(r, g, program, &l.entries)
}

pub fn rename_loadout(r: &Rules, g: &mut GameState, loadout: u32, name: &str) -> Result<(), String> {
    let name = loadout_name(r, name)?;
    loadout_mut(g, loadout)?.name = name;
    Ok(())
}

/// Removes a loadout; later ones move up a slot.
pub fn delete_loadout(g: &mut GameState, loadout: u32) -> Result<(), String> {
    loadout_mut(g, loadout)?;
    g.career.library.remove(loadout as usize);
    // The startup program (293): cleared with its slot, moved up with a later one.
    g.career.startup = match g.career.startup {
        Some(s) if s == loadout => None,
        Some(s) if s > loadout => Some(s - 1),
        s => s,
    };
    Ok(())
}

/// Replaces the whole library with `library` (344: the web client's copy kept outside the
/// save, so it carries across games). Each name is checked as a save's; at most
/// `library_slots`. The startup mark stays on its slot while that slot is still held.
pub fn import_library(r: &Rules, g: &mut GameState, library: &[Loadout]) -> Result<(), String> {
    if library.len() > r.p.programs.library_slots {
        return Err(format!("The library is full ({} loadouts)", r.p.programs.library_slots));
    }
    let mut kept = Vec::with_capacity(library.len());
    for l in library {
        kept.push(Loadout { name: loadout_name(r, &l.name)?, ..l.clone() });
    }
    g.career.startup = g.career.startup.filter(|&s| (s as usize) < kept.len());
    g.career.library = kept;
    Ok(())
}

/// Marks a saved program as the startup program (`None`: none), which loads into the first
/// tab at every run's start (293). Needs Bootstrap.
pub fn set_startup(g: &mut GameState, loadout: Option<u32>) -> Result<(), String> {
    if !super::bootstrap_open(g) {
        return Err(format!("startup program: {}", super::BOOTSTRAP_LOCKED));
    }
    if let Some(l) = loadout {
        loadout_mut(g, l)?;
    }
    g.career.startup = loadout;
    Ok(())
}
