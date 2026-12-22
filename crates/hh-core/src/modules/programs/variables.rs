//! (328) Program variables (docs/rules/programs-variables.md): named numbers shared by every
//! program tab. The career keeps each one's initial value (`Career.variables`, the
//! Variables panel's table); every run starts its current values (`Run.variables`) from
//! them; a `SET` line changes a current value. Opened for the career by the Fringe
//! Institute's first completion (the career flag [`VARIABLES_FLAG`]), and by Cheats.

use std::collections::BTreeMap;

use crate::content::content;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{Entry, GameState};

/// The career flag that opens variables (the Fringe Institute's `career_flag` reward).
pub const VARIABLES_FLAG: &str = "program_variables";

/// Why a line using a variable waits.
pub const VARIABLES_LOCKED: &str = "variables open with the Fringe Institute";

/// Variables are open for this career.
pub fn open(g: &GameState) -> bool {
    g.career.flags.contains(VARIABLES_FLAG)
}

/// A name a variable may take: ALL CAPS, digits and underscores, a capital first, at least
/// two characters (one capital letter is a program tab's), at most `variable_name_max`.
pub fn name_ok(r: &Rules, name: &str) -> Result<(), String> {
    let max = r.p.programs.variable_name_max;
    if !well_formed(name) {
        return Err(format!(
            "{name:?}: a variable's name is capital letters, digits and underscores, starting with a letter, \
             at least two characters"
        ));
    }
    if name.chars().count() > max {
        return Err(format!("{name:?}: a variable's name is at most {max} characters"));
    }
    // 446: `max` ends a `fund` line. Refused here alone, so a table that already holds one
    // still reads its lines.
    if !not_a_game_word(name) || name == "MAX" {
        return Err(format!("{name:?} is already a name in the game"));
    }
    Ok(())
}

/// The form alone (the text form's reader, with no rules at hand): `[A-Z][A-Z0-9_]+`.
pub fn well_formed(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_uppercase())
        && name.len() >= 2
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Neither a content row's name ([`names_content`]) nor a word the text form reads in a
/// number's place: a reading (`DAY`, `YEAR`) or `ALL`. A variable must be one, so a line
/// naming it never reads two ways.
pub fn not_a_game_word(name: &str) -> bool {
    let lower = name.to_lowercase().replace('_', " ");
    !names_content(name) && lower != "all" && !crate::program_text::reads_as_reading(&lower)
}

/// A content row's id or name, any case (`AEGIS`): a variable may not take it, so a line
/// naming the row never reads as a variable.
pub fn names_content(name: &str) -> bool {
    let c = content();
    let lower = name.to_lowercase();
    let hit = |id: &str, n: &str| id.to_lowercase() == lower || n.to_lowercase() == lower;
    c.commands.iter().any(|x| hit(&x.id, &x.name))
        || c.buildings.iter().any(|x| hit(&x.id, &x.name))
        || c.resources.iter().any(|x| hit(&x.id, &x.name))
        || c.research.iter().any(|x| hit(&x.id, &x.name))
        || c.projects.iter().any(|x| hit(&x.id, &x.name))
        || c.earth_tech_tracks.iter().any(|x| hit(&x.id, &x.name))
}

/// The variable is in the table.
pub fn known(g: &GameState, name: &str) -> bool {
    g.career.variables.contains_key(name)
}

/// A variable's current value (0 for one not in the run's table).
pub fn value(g: &GameState, name: &str) -> Fx {
    g.run.variables.get(name).copied().unwrap_or(Fx::ZERO)
}

/// A variable's current value as a count: whole, at least 0.
pub fn count(g: &GameState, name: &str) -> u32 {
    u32::try_from(value(g, name).floor_int().max(0)).unwrap_or(u32::MAX)
}

/// Adds a variable to the table or sets its initial value (the Variables panel's edit, a
/// text header line); its current value takes the new initial value at once.
pub fn set_variable(r: &Rules, g: &mut GameState, name: &str, value: Fx) -> Result<(), String> {
    if !known(g, name) {
        name_ok(r, name)?;
        let most = r.p.programs.variable_max;
        if g.career.variables.len() >= most {
            return Err(format!("at most {most} variables"));
        }
    }
    g.career.variables.insert(name.to_string(), value);
    g.run.variables.insert(name.to_string(), value);
    Ok(())
}

/// Removes a variable from the table: refused while a program line names it.
pub fn remove_variable(g: &mut GameState, name: &str) -> Result<(), String> {
    if !known(g, name) {
        return Err(format!("no variable {name}"));
    }
    for (i, p) in g.run.programs.iter().enumerate() {
        if let Some(n) = p.entries.iter().position(|e| e.variables().contains(&name)) {
            return Err(format!("{name} is used by Program {}, line {}", crate::state::slot_letter(i as u32), n + 1));
        }
    }
    g.career.variables.remove(name);
    g.run.variables.remove(name);
    Ok(())
}

/// A run's start: every current value from its initial value.
pub fn start_run(g: &mut GameState) {
    g.run.variables = g.career.variables.clone();
}

/// The initial values of the variables `entries` name, from the table (a saved program
/// keeps them beside its lines).
pub fn named_in(g: &GameState, entries: &[Entry]) -> BTreeMap<String, Fx> {
    entries
        .iter()
        .flat_map(|e| e.variables())
        .filter_map(|n| g.career.variables.get(n).map(|v| (n.to_string(), *v)))
        .collect()
}

/// A saved program's variables that the table lacks join it (never overwriting one it
/// has), past the table's size limit too: a loaded program's lines must name known ones.
pub fn adopt(g: &mut GameState, variables: &BTreeMap<String, Fx>) {
    for (n, v) in variables {
        if !known(g, n) {
            g.career.variables.insert(n.clone(), *v);
            g.run.variables.insert(n.clone(), *v);
        }
    }
}
