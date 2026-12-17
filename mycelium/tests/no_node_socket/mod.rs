//! What a test of a session with no node socket stands on: a home
//! whose machine has a name, and the place a worker socket of
//! another account's would stand, for the command to read whose its
//! node is by.

use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

/// A home whose node, were there one, would go by `skiff`: the name
/// a node records for every command on its machine to read.
pub fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    let state = home.path().join("s/mycelium");
    fs::create_dir_all(&state).expect("the state folder");
    fs::write(state.join("machine"), "skiff\n").expect("the machine's name");
    home
}

/// Where a worker socket of another account's would stand: a name no
/// file bears, in a folder another account than the one running the
/// tests holds, which is how the command reads whose a socket that
/// isn't there is. The test's account can make no socket that is
/// another's, so none stands there.
pub fn anothers(home: &Path) -> PathBuf {
    let me = fs::metadata(home).expect("the home's facts").uid();
    let folder = ["/", "/nix/store", "/etc", "/usr"]
        .into_iter()
        .map(Path::new)
        .find(|folder| fs::metadata(folder).is_ok_and(|facts| facts.uid() != me));
    let Some(folder) = folder else {
        panic!(
            "account {me} holds each of /, /nix/store, /etc and /usr that is here, so no \
             folder stands for another account's: these cases run as an account that \
             isn't the system's own"
        )
    };
    folder.join("no-node-of-this-account.sock")
}
