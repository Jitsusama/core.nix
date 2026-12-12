//! Which log a process holds open, by the name the kernel gives it.
//!
//! A session's owner is proved, among the rest, by its process
//! holding the session's log open. The kernel names each file a
//! process holds open in the process's `fd` folder, as the process
//! sees it: one in a mount namespace of its own can hold a file of
//! its own making at the very path a session's log would lie at,
//! where the node sees no file at all. So a name counts as a log only
//! where a file lies at it as the node sees it.

use super::*;

// A process names a log of the session's in the logs' folder, and
// nothing lies there for the node: what a file made on a mount of
// the process's own, laid over that folder, reads as from outside.
#[test]
fn a_process_that_names_a_log_the_node_sees_no_file_at_owns_no_session_by_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    pi_runs(&socket, P7001, UNFENCED);
    holds_log(&socket, P7001, "s-own");
    let logs = fs::canonicalize(socket.with_file_name("sessions")).expect("its real path");
    let says = json!({"session": "s-own",
                      "owner": {"pid": P7001, "startTicks": started_at(P7001)}});
    let claims = [asker::Claim::of("s-own", &says).expect("it names its session")];
    let processes = Processes::Folder(procs_of(&socket));
    let proved = || asker::proved(&claims, &processes, &socket.with_file_name("hosts"), &logs);
    assert_eq!(
        proved(),
        Ok(vec![("s-own".to_owned(), P7001)]),
        "it owns the session while the log lies where it names it"
    );

    let log = logs
        .join("--home-joel--")
        .join("2026-11-15T17-00-00-000Z_s-own.jsonl");
    fs::remove_file(log).expect("the file goes, and the name the process gives stays");
    assert_eq!(
        proved(),
        Ok(Vec::new()),
        "a name with no file at it for the node proves nothing"
    );
}
