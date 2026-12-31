//! The loadout library (the career's saved programs): save, load, rename, delete.

use crate::action::Action;
use crate::rules::Rules;
use crate::state::{slot_letter, Entry, GameState, Loadout, Program};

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

/// Saves a program's lines to the library: a new slot (`slot` `None`; 360: the library has
/// no cap) or over an existing one. A new save under a name the library holds replaces the
/// first loadout of that name in place (389), name included.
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
    let slot = slot.or_else(|| g.career.library.iter().position(|l| l.name == name).map(|i| i as u32));
    let wrote = match slot {
        None => {
            g.career.library.push(Loadout::new(name, entries));
            g.career.library.len() as u32 - 1
        }
        Some(i) => {
            let l = loadout_mut(g, i)?;
            l.name = name;
            l.entries = entries;
            i
        }
    };
    // (395) The tab's lines are saved now: a program's `load` may replace them. (402) The
    // slot written is the tab's source.
    let p = &mut g.run.programs[program as usize];
    p.mark_saved();
    p.source = Some(wrote);
    p.inline = false;
    super::variables::refresh(r, g);
    Ok(())
}

/// Replaces a program's lines with a loadout's ([`super::set_program`]: what this run
/// hasn't unlocked yet loads, and is passed over free when run). (524) The variables its `var` lines
/// declare are read with it. This is the Library's Load, which replaces whatever the tab holds; a
/// program's `load` line asks [`super::load_blocked`] first, and a run's start [`load_startup`].
pub fn load_loadout(r: &Rules, g: &mut GameState, loadout: u32, program: u32) -> Result<(), String> {
    let l = loadout_mut(g, loadout)?.clone();
    // (487) A line whose variable has another type here loads as text, red.
    let entries = super::placed(r, g, program, &l.entries, Some(loadout))?;
    super::put_entries(g, program, &entries)?;
    // (395) Loaded lines are saved ones. (402) The loadout is the tab's source.
    let p = &mut g.run.programs[program as usize];
    p.mark_saved();
    p.source = Some(loadout);
    p.inline = false;
    p.cleared.clear();
    super::variables::refresh(r, g);
    Ok(())
}

/// (564, 573) After each player action `a`, on the run's first day (day 0): the run counts as begun
/// on the startup program (`Run::startup_loaded`) once the first tab holds it with no Text draft over
/// it, whatever step left it so (a save over it, its edits undone, a load, a new startup mark),
/// compared as a run's start does ([`load_startup`]). Only a load into the first tab (a "New game
/// from…" start's, which the page sends, too) or a change of the mark takes that back: an edit, or
/// (570) a load into another tab, says nothing of what the run began on.
pub fn settle_start(r: &Rules, g: &mut GameState, a: &Action) {
    if g.run.day != 0 {
        return;
    }
    let holds = super::meta_open(g)
        && g.run.programs.first().is_some_and(|p| !p.draft)
        && g.career.startup.is_some_and(|l| super::holds_loadout(r, g, l, 0));
    if holds {
        g.run.startup_loaded = true;
    } else if matches!(a, Action::LoadLoadout { program: 0, .. } | Action::SetStartup { .. }) {
        g.run.startup_loaded = false;
    }
}

/// (573) On the run's first day, what still lets it count, from where the player stands
/// ([`settle_start`]): with a startup program marked, `save_over` (the first tab's unsaved edits
/// saved over it, or it loaded there) or `load`; with none, `mark` (the first tab holds a saved
/// program), `mark_load` (another one is saved), `save_mark` (the first tab's lines, nothing
/// saved yet) or `write` (no lines there either).
pub fn first_day_step(r: &Rules, g: &GameState) -> &'static str {
    let first = g.run.programs.first();
    if g.career.startup.is_some() {
        return if first.is_some_and(Program::unsaved) { "save_over" } else { "load" };
    }
    let draft = first.is_some_and(|p| p.draft);
    if !draft && (0..g.career.library.len() as u32).any(|l| super::holds_loadout(r, g, l, 0)) {
        "mark"
    } else if !g.career.library.is_empty() {
        "mark_load"
    } else if draft || first.is_some_and(|p| !p.entries.is_empty()) {
        "save_mark"
    } else {
        "write"
    }
}

/// (564) The first tab's unsaved edits would keep the startup program from loading over them at the
/// next run's start ([`load_startup`]).
pub fn startup_blocked(r: &Rules, g: &GameState) -> bool {
    g.run.programs.first().is_some_and(|p| {
        p.unsaved() && (p.draft || !g.career.startup.is_some_and(|l| super::holds_loadout(r, g, l, 0)))
    })
}

/// A run's start (293): the startup program, once one is marked and Metaprogramming owned, loads
/// into the first tab as a program's `load` line would (549): never over unsaved edits
/// ([`Program::unsaved`]), which stay and run, the tab's light saying so (`Program::startup_held`);
/// one whose lines are the startup program's all the same, with no Text draft over them, is not held back. One the
/// tab can't take (a malformed line) loads nothing. Then every tab's variables are read, the kept tabs' too.
pub fn load_startup(r: &Rules, g: &mut GameState) {
    if let Some(loadout) = g.career.startup.filter(|_| super::meta_open(g)) {
        if g.run.programs.first().is_some_and(Program::unsaved) {
            // The tab stays, so its variables are declared before its lines are compared.
            super::variables::refresh(r, g);
            if startup_blocked(r, g) {
                g.run.programs[0].startup_held = true;
            } else {
                super::interpreter::held_source(r, g, &super::Loading::Library(loadout), 0);
                g.run.startup_loaded = true;
            }
        } else {
            let mut h = g.clone();
            if load_loadout(r, &mut h, loadout, 0).is_ok() {
                h.run.startup_loaded = true;
                *g = h;
            }
        }
    }
    super::variables::refresh(r, g);
}

/// (410) Replaces a program's lines with inline lines (an inline `load {...} into` line),
/// checked as a Library load's are: saved lines (395), with no source, marked inline.
/// (491) No lines (`load {}`) clear the tab as an edit that empties it does (443, its undo
/// included) and free its processors.
pub fn load_inline(r: &Rules, g: &mut GameState, lines: &[Entry], program: u32) -> Result<(), String> {
    if lines.is_empty() {
        super::set_program(r, g, program, &[])?;
        return super::set_processors(g, program, 0);
    }
    let lines = &*super::placed(r, g, program, lines, None)?;
    super::put_entries(g, program, lines)?;
    let p = &mut g.run.programs[program as usize];
    p.mark_saved();
    p.source = None;
    p.inline = true;
    p.cleared.clear();
    super::variables::refresh(r, g);
    Ok(())
}

pub fn rename_loadout(r: &Rules, g: &mut GameState, loadout: u32, name: &str) -> Result<(), String> {
    let name = loadout_name(r, name)?;
    let was = std::mem::replace(&mut loadout_mut(g, loadout)?.name, name.clone());
    super::variables::renamed(g, &was, &name);
    // 524: other `load` lines may name it now.
    super::variables::refresh(r, g);
    Ok(())
}

/// Removes a loadout; later ones move up a slot.
pub fn delete_loadout(r: &Rules, g: &mut GameState, loadout: u32) -> Result<(), String> {
    loadout_mut(g, loadout)?;
    g.career.library.remove(loadout as usize);
    // The startup program (293): cleared with its slot, moved up with a later one.
    g.career.startup = match g.career.startup {
        Some(s) if s == loadout => None,
        Some(s) if s > loadout => Some(s - 1),
        s => s,
    };
    // (402) Each tab's source likewise, (443) its undoable clears' too.
    for source in g.run.programs.iter_mut().flat_map(Program::sources) {
        *source = match *source {
            Some(s) if s == loadout => None,
            Some(s) if s > loadout => Some(s - 1),
            s => s,
        };
    }
    super::variables::refresh(r, g);
    Ok(())
}

/// Replaces the whole library with `library` (344: the web client's copy kept outside the
/// save, so it carries across games). Each name is checked as a save's. The startup mark
/// stays on its slot while that slot is still held.
pub fn import_library(r: &Rules, g: &mut GameState, library: &[Loadout]) -> Result<(), String> {
    let mut kept = Vec::with_capacity(library.len());
    for l in library {
        kept.push(Loadout { name: loadout_name(r, &l.name)?, ..l.clone() });
    }
    g.career.startup = g.career.startup.filter(|&s| (s as usize) < kept.len());
    // (402) A tab's source follows its program by name into the new list, else is cleared.
    for source in g.run.programs.iter_mut().flat_map(Program::sources) {
        let name = source.and_then(|s| g.career.library.get(s as usize)).map(|l| l.name.clone());
        *source = name.and_then(|n| kept.iter().position(|l| l.name == n)).map(|i| i as u32);
    }
    g.career.library = kept;
    super::variables::refresh(r, g);
    Ok(())
}

/// Marks a saved program as the startup program (`None`: none), which loads into the first
/// tab at every run's start (293), unless the tab has unsaved edits (549). Needs Metaprogramming.
pub fn set_startup(g: &mut GameState, loadout: Option<u32>) -> Result<(), String> {
    if !super::meta_open(g) {
        return Err(format!("startup program: {}", super::META_LOCKED));
    }
    if let Some(l) = loadout {
        loadout_mut(g, l)?;
    }
    g.career.startup = loadout;
    Ok(())
}
