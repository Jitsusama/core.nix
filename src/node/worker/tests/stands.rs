//! A worker's session that stands through its program's start-again:
//! where the process that held its presence ran in a hold the node
//! still keeps, the presence and the leases the node wrote stand as
//! the connection closes, until a process in that hold presents or
//! the hold ends.

use std::fs;
use std::path::Path;

use serde_json::json;

use super::leases::{comes, gone, held_for, lease, leases, present_as, refuses};
use super::{Client, alone_with, presence, worker_within};
use crate::store::Store;
use crate::store::memory::Memory;

/// Waits until the node has taken the hang-up of the connection that
/// held `session`: a watch of it is refused once no connection of
/// this process's holds it, which the node says only after it has
/// let the presence go or left it standing.
fn left(worker: &Path, session: &str) {
    comes("the node never took the hang-up", || {
        let mut watch = Client::connect(worker);
        let said = watch.ask(&json!({"Watch": {"session": session}}));
        refuses(&said, "isn't present through this process")
    });
}

/// Whether `store` keeps a presence of `session`.
fn stands(store: &impl Store, session: &str) -> bool {
    store.presences().iter().any(|kept| kept.session == session)
}

/// Has the stand-in for `/proc` under `dir` say this process runs
/// below `program`, so the node finds it in another hold, or in none.
fn runs_below(dir: &Path, program: u32) {
    let status = dir
        .join("proc")
        .join(std::process::id().to_string())
        .join("status");
    fs::write(status, format!("Name:\tpi\nPPid:\t{program}\n")).expect("its status is written");
}

/// Has the record of the hold at `hold` say `field` is `value`, put
/// in place whole, so the node reads the record before or after and
/// never cut short.
fn records(hold: &Path, field: &str, value: serde_json::Value) {
    let was = fs::read(hold).expect("the hold's record reads");
    let mut record: serde_json::Value = serde_json::from_slice(&was).expect("a record");
    record[field] = value;
    let staged = hold.with_extension("staged");
    fs::write(&staged, record.to_string()).expect("the record is staged");
    fs::rename(&staged, hold).expect("the record is put in place");
}

// A seat's program that started again closed its connection and
// opened another, and between the two the node took its presence and
// its leases away: every peer read the session as gone and its files
// as free, then as back (the owner's ruling of 5 December 2026). The
// hold it runs in outlives its program, so where that hold still
// lives the presence and the leases stand as the connection closes,
// and go once the hold ends. No timer lets them go. The hold is the
// one its process ran in as it presented, since a process that has
// ended runs in none; and one whose hold ended before it hung up
// stands for nothing. A hold's end lets go what stood for it alone:
// the look that lets one session go leaves one standing for a hold
// that lives.
#[tokio::test]
async fn a_session_that_hangs_up_in_a_living_hold_stands_until_the_hold_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(4242));
    let hold = given.held.join("5e551011.json");
    let other = given.held.join("b0b0d1ce.json");
    let (stop, node) = alone_with(&store, &socket, given);
    let (kept, folder) = (store.clone(), dir.path().to_owned());
    tokio::task::spawn_blocking(move || {
        // One stands for the other hold, until a session presents
        // there.
        runs_below(&folder, 4343);
        drop(present_as(&worker, "03d4", "9WRKR3"));
        left(&worker, "03d4");
        runs_below(&folder, 4242);

        let mut present = present_as(&worker, "01b2", "7WRKR1");
        let said = [lease("mycelium:src/a.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        // Its process has ended by the time the node takes its
        // hang-up, so the kernel shows it below no hold by then.
        runs_below(&folder, 1);
        drop(present);
        left(&worker, "01b2");
        assert!(
            stands(&kept, "01b2"),
            "its presence stands, the hold it ran in living"
        );
        assert_eq!(
            held_for(&kept, "01b2"),
            Some(json!({"session": "01b2", "leases": said})),
            "and its leases still read to a peer"
        );

        // The hold ends, and both go with it.
        fs::remove_file(&hold).expect("the hold's record is taken away");
        gone(&kept, "01b2");
        assert_eq!(held_for(&kept, "01b2"), None, "its leases go with it");
        assert!(
            stands(&kept, "03d4"),
            "the look that let it go leaves one whose hold lives"
        );

        // In a hold that ends before it hangs up, it is let go as it
        // hangs up, as it was.
        runs_below(&folder, 4343);
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        assert!(
            !stands(&kept, "03d4"),
            "which ends the one that stood for that hold"
        );
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        fs::remove_file(&other).expect("the other hold's record is taken away");
        drop(present);
        left(&worker, "01b2");
        assert!(!stands(&kept, "01b2"), "it stands for no hold that ended");
        assert_eq!(held_for(&kept, "01b2"), None, "nor do its leases");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The program a hold starts again presents the same session from a
// new process below that hold. It takes the presence and the leases
// over as they stand: the leases read as they did until it says its
// own, and what the first connection wrote is the second's to let
// go, so nothing the node wrote is left behind when the hold ends.
// A hold that parks runs no program, so none starts again in place:
// what stood for it goes as it parks, where it read live, and held
// its leases against every peer, for as long as the park lasted.
#[tokio::test]
async fn a_session_that_starts_again_in_its_hold_takes_its_leases_as_they_stand() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(4242));
    let hold = given.held.join("5e551011.json");
    let (stop, node) = alone_with(&store, &socket, given);
    let kept = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        let said = [lease("mycelium:src/a.rs"), lease("mycelium:src/b.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        drop(present);
        left(&worker, "01b2");

        let mut again = present_as(&worker, "01b2", "7WRKR1");
        assert_eq!(
            held_for(&kept, "01b2"),
            Some(json!({"session": "01b2", "leases": said})),
            "its leases stand until it says its own"
        );
        let watching = Client::connect(&worker).ask(&json!({"Watch": {"session": "01b2"}}));
        assert_eq!(watching, json!({"Ok": "Watching"}), "and it is held anew");
        assert_eq!(again.ask(&leases(&said[1..])), json!({"Ok": "Leased"}));
        let holding = held_for(&kept, "01b2").expect("its holding is kept");
        assert_eq!(holding["leases"], json!(said[1..]), "the list said last");

        // It starts again once more, saying no leases this time, and
        // the hold parks: what an earlier connection wrote goes too.
        drop(again);
        left(&worker, "01b2");
        let again = present_as(&worker, "01b2", "7WRKR1");
        drop(again);
        left(&worker, "01b2");
        assert!(stands(&kept, "01b2"), "it stands as it did");
        assert!(held_for(&kept, "01b2").is_some(), "with its leases");
        records(&hold, "parked", json!(true));
        gone(&kept, "01b2");
        assert_eq!(
            held_for(&kept, "01b2"),
            None,
            "what the connection before it wrote was its to let go"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A presence stands for the hold its process ran in, and no other. A
// process in another hold neither takes it over nor ends it, and may
// not be its session while it stands, as it may not be one a living
// connection holds. Another session presenting in the same hold ends
// it: the hold's program is now that session, so the one before it
// has gone, and the name it answered to is free. And one that hangs
// up beside a living session of its hold is let go as it was: the
// harness's worker says only its seat's own program presents, though
// a program that seat starts by hand may present as a session of its
// own, which no hold starts again. The node can't tell the two apart,
// so of two that close it is the last that stands, whichever it is.
// A hold whose holder runs no longer has ended, its record still
// there, and what stood for it goes.
#[tokio::test]
async fn another_session_presenting_in_the_hold_ends_the_one_that_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(4242));
    let hold = given.held.join("5e551011.json");
    let (stop, node) = alone_with(&store, &socket, given);
    let (kept, folder) = (store.clone(), dir.path().to_owned());
    tokio::task::spawn_blocking(move || {
        let mut present = present_as(&worker, "01b2", "7WRKR1");
        let said = [lease("mycelium:src/a.rs")];
        assert_eq!(present.ask(&leases(&said)), json!({"Ok": "Leased"}));
        let beside = present_as(&worker, "04e5", "4WRKR4");
        drop(beside);
        left(&worker, "04e5");
        assert!(
            !stands(&kept, "04e5"),
            "one beside a living session of its hold is let go"
        );
        drop(present);
        left(&worker, "01b2");
        assert!(stands(&kept, "01b2"), "it stands, its hold living");

        // From the other hold: another session ends nothing, and the
        // one that stands is no session of that hold's to be.
        runs_below(&folder, 4343);
        let other = present_as(&worker, "03d4", "9WRKR3");
        assert!(stands(&kept, "01b2"), "another hold's session ends none");
        assert!(held_for(&kept, "01b2").is_some(), "nor its leases");
        let mut taking = Client::connect(&worker);
        let refused = taking.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert!(
            refuses(&refused, "a worker can't be it"),
            "one in another hold is not it: {refused}"
        );
        assert!(stands(&kept, "01b2"), "and it stands on");
        drop(other);
        left(&worker, "03d4");

        // From its own hold: another session ends it.
        runs_below(&folder, 4242);
        let mut next = present_as(&worker, "02c3", "8WRKR2");
        assert!(!stands(&kept, "01b2"), "the one that stood has ended");
        assert_eq!(held_for(&kept, "01b2"), None, "and its leases are let go");
        assert!(stands(&kept, "02c3"), "the session that presented is kept");
        let named = next.ask(&json!({"Presence": {"presence": presence("02c3", "7WRKR1")}}));
        assert_eq!(named, json!({"Ok": "Present"}), "its name is free to take");

        // Of two that close, the first is let go beside the other and
        // the last stands.
        let beside = present_as(&worker, "04e5", "4WRKR4");
        drop(next);
        left(&worker, "02c3");
        assert!(!stands(&kept, "02c3"), "the first to close is let go");
        drop(beside);
        left(&worker, "04e5");
        assert!(stands(&kept, "04e5"), "and the last stands");

        // The hold's holder runs no longer, though its record is there.
        records(&hold, "holder", json!(2_000_000_000));
        gone(&kept, "04e5");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
