//! What a line that names the pack loop meets, now that the loop, its
//! verb and the node's flag for its file are out of mycelium: the
//! parser's refusal, before anything runs.

use std::process::Command;

// Our councils on the loop's leaving (000310 and 000311, 11 and 12
// December 2026): what the change promises a unit still naming
// either was held by no case. Each line here was refused at the
// parser before the loop left too, for what follows the name, so
// nothing runs where this is tried on that code: the words alone
// tell the two apart.
#[test]
fn a_line_naming_the_pack_loop_ends_at_the_parser() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for (line, says) in [
        (
            &["node", "--cordon"][..],
            "unexpected argument '--cordon' found",
        ),
        (
            &["pack", "--no-such-flag"][..],
            "unrecognized subcommand 'pack'",
        ),
    ] {
        let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .args(line)
            .env("HOME", dir.path())
            .env("XDG_RUNTIME_DIR", dir.path())
            .env("XDG_STATE_HOME", dir.path())
            // No socket of the session running the tests: the line is
            // to end before any is asked, and where it does not, it
            // asks none but what is in the folder made here.
            .env_remove("MYCELIUM_WORKER_SOCKET")
            .env_remove("AGENTS_RUNTIME_DIR")
            .output()
            .expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert_eq!(
            ran.status.code(),
            Some(64),
            "{line:?} ends as a line asked wrongly: {said}"
        );
        assert!(
            said.contains(says),
            "{line:?} is refused for the name itself: {said}"
        );
    }
}
