//! What `mycelium holder` is told of the words each start of its
//! program runs within, and the words it makes of them.

use std::path::Path;

use mycelium::hold::launcher::Follows;
use mycelium::hold::start::login_shell;

/// The words a held program starts inside: a login shell, for a hold a
/// node starts, or none for a hold from a terminal, which has the
/// person's environment already. A node's names its realm's `kit`. Each
/// runs `within` its fence's launcher first, where it names one, so the
/// login shell's profile runs inside the fence too, as a run's does.
pub(super) fn held_through(
    within: &[String],
    login: bool,
    realm: &str,
    kit: Option<&Path>,
) -> Vec<String> {
    let mut through = within.to_vec();
    if login {
        through.extend(login_shell(realm, kit));
    }
    through
}

/// A fence's launcher, as the words a held program starts within.
#[derive(Debug, Clone)]
pub(super) struct Within(pub(super) Vec<String>);

/// The launcher `said` names, a JSON list of its words, the first a
/// program.
pub(super) fn within(said: &str) -> Result<Within, String> {
    let words: Vec<String> = serde_json::from_str(said)
        .map_err(|error| format!("{said:?} is no JSON list of words: {error}"))?;
    if words.first().is_none_or(String::is_empty) {
        return Err(format!("{said:?} names no launcher"));
    }
    Ok(Within(words))
}

/// Where a launcher is declared, as `said` says it in JSON: what the
/// node that begins a hold within one tells its holder beside the
/// launcher's words, which reads it there again as each start begins.
pub(super) fn follows(said: &str) -> Result<Follows, String> {
    serde_json::from_str(said)
        .map_err(|error| format!("{said:?} doesn't say where a launcher is declared: {error}"))
}
