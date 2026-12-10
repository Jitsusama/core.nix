//! A room's word of a session on the room beside it
//! ([`super::shown_alone`]), said in one breath with the facts that
//! say which rooms it links. The node hears what an end says of its
//! sessions ahead of the facts that wait before it, so such a word
//! is weighed before those facts are heard. These hold which links
//! it is weighed by then: those of the facts it was said after, as
//! hearing them in their order would weigh it, and no others.
//! The first case is the one that failed; the rest held before it
//! was mended and hold what the mend must not lend.

use super::shown_alone::{Home, Room, home, names, tells};
use super::*;

/// The lines the log holds, past its first `before`, of tern's word
/// of `session`.
fn said_of(before: usize, session: &str) -> Vec<String> {
    let of = format!("tern told of {session} ");
    (crate::lines::said().into_iter().skip(before))
        .filter(|line| line.contains(&of))
        .collect()
}

/// Skiff's node linking tern, with wren, gull and heron workers in
/// its book, and tern, its link open and its first facts heard:
/// they say it links wren, and a word of wren's session is listed.
async fn tern_heard(dir: &Path, store: &Memory) -> (Home, Room) {
    let (skiff, mut rooms) = home(dir, store, &["tern"], &["wren", "gull", "heron"]);
    let mut tern = rooms.remove(0);
    tern.opens(&["wren"]).await;
    tern.says(&[tells("s-wren", "WRENAA", "wren")]).await;
    skiff.lists_one("s-wren").await;
    (skiff, tern)
}

/// Has tern say a word of a session on wren, which it has linked
/// since it opened, and returns once skiff lists it: an end's words
/// of its sessions are heard in the order it said them, so each
/// said before this one was weighed by then.
async fn marked(skiff: &Home, tern: &mut Room) {
    tern.says(&[tells("s-mark", "MARKAA", "wren")]).await;
    skiff.lists_one("s-mark").await;
}

// Home's log, 10 December 2026, said 640 times in 36 minutes of
// ten rooms that one «told of … as living on …, which it never
// said it links itself». By a read of the code, and no capture
// of a link: a room says which rooms it links, then who lives on
// them, and the node heard the second ahead of the first, so a
// word said in one breath with the facts that first name its room
// was weighed by the links heard before them and let go, its row
// in no list until the room said that session again.
#[tokio::test]
async fn one_said_in_a_breath_with_the_facts_that_first_name_its_room_is_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = [
        tern.links(&["wren", "gull"]),
        tells("s-gull", "GULLAA", "gull"),
    ];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    let said = said_of(before, "s-gull");
    assert!(said.is_empty(), "nothing of it is let go: {said:?}");
    let all = skiff.lists().await;
    assert!(names(&all, "s-gull"), "it is listed: {all:?}");
}

// The facts said ahead of a word lend it no room they don't name:
// one of a session on heron, said in a breath with facts that add
// gull, is let go in the words it is let go by when heard in turn.
#[tokio::test]
async fn one_said_in_a_breath_with_facts_that_name_another_room_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = [
        tern.links(&["wren", "gull"]),
        tells("s-heron", "HERONA", "heron"),
    ];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    let all = skiff.lists().await;
    assert!(!names(&all, "s-heron"), "it is listed nowhere: {all:?}");
    let said = said_of(before, "s-heron");
    assert_eq!(said.len(), 1, "and the log says so once: {said:?}");
    assert!(
        said[0].contains("as living on heron, which it never said it links itself"),
        "in the words of a room it never said it links: {said:?}"
    );
}

// Only an end's own facts say which rooms it links: facts it says
// under another machine's name are kept of no machine, and lend
// the word said after them nothing.
#[tokio::test]
async fn one_said_in_a_breath_with_facts_of_another_machines_name_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;

    let mut wrens = facts::measure("wren", &facts::Sources::nowhere());
    wrens.state = Readiness::Ready;
    wrens.links = vec!["gull".to_owned()];
    let breath = [
        link::Frame::Machine(Box::new(wrens)),
        tells("s-gull", "GULLAA", "gull"),
    ];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    let all = skiff.lists().await;
    assert!(!names(&all, "s-gull"), "it is listed nowhere: {all:?}");
}

// Facts say more rooms than an end keeps of them
// (`link::stubs::MOST`), and those past the cut are rooms the end
// never heard it links: a word of a session on one is let go,
// said in a breath with those facts as said after them.
#[tokio::test]
async fn one_said_in_a_breath_with_facts_that_name_its_room_past_the_cut_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;

    let mut many: Vec<String> = (0..link::stubs::MOST)
        .map(|nth| format!("room{nth:03}"))
        .collect();
    many[0] = "wren".to_owned();
    many.push("gull".to_owned());
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let breath = [tern.links(&many), tells("s-gull", "GULLAA", "gull")];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    let all = skiff.lists().await;
    assert!(!names(&all, "s-gull"), "it is listed nowhere: {all:?}");
}

// An end fallen behind keeps only the newest of the facts waiting,
// so of «links gull», a word of a session on gull and «links gull
// no more» in one breath, the first facts are never heard at all.
// Whatever the word was weighed by, the facts that are heard end
// it: the list comes to hold no row of gull's.
#[tokio::test]
async fn one_said_between_facts_that_name_its_room_and_facts_that_dont_is_listed_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;

    let breath = [
        tern.links(&["wren", "gull"]),
        tells("s-gull", "GULLAA", "gull"),
        tern.links(&["wren"]),
    ];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    skiff.lists_no_more("s-gull").await;
    let all = skiff.lists().await;
    assert!(
        names(&all, "s-wren") && names(&all, "s-mark"),
        "and the rows of the room it links still stand: {all:?}"
    );
}
