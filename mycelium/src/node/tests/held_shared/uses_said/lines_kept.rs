//! A list of the sessions, asked over and over. Every session's
//! harness and each of the person's views ask a node for all its
//! sessions again and again, and each answer copied every session the
//! node holds and wrote it as JSON anew: on a node of five hundred
//! sessions, a few of them its own machine's, 210 of 9,971 samples of
//! its processor in ten minutes. These hold a list to copying only
//! the sessions it lays a hold's uses on, to saying the bytes a list
//! always said, to writing anew only the sessions that moved, and to
//! letting go the line of a session it holds no more.

use std::sync::Weak;

use super::trees_said::{ENDED, cut, disk, kept, two_knowing_trees};
use super::*;
use crate::node::session_made::written::{KEPT, WRITTEN};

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

/// How many sessions a list of skiff's, asked on this thread, writes
/// as JSON.
fn written_by_a_list(skiff: &Shared<Memory>) -> usize {
    let before = WRITTEN.get();
    skiff.line(Request::Sessions).expect("the sessions' line");
    WRITTEN.get() - before
}

/// Has dory say `id` anew, titled `title`, and skiff read it.
fn retitled(skiff: &Shared<Memory>, store: &Memory, (id, address): (&str, &str), title: &str) {
    let mut said = says(id, address, 7003);
    said["title"] = json!(title);
    store.start_elsewhere(id, ELSEWHERE, said);
    skiff.read_sessions();
}

// A session that stands is the very one it was at the ask before,
// so a list asked again has nothing new to write of it: only the
// session of its own machine, whose hold's uses are read at each
// ask, and one that moved since.
#[tokio::test]
async fn a_list_of_the_sessions_asked_again_writes_only_those_that_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, _holds) = one_here_two_elsewhere(dir.path());

    assert_eq!(
        written_by_a_list(&skiff),
        3,
        "a list first asked writes skiff's own and dory's two"
    );
    assert_eq!(
        written_by_a_list(&skiff),
        1,
        "asked again, only skiff's own, which a hold's uses are laid on"
    );

    retitled(&skiff, &store, ("s-far-2", "OAR003"), "Bailing");
    assert_eq!(
        written_by_a_list(&skiff),
        2,
        "once one of dory's moved, that one and skiff's own"
    );
    assert_eq!(
        written_by_a_list(&skiff),
        1,
        "and asked once more, only skiff's own again"
    );
}

/// The session `id` as skiff holds it, held by nobody the more for
/// the asking.
fn as_held(skiff: &Shared<Memory>, id: &str) -> Weak<Session> {
    let held = skiff.lock().state.shared_sessions();
    let one = held.iter().find(|one| one.id == id);
    Arc::downgrade(one.expect("a session skiff holds"))
}

// A line is kept with the session it was written of, so it holds
// that session for as long as it is kept: the line of a session the
// node holds no more, as one that moved is held no more as it was,
// goes at the next list, and no list keeps a line it did not say
// from.
#[tokio::test]
async fn a_line_kept_of_a_session_is_let_go_at_the_list_after_it_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, _holds) = one_here_two_elsewhere(dir.path());
    skiff.line(Request::Sessions).expect("the sessions' line");
    assert_eq!(
        KEPT.get(),
        2,
        "a line for each of dory's two, and none for skiff's own"
    );
    let was = as_held(&skiff, "s-far-2");

    retitled(&skiff, &store, ("s-far-2", "OAR003"), "Bailing");
    let held_until = was.strong_count();
    assert!(
        held_until > 0,
        "the line kept of it holds the session as it was until a list is asked"
    );
    skiff.line(Request::Sessions).expect("the sessions' line");
    assert!(
        was.strong_count() < held_until,
        "the list after lets that line go: {} hold the session as it was, {held_until} before",
        was.strong_count()
    );
    assert_eq!(
        KEPT.get(),
        2,
        "and keeps a line for each of dory's two as they are, no more"
    );
}

/// The sessions' line as a list always said it: the answer made
/// whole, and all of it written as a line.
fn written_whole(skiff: &Shared<Memory>) -> Vec<u8> {
    let answer = Answer::from(skiff.answer(Request::Sessions));
    as_line(&answer).expect("the answer's line")
}

/// The sessions' line written whole, and as skiff's socket writes it,
/// with no reading of a hold made between the two. A reading says
/// when it was made and is kept a few seconds, so the line whole is
/// written before and after, and both are written again where a
/// reading came between.
fn both_ways(skiff: &Shared<Memory>) -> (String, String) {
    let text = |line: Vec<u8>| String::from_utf8(line).expect("a line of JSON");
    for _ in 0..8 {
        let whole = written_whole(skiff);
        let line = skiff.line(Request::Sessions).expect("the sessions' line");
        if whole == written_whole(skiff) {
            return (text(whole), text(line));
        }
    }
    panic!("a hold was read anew between two writings of one list, eight times over");
}

// A client reads a list by its bytes, and so does every program
// that asks one: whatever a list keeps of a session between asks,
// it says the bytes the answer written whole says, of a session of
// its own machine with what its hold uses and its trees hold, of
// one another machine holds, and of one that moved since.
#[tokio::test]
async fn a_list_of_the_sessions_says_byte_for_byte_what_its_answer_whole_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = two_knowing_trees(dir.path());
    cut(dir.path(), "trees/oar", &["s-1"]);
    let counted = disk(&dir.path().join("trees"), ENDED, &[("oar", 1000)]);
    let _looks = kept(dir.path(), &json!([counted]));
    let far = |id: &str, address: &str, title: &str| {
        let mut said = says(id, address, 7009);
        said["title"] = json!(title);
        skiff.store.start_elsewhere(id, ELSEWHERE, said);
        skiff.read_sessions();
    };
    far("s-far-1", "OAR003", "Rowing");
    far("s-far-2", "OAR004", "Rowing");

    let (whole, line) = both_ways(&skiff);
    assert_eq!(line, whole, "a list first asked");
    let said: Value = serde_json::from_str(&line).expect("a line of JSON");
    let rows = said["Ok"]["Sessions"].as_array().map_or(0, Vec::len);
    assert_eq!(rows, 4, "skiff's two and dory's two: {line}");
    assert_eq!(
        uses(&skiff, "s-1")["trees"]["bytes"],
        json!(1000),
        "with what a hold uses and its trees hold laid on skiff's own"
    );
    let (whole, again) = both_ways(&skiff);
    assert_eq!(again, whole, "the list asked again, nothing moved");

    far("s-far-2", "OAR004", "Bailing");
    let (whole, moved) = both_ways(&skiff);
    assert_eq!(moved, whole, "the list once a session of dory's moved");
    assert!(
        moved.contains("Bailing") && !line.contains("Bailing"),
        "and it says what that session says since: {moved}"
    );
}
