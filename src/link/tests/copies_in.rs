//! The machine that keeps copies of the quests shared with this
//! machine, where it dials this one: a node told its name lets that
//! name in by the one link whose key's line says it keeps copies,
//! and keeps no record of it.
//!
//! The security seat's row on a room (10 December 2026): that
//! machine dials a room, let in by a line of the room's file of
//! keys, and the room's end kept what it said of its machine as a
//! machine ready for work, so a start asked on a room could be
//! placed on a machine that takes none, and what that machine said
//! of itself steered the room's placing. The leave-out goes by the
//! node's own start line and the key's line both: the link's word
//! alone is the word of whoever starts that end.

use super::*;

/// Tells `store` its node is told `name` is what the machine that
/// keeps copies says where it dials this node, as a node's store is
/// as it is opened.
pub(super) fn told_dials_in(store: &Memory, name: &str) {
    store.tell_copies_dial_in(Some(name));
}

/// The far end's halves of a pipe, and skiff's end of the link over
/// it.
pub(super) type Ends = (
    tokio::task::JoinHandle<io::Result<Ending>>,
    ReadHalf<DuplexStream>,
    WriteHalf<DuplexStream>,
);

/// What makes skiff's end of a link on a store, and a pipe to it.
type Linked<'made> = &'made dyn Fn(Memory) -> Ends;

/// Skiff's end of a link that came in by a key a hand pinned to
/// `far`, on `store`, started with the word that `far` keeps copies
/// of the quests shared with it where `keeps`.
fn skiff_keyed(store: Memory, far: &str, keeps: bool) -> Ends {
    let (near, far_end) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let proven = Proven {
        by: member("skiff"),
        far: far.to_owned(),
    };
    let skiff_end = tokio::spawn(async move {
        let end = connection(reading, writing);
        if keeps {
            run(store, &membership::KeepsCopies(proven), end, None, None).await
        } else {
            run(store, &proven, end, None, None).await
        }
    });
    let (far_reading, far_writing) = tokio::io::split(far_end);
    (skiff_end, far_reading, far_writing)
}

/// What `name` says its machine is, as measured now.
pub(super) fn machine_of(name: &str) -> Frame {
    Frame::Machine(Box::new(facts::measure(name, &facts::Sources::nowhere())))
}

/// The machines `store` holds a record of, by name.
fn machines_kept(store: &Memory) -> Vec<String> {
    (store.machines().into_iter()).map(|one| one.name).collect()
}

/// What skiff says over `ends` to a far end that says hello as
/// `said`, then its machine, and goes once skiff has said its own
/// or ended, by the kinds of its frames; and how skiff's end of the
/// link ended.
pub(super) async fn heard_of(ends: Ends, said: &str) -> (Vec<String>, io::Result<Ending>) {
    let (skiff_end, far_reading, mut far_writing) = ends;
    let hello = Frame::Hello(realm(said).hello());
    says(&mut far_writing, &[hello, machine_of(said)]).await;
    let mut lines = BufReader::new(far_reading).lines();
    // A link let in says this machine; one refused ends, which this
    // reads as the pipe's end.
    let mut heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    heard.extend(heard_until(&mut lines, |_| false).await);
    let kinds = (heard.iter())
        .map(|frame| tally::kind(frame).to_owned())
        .collect();
    (kinds, skiff_end.await.expect("skiff's end ran"))
}

#[tokio::test]
async fn a_machine_told_to_dial_in_and_let_in_by_its_keys_word_is_kept_in_no_record() {
    for left in [None, Some(Readiness::Ready), Some(Readiness::Unreachable)] {
        let skiff = Memory::default();
        told_dials_in(&skiff, "tern");
        if let Some(left) = left {
            let mut before = facts::measure("tern", &facts::Sources::nowhere());
            before.state = left;
            skiff
                .put_machine(&before)
                .expect("kept as an earlier link left it");
        }
        let said = crate::lines::said().len();
        let (kinds, ended) = heard_of(skiff_keyed(skiff.clone(), "tern", true), "tern").await;
        assert!(
            ended.is_ok() && kinds.iter().any(|kind| kind == "Machine"),
            "the link is let in and skiff says its machine: {kinds:?}, {ended:?}"
        );
        assert!(
            skiff.admitted_at("tern").is_some(),
            "let in under the name the node was told"
        );
        let kept = machines_kept(&skiff);
        assert!(
            !kept.iter().any(|name| name == "tern"),
            "no record of it is kept for placement or a carry to judge, one an earlier \
             link left ({left:?}) among them: {kept:?}"
        );
        let lines = crate::lines::said();
        let taken: Vec<&String> = (lines[said..].iter())
            .filter(|line| line.starts_with("the record an earlier link left of tern"))
            .collect();
        assert_eq!(
            taken.len(),
            usize::from(left.is_some()),
            "a record that was taken away is said once: {taken:?}"
        );
        assert!(
            (lines[said..].iter()).any(|line| {
                line.starts_with("tern is linked as the machine this node is told keeps copies")
            }),
            "and the log says what the link is let in as: {:?}",
            &lines[said..]
        );
    }
}

#[tokio::test]
async fn a_far_end_that_says_the_name_told_to_dial_in_is_let_in_by_its_keys_word_alone() {
    let plain = |store: Memory| skiff_over(store, |made| made, None);
    let keyed = |store: Memory| skiff_keyed(store, "tern", false);
    let other_letters = |store: Memory| skiff_keyed(store, "TERN", true);
    let another = |store: Memory| skiff_keyed(store, "osprey", true);
    let long = "n".repeat(5000);
    let lengthy = |store: Memory| skiff_keyed(store, &long, true);
    let ways: [(&str, Linked, &str, &str); 5] = [
        ("a plain dial", &plain, "tern", "let in by such a key alone"),
        (
            "a key with no word",
            &keyed,
            "tern",
            "let in by such a key alone",
        ),
        (
            "its key's word in other letters",
            &other_letters,
            "TERN",
            "letter for letter",
        ),
        (
            "the word given another name",
            &another,
            "osprey",
            "letter for letter",
        ),
        (
            "the word given a long name",
            &lengthy,
            &long,
            "letter for letter",
        ),
    ];
    for (way, linked, said, why) in ways {
        let skiff = Memory::default();
        told_dials_in(&skiff, "tern");
        let (kinds, ended) = heard_of(linked(skiff.clone()), said).await;
        assert_eq!(
            kinds,
            ["Hello"],
            "{way}: it is said skiff's hello and nothing more"
        );
        let refused = ended.err().map(|refused| refused.to_string());
        let refused = refused.unwrap_or_else(|| panic!("{way}: the link is refused"));
        assert!(
            refused.contains(why) && refused.contains("this node is told"),
            "{way}: saying why: {refused}"
        );
        assert!(
            refused.chars().count() < 1000,
            "{way}: in words no longer for the name the far end chose: {}",
            refused.chars().count()
        );
        assert_eq!(
            (skiff.admitted_at(said), skiff.admitted_at("tern")),
            (None, None),
            "{way}: no link is let in under either name"
        );
        assert!(
            machines_kept(&skiff).is_empty() && skiff.link_refused("tern").is_none(),
            "{way}: and nothing is kept under the name"
        );
    }
}

// The keeper of the link's code (10 December 2026): the word a link
// was started with is the word of whoever starts that end, so by
// itself it leaves no record out. A node told no name keeps what
// such a machine says of itself, as a node built before the name
// does.
#[tokio::test]
async fn a_machine_let_in_by_its_keys_word_at_a_node_told_no_name_is_kept_as_ever() {
    let skiff = Memory::default();
    let (kinds, ended) = heard_of(skiff_keyed(skiff.clone(), "tern", true), "tern").await;
    assert!(
        ended.is_ok() && kinds.iter().any(|kind| kind == "Machine"),
        "the link is let in: {kinds:?}, {ended:?}"
    );
    let kept = machines_kept(&skiff);
    assert_eq!(kept, ["tern"], "and a record of it is kept, as of any");
}

// A node that dials that machine itself is told its name by another
// word, and refuses the name by a key's line whatever the line says.
#[tokio::test]
async fn a_node_that_dials_the_machine_that_keeps_copies_refuses_its_name_by_a_keys_word() {
    let skiff = Memory::default();
    skiff.tell_copies(Some("tern"));
    let (kinds, ended) = heard_of(skiff_keyed(skiff.clone(), "tern", true), "tern").await;
    assert_eq!(kinds, ["Hello"], "it is said skiff's hello and no more");
    let refused = ended.err().map(|refused| refused.to_string());
    assert!(
        refused
            .as_deref()
            .is_some_and(|why| why.contains("which is reached by that dial alone")),
        "refused as by any way but its own dial: {refused:?}"
    );
    assert!(
        machines_kept(&skiff).is_empty(),
        "and nothing is kept of it"
    );
}

// Our council on that change (000067, four reviewers) and the
// lead's order of its rows: a record that can't be taken away as
// that machine's link is let in is left as it read. The write an
// end makes for a machine it reached wrote one left out of reach
// back as ready, by facts nothing then renews.
#[tokio::test]
async fn a_record_that_cant_be_taken_away_is_left_as_it_read_where_the_machine_dials_in() {
    let skiff = Memory::default();
    told_dials_in(&skiff, "tern");
    let mut before = facts::measure("tern", &facts::Sources::nowhere());
    before.state = Readiness::Unreachable;
    skiff
        .put_machine(&before)
        .expect("kept as an earlier link left it");
    skiff.fail_machine_removals(true);
    let said = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) = skiff_keyed(skiff.clone(), "tern", true);
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    let mut heard = BufReader::new(far_reading).lines();
    let heard = heard_until(&mut heard, |frame| matches!(frame, Frame::Machine(_))).await;
    assert!(
        matches!(heard.last(), Some(Frame::Machine(_))),
        "the link is let in all the same and skiff says its machine: {heard:?}"
    );
    // Read while the link stands: its end reads any record out of
    // reach again. The write this holds off ran before skiff first
    // said its machine, which is why it is read here; were it moved
    // later, this would want a later read.
    let kept: Vec<(String, Readiness)> = (skiff.machines().into_iter())
        .map(|one| (one.name, one.state))
        .collect();
    assert_eq!(
        kept,
        [("tern".to_owned(), Readiness::Unreachable)],
        "the record stands as it was left and is written back as ready by nothing"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    let logged = crate::lines::said();
    let unmoved: Vec<&String> = (logged[said..].iter())
        .filter(|line| line.starts_with("the record an earlier link left of tern can't be"))
        .collect();
    assert_eq!(unmoved.len(), 1, "and the log says so once: {unmoved:?}");
}

// The same council: a key whose line gives the word to another
// name, whose far end says the name this node is told, was passed
// where the name is asked and refused by the key's own check after
// it, which kept why under the told name on the word of a far end
// that is not that machine. It is refused where the name is asked,
// and nothing is kept or moved under the name.
#[tokio::test]
async fn a_key_given_the_word_for_another_name_is_refused_the_name_told_with_nothing_kept_under_it()
{
    let skiff = Memory::default();
    told_dials_in(&skiff, "tern");
    let mut before = facts::measure("tern", &facts::Sources::nowhere());
    before.state = Readiness::Stopped;
    skiff
        .put_machine(&before)
        .expect("kept as an earlier link left it");
    let (kinds, ended) = heard_of(skiff_keyed(skiff.clone(), "osprey", true), "tern").await;
    assert_eq!(kinds, ["Hello"], "it is said skiff's hello and no more");
    let refused = ended.err().map(|refused| refused.to_string());
    assert!(
        skiff.link_refused("tern").is_none(),
        "nothing is kept under the name told: {refused:?}"
    );
    assert!(
        (refused.as_deref()).is_some_and(|why| {
            why.contains("that key is pinned to osprey, which lets in no other name")
                && why.contains("this node is told")
        }),
        "refused where the name is asked, saying why: {refused:?}"
    );
    let kept: Vec<(String, Readiness)> = (skiff.machines().into_iter())
        .map(|one| (one.name, one.state))
        .collect();
    assert_eq!(
        (kept, skiff.admitted_at("tern")),
        (vec![("tern".to_owned(), Readiness::Stopped)], None),
        "nothing under the name is moved, and no link is let in under it"
    );
}

// Our council (000067): the name in other letters over a way that
// is not the word's key was refused by a fold of letters no test
// held; every such way said the name as the node was told it.
#[tokio::test]
async fn the_name_told_to_dial_in_is_refused_in_other_letters_over_a_way_without_the_word() {
    let plain = |store: Memory| skiff_over(store, |made| made, None);
    let keyed = |store: Memory| skiff_keyed(store, "Tern", false);
    let ways: [(&str, Linked, &str); 2] = [
        ("a plain dial", &plain, "TERN"),
        ("a key with no word", &keyed, "Tern"),
    ];
    for (way, linked, said) in ways {
        let skiff = Memory::default();
        told_dials_in(&skiff, "tern");
        let (kinds, ended) = heard_of(linked(skiff.clone()), said).await;
        assert_eq!(kinds, ["Hello"], "{way}: it is said skiff's hello alone");
        let refused = ended.err().map(|refused| refused.to_string());
        assert!(
            (refused.as_deref()).is_some_and(|why| why.contains("let in by such a key alone")),
            "{way}: {said} is refused as the name itself is: {refused:?}"
        );
        assert!(
            machines_kept(&skiff).is_empty() && skiff.admitted_at(said).is_none(),
            "{way}: and nothing is kept or let in under it"
        );
    }
}

// The tests' keeper and the writer both (10 December 2026): the
// name is asked ahead of all else a key's line holds its far end
// to, and asks the name the key is pinned to alone. That machine
// held off is refused after, by the hold, in the hold's own words,
// which its far end reads its hold by, kept under its own name.
#[tokio::test]
async fn the_machine_told_to_dial_in_and_held_off_is_refused_in_the_holds_own_words() {
    let skiff = Memory::default();
    told_dials_in(&skiff, "tern");
    let holds = tempfile::tempdir().expect("a folder of holds");
    let held = membership::HeldOff(holds.path().to_owned());
    let now = jiff::Timestamp::now();
    held.hold("tern", 5, now).expect("tern is held off");
    let (near, far_end) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let proven = Proven {
        by: member("skiff"),
        far: "tern".to_owned(),
    };
    let keyed = membership::Holding::new(membership::KeepsCopies(proven), held);
    let store = skiff.clone();
    let skiff_end = tokio::spawn(async move {
        let end = connection(reading, writing);
        run(store, &keyed, end, None, None).await
    });
    let (far_reading, far_writing) = tokio::io::split(far_end);
    let (kinds, ended) = heard_of((skiff_end, far_reading, far_writing), "tern").await;
    assert_eq!(kinds, ["Hello"], "it is said skiff's hello and no more");
    assert!(ended.is_err(), "and the link is refused: {ended:?}");
    let kept = skiff.link_refused("tern");
    let until =
        (kept.as_deref()).and_then(|why| membership::held_off_until(why, "tern", "skiff", now));
    assert!(
        until.is_some(),
        "refused by its hold, in the words a machine held off reads, kept under its name: \
         {kept:?}"
    );
}

// The link keeper's row and our council's (000070): a key whose
// line has the word and that names no machine it is pinned to was
// let in under the name told, since only a key pinned to another
// name was refused it. No membership says the two apart today;
// one that came to would let any far end in under the name. It
// is refused.
#[test]
fn a_key_with_the_word_that_names_no_machine_it_is_pinned_to_is_refused_the_name_told() {
    let skiff = Memory::default();
    told_dials_in(&skiff, "tern");
    let refused = copies::its_own_way_alone(&skiff, "tern", (true, None));
    assert!(
        refused.as_ref().is_err_and(|why| {
            why.contains("that key is pinned to no name")
                && why.contains("this node is told that tern")
        }),
        "a key that names no machine lets in no name: {refused:?}"
    );
    assert_eq!(
        copies::its_own_way_alone(&skiff, "tern", (true, Some("tern"))),
        Ok(()),
        "and one pinned to the name is let in, as it was"
    );
}

// Our council (000070): the name a key is pinned to is compared
// letter for letter and said no longer than a name may be, and no
// test held either.
#[test]
fn a_key_pinned_to_the_name_in_other_letters_is_refused_it_and_a_long_name_is_said_cut() {
    let skiff = Memory::default();
    told_dials_in(&skiff, "tern");
    let other = copies::its_own_way_alone(&skiff, "tern", (true, Some("Tern")));
    assert!(
        other.as_ref().is_err_and(|why| {
            why.contains("that key is pinned to Tern, which lets in no other name")
        }),
        "the name in other letters is another name: {other:?}"
    );
    let long = "o".repeat(5000);
    let cut = copies::its_own_way_alone(&skiff, "tern", (true, Some(&long)))
        .expect_err("a key pinned to another name");
    let most = store::folders::COPIES_NAME_MOST;
    assert!(
        cut.contains(&format!("pinned to {}, which", "o".repeat(most))),
        "the key's name is said to its first {most} letters, of {} in the refusal",
        cut.chars().count()
    );
}
