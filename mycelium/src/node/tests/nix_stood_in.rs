//! Stand-ins for nix beside a node's socket, for the tests of what a
//! node takes: the store they fetch into, and the build of it that
//! the node runs.

use super::*;

/// Stand-ins for nix beside the node on `socket`, in a folder that is
/// already there: its `nix-store` fetches every path, and its `nix`
/// finds every path signed but one naming `unsigned`, refused in
/// words of its own, and describes each as no content-addressed one,
/// its hash `sha256-AAAA`. Its store is made beside them.
pub(super) fn stand_in_nix(socket: &Path) -> PathBuf {
    crate::stand_in::program(&socket.with_file_name("nix-store"), "#!/bin/sh\n");
    crate::stand_in::program(
        &socket.with_file_name("nix"),
        "#!/bin/sh\ncase \"$*\" in *unsigned*) echo \"error: path '$6' is untrusted\" >&2; \
         exit 1;; path-info*) echo '[{\"narHash\":\"sha256-AAAA\"}]';; esac\n",
    );
    let store = socket.with_file_name("store");
    fs::create_dir(&store).expect("its store is made");
    // Its node runs a build of that store that says a revision, as
    // one must to take any: the program beside its socket names it.
    let ran = store.join("0123456789abcdfghijklmnpqrsvwxyz-ran-mycelium");
    fs::create_dir_all(ran.join("bin")).expect("the build its node runs");
    fs::create_dir_all(ran.join("share/mycelium")).expect("its revision's folder");
    fs::write(ran.join("share/mycelium/revision"), "999\n").expect("its revision");
    fs::write(ran.join("bin/mycelium"), "").expect("the program its node is");
    std::os::unix::fs::symlink(ran.join("bin/mycelium"), socket.with_file_name("mycelium"))
        .expect("its node runs that build");
    store
}
