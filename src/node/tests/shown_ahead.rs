//! A room's word of a session on the room beside it
//! ([`super::shown_alone`]), said in one breath with the facts that
//! say which rooms it links. The node hears what an end says of its
//! sessions ahead of the facts that wait before it, so such a word
//! is weighed before those facts are heard. These hold which links
//! it is weighed by then: those of the facts it was said after, as
//! hearing them in their order would weigh it, and no others.
//! The first case is the one that failed, and the last two failed
//! once it was mended; the rest held before each mend and hold what
//! neither must lend.

use super::shown_alone::{Home, Room, home, names, tells};
use super::*;
use crate::share::exchange::Say;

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

/// An ask for a file of a quest, which is a share: facts said after
/// one wait for it, and a word of a session passes both.
fn share() -> link::Frame {
    link::Frame::Share(Say::Want {
        quest: "QEST-20261126-SKIFF1".to_owned(),
        file: "README.md".to_owned(),
        at: None,
    })
}

/// Returns once the store keeps tern's machine as linking `links`
/// and no others: at once where it is kept so already, and else
/// once facts that say `links` and no others are heard. Each facts
/// a [`Room`] says are measured anew (`Room::links`) and say when,
/// so those measured at another instant differ from the last kept
/// and the record is written whole, as said
/// (`link::stubs::Written::more`): it holds the links of the last
/// facts heard. A case that waits for the links the record held
/// before its breath waits for nothing.
async fn terns_links_kept(store: &Memory, links: &[&str]) {
    let kept = async {
        loop {
            let terns = store.machines().into_iter().find(|one| one.name == "tern");
            let said: Vec<String> = terns.map(|tern| tern.links).unwrap_or_default();
            if said.len() == links.len() && links.iter().all(|one| said.iter().any(|it| it == one))
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("tern's facts are heard in time");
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
    let before = crate::lines::said().len();

    let mut wrens = facts::measure("wren", &facts::Sources::nowhere());
    wrens.state = Readiness::Ready;
    wrens.links = vec!["gull".to_owned()];
    let breath = [
        link::Frame::Machine(Box::new(wrens)),
        tells("s-gull", "GULLAA", "gull"),
        tells("s-near", "NEARAA", "wren"),
    ];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    let all = skiff.lists().await;
    assert!(!names(&all, "s-gull"), "it is listed nowhere: {all:?}");
    // Nor is a word said after such facts weighed by no links at
    // all: one of a session on wren, which tern linked before the
    // breath, is weighed by the links kept of tern and listed. That
    // shows only where the link draws the word with those facts
    // still waiting, as one write brings them; drawn apart, the
    // facts are refused in their turn and this passes whatever
    // weighs the word.
    assert!(names(&all, "s-near"), "one on wren is listed: {all:?}");
    let near = said_of(before, "s-near");
    assert!(near.is_empty(), "and nothing of it is let go: {near:?}");
    // Facts under another machine's name are refused before any
    // row is taken off the list, so a row they lent would stand:
    // the list is what says they lent none, and the log how the
    // word was let go.
    let said = said_of(before, "s-gull");
    assert_eq!(said.len(), 1, "and the log says so once: {said:?}");
    assert!(
        said[0].contains("as living on gull, which it never said it links itself"),
        "in the words of a room it never said it links: {said:?}"
    );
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
    let before = crate::lines::said().len();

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
    // Those facts, heard in their turn, take a row of a room past
    // the cut off the list whatever the word was weighed by: that
    // it was let go as it was weighed is what the log says.
    let said = said_of(before, "s-gull");
    assert_eq!(said.len(), 1, "and the log says so once: {said:?}");
    assert!(
        said[0].contains("as living on gull, which it never said it links itself"),
        "in the words of a room it never said it links: {said:?}"
    );
}

// An end fallen behind keeps only the newest of the facts waiting,
// so of «links gull», a word of a session on gull and «links gull
// no more» in one breath, the first facts are never heard at all.
// The word is weighed by the facts it was said after, so nothing
// says it was let go; the facts that are heard end it, and the
// list comes to hold no row of gull's.
#[tokio::test]
async fn one_said_between_facts_that_name_its_room_and_facts_that_dont_is_listed_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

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
    let said = said_of(before, "s-gull");
    assert!(
        said.is_empty(),
        "it was weighed by the facts said before it, not those after: {said:?}"
    );
}

// Of two facts said before a word, the last are the ones it was
// said after: «links gull», «links gull no more» and then a word
// of a session on gull is a word of a room the end links no more.
#[tokio::test]
async fn one_said_after_two_facts_is_weighed_by_the_last_of_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = [
        tern.links(&["wren", "gull"]),
        tern.links(&["wren"]),
        tells("s-gull", "GULLAA", "gull"),
    ];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    let said = said_of(before, "s-gull");
    assert_eq!(said.len(), 1, "the log says once it is let go: {said:?}");
    let all = skiff.lists().await;
    assert!(!names(&all, "s-gull"), "it is listed nowhere: {all:?}");
}

// A room says each session of the room beside it after the one
// `Machine` that names that room, so the words that pass those
// facts are many: each is weighed by them, not the first alone.
#[tokio::test]
async fn each_said_in_a_breath_after_the_facts_that_name_its_room_is_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = [
        tern.links(&["wren", "gull"]),
        tells("s-gull", "GULLAA", "gull"),
        tells("s-gull-2", "GULLBB", "gull"),
        tells("s-gull-3", "GULLCC", "gull"),
    ];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    let all = skiff.lists().await;
    for session in ["s-gull", "s-gull-2", "s-gull-3"] {
        assert!(names(&all, session), "{session} is listed: {all:?}");
        let said = said_of(before, session);
        assert!(said.is_empty(), "nothing of {session} is let go: {said:?}");
    }
}

// What the facts heard take off the list is no less for facts
// that wait: with «links wren», a share, «links wren and gull», a
// word of a session on gull and «links wren and heron» in one
// breath, the last facts are heard in the second's place, and
// once they are heard no row of gull's stands. The word itself was
// let go by nothing: it was listed by the facts it was said after,
// and its row went with the facts that name no gull.
#[tokio::test]
async fn one_whose_room_the_last_facts_heard_dont_name_is_listed_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = [
        tern.links(&["wren"]),
        share(),
        tern.links(&["wren", "gull"]),
        tells("s-gull", "GULLAA", "gull"),
        tern.links(&["wren", "heron"]),
    ];
    tern.breathes(&breath).await;
    terns_links_kept(&store, &["wren", "heron"]).await;

    let all = skiff.lists().await;
    assert!(!names(&all, "s-gull"), "it is listed no more: {all:?}");
    assert!(names(&all, "s-wren"), "wren's row stands: {all:?}");
    let said = said_of(before, "s-gull");
    assert!(
        said.is_empty(),
        "the word was weighed by the facts it was said after: {said:?}"
    );
}

// Facts an end says under another machine's name say nothing of
// what it links, heard or waiting: with a row of gull's listed,
// «links wren», a share and facts under wren's name that link gull
// in one breath leave the list no row of gull's.
#[tokio::test]
async fn facts_of_another_machines_name_that_wait_keep_no_row_the_facts_heard_take() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let links_both = tern.links(&["wren", "gull"]);
    tern.says(&[links_both, tells("s-gull", "GULLAA", "gull")])
        .await;
    skiff.lists_one("s-gull").await;

    let mut wrens = facts::measure("wren", &facts::Sources::nowhere());
    wrens.state = Readiness::Ready;
    wrens.links = vec!["gull".to_owned()];
    let breath = [
        tern.links(&["wren"]),
        share(),
        link::Frame::Machine(Box::new(wrens)),
    ];
    tern.breathes(&breath).await;

    skiff.lists_no_more("s-gull").await;
    let all = skiff.lists().await;
    assert!(names(&all, "s-wren"), "wren's row stands: {all:?}");
}

/// What moved of `session` since its room last said it whole: its
/// title, now `title`, as a room that takes patches is told it.
fn retitled(session: &str, title: &str) -> link::Frame {
    link::Frame::Patch {
        session: session.to_owned(),
        set: serde_json::Map::from_iter([("title".to_owned(), json!(title))]),
        unset: Vec::new(),
        leases: None,
        held: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
    }
}

// A room says a session whole once and what moved of it after, and
// both go ahead of the facts they were said after. The mend above
// weighed the whole word by those facts and what moved by the links
// heard before them, so of «links gull», a session on gull and its
// new title in one breath the first was listed and the second took
// its row off, said as let go: read of the code after the mend,
// and seen on no link. What moved is weighed as the whole word is.
#[tokio::test]
async fn what_moved_of_one_said_in_a_breath_with_the_facts_that_name_its_room_keeps_it_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = [
        tern.links(&["wren", "gull"]),
        tells("s-gull", "GULLAA", "gull"),
        retitled("s-gull", "Rows the lane"),
    ];
    tern.breathes(&breath).await;
    marked(&skiff, &mut tern).await;

    let said = said_of(before, "s-gull");
    assert!(said.is_empty(), "nothing of it is let go: {said:?}");
    let all = skiff.lists().await;
    let titled: Vec<_> = (all.iter().filter(|one| one.id == "s-gull"))
        .map(|one| one.title.as_deref())
        .collect();
    assert_eq!(
        titled,
        [Some("Rows the lane")],
        "it is listed as it now stands: {all:?}"
    );
}

// Facts wait for a share said before them, and a word of a session
// waits for neither. Of «links wren», a share, «links wren and gull»
// and a word of a session on gull in one breath, the word is heard
// first and listed by the facts it was said after, and then the
// first facts, which name no gull: they took its row off, and the
// facts that name gull, heard after the share, brought none back.
// Facts heard take no row of a room that facts of the same end,
// still waiting, name.
#[tokio::test]
async fn one_said_after_facts_that_wait_behind_a_share_stays_listed_through_the_facts_before_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = [
        tern.links(&["wren"]),
        share(),
        tern.links(&["wren", "gull"]),
        tells("s-gull", "GULLAA", "gull"),
    ];
    tern.breathes(&breath).await;
    terns_links_kept(&store, &["wren", "gull"]).await;

    let said = said_of(before, "s-gull");
    assert!(said.is_empty(), "nothing of it is let go: {said:?}");
    let all = skiff.lists().await;
    assert!(names(&all, "s-gull"), "it is listed still: {all:?}");
}

// The same, with two facts heard before the ones that name gull,
// a share after each: «links wren», a share, «links wren» again, a
// share, «links wren and gull» and a word of a session on gull in
// one breath. Each of the first two takes rows as it is heard, and
// the facts that name gull wait behind both: the row stands through
// each. The case above has one facts waiting when the first is
// heard, so a sweep lent the links of the first one waiting alone
// passed it.
#[tokio::test]
async fn one_said_after_facts_that_wait_behind_two_shares_stays_listed_through_each_before_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = [
        tern.links(&["wren"]),
        share(),
        tern.links(&["wren"]),
        share(),
        tern.links(&["wren", "gull"]),
        tells("s-gull", "GULLAA", "gull"),
    ];
    tern.breathes(&breath).await;
    terns_links_kept(&store, &["wren", "gull"]).await;

    let said = said_of(before, "s-gull");
    assert!(said.is_empty(), "nothing of it is let go: {said:?}");
    let all = skiff.lists().await;
    assert!(names(&all, "s-gull"), "it is listed still: {all:?}");
}

/// How many words of sessions [`those_said_before_facts_that_wait`]
/// says: more than a link hears ahead of facts before the facts
/// take their turn (sixteen, `HEARD_AHEAD_MOST` in `link`), so the
/// last of them are heard after the facts they were said after.
const SAID_PAST_THE_TURN: usize = 20;

/// A breath of «links wren», [`SAID_PAST_THE_TURN`] words of
/// sessions on gull, a share and «links wren and gull».
fn those_said_before_facts_that_wait(tern: &Room) -> Vec<link::Frame> {
    let words = (0..SAID_PAST_THE_TURN).map(|nth| {
        tells(
            &format!("s-gull-{nth:02}"),
            &format!("GULL{nth:02}"),
            "gull",
        )
    });
    std::iter::once(tern.links(&["wren"]))
        .chain(words)
        .chain([share(), tern.links(&["wren", "gull"])])
        .collect()
}

// Facts that wait lend a sweep the rooms they name, and a word
// nothing: one said before them is weighed by the facts it was
// said after, heard or passed. Of «links wren», twenty words of
// sessions on gull, a share and «links wren and gull» in one
// breath, the first sixteen words pass the first facts and the
// rest are heard after them, while the facts that name gull still
// wait behind the share: each is let go, and none is listed once
// those facts are heard.
#[tokio::test]
async fn those_said_before_facts_that_wait_are_lent_no_room_those_facts_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut tern) = tern_heard(dir.path(), &store).await;
    let before = crate::lines::said().len();

    let breath = those_said_before_facts_that_wait(&tern);
    tern.breathes(&breath).await;
    terns_links_kept(&store, &["wren", "gull"]).await;

    let all = skiff.lists().await;
    let listed: Vec<_> = (all.iter().map(|one| one.id.as_str()))
        .filter(|id| id.starts_with("s-gull-"))
        .collect();
    assert!(listed.is_empty(), "none of them is listed: {listed:?}");
    for nth in 0..SAID_PAST_THE_TURN {
        let said = said_of(before, &format!("s-gull-{nth:02}"));
        assert_eq!(said.len(), 1, "the log says once it is let go: {said:?}");
        assert!(
            said[0].contains("as living on gull, which it never said it links itself"),
            "in the words of a room it never said it links: {said:?}"
        );
    }
}
