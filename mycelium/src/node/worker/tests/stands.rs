//! A worker's session that stands through its program's start-again:
//! where the process that held its presence ran in a hold the node
//! still keeps, the presence and the leases the node wrote stand as
//! the connection closes, until a process in that hold presents or
//! the hold ends.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use serde_json::json;

use super::super::{Holdings, Present};
use super::leases::{comes, gone, held_for, lease, leases, present_as, refuses};
use super::{Client, alone_with, presence, worker_within};
use crate::node::Shared;
use crate::node::tests::{P4242, P4343};
use crate::store::Store;
use crate::store::memory::Memory;

mod arriving;
mod asked;
mod book_word;
mod by_node;
mod came_back;
mod carried;
mod claim_ended;
mod claimed;
mod drawn;
mod filed;
mod held_back;
mod held_for;
mod kept;
mod landed_parked;
mod last_word;
mod left_unsaid;
mod let_go_said;
mod named_here;
mod node_before;
mod not_presenting;
mod outlived;
mod parked_weigh;
mod path_named;
mod raced;
mod read_once;
mod refused;
mod restarts;
mod rouse;
mod rouse_home;
mod roused;
mod steered;
mod stopped;
mod timed;
mod told_why;
mod unheld;
mod unsaid;
mod unstarted;
mod works;

/// Waits until the node has taken the hang-up of the connection that
/// held `session`: a watch of it is refused once no connection of
/// this process's holds it, which the node says only after it has
/// let the presence go or left it standing. It says the same at once
/// of a watcher whose start isn't the one the presence connected
/// under, so a test that moved the stand-in's start since sets it
/// back before it asks this, or this waits on nothing.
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

/// Sets the mode of `folder`, as a case does that has this account
/// refused a listing or a search of it, and again to set it back.
fn moded(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("its mode is set");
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

/// A connection to the node of `shared` from this process, read as it
/// connected to have started at `started`, holding nothing yet.
fn connects<'a>(
    shared: &'a Shared<Memory>,
    holdings: &'a Holdings,
    started: Option<u64>,
) -> Present<'a, Memory> {
    let pid = i32::try_from(std::process::id()).expect("a process's number");
    Present {
        shared,
        holdings,
        id: holdings.open((pid, started)),
        pid,
        started,
    }
}

/// What a session says of itself as `address` ([`presence`]), on a
/// quest of that address's own. The sessions the worker machine
/// holds beside a case's are all of one quest, and a session judged
/// not presenting is told to those of its quest: that is its own
/// web's case to hold (`not_presenting.rs`), and none of the cases
/// of whom its lead and the book name.
fn on_own_quest(session: &str, address: &str) -> serde_json::Value {
    let mut said = presence(session, address);
    said["quest"] = json!(format!("QEST-20261106-{address}"));
    said
}

/// What this thread's log keeps of whom a session judged not
/// presenting is told and on what ground, which its notice is too
/// short to say.
fn grounds() -> String {
    let mut said = crate::lines::said();
    said.retain(|line| line.contains(" is told as a longer notice would say:"));
    said.join("\n")
}

/// How many lines this thread's log holds that say `what`.
fn says(what: &str) -> usize {
    let said = crate::lines::said();
    said.iter().filter(|line| line.contains(what)).count()
}

/// Has the record of the hold at `hold` say `field` is `value`, put
/// in place whole, so the node reads the record before or after and
/// never cut short.
pub(super) fn records(hold: &Path, field: &str, value: serde_json::Value) {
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
    let given = worker_within(dir.path(), Some(P4242));
    let hold = given.held.join("5e551011.json");
    let other = given.held.join("b0b0d1ce.json");
    let (stop, node) = alone_with(&store, &socket, given);
    let (kept, folder) = (store.clone(), dir.path().to_owned());
    tokio::task::spawn_blocking(move || {
        // One stands for the other hold, until a session presents
        // there.
        runs_below(&folder, P4343);
        drop(present_as(&worker, "03d4", "9WRKR3"));
        left(&worker, "03d4");
        runs_below(&folder, P4242);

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
        runs_below(&folder, P4343);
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

    // The node's look itself, over a worker of its own: a held folder that
    // can't be read ends nothing, since every hold would read as gone, and
    // one read without the hold ends what stood for it.
    let machine = tempfile::tempdir().expect("a temporary folder");
    let shared = super::reads::worker_machine(machine.path(), None);
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    present.leave();
    let away = shared.held.with_extension("away");
    fs::rename(&shared.held, &away).expect("what is held is moved away");
    holdings.let_go_ended(&shared);
    assert!(
        stands(&shared.store, "05f6"),
        "a held folder that can't be read ends nothing"
    );
    fs::rename(&away, &shared.held).expect("and is put back");
    fs::remove_file(shared.held.join("5e551011.json")).expect("its hold's record goes");
    holdings.let_go_ended(&shared);
    assert!(
        !stands(&shared.store, "05f6"),
        "and a look that reads no such hold ends it"
    );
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
    let given = worker_within(dir.path(), Some(P4242));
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

        // An end asked of a hold marks it, naming its program, before
        // that program is told: one that hangs up then stands for
        // nothing, since its hold starts it no more. A mark another
        // run left names another program, and ends nothing.
        records(&hold, "parked", json!(false));
        let mark = hold.with_extension("ending");
        fs::write(&mark, "4000").expect("a mark another run left");
        drop(present_as(&worker, "01b2", "7WRKR1"));
        left(&worker, "01b2");
        assert!(stands(&kept, "01b2"), "a stale mark ends nothing");
        let ending = present_as(&worker, "01b2", "7WRKR1");
        fs::write(&mark, P4242.to_string()).expect("the mark of an end asked for");
        drop(ending);
        left(&worker, "01b2");
        assert!(
            !stands(&kept, "01b2"),
            "one that hangs up in a hold that is ending stands for nothing"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A program below a hold connects, presents and hangs up as fast as
// it likes, and each time the node's log took a line. So what stands
// is said once a minute a node, and the rest by their count once the
// minute is over, naming the last. A presence let go as another
// session presented is a program's to bring about as often, and is
// paced the same, though apart: under one pace with what stands, the
// only line saying a session ended was the one a minute of standing
// hid, and the count said neither which it was nor who ended it (the
// round on this change, 5 December 2026). One let go as its hold
// ended or parked is said each time, since a hold ends once.
#[tokio::test(start_paused = true)]
async fn what_stands_is_said_at_its_own_pace_and_no_let_go_is_hidden_by_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let stood = "stands past its connection's close";
    let presented = "presents in the hold it ran in";
    let ended = "is let go: the hold it ran in, 5e551011, has ended";
    for (session, address) in [("05f6", "3WRKR5"), ("06a7", "2WRKR6"), ("05f6", "3WRKR5")] {
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(session, address));
        assert!(answer.is_ok(), "{session} is present: {answer:?}");
        present.leave();
    }
    assert_eq!(
        says(stood),
        1,
        "the first to stand is said, the rest counted"
    );
    assert_eq!(
        says("of 05f6, which stood since its connection closed, is let go: 06a7 presents"),
        1,
        "the first let go as another presents is said, whatever stood"
    );
    assert_eq!(says(presented), 1, "and the next is counted");
    fs::remove_file(shared.held.join("5e551011.json")).expect("its hold's record goes");
    fs::remove_file(crate::hold::socket(&shared.held, "5e551011")).expect("and its socket");
    holdings.let_go_ended(&shared);
    assert_eq!(says(ended), 1, "one let go with its hold is said each time");

    tokio::time::sleep(std::time::Duration::from_secs(61)).await;
    let said = crate::lines::said();
    let counted = [
        "2 more of this node's workers' presences stood past their connections' close in \
         the minute now over, the last of 05f6",
        "1 more of this node's workers' presences that stood were let go as another \
         session presented in their hold in the minute now over, the last of 06a7 as \
         05f6 presented",
    ];
    for line in counted {
        assert!(said.iter().any(|one| one == line), "{line}: {said:?}");
    }
    tokio::time::sleep(std::time::Duration::from_secs(61)).await;
    assert_eq!(
        crate::lines::said(),
        said,
        "a count said once is said no more"
    );
}

// An end asked of a hold marks it before its program is told, and a
// hold so marked starts nothing again. The program's hang-up reads
// the mark; but a program that hung up before the end was asked
// stands already, and the holder may be a while taking its record
// away. So the node's look lets go what stands for a hold that is
// marked, as it does for one that parked, and a mark another run
// left ends nothing there either.
#[tokio::test]
async fn a_hold_asked_to_end_lets_go_what_stands_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let mark = shared.held.join("5e551011.ending");
    let closing = connects(&shared, &holdings, Some(500));
    let answer = closing.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    fs::write(&mark, P4242.to_string()).expect("the mark of an end asked for");
    closing.leave();
    assert!(
        !stands(&shared.store, "05f6"),
        "one that hangs up under the mark stands for nothing"
    );

    fs::remove_file(&mark).expect("the mark is taken away");
    let standing = connects(&shared, &holdings, Some(500));
    let answer = standing.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is present again: {answer:?}");
    standing.leave();
    fs::write(&mark, "4000").expect("a mark another run left");
    holdings.let_go_ended(&shared);
    assert!(
        stands(&shared.store, "05f6"),
        "a look that reads another run's mark ends nothing"
    );
    fs::write(&mark, P4242.to_string()).expect("the mark of an end asked for");
    holdings.let_go_ended(&shared);
    assert!(
        !stands(&shared.store, "05f6"),
        "and one that reads this run's lets go what stood"
    );
}

// A connection is below a hold while its process is the one that
// connected. Once another process has its number, the hold that one
// runs in is none of the connection's: presenting through it ends
// nothing that stands there, its presence names no hold, and it
// stands for none as it closes. Where the machine tells when a
// process began and the node read nothing as this one connected, the
// process had gone by then, so whatever holds its number now is
// another: it is judged the same, as the socket's other asks refuse
// one they can't tell from a process that took its number since.
#[tokio::test]
async fn a_connection_whose_process_cant_be_told_is_below_no_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let wake = |session: &str| {
        let kept = shared.store.presences();
        let its = kept.iter().find(|kept| kept.session == session);
        its.and_then(|its| its.body.get("wake").cloned())
    };
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    assert!(wake("05f6").is_some(), "and names the hold it runs in");
    present.leave();

    for (session, address, started) in [("06a7", "2WRKR6", Some(500)), ("07b8", "1WRKR7", None)] {
        // Its number is another process's by the time it presents.
        let taken = connects(&shared, &holdings, started);
        super::reads::started(dir.path(), 501);
        let answer = taken.be(presence(session, address));
        assert!(answer.is_ok(), "{session} is present: {answer:?}");
        assert!(
            stands(&shared.store, "05f6"),
            "{session}, started {started:?}, ends nothing that stands"
        );
        assert_eq!(wake(session), None, "{session} names no hold");
        taken.leave();
        assert!(
            !stands(&shared.store, session),
            "{session} stands for no hold"
        );
    }
}

// A presence stands for the hold its process ran in, and no other. A
// process in another hold neither takes it over nor ends it, and may
// not be its session while it stands, as it may not be one a living
// connection holds. Another session presenting in the same hold ends
// it: the hold's program is now that session, so the one before it
// has gone, and the name it answered to is free. And one that hangs
// up beside a living session of its hold is let go as it was: the
// harness's worker says only its session's own program presents, though a
// program that session starts by hand may present as a session of its own,
// which no hold starts again. The node can't tell the two apart, so of two
// that close it is the last that stands, whichever it is. A hold whose
// holder runs no longer has ended, its record still there, and what stood
// for it goes.
#[tokio::test]
async fn another_session_presenting_in_the_hold_ends_the_one_that_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(P4242));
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
        runs_below(&folder, P4343);
        super::reads::started(&folder, 100);
        let mut other = present_as(&worker, "03d4", "9WRKR3");
        assert!(stands(&kept, "01b2"), "another hold's session ends none");
        assert!(held_for(&kept, "01b2").is_some(), "nor its leases");
        let mut taking = Client::connect(&worker);
        let refused = taking.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert!(
            refuses(&refused, "a worker can't be it"),
            "one in another hold is not it: {refused}"
        );
        assert!(stands(&kept, "01b2"), "and it stands on");

        // The number of the process that connected from the other hold
        // is taken by one that started later, below this hold. The
        // connection is no more of this hold for that, so presenting
        // through it neither ends what stands here nor is that session.
        runs_below(&folder, P4242);
        super::reads::started(&folder, 200);
        let refused = other.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert!(
            refuses(&refused, "a worker can't be it"),
            "a number another process took names no hold of the connection's: {refused}"
        );
        assert!(
            stands(&kept, "01b2") && held_for(&kept, "01b2").is_some(),
            "and it stands on, its leases with it"
        );
        // Started as the connection's process did once more, so the
        // watch that waits on its hang-up is that process's.
        super::reads::started(&folder, 100);
        drop(other);
        left(&worker, "03d4");

        // One that holds another session is not free to take over what
        // stands. Its process below this hold now, it presents as the
        // session that stands: that ends it, leases and all, and the
        // connection is it anew.
        runs_below(&folder, P4343);
        let mut moved = present_as(&worker, "03d4", "9WRKR3");
        runs_below(&folder, P4242);
        let anew = moved.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(anew, json!({"Ok": "Present"}), "it is the session anew");
        assert_eq!(held_for(&kept, "01b2"), None, "with none of its leases");
        assert_eq!(moved.ask(&leases(&said)), json!({"Ok": "Leased"}));
        drop(moved);
        left(&worker, "01b2");
        assert!(stands(&kept, "01b2"), "and it stands as it hangs up");

        // From its own hold: another session ends it.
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

        // Another session presenting in the hold ends what stood there
        // though its own presence is refused, here for a name that a
        // session living in the other hold answers to.
        runs_below(&folder, P4343);
        let far = present_as(&worker, "05f6", "3WRKR5");
        runs_below(&folder, P4242);
        let mut named = Client::connect(&worker);
        let refused = named.ask(&json!({"Presence": {"presence": presence("06a7", "3WRKR5")}}));
        assert!(
            refuses(&refused, "a worker can't be it"),
            "its name is another's: {refused}"
        );
        assert!(!stands(&kept, "04e5"), "what stood has ended all the same");
        drop(far);

        // The hold's holder runs no longer, though its record is there.
        drop(present_as(&worker, "04e5", "4WRKR4"));
        left(&worker, "04e5");
        assert!(stands(&kept, "04e5"), "it stands once more");
        records(&hold, "holder", json!(2_000_000_000));
        gone(&kept, "04e5");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
