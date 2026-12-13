//! A worker's session kept while the hold it ran in is parked: where
//! its last word was that it parked, its presence stands past its
//! connection's close and its leases go, until the program its hold
//! wakes takes it over or the hold ends, and a node started after
//! the one that kept it takes it up by that node's own mark.

use std::fs;
use std::path::Path;

use serde_json::json;

use super::super::leases::{held_for, lease};
use super::super::presence;
use super::{P4242, P4343, connects, records, runs_below, says, stands};
use crate::node::Shared;
use crate::node::worker::{Holdings, Present};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// Says the presence of session 05f6 on `present`, in `state`.
pub(super) fn said_as(present: &Present<'_, Memory>, state: &str) -> Result<(), String> {
    let mut said = presence("05f6", "3WRKR5");
    said["state"] = json!(state);
    present.be(said).map(|_| ())
}

/// Has the record of the hold at `hold` say it is parked, with no
/// program of its own, as its holder writes a park; or woken, its
/// program [`P4242`] again.
pub(super) fn rests(hold: &Path, parked: bool) {
    records(hold, "pid", json!(if parked { 0 } else { P4242 }));
    records(hold, "parked", json!(parked));
}

/// Has session 05f6 say it parked, from the hold recorded at `hold`,
/// and hang up as that hold parks.
pub(super) fn parks(shared: &Shared<Memory>, holdings: &Holdings, hold: &Path) {
    parks_once(shared, holdings, hold, || ());
}

/// As [`parks`], with `laid` done once the session has said its
/// park, before it hangs up: what it leaves is there as the node
/// comes to keep the presence, and unseen as the session presents.
fn parks_once(shared: &Shared<Memory>, holdings: &Holdings, hold: &Path, laid: impl FnOnce()) {
    rests(hold, false);
    let parking = connects(shared, holdings, Some(500));
    said_as(&parking, "parked").expect("it is present, parked");
    laid();
    rests(hold, true);
    parking.leave();
}

/// Whether the store's presence of session 05f6 says what a peer
/// wakes it by: that it parked, the hold's wake file `wake`, and no
/// end.
fn says_its_park(shared: &Shared<Memory>, wake: &Path) -> bool {
    let own = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    own.is_some_and(|one| {
        one.body["state"] == "parked"
            && one.body["wake"].as_str() == wake.to_str()
            && one.body.get("ended").is_none_or(serde_json::Value::is_null)
    })
}

/// What the program the hold at `hold` wakes is answered as it
/// presents session 05f6 to the node of `holdings`, before it hangs
/// up in the hold that lives.
fn woken(shared: &Shared<Memory>, holdings: &Holdings, hold: &Path) -> Result<(), String> {
    rests(hold, false);
    let program = connects(shared, holdings, Some(500));
    let answered = said_as(&program, "idle");
    program.leave();
    answered
}

// A room's node let a worker's presence go as its hold parked, so a
// session parked on a room read as ended everywhere: its home took
// it for gone, and nothing sent to it after could wake it (what
// packing a room asks of its node, 6 December 2026). A parked hold
// starts no program until it is woken, but its session is there to
// be woken: where the session's last word was that it parked, its
// presence is kept and its leases let go, until the program its hold
// wakes takes it over or the hold ends. The node marks which it kept
// in its own folder, so one started after it takes that presence up.
#[tokio::test]
async fn a_session_that_parked_is_kept_until_its_hold_wakes_or_ends() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let wake = shared.held.join("5e551011.wake");
    let kept = "is kept past its connection's close";
    let parking = connects(&shared, &holdings, Some(500));
    said_as(&parking, "parked").expect("it is present, parked");
    let leased = parking.lease(&json!([lease("mycelium:src/a.rs")]));
    assert!(leased.is_ok(), "it holds a lease: {leased:?}");
    rests(&hold, true);
    parking.leave();
    assert!(stands(&shared.store, "05f6"), "a parked session is let go");
    assert_eq!(held_for(&shared.store, "05f6"), None, "its leases go");
    holdings.let_go_ended(&shared);
    holdings.let_go_ended(&shared);
    assert!(says_its_park(&shared, &wake), "a look lets it go");
    assert_eq!(says(kept), 1, "and it is said once");

    // A node started after this one holds nothing, and what the one
    // before wrote is the word of a process that ended: it takes the
    // presence up by its mark, and the program the hold wakes is that
    // session again, on the new node's connection.
    shared.store.start_node_again();
    let after = Holdings::default();
    after.let_go_ended(&shared);
    after.let_go_ended(&shared);
    let own = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    assert!(
        own.is_some_and(|one| one.lives),
        "a node started since holds it as its own"
    );
    assert!(says_its_park(&shared, &wake), "and as the park it was");
    assert_eq!(says("stands again as this node starts"), 1);
    rests(&hold, false);
    let program = connects(&shared, &after, Some(500));
    said_as(&program, "idle").expect("woken, it is that session");
    assert!(!mark.exists(), "woken, it is no presence kept for a park");

    // One whose last word wasn't that it parked goes as its hold
    // parks, as before: nothing says it is there to be woken.
    rests(&hold, true);
    program.leave();
    assert!(
        !stands(&shared.store, "05f6"),
        "one that never parked is kept"
    );

    // Nor is one that said it ended as it parked: nothing wakes it.
    rests(&hold, false);
    let ended = connects(&shared, &after, Some(500));
    let mut last = presence("05f6", "3WRKR5");
    last["state"] = json!("parked");
    last["ended"] = json!("2026-12-06T11:00:00Z");
    let answer = ended.be(last);
    assert!(
        answer.is_ok(),
        "it is present, parked and ended: {answer:?}"
    );
    rests(&hold, true);
    ended.leave();
    assert!(!stands(&shared.store, "05f6"), "one that ended is kept");

    // And one kept goes as an end is asked of its parked hold, which
    // wakes nothing after, and with its hold. A parked hold runs no
    // program, so the mark of its end names none; one that names a
    // run was left from before the park and ends nothing.
    let ending = shared.held.join("5e551011.ending");
    for asked in [true, false] {
        parks(&shared, &after, &hold);
        assert!(stands(&shared.store, "05f6") && mark.exists(), "it is kept");
        if asked {
            fs::write(&ending, P4242.to_string()).expect("a mark left of a run before");
            after.let_go_ended(&shared);
            assert!(stands(&shared.store, "05f6"), "a run's mark ends no park");
            fs::write(&ending, "").expect("the mark of an end asked of a park");
        } else {
            fs::remove_file(&hold).expect("its hold's record goes");
        }
        after.let_go_ended(&shared);
        assert!(
            !stands(&shared.store, "05f6"),
            "its hold ended, asked {asked}, and it stands"
        );
        assert!(!mark.exists(), "and the mark goes with it");
        let _ = fs::remove_file(&ending);
    }
}

// A node started again finds the park the one before kept as the
// word of a process that ended, and a parked presence is nobody's to
// be until the node holds it: so the program its hold wakes was
// refused for as long as the file stood. The node takes it up by its
// own mark of which presence it kept for which hold, and by nothing
// the file says: while the node that kept it is still ending the
// store refuses it, the mark waits and the log says the clause at a
// pace; and a program below another hold is never that session,
// refused by the store before the node's look takes the presence
// up and as a living session's after.
#[tokio::test]
async fn a_node_started_again_takes_up_what_it_kept_by_its_own_mark_alone() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let (parked, again) = ("living or parked", "stands again as this node starts");
    parks(&shared, &Holdings::default(), &hold);

    // The node that kept it hasn't ended yet.
    shared.store.start_node_again();
    shared.store.leave_writer_ending("05f6");
    let after = Holdings::default();
    for _ in 0..2 {
        let refused = woken(&shared, &after, &hold).expect_err("its keeper still ends");
        let clause = crate::store::PARKS_WRITER_NOT_ENDED;
        assert!(refused.contains(clause), "while its keeper ends: {refused}");
    }
    assert_eq!(
        says(crate::store::PARKS_WRITER_NOT_ENDED),
        1,
        "the log says the clause, at a pace"
    );
    assert!(mark.exists(), "and the mark waits for it");
    // Another session of that hold, which said no park, is let go as
    // it hangs up, and the mark of the one kept is none of its.
    let beside = connects(&shared, &after, Some(500));
    let answer = beside.be(presence("06a7", "2WRKR6"));
    assert!(answer.is_ok(), "another session of the hold: {answer:?}");
    rests(&hold, true);
    beside.leave();
    assert!(!stands(&shared.store, "06a7"), "it parked nothing");
    let named = fs::read_to_string(&mark).expect("the mark stands");
    assert_eq!(named, "05f6", "and names the one kept still");
    shared.store.let_writer_end("05f6");
    woken(&shared, &after, &hold).expect("its keeper ended, it is that session");
    assert_eq!(says(again), 1, "it was taken up as the node's own first");
    assert!(!mark.exists(), "woken, it is kept for no park");

    // A program below another hold is not that session, before the
    // node's look takes the presence up or after.
    parks(&shared, &after, &hold);
    shared.store.start_node_again();
    let after = Holdings::default();
    runs_below(room.path(), P4343);
    for looked in [false, true] {
        let refused = woken(&shared, &after, &hold).expect_err("another hold's");
        let why = [crate::store::PARK_NAMES_ANOTHER_WAKE, parked][usize::from(looked)];
        assert!(refused.contains(why), "another hold's program: {refused}");
        assert_eq!(says(again), 1 + usize::from(looked), "looked {looked}");
        assert!(mark.exists(), "the mark stays its own hold's");
        after.let_go_ended(&shared);
    }
    runs_below(room.path(), P4242);
    woken(&shared, &after, &hold).expect("its own hold's program is");
}

// Council 000049 (F1, F22), 6 December 2026. A park the node kept may
// stand with no mark beside its hold: the node ended between its
// session's word that it parked and the mark, or the machine started
// again, its marks gone with its runtime folder while its presences
// stayed. No node takes such a park up, by the wake its file names
// or by a mark beside another hold, and before this the program its
// hold woke was refused for as long as the file stood. That program
// is the session still: the store's rule of when a park gives way
// judges it, so one below another hold, or one whose park's writer
// still ends, is refused in that rule's words.
#[tokio::test]
async fn a_park_no_mark_names_gives_way_to_the_program_its_hold_wakes() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let again = "stands again as this node starts";
    parks(&shared, &Holdings::default(), &hold);
    assert!(stands(&shared.store, "05f6") && mark.exists(), "it is kept");
    fs::remove_file(&mark).expect("the mark is taken away");
    shared.store.start_node_again();
    let after = Holdings::default();
    after.let_go_ended(&shared);
    // Nor by a mark beside another hold than the one its park names.
    let astray = shared.held.join("b0b0d1ce.kept");
    fs::write(&astray, "05f6").expect("a mark beside another hold");
    after.let_go_ended(&shared);
    assert!(!astray.exists(), "its park names another hold's wake");
    assert_eq!(says(again), 0, "no node takes it up by its file's wake");
    assert!(stands(&shared.store, "05f6"), "and it stands as it was");
    // Councils 000058 (F1, F10, F17) and 000059 (F2, F7, F10, F16,
    // F21): its names stay its own all the while. Another session
    // listing its address, or saying its id in another case, is
    // refused by that name before the store is asked, where the park
    // names no boot and where it names this one, as the folders do.
    let park = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    let park = park.expect("the park stands").body;
    let boot = crate::store::folders::boot_id();
    for named in [None, boot.as_deref()] {
        let mut laid = (*park).clone();
        laid["owner"] = json!({"pid": 1, "bootId": named});
        shared.store.start_here("05f6", laid, false);
        for (another, address, held) in [("06a7", "3WRKR5", "3WRKR5"), ("05F6", "4WRKR7", "05f6")] {
            let program = connects(&shared, &after, Some(500));
            let answer = program.be(presence(another, address));
            let refused = answer.expect_err("a parked session's name");
            let wanted = format!("{held} is a session living or parked");
            assert!(
                refused.starts_with(&wanted),
                "{another}, the park's boot {named:?}: {refused}"
            );
            program.leave();
        }
    }
    assert!(stands(&shared.store, "05f6"), "and the park stands still");

    runs_below(room.path(), P4343);
    let refused = woken(&shared, &after, &hold).expect_err("another hold's");
    let another = crate::store::PARK_NAMES_ANOTHER_WAKE;
    assert!(
        refused.contains(another),
        "another hold's program: {refused}"
    );
    runs_below(room.path(), P4242);
    shared.store.leave_writer_ending("05f6");
    let refused = woken(&shared, &after, &hold).expect_err("its writer still ends");
    let ending = crate::store::PARKS_WRITER_NOT_ENDED;
    assert!(refused.contains(ending), "while its writer ends: {refused}");
    shared.store.let_writer_end("05f6");
    woken(&shared, &after, &hold).expect("its writer ended, and it names this hold's wake");
    let own = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    assert!(
        own.is_some_and(|one| one.lives && one.body["state"] == "idle"),
        "it is present as its program says it"
    );
    assert_eq!(says(again), 0, "taken up by no node on the way");
}

// Council 000051 (F1, F8, F9, F14, F20), 6 December 2026. With the
// park of the very session a worker presents left to the store, two
// things hold who may be a parked session, and neither had a test
// through the worker. A program below no hold is refused a park of
// this boot whatever wake it says, since the node takes a said wake
// away and says the kernel's. And a park of an earlier boot is no
// park: the machine started again, so no hold is left to wake it,
// and it bars the session to no worker, below another hold or none,
// as an ended session's file bars none.
#[tokio::test]
async fn a_park_bars_its_session_below_no_hold_in_its_boot_and_to_none_after() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let hold = shared.held.join("5e551011.json");
    let wake = shared.held.join("5e551011.wake");
    parks(&shared, &Holdings::default(), &hold);
    fs::remove_file(shared.held.join("5e551011.kept")).expect("the mark is taken away");
    shared.store.start_node_again();
    let after = Holdings::default();
    let park = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    let park = park.expect("the park stands").body;
    assert_eq!(
        park["wake"].as_str(),
        wake.to_str(),
        "naming its hold's wake"
    );

    runs_below(room.path(), 1);
    let below_none = crate::store::PARK_NAMES_A_WAKE_SAID_BELOW_NONE;
    for said_wake in [None, wake.to_str()] {
        let program = connects(&shared, &after, Some(500));
        let mut said = presence("05f6", "3WRKR5");
        said["wake"] = json!(said_wake);
        let refused = program.be(said).expect_err("it runs below no hold");
        assert!(
            refused.contains(below_none),
            "saying the wake {said_wake:?}: {refused}"
        );
        program.leave();
    }
    assert!(says_its_park(&shared, &wake), "and the park stands");

    if crate::store::folders::boot_id().is_none() {
        eprintln!("skipped: this machine names no boot, so no park reads as an earlier one's");
        return;
    }
    // Council 000058 (F2, F15, F20, F25): nor does it hold its address
    // against another session, whose file would else stand for good.
    let mut before = (*park).clone();
    before["owner"] = json!({"pid": 1, "bootId": "an-earlier-boot"});
    shared.store.start_here("05f6", before, false);
    let another = connects(&shared, &after, Some(500));
    let taken = another.be(presence("06a7", "3WRKR5")).map(|_| ());
    assert_eq!(taken, Ok(()), "an earlier boot's park holds no name");
    // Council 000059 (F9): while that one lives the address is its
    // own, to the earlier park's session as to any other.
    let late = connects(&shared, &after, Some(500));
    let refused = late.be(presence("05f6", "3WRKR5"));
    let refused = refused.expect_err("a living session's address");
    assert!(refused.contains("living or parked"), "{refused}");
    late.leave();
    another.leave();
    assert!(
        !stands(&shared.store, "06a7"),
        "below no hold, it is let go"
    );
    for below in [P4343, 1] {
        let mut before = (*park).clone();
        before["owner"] = json!({"pid": 1, "bootId": "an-earlier-boot"});
        shared.store.start_here("05f6", before, false);
        runs_below(room.path(), below);
        // Each to a node that holds nothing, as one just started.
        let taken = woken(&shared, &Holdings::default(), &hold);
        assert_eq!(
            taken,
            Ok(()),
            "below {below}: an earlier boot's park bars none"
        );
    }
    // Council 000059 (F3, F8, F15, F22): by a mark that outlived the
    // machine's start no node says an earlier boot's park again as
    // its own, living, over an address another may hold by then.
    let mut before = (*park).clone();
    before["owner"] = json!({"pid": 1, "bootId": "an-earlier-boot"});
    shared.store.start_here("05f6", before, false);
    let mark = shared.held.join("5e551011.kept");
    fs::write(&mark, "05f6").expect("the mark is laid again");
    rests(&hold, true);
    let later = Holdings::default();
    later.let_go_ended(&shared);
    assert!(!mark.exists(), "an earlier boot's mark is taken away");
    let own = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    assert!(
        own.is_none_or(|one| !one.lives),
        "and its park is said again by no node"
    );
    let another = connects(&shared, &later, Some(500));
    let taken = another.be(presence("06a7", "3WRKR5")).map(|_| ());
    assert_eq!(taken, Ok(()), "so its address is another's to take");
    another.leave();
    assert_eq!(
        says("stands again as this node starts"),
        0,
        "taken up by none"
    );
}

// Council 000058 (F12), 6 December 2026. A room packs many parked
// sessions, and each test before this kept one beside one hold. A
// node started again takes up each presence the one before marked,
// in the one look, past every mark that names nothing to keep: no
// such mark leaves those listed after it as the word of a process
// that ended.
#[tokio::test]
async fn a_node_started_again_takes_up_each_it_kept_past_marks_of_none() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let other = shared.held.join("b0b0d1ce.json");
    parks(&shared, &holdings, &hold);
    // Another session parks below the other hold.
    runs_below(room.path(), P4343);
    let parking = connects(&shared, &holdings, Some(500));
    let mut said = presence("06a7", "2WRKR6");
    said["state"] = json!("parked");
    let answer = parking.be(said);
    assert!(answer.is_ok(), "it is present, parked: {answer:?}");
    records(&other, "pid", json!(0));
    records(&other, "parked", json!(true));
    parking.leave();
    runs_below(room.path(), P4242);
    // Marks of no presence, three to the two kept: in whatever order
    // the folder lists them, a look ended at one leaves some standing.
    let stale =
        ["00000000", "6f6f6f6f", "ffffffff"].map(|id| shared.held.join(id).with_extension("kept"));
    for mark in &stale {
        fs::write(mark, "0c0c").expect("a mark of none is written");
    }

    shared.store.start_node_again();
    Holdings::default().let_go_ended(&shared);
    for session in ["05f6", "06a7"] {
        let own = (shared.store.presences().into_iter()).find(|one| one.session == session);
        assert!(
            own.is_some_and(|one| one.lives && one.body["state"] == "parked"),
            "{session} is taken up by the one look"
        );
    }
    assert_eq!(says("stands again as this node starts"), 2, "each once");
    for mark in &stale {
        assert!(!mark.exists(), "a mark of none is taken away: {mark:?}");
    }
}

// A mark outlives what it names only while that may yet be taken up.
// One whose presence the store refuses for good as another's, or
// that says no park for that hold, or is gone, is taken away, so no
// later look or presenting acts on it; one refused for a cause that
// says nothing of whose the session is waits for the next look.
#[tokio::test]
async fn a_mark_of_what_was_kept_goes_once_nothing_may_take_it_up() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let wake = shared.held.join("5e551011.wake");
    let untaken = "isn't taken up";
    let no_park = "is taken away: its presence is none to keep for that hold";
    let gone = "is taken away: it has no presence here";
    parks(&shared, &Holdings::default(), &hold);
    shared.store.start_node_again();
    let after = Holdings::default();

    // A folder the account may not write refuses it once.
    shared
        .store
        .refuse_own_presence(std::io::ErrorKind::PermissionDenied);
    after.let_go_ended(&shared);
    assert!(mark.exists(), "a refusal that says nothing of whose");
    assert_eq!(says(untaken), 1, "and it is said");

    // A park that names no process is nobody's to wait out.
    let mut laid = presence("05f6", "3WRKR5");
    laid["state"] = json!("parked");
    laid["wake"] = json!(wake.to_str().expect("a path that reads"));
    laid["owner"] = json!({"pid": 0});
    shared.store.start_here("05f6", laid, false);
    after.let_go_ended(&shared);
    after.let_go_ended(&shared);
    assert!(!mark.exists(), "refused for good, its mark goes");
    assert_eq!(says("keeps it for that hold no more"), 1, "said once");
    assert_eq!(says(untaken), 2, "and no more after");
    assert!(stands(&shared.store, "05f6"), "the park stands as it was");

    // One that says no park, and one gone from a whole reading.
    fs::write(&mark, "05f6").expect("a mark is written");
    shared
        .store
        .start_here("05f6", presence("05f6", "3WRKR5"), true);
    after.let_go_ended(&shared);
    assert!(!mark.exists(), "its session says no park");
    fs::write(&mark, "0a0a").expect("a mark is written");
    after.let_go_ended(&shared);
    assert!(!mark.exists(), "its session is gone");
    assert_eq!(says(untaken), 2, "neither is a refusal to say");
    assert_eq!((says(no_park), says(gone)), (1, 1), "each said as it is");

    // One that stands on another machine alone is none of this
    // node's, whatever park it says.
    let mut far = presence("0b0b", "5WRKR9");
    far["state"] = json!("parked");
    far["wake"] = json!(wake.to_str().expect("a path that reads"));
    shared.store.start_elsewhere("0b0b", "tern", far);
    fs::write(&mark, "0b0b").expect("a mark is written");
    after.let_go_ended(&shared);
    assert!(!mark.exists(), "its session stands elsewhere alone");
    // A reading that came up short takes away the mark of a presence
    // it read, and leaves one whose presence it didn't.
    shared.store.refuse_presences(&["0b0b"]);
    fs::write(&mark, "0b0b").expect("a mark is written");
    after.let_go_ended(&shared);
    assert!(mark.exists(), "one unread may yet say its park");
    assert_eq!(says(gone), 2, "and nothing is said of one that waits");
    fs::write(&mark, "05f6").expect("a mark is written");
    after.let_go_ended(&shared);
    assert!(!mark.exists(), "one read that says no park");
    assert_eq!((says(no_park), says(gone)), (2, 2), "said once each");
    assert_eq!(says(untaken), 2, "and none of them is a refusal");
    assert_eq!(says("stands again as this node starts"), 0, "nor taken up");
}

// The program a hold wakes takes the kept presence over, its mark
// kept until that program's own presence is: where another laid a
// park over the file the node kept, the store refuses the woken
// program, its hold of the session ends as another's and the mark
// goes with it, so no second presence takes the laid park up as one
// this node kept. What is laid there is then a park as any other,
// which the store's rule judges for the program presenting next.
#[tokio::test]
async fn a_park_laid_over_what_was_kept_ends_the_hold_and_is_a_park_as_any_other() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let wake = shared.held.join("5e551011.wake");
    parks(&shared, &holdings, &hold);
    let mut laid = presence("05f6", "3WRKR5");
    laid["state"] = json!("parked");
    laid["wake"] = json!(wake.to_str().expect("a path that reads"));
    laid["owner"] = json!({"pid": 1});
    shared.store.start_here("05f6", laid, false);

    let first = woken(&shared, &holdings, &hold).expect_err("a park was laid over it");
    assert!(
        first.ends_with(crate::store::PARK_OVER_A_HELD_PRESENCE),
        "the store says which clause: {first}"
    );
    assert_eq!(says("a worker's hold of 05f6 ended"), 1, "its hold ended");
    assert!(
        !mark.exists(),
        "its hold ended as another's, and the mark stands"
    );
    assert!(stands(&shared.store, "05f6"), "the laid park stands");
    let second = woken(&shared, &holdings, &hold);
    assert_eq!(second, Ok(()), "its writer ended, and it names this wake");
    assert_eq!(
        says("stands again as this node starts"),
        0,
        "taken up by none"
    );
}

// A program's hang-up reaches the node as its holder takes the
// program's end, so the record may say the park only after: the
// presence stands with its leases as any does while its hold lives,
// and the look that finds the hold parked keeps it, lets its leases
// go and marks it. Woken, the hold's program may be another session:
// the one kept is let go then and its mark with it, on the node that
// kept it and on one started after, which takes it up to let it go.
#[tokio::test]
async fn a_look_keeps_what_parked_after_it_hung_up_until_another_presents() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let kept = "is kept past its connection's close";
    let mut holdings = Holdings::default();
    for again in [false, true] {
        rests(&hold, false);
        let parking = connects(&shared, &holdings, Some(500));
        said_as(&parking, "parked").expect("it is present, parked");
        let leased = parking.lease(&json!([lease("mycelium:src/a.rs")]));
        assert!(leased.is_ok(), "it holds a lease: {leased:?}");
        parking.leave();
        let leased = held_for(&shared.store, "05f6");
        assert!(leased.is_some(), "its hold lives, so its lease stands");
        assert!(!mark.exists(), "and nothing is kept for a park yet");
        rests(&hold, true);
        holdings.let_go_ended(&shared);
        holdings.let_go_ended(&shared);
        assert!(stands(&shared.store, "05f6"), "the look keeps it");
        assert_eq!(held_for(&shared.store, "05f6"), None, "its leases go");
        let named = fs::read_to_string(&mark).ok();
        assert_eq!(named.as_deref(), Some("05f6"), "and it is marked");
        assert_eq!(says(kept), 1 + usize::from(again), "said once");
        if again {
            shared.store.start_node_again();
            holdings = Holdings::default();
        }
        rests(&hold, false);
        let other = connects(&shared, &holdings, Some(500));
        let answer = other.be(presence("06a7", "2WRKR6"));
        assert!(answer.is_ok(), "another session of the hold: {answer:?}");
        assert!(!stands(&shared.store, "05f6"), "the one kept is let go");
        assert!(!mark.exists(), "and its mark with it");
        other.leave();
    }
}

// The mark is the node's own plain file, made anew each time. Where
// a link, a pipe, an empty folder or a file another name reaches
// stands in its place, as a held program that shares the node's
// account could leave one, the node opens none of them, writes
// nothing through one and waits on none: it takes what stands away,
// makes its mark, its account's alone to read or write, and keeps
// the presence, and the log says it took something away. Only what
// it can't take away, a folder that holds something, keeps nothing:
// the presence goes as its hold parks, and the log says where.
#[tokio::test]
async fn a_mark_is_made_anew_whatever_stood_in_its_place() {
    use std::os::unix::fs::PermissionsExt as _;
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let taken = "is taken away for the mark made anew";
    let aside = room.path().join("aside");
    for (round, stood) in ["link", "pipe", "folder", "file"].into_iter().enumerate() {
        fs::write(&aside, "another's").expect("a file elsewhere");
        parks_once(&shared, &holdings, &hold, || match stood {
            "link" => std::os::unix::fs::symlink(&aside, &mark).expect("a link there"),
            "pipe" => {
                let made = std::process::Command::new("mkfifo").arg(&mark).status();
                assert!(made.is_ok_and(|made| made.success()), "mkfifo made no pipe");
            }
            "folder" => fs::create_dir(&mark).expect("an empty folder there"),
            _ => {
                let all = fs::Permissions::from_mode(0o666);
                fs::set_permissions(&aside, all).expect("a file anyone may write");
                fs::hard_link(&aside, &mark).expect("another name of that file");
            }
        });
        let elsewhere = fs::read_to_string(&aside).ok();
        assert_eq!(elsewhere.as_deref(), Some("another's"), "written: {stood}");
        assert!(stands(&shared.store, "05f6"), "a {stood} cost its presence");
        let made = mark.symlink_metadata().expect("the mark stands");
        assert!(made.file_type().is_file(), "a {stood} stands there still");
        assert_eq!(made.permissions().mode() & 0o777, 0o600, "over a {stood}");
        let named = fs::read_to_string(&mark).ok();
        assert_eq!(named.as_deref(), Some("05f6"), "over a {stood}");
        assert_eq!(says(taken), round + 1, "a {stood} taken away is said");
        woken(&shared, &holdings, &hold).expect("woken, it is that session");
        assert!(!mark.exists(), "woken, the mark is spent");
    }

    let unkept = format!(
        "isn't kept for its parked hold: its mark at {} can't be made",
        mark.display()
    );
    parks_once(&shared, &holdings, &hold, || {
        fs::create_dir(&mark).expect("a folder in the mark's place");
        fs::write(mark.join("held"), "").expect("which holds something");
    });
    assert!(!stands(&shared.store, "05f6"), "nothing is kept by it");
    assert_eq!(says(&unkept), 1, "and the log says where its mark is");
    assert_eq!(says(taken), 4, "nothing was taken away");
}

// A reading of the presences that came up short, or that gave one
// file up unread, says nothing of a session it left out: taken for
// one whose last word was no park, a parked session went as ended at
// the first look made while its file wouldn't read, which is what
// keeping it is against (council 000045). So what such a reading
// leaves out stands as it is, its leases with it, until a look reads
// it: as its connection closes, once it is kept, and as a node
// started after takes it up, whose mark waits the same way.
#[tokio::test]
async fn a_reading_that_left_a_session_out_ends_nothing_of_its_park() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    let unread = |given_up: bool, sessions: &[&str]| {
        if given_up {
            shared.store.give_up_presences(sessions);
        } else {
            shared.store.refuse_presences(sessions);
        }
    };
    for given_up in [false, true] {
        rests(&hold, false);
        let parking = connects(&shared, &holdings, Some(500));
        said_as(&parking, "parked").expect("it is present, parked");
        let leased = parking.lease(&json!([lease("mycelium:src/a.rs")]));
        assert!(leased.is_ok(), "it holds a lease: {leased:?}");
        rests(&hold, true);
        unread(given_up, &["05f6"]);
        parking.leave();
        holdings.let_go_ended(&shared);
        unread(given_up, &[]);
        assert!(stands(&shared.store, "05f6"), "unread, it is let go");
        let leased = held_for(&shared.store, "05f6");
        assert!(
            leased.is_some(),
            "nothing said it parked, so its lease stands"
        );
        assert!(!mark.exists(), "and nothing is marked by a guess");
        holdings.let_go_ended(&shared);
        assert!(mark.exists(), "read, it says its park and is kept");
        assert_eq!(held_for(&shared.store, "05f6"), None, "its leases go");

        unread(given_up, &["05f6"]);
        holdings.let_go_ended(&shared);
        unread(given_up, &[]);
        assert!(stands(&shared.store, "05f6"), "kept, then unread, it goes");
        assert!(mark.exists(), "and its mark with it");
        woken(&shared, &holdings, &hold).expect("woken, it is that session");
    }

    // A file given up unread leaves the reading whole: the mark of a
    // node started since waits for it all the same.
    parks(&shared, &holdings, &hold);
    shared.store.start_node_again();
    let after = Holdings::default();
    shared.store.give_up_presences(&["05f6"]);
    after.let_go_ended(&shared);
    assert!(mark.exists(), "given up unread, its mark is taken away");
    shared.store.give_up_presences(&[]);
    after.let_go_ended(&shared);
    assert_eq!(says("stands again as this node starts"), 1, "read, it is");
    woken(&shared, &after, &hold).expect("and woken, it is that session");
}

// The mark was spent as the woken program took the presence over,
// before its own presence was judged: one refused then for a cause
// that says nothing of whose the session is left a park with no
// mark, which no node started after could take up, so the program
// its hold woke was refused for good (council 000045). The mark is
// spent once the presence the program says is kept, or its hold of
// the session ends.
#[tokio::test]
async fn a_mark_is_spent_only_once_the_woken_programs_presence_is_kept() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");
    parks(&shared, &holdings, &hold);
    shared
        .store
        .refuse_own_presence(std::io::ErrorKind::PermissionDenied);
    let refused = woken(&shared, &holdings, &hold).expect_err("its folder refuses it once");
    assert!(refused.contains("isn't kept"), "refused as: {refused}");
    assert!(mark.exists(), "refused so, the park's mark is spent");

    shared.store.start_node_again();
    let after = Holdings::default();
    woken(&shared, &after, &hold).expect("a node started since takes it up");
    assert_eq!(says("stands again as this node starts"), 1, "by its mark");
    assert!(
        !mark.exists(),
        "kept as its program says it, the mark is spent"
    );
}
