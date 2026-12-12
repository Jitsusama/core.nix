//! Who a lent machine's node may name as the starter of a hold of its
//! own, as the machine that hears it keeps the word.
//!
//! A lent machine's node is whoever runs on it, so its word of a
//! starter is no book's. Until 11 December 2026 none of it was kept,
//! and a lane a session of that machine sprouted there read at home as
//! started by nobody: its starter could be told nothing of it. The
//! word is kept unless this machine's own rows show the address on
//! another machine than the one that said it, this machine's own
//! sessions among them: so such a machine speaks for its own sessions,
//! and for one nothing here has heard of yet, and never names a
//! session of this machine's or of another's.

use super::*;

/// Skiff's end of a link that hears tern as a worker, on `skiff`, and
/// the far end's writing half.
fn hears_tern_lent(
    skiff: &Memory,
) -> (
    tokio::task::JoinHandle<io::Result<Ending>>,
    ReadHalf<DuplexStream>,
    WriteHalf<DuplexStream>,
) {
    skiff_over(
        skiff.clone(),
        |connection| Connection {
            worker: true,
            ..connection
        },
        None,
    )
}

/// Tern's hello and what it has, living as `living`, then `frames`.
async fn tern_says(writing: &mut WriteHalf<DuplexStream>, living: &[&str], frames: &[Frame]) {
    let opening = [
        Frame::Hello(realm("tern").hello()),
        Frame::Have {
            messages: Vec::new(),
            living: Some(living.iter().map(|&one| one.to_owned()).collect()),
        },
    ];
    says(writing, &opening).await;
    says(writing, frames).await;
}

/// The presence of `session`, in no hold, going by `address`.
fn addressed(session: &str, address: &str) -> Frame {
    Frame::Presence {
        session: session.to_owned(),
        body: json!({"session": session, "addresses": [address], "groups": []}),
        leases: None,
        held: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
    }
}

/// The log's lines since `before` that say a starter wasn't kept.
fn unkept_said(before: usize) -> Vec<String> {
    let said = crate::lines::said().into_iter().skip(before);
    said.filter(|line| line.contains("so its word of who started it is not kept"))
        .collect()
}

// A session of the lent machine sprouts a lane there: that machine's
// node says the lane's starter, and its own presence shows the address
// on that machine alone, so the word is kept.
#[tokio::test]
async fn a_lent_machine_names_a_session_of_its_own_as_its_lanes_starter() {
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(
        &mut far_writing,
        &["seat", "lane"],
        &[
            addressed("seat", "OAR001"),
            started("lane", true, Some("OAR001")),
        ],
    )
    .await;
    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        starter_kept(&skiff, "lane"),
        json!("OAR001"),
        "the address is shown on tern alone, so tern's word of it is kept"
    );
}

// The lane's presence may come before its starter's, or its starter
// may be a cell with no session yet: an address shown nowhere is one
// this machine has not heard of, and the word is kept.
#[tokio::test]
async fn a_lent_machine_names_a_starter_shown_nowhere_yet() {
    let skiff = Memory::default();
    skiff.start_here(
        "home",
        json!({"session": "home", "addresses": ["HOME01"], "groups": []}),
        true,
    );
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(
        &mut far_writing,
        &["lane"],
        &[started("lane", true, Some("OAR001"))],
    )
    .await;
    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        starter_kept(&skiff, "lane"),
        json!("OAR001"),
        "no row shows the address, so tern's word of it is kept"
    );
}

// What is dropped is said, once for a link however many it drops, with
// the address, so a starter that reads as nobody can be told from one
// never said.
#[tokio::test]
async fn a_starter_not_kept_of_a_lent_machine_is_said_once_a_link() {
    let skiff = Memory::default();
    skiff.start_here(
        "home",
        json!({"session": "home", "addresses": ["HOME01"], "groups": []}),
        true,
    );
    let before = crate::lines::said().len();
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(
        &mut far_writing,
        &["lane", "other"],
        &[
            started("lane", true, Some("HOME01")),
            started("other", true, Some("home01")),
        ],
    )
    .await;
    until(&skiff, |store| store.presences().len() == 3).await;
    assert_eq!(
        unkept_said(before),
        [
            "tern says HOME01 started held-lane there, and this machine's rows show \
             that address on another machine than tern, so its word of who started it \
             is not kept: a lent machine's node speaks for its own sessions alone; \
             said once while this link stands"
        ],
        "once for the two, naming the first"
    );
}

// One lent machine never names a session of another machine's as the
// starter of its lane: what that starter is then told, and whatever
// reads a row's starter, would go by a stranger's word.
#[tokio::test]
async fn a_lent_machine_never_names_a_session_another_machine_shows() {
    let skiff = Memory::default();
    let far = json!({"session": "far", "addresses": ["OAR001"], "groups": []});
    skiff
        .put_presence("far", "kestrel", &far)
        .expect("kestrel's presence is kept");
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(
        &mut far_writing,
        &["lane"],
        &[started("lane", true, Some("OAR001"))],
    )
    .await;
    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        starter_kept(&skiff, "lane"),
        Value::Null,
        "kestrel shows the address, so tern's word of it is not kept"
    );
}

// A machine out of reach too long to count for where a message goes
// still shows its sessions' addresses: it is another machine yet, and
// one that comes back with its session is named by no lent machine in
// the meantime.
#[tokio::test]
async fn a_lent_machine_never_names_a_session_of_a_machine_long_out_of_reach() {
    let skiff = Memory::default();
    let far = json!({"session": "far", "addresses": ["OAR001"], "groups": []});
    skiff
        .put_presence("far", "kestrel", &far)
        .expect("kestrel's presence is kept");
    let long = now() - usable::UNREACHED_STILL_COUNTS - 60_000;
    store::out_of_reach(&skiff, "kestrel", long, None, now());
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(
        &mut far_writing,
        &["lane"],
        &[started("lane", true, Some("OAR001"))],
    )
    .await;
    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        starter_kept(&skiff, "lane"),
        Value::Null,
        "kestrel showed the address, however long ago a link reached it"
    );
}

// An address is one whatever its case, as the mesh compares them, so
// one this machine's own session lists in small letters is its own.
#[tokio::test]
async fn a_lent_machine_never_names_this_machines_session_in_another_case() {
    let skiff = Memory::default();
    skiff.start_here(
        "home",
        json!({"session": "home", "addresses": ["oar001"], "groups": []}),
        true,
    );
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(
        &mut far_writing,
        &["lane"],
        &[started("lane", true, Some("OAR001"))],
    )
    .await;
    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        starter_kept(&skiff, "lane"),
        Value::Null,
        "this machine's own session goes by it"
    );
}

// What was never kept of any end's word is kept of a lent machine's
// no more: a starter of a session nothing holds, and a word that is
// no address.
#[tokio::test]
async fn a_lent_machine_names_no_starter_of_what_nothing_holds_or_by_no_address() {
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(
        &mut far_writing,
        &["unheld", "spaced"],
        &[
            started("unheld", false, Some("OAR001")),
            started("spaced", true, Some("not an address")),
        ],
    )
    .await;
    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        (
            starter_kept(&skiff, "unheld"),
            starter_kept(&skiff, "spaced")
        ),
        (Value::Null, Value::Null),
        "none for a session nothing holds, and none that is no address"
    );
}

// A cell that ran on this machine and runs on the lent one now left
// a row here that lives no more. Such a row shows its address
// nowhere, so the lent machine's word of that cell is kept.
#[tokio::test]
async fn a_lent_machine_names_one_whose_session_here_has_ended() {
    let skiff = Memory::default();
    skiff.start_here(
        "ended",
        json!({"session": "ended", "addresses": ["OAR001"], "groups": []}),
        false,
    );
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(
        &mut far_writing,
        &["lane"],
        &[started("lane", true, Some("OAR001"))],
    )
    .await;
    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        starter_kept(&skiff, "lane"),
        json!("OAR001"),
        "the one row here that lists the address has ended"
    );
}
