//! A list of the sessions, asked over and over. Every session's
//! harness and each of the person's views ask a node for all its
//! sessions again and again, and each answer copied every session the
//! node holds and wrote it as JSON anew: on a node of five hundred
//! sessions, a few of them its own machine's, 210 of 9,971 samples of
//! its processor in ten minutes. These hold a list to copying only
//! the sessions it lays a hold's uses on, and to saying the bytes a
//! list always said.

use super::*;

/// The machine the sessions skiff holds none of run on.
const ELSEWHERE: &str = "dory";

/// Skiff's node over `dir` as [`one_in_its_scope`] makes it, holding
/// besides its own `s-1` two sessions of dory's, `s-far-1` and
/// `s-far-2`; with it the store it reads, and the holder of its hold.
fn one_here_two_elsewhere(dir: &Path) -> (Shared<Memory>, Memory, Process) {
    let (store, holds) = (Memory::default(), holder());
    held_by(dir, "ab12", (holds.pid(), 7001), SINCE, &["pi"]);
    runs_in(dir, holds.pid(), &scope("ab12"));
    counted(dir, "ab12");
    store.start_here("s-1", says("s-1", "OAR001", 7001), true);
    store.start_elsewhere("s-far-1", ELSEWHERE, says("s-far-1", "OAR002", 7002));
    store.start_elsewhere("s-far-2", ELSEWHERE, says("s-far-2", "OAR003", 7003));
    (skiff_over(dir, &store), store, holds)
}

// A list lays what a hold's scope uses on a copy of its session,
// never on the session held, so it copied every session to lay it on
// the few of its own machine.
#[tokio::test]
async fn a_list_of_the_sessions_copies_none_another_machine_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, _holds) = one_here_two_elsewhere(dir.path());
    let all = listed(&skiff);
    assert_eq!(all.len(), 3, "skiff holds its own and dory's two");
    assert_eq!(
        all["s-far-1"]["machine"],
        json!(ELSEWHERE),
        "dory's are held as dory's"
    );

    let copies = copied(|| {
        let line = skiff.line(Request::Sessions).expect("the sessions' line");
        assert!(
            line.starts_with(br#"{"Ok":{"Sessions":["#),
            "a list of the sessions: {}",
            String::from_utf8_lossy(&line)
        );
    });
    assert_eq!(
        copies, 1,
        "the one session a hold's uses are laid on, and neither of dory's"
    );
}
