//! A login that names no folder its node could serve in, and what a
//! program started by one is told.

use std::env;

use super::{login_runtime, set};

/// Why a program of `realm` goes no further, where its login names no
/// folder a node could serve in: no runtime folder ([`login_runtime`])
/// and no `TMPDIR`, a variable that says no letters naming none. The
/// folder left is the temporary folder every account of the machine
/// shares, which another account may make first, so a node serves no
/// socket there and a command looks for none. A `node` is refused
/// whatever socket it names, since its held sessions and its record of
/// the networks reached lie in that folder too. Any other command is
/// refused unless it names its socket (`socket_named`), which it then
/// asks. None where a folder is named.
pub fn unplaced(realm: &str, node: bool, socket_named: bool) -> Option<String> {
    let named = login_runtime().is_some() || set(env::var_os("TMPDIR").as_ref()).is_some();
    match (named, node, socket_named) {
        (true, ..) | (false, false, true) => None,
        (false, true, _) => Some(format!(
            "no runtime folder is named for this login, so {realm}'s node serves no socket; \
             set XDG_RUNTIME_DIR to a folder only this account enters and start it again"
        )),
        (false, false, false) => Some(
            "no runtime folder is named for this login, so no node is looked for; set \
             XDG_RUNTIME_DIR to the folder its node serves in, or name its socket with \
             `--socket`"
                .to_owned(),
        ),
    }
}
