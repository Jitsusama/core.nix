//! A login that names no folder its node could serve in: what a
//! program started by one is told, and where a command that names its
//! socket then looks for what lies beside a node's socket.

use std::env;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::{login_runtime, set};

/// The folder of the socket a command named, kept where its login
/// names no folder of its own ([`unplaced`]).
static BESIDE: OnceLock<PathBuf> = OnceLock::new();

/// Why a program of `realm` goes no further, where its login names no
/// folder a node could serve in: no runtime folder ([`login_runtime`])
/// and no `TMPDIR`, a variable that says no letters naming none. The
/// folder left is the temporary folder every account of the machine
/// shares, which another account may make first, so a node serves no
/// socket there and a command looks for none. A `node` is refused
/// whatever socket it names, since its held sessions and its record of
/// the networks reached lie in that folder too. Any other command is
/// refused unless it names its `socket`, which it then asks, and the
/// folder that socket lies in is from then on the one every realm's
/// node is taken to serve in ([`left`]): the sessions held and the
/// other realms' sockets are looked for beside the socket it already
/// trusts, never in the shared folder. None where a folder is named.
pub fn unplaced(realm: &str, node: bool, socket: Option<&Path>) -> Option<String> {
    if login_runtime().is_some() || set(env::var_os("TMPDIR").as_ref()).is_some() {
        return None;
    }
    match socket.and_then(folder_of) {
        _ if node => Some(format!(
            "no runtime folder is named for this login, so {realm}'s node serves no socket; \
             set XDG_RUNTIME_DIR to a folder only this account enters and start it again"
        )),
        Some(folder) => {
            // Asked once, as a command starts, so nothing was kept before.
            let _ = BESIDE.set(folder);
            None
        }
        None => Some(
            "no runtime folder is named for this login, so no node is looked for; set \
             XDG_RUNTIME_DIR to the folder its node serves in, or name its socket with \
             `--socket`"
                .to_owned(),
        ),
    }
}

/// The folder `socket` lies in, whole from the root; none for a path
/// that lies in no folder, which names no socket.
fn folder_of(socket: &Path) -> Option<PathBuf> {
    std::path::absolute(socket)
        .ok()?
        .parent()
        .map(Path::to_owned)
}

/// The folder every realm's node serves in for a login that names no
/// runtime folder: the one a command's named socket lies in, where the
/// login names no temporary folder either ([`unplaced`]), else
/// `mycelium` under the temporary folder `TMPDIR` names.
pub(super) fn left() -> PathBuf {
    BESIDE
        .get()
        .cloned()
        .unwrap_or_else(|| env::temp_dir().join("mycelium"))
}
