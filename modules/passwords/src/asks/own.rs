//! The rows a machine hides of its own, beside the fence's list: places
//! only it holds, which a list published for every machine can't name
//! (the passwords module's `alsoHidden`). They reach the daemon in its
//! settings, which the store holds, so no agent writes them.

use std::path::{Component, Path};

use super::words::MISHIDDEN;

/// The machine's own rows, as the list's `home` says its: each a path
/// from home, a folder's ending in `/`. One that is no path under home
/// refuses every ask, the journal naming it: an absolute path, a bare
/// `/` among them, one that climbs with `..` or opens with `./`, and an
/// empty row. Joined to home, such a row hides another place than the
/// one meant, or none, and the command would run with that one whole.
pub(super) fn rows(given: &[String]) -> Result<Vec<String>, &'static str> {
    for row in given {
        let under = !row.is_empty()
            && Path::new(row)
                .components()
                .all(|part| matches!(part, Component::Normal(_)));
        if !under {
            eprintln!("<3>passwords: this machine's own hidden row {row:?} is no path under home");
            return Err(MISHIDDEN);
        }
    }
    Ok(given.to_vec())
}
