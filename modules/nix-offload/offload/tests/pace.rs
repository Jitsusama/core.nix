//! nix-offload standing in for the ssh a copy up's Nix starts (src/pace.rs):
//! what Nix writes reaches the real ssh whole and booked in the pace's
//! ledger, the real ssh runs with the copy's own `PATH` and none of the
//! stand-in's words, and the stand-in ends as ssh ended.

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

/// A real ssh that keeps what it was given, its words and what it was
/// run with beside it, and ends 7.
const REAL: &str = r#"#!/bin/sh
here=$(dirname "$0")
echo "$@" > "$here/words"
echo "${NIX_OFFLOAD_PACED_SSH:-none} $PATH" > "$here/ran-with"
cat > "$here/took"
exit 7
"#;

#[test]
fn the_stand_in_passes_a_copy_on_to_the_real_ssh_booked_and_ends_as_it_did() {
    let folder = tempfile::tempdir().expect("no folder for the real ssh");
    let runtime = tempfile::tempdir().expect("no runtime folder");
    let real = folder.path().join("real-ssh");
    fs::write(&real, REAL).expect("no real ssh written");
    fs::set_permissions(&real, fs::Permissions::from_mode(0o755)).expect("not made runnable");
    let paced = folder.path().join("paced");
    fs::create_dir(&paced).expect("no folder for the stand-in");
    let stand_in = paced.join("ssh");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_nix-offload"), &stand_in)
        .expect("no stand-in linked");
    let own_path = std::env::var("PATH").unwrap_or_default();
    let copied: Vec<u8> = (0..300_000)
        .map(|at| u8::try_from(at % 253).unwrap())
        .collect();
    let mut running = Command::new(&stand_in)
        .args(["-x", "builder", "nix-daemon", "--stdio"])
        .env("PATH", format!("{}:{own_path}", paced.display()))
        .env("NIX_OFFLOAD_PACED_SSH", &real)
        .env("NIX_OFFLOAD_PACED_PATH", &own_path)
        .env("NIX_OFFLOAD_PACE_PER_MINUTE", "6000000000")
        .env("XDG_RUNTIME_DIR", runtime.path())
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the stand-in didn't start");
    // Kept until how it ended is said, which tells why a write failed.
    let written = running
        .stdin
        .take()
        .expect("no way in to the stand-in")
        .write_all(&copied);
    let ended = running
        .wait_with_output()
        .expect("the stand-in wasn't waited on");
    assert_eq!(
        ended.status.code(),
        Some(7),
        "the stand-in didn't end as ssh did: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
    written.expect("the copy couldn't be written to the stand-in");
    assert!(
        fs::read(folder.path().join("took")).ok() == Some(copied),
        "the real ssh wasn't given the copy whole"
    );
    assert_eq!(
        fs::read_to_string(folder.path().join("words"))
            .ok()
            .as_deref(),
        Some("-x builder nix-daemon --stdio\n"),
        "the real ssh wasn't given the words Nix gave"
    );
    assert_eq!(
        fs::read_to_string(folder.path().join("ran-with")).ok(),
        Some(format!("none {own_path}\n")),
        "the real ssh ran with the stand-in's words or path"
    );
    assert!(
        runtime
            .path()
            .join("nix-offload-there/paced-ledger")
            .exists(),
        "the copy wasn't booked in the pace's ledger"
    );
}
