//! The tests of what a node takes of the tokens a machine beside it
//! feeds it: written only where its link's end marked the hand as a
//! proved machine beside's, only until the machine it borrows from
//! hands it anything, and ended by that machine's hands from then on.
//! Each hand is read off the wire, as an end from before this says it.

use super::*;

/// When each token here runs out, in seconds since the epoch.
const UNTIL: i64 = 4_000_000_000;

/// Skiff's node, borrowing from `lender` and writing what it is fed
/// into `folder`.
fn skiff(lender: Option<&str>, folder: &Path) -> Shared<Memory> {
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let given = Given {
        lends_from: lender.map(str::to_owned),
        feeds_to: Some(folder.to_owned().into()),
        ..bare("/nowhere/steer".into(), None)
    };
    let node = (membership.hello(), "/nowhere/node".into());
    Shared::of(Memory::default(), node, given, to_dial).0
}

/// A hand of no lend that feeds each `(name, token)` of `feeds`, its
/// lend marked as what a machine beside passes on where `beside`.
fn feeding(beside: bool, feeds: &[(&str, &str)]) -> crate::lend::Hands {
    let mut lend = json!({"vms": [], "budgets": {}});
    if beside {
        lend["passed_on"] = json!(true);
    }
    let feeds: Vec<Value> = feeds
        .iter()
        .map(|(name, token)| json!({"name": name, "token": token, "until": UNTIL}))
        .collect();
    serde_json::from_value(json!({"lend": lend, "key": "", "feeds": feeds})).expect("a hand")
}

/// The token written as `name` in `folder`, if one is.
fn written(folder: &Path, name: &str) -> Option<String> {
    fs::read_to_string(folder.join(name)).ok()
}

#[test]
fn what_a_machine_beside_passes_on_is_written_until_its_lender_hands_and_never_after() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let alone = skiff(None, folder.path());
    let fed = feeding(true, &[("forge", "planted-token")]);
    assert_eq!(alone.take_hands("kestrel", fed), Ok(Response::Handed));
    let shared = skiff(Some("osprey"), folder.path());
    let unmarked = feeding(false, &[("forge", "planted-token")]);
    assert_eq!(shared.take_hands("kestrel", unmarked), Ok(Response::Handed));
    assert_eq!(
        written(folder.path(), "forge"),
        None,
        "a node that borrows from none, and a hand no link's end marked, write nothing"
    );
    let beside = feeding(true, &[("forge", "beside-token")]);
    assert_eq!(shared.take_hands("kestrel", beside), Ok(Response::Handed));
    assert_eq!(
        written(folder.path(), "forge").as_deref(),
        Some("beside-token"),
        "what a proved machine beside feeds is written before osprey hands anything"
    );
    let record = fs::read(folder.path().join(".mycelium-feeds.json")).expect("its record");
    let record: Value = serde_json::from_slice(&record).expect("a record");
    assert_eq!(record["forge"], json!(UNTIL), "ending when its lender said");
    let lenders = feeding(false, &[("forge", "lenders-token")]);
    assert_eq!(shared.take_hands("osprey", lenders), Ok(Response::Handed));
    assert_eq!(
        written(folder.path(), "forge").as_deref(),
        Some("lenders-token"),
        "osprey's first hand puts its own in its place"
    );
    let again = feeding(true, &[("forge", "beside-again-token")]);
    assert_eq!(shared.take_hands("kestrel", again), Ok(Response::Handed));
    assert_eq!(
        written(folder.path(), "forge").as_deref(),
        Some("lenders-token"),
        "and from then on a machine beside passes nothing on to it"
    );
    let log = crate::lines::said();
    assert!(
        log.iter().all(|line| !line.contains("-token")),
        "no line of the log holds a token: {log:?}"
    );
}

#[test]
fn its_lenders_first_hand_ends_what_a_machine_beside_passed_on_that_it_feeds_none_of() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff(Some("osprey"), folder.path());
    let beside = feeding(true, &[("forge", "beside"), ("atoll", "beside")]);
    assert_eq!(shared.take_hands("kestrel", beside), Ok(Response::Handed));
    assert_eq!(
        (
            written(folder.path(), "forge"),
            written(folder.path(), "atoll")
        ),
        (Some("beside".to_owned()), Some("beside".to_owned())),
        "both a machine beside passed on are written"
    );
    let lenders = feeding(false, &[("forge", "lenders")]);
    assert_eq!(shared.take_hands("osprey", lenders), Ok(Response::Handed));
    assert_eq!(
        (
            written(folder.path(), "forge"),
            written(folder.path(), "atoll")
        ),
        (Some("lenders".to_owned()), None),
        "osprey's first hand leaves only what osprey feeds"
    );
}

#[test]
fn a_take_back_that_carries_none_takes_away_what_a_machine_beside_passed_on() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff(Some("osprey"), folder.path());
    let beside = feeding(true, &[("forge", "beside")]);
    assert_eq!(shared.take_hands("kestrel", beside), Ok(Response::Handed));
    assert_eq!(
        written(folder.path(), "forge").as_deref(),
        Some("beside"),
        "what a machine beside passed on is written"
    );
    let cut = feeding(false, &[]);
    assert_eq!(shared.take_hands("osprey", cut), Ok(Response::Handed));
    assert_eq!(
        written(folder.path(), "forge"),
        None,
        "and osprey's take-back that carries none takes it away"
    );
}
