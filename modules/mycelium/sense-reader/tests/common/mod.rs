//! What the reader's tests share: how a stand-in is put where a child
//! of the test runs it.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Makes `script` a stand-in at `path`, copied into place by `cp` so this
/// process never holds it open for writing. The cases run on threads, and
/// a child one of them forks keeps every file open here until it runs its
/// own program; a stand-in run meanwhile is refused as busy (ETXTBSY),
/// which read as a node that didn't answer on a loaded machine.
pub fn executable(path: &Path, script: &str) {
    let aside = path.with_extension("written");
    fs::write(&aside, script).expect("the stand-in is written aside");
    let copying = std::process::Command::new("cp")
        .arg(&aside)
        .arg(path)
        .status()
        .expect("cp runs");
    assert!(
        copying.success(),
        "cp put no stand-in at {}",
        path.display()
    );
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("it is made to run");
}
