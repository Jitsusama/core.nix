//! The tests of how a start is kept that another machine's node
//! answered as a hold held on this one, which this node refuses: in
//! its book, under the name it was asked by, and on its log.

use super::far::{said_of, skiff_asking_tern};
use super::stood_asked::holds as held_here;
use super::*;

/// What the refusal of a hold held on skiff opens with.
const OPENS: &str = "tern answered its start as a hold held on skiff";

/// The lines of the book of starts kept in `dir`, oldest first.
fn book(dir: &Path) -> Vec<Value> {
    let kept = fs::read_to_string(dir.join("starts.jsonl")).expect("the book of its starts");
    kept.lines()
        .map(|line| serde_json::from_str(line).expect("a line of the book"))
        .collect()
}

/// What `skiff`'s node answers the start of `pi`, pinned to tern, that
/// the cell present on skiff asks under the name `once`.
async fn asked_under(skiff: &Shared<Memory>, once: &str) -> Reply {
    let asked = Start {
        work: work(vec![Need::Machine("tern".to_owned())]),
        once: Some(once.to_owned()),
        ..start_of_skiff()
    };
    let by = By::Agent(crate::declared::Kind::None);
    let cell = Some("s-asker".to_owned());
    skiff
        .counted((by, cell), asked, 0, Whither::Placed, None)
        .await
}

/// Skiff's node in `dir`, which holds 5e55aa01 itself and has refused
/// the start it asked of tern under `look-1`, tern's stand-in having
/// answered it as that hold. The stand-in answers one start more, as
/// 5e55aa02, and none after.
async fn skiff_that_refused(dir: &Path, store: &Memory) -> Shared<Memory> {
    let answers = ["5e55aa01", "5e55aa02"];
    let mut skiff = skiff_asking_tern(dir, store, &answers).await;
    skiff.held = dir.join("held");
    held_here(&skiff.held, "5e55aa01");
    let refused = asked_under(&skiff, "look-1").await;
    let why = refused.expect_err("a hold held here is none of tern's");
    assert!(why.starts_with(OPENS), "{why}");
    skiff
}

/// The hold of the start `skiff`'s node answers as begun when asked
/// under `look-1`.
async fn begun_under_the_name(skiff: &Shared<Memory>) -> String {
    let begun = asked_under(skiff, "look-1").await;
    let Ok(Response::Started(begun)) = begun else {
        panic!("a start asked under the name: {begun:?}");
    };
    begun.held
}

// Our council 000158 on the refusal (8 December 2026; F4, F8, F16,
// F21): its test showed that the book keeps nothing under the hold,
// which is as true of a start kept as one that began nothing, which
// spends none of its asker's hour, and of one kept nowhere. The node
// sorts which refusals it keeps as ones that began nothing by
// where each was to start and by its words, and a change there
// could move this one with every test green. It is kept as a hold
// that is no id is: as a
// start that failed, under no hold. This node lets the name it was
// asked by go, so one asked again under it is a start of its own and
// no asking of tern again, which the book would keep as such. The
// name is one this node holds starts by: asked a third time, it
// answers the start that began, where tern's stand-in answers none.
#[tokio::test]
async fn a_start_refused_as_a_hold_held_here_is_kept_as_failed_and_holds_no_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_that_refused(dir.path(), &store).await;
    let kept = book(dir.path());
    let [last] = &kept[..] else {
        panic!("the start is kept the once: {kept:?}");
    };
    assert_eq!(
        (last.get("held"), last.get("refused")),
        (None, None),
        "under no hold, and not as one that began nothing: {last}"
    );
    let failed = last["failed"].as_str();
    assert!(
        failed.is_some_and(|failed| failed.starts_with(OPENS)),
        "as one that failed, in the refusal's first words: {last}"
    );

    // Asked again under the name, it goes to tern, whose stand-in
    // answers its next hold whatever name it is sent.
    let again = begun_under_the_name(&skiff).await;
    assert_eq!(again, "5e55aa02", "tern was asked");
    let kept = book(dir.path());
    let [_, last] = &kept[..] else {
        panic!("each start is kept the once: {kept:?}");
    };
    assert_eq!(
        (last["held"].as_str(), last.get("again")),
        (Some("5e55aa02"), None),
        "a start of its own, and no asking again: {last}"
    );
    let joined = begun_under_the_name(&skiff).await;
    assert_eq!(joined, "5e55aa02", "the name now holds the one that began");
}

// The same council's other half: a start answered as begun on
// another machine is looked for a sprout's patience on, and said
// where no session of it was seen. The one refused is no start
// there to this node, so none of it is looked for; the start that
// began after it is, which shows the look was there to be made.
#[tokio::test]
async fn no_session_is_looked_for_of_a_start_refused_as_a_hold_held_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_that_refused(dir.path(), &store).await;
    assert_eq!(begun_under_the_name(&skiff).await, "5e55aa02");
    tokio::time::pause();
    tokio::time::sleep(SPROUT_PRESENT_WITHIN * 2).await;
    tokio::time::resume();
    let said = said_of("5e55aa02");
    let [line] = &said[..] else {
        panic!("the one begun is looked for, and said once: {said:?}");
    };
    assert!(line.contains("seen no session"), "the look's line: {line}");
    assert_eq!(
        said_of("5e55aa01"),
        Vec::<String>::new(),
        "no session of the one refused is awaited"
    );
}
