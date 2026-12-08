//! A lane that is no loss where a node might take it for one: an end
//! noted of the hold that was asked, by whatever name its machine
//! answers, and a lane that went on to stand on another machine,
//! this one among them.

use super::told_lost::{
    booked, ended_here, lane_on, lane_saying, looks_in, runs_here, started, told_lost,
};
use super::*;

/// Has `skiff` take this process, which asks it, for a shell in the
/// person's terminal, by a stand-in for /proc in `dir`.
fn asked_by_the_person(dir: &Path, skiff: &mut Shared<Memory>) {
    let procs = dir.join("proc");
    let client = procs.join(std::process::id().to_string());
    fs::create_dir_all(&client).expect("its folder");
    fs::write(client.join("status"), "Name:\tsh\nPPid:\t1\n").expect("its status");
    let group = "0::/user.slice/user-1000.slice/user@1000.service/session.slice/kitty.scope\n";
    fs::write(client.join("cgroup"), group).expect("its group");
    skiff.processes = Arc::new(Processes::Folder(procs));
    skiff.client = i32::try_from(std::process::id()).ok();
}

// Our council 000128, 7 December 2026: the end a node noted as
// relayed was the machine and hold its far end answered, not the one
// it asked. A machine answering by another name had this node keep
// a pair no going matches as ended on purpose, and the lane truly
// asked was told as lost ten minutes on.
#[tokio::test]
async fn the_end_noted_is_of_the_hold_asked_by_whatever_name_its_machine_answers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "a1", &json!({}));
    booked(dir.path(), "osprey", "b1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0a01", "LANE01"), ("tern", "a1"), 0);
    lane_on(&store, ("0b01", "LANE02"), ("osprey", "b1"), 0);
    let mut skiff = started(dir.path(), &store);
    asked_by_the_person(dir.path(), &mut skiff);
    // Tern answers of the hold asked, by another machine's name.
    let ends = skiff.asks.ending_another_as("tern", "a1", ("osprey", "a1"));

    let ended = skiff.end("a1", None).await;
    assert!(
        matches!(ended, Ok(Response::Ended { .. })),
        "tern takes the end the person asks: {ended:?}"
    );
    let asked = ends.lock().expect("the ends asked").len();
    assert_eq!(asked, 1, "one end is asked of tern");

    // Both go: the one asked as asked, the other with no end asked.
    store.remove_presence("0a01", "tern").expect("let go");
    store.remove_presence("0b01", "osprey").expect("let go");
    looks_in(&skiff, 1);
    looks_in(&skiff, 12);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding: {told:?}");
    assert!(
        told[0].contains("held b1,") && !told[0].contains("held a1,"),
        "the hold asked is no loss, and the other machine's still is: {told:?}"
    );
}

// Our council 000129, 8 December 2026: an answer that names another
// hold than the one asked is the one sign the hold asked may not
// have ended, and it was noted as ended on purpose all the same, so
// had it run on and been lost its starter was told nothing. Neither
// hold is noted, and the answer goes back as its machine gave it.
#[tokio::test]
async fn an_end_answered_as_another_hold_is_noted_of_neither() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "a1", &json!({}));
    booked(dir.path(), "osprey", "b1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0a01", "LANE01"), ("tern", "a1"), 0);
    lane_on(&store, ("0b01", "LANE02"), ("osprey", "b1"), 0);
    let mut skiff = started(dir.path(), &store);
    asked_by_the_person(dir.path(), &mut skiff);
    let ends = skiff.asks.ending_another_as("tern", "a1", ("osprey", "b1"));

    match skiff.end("a1", None).await {
        Ok(Response::Ended { machine, held, .. }) => assert_eq!(
            (machine.as_str(), held.as_str()),
            ("osprey", "b1"),
            "the answer goes back as tern gave it"
        ),
        other => panic!("tern takes the end the person asks: {other:?}"),
    }
    let asked = ends.lock().expect("the ends asked").clone();
    assert_eq!(asked.len(), 1, "one end is asked of tern: {asked:?}");
    assert_eq!(asked[0].0, "a1", "of the hold the person named");
    let logged = crate::lines::said();
    let both = "tern answered the end of a1 this node asked of it as an end of b1 on osprey";
    assert!(
        logged.iter().any(|line| line.contains(both)),
        "the log says both holds, each as what it is: {logged:?}"
    );

    // Both go, and nothing says either was ended on purpose.
    store.remove_presence("0a01", "tern").expect("let go");
    store.remove_presence("0b01", "osprey").expect("let go");
    looks_in(&skiff, 1);
    looks_in(&skiff, 12);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding: {told:?}");
    assert!(
        told[0].contains("held a1,") && told[0].contains("held b1,"),
        "the hold asked and the one tern named are both told: {told:?}"
    );
}

// Our council 000131, 8 December 2026: both cases of an answer of
// another hold had the machine name another machine too, so nothing
// stood the plainest wrong answer, a machine answering in its own
// name of another of its own holds, where noting the hold it named
// is most tempting: it did say it ended that one.
#[tokio::test]
async fn an_end_answered_as_another_of_its_machines_own_holds_is_noted_of_neither() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "a1", &json!({}));
    booked(dir.path(), "tern", "b1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0a01", "LANE01"), ("tern", "a1"), 0);
    lane_on(&store, ("0b01", "LANE02"), ("tern", "b1"), 0);
    let mut skiff = started(dir.path(), &store);
    asked_by_the_person(dir.path(), &mut skiff);
    let _ends = skiff.asks.ending_another_as("tern", "a1", ("tern", "b1"));

    let ended = skiff.end("a1", None).await;
    assert!(
        matches!(ended, Ok(Response::Ended { .. })),
        "tern takes the end the person asks: {ended:?}"
    );
    let logged = crate::lines::said();
    let both = "tern answered the end of a1 this node asked of it as an end of b1 on tern";
    assert!(
        logged.iter().any(|line| line.contains(both)),
        "the log says both holds: {logged:?}"
    );

    store.remove_presence("0a01", "tern").expect("let go");
    store.remove_presence("0b01", "tern").expect("let go");
    looks_in(&skiff, 1);
    looks_in(&skiff, 12);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding: {told:?}");
    assert!(
        told[0].contains("held a1,") && told[0].contains("held b1,"),
        "the hold asked and the one tern named are both told: {told:?}"
    );
}

/// Whether skiff's file of relayed ends in `dir` keeps any going as
/// a move on.
fn keeps_a_move_on(dir: &Path) -> bool {
    let kept = fs::read_to_string(dir.join("lost-asked-work.jsonl")).expect("its file");
    kept.contains("\"session\"")
}

// The same council: a going was kept as a move on where any presence
// of the lane's id stood under another machine's name, whatever it
// said: a home node's stub of the lane on the very machine it had
// ended on, or a word of it written long before it went. One look
// at either kept a real loss from its starter for eight days, where
// before it only held the telling back while that presence stood.
#[tokio::test]
async fn a_stub_or_an_older_word_elsewhere_is_no_move_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "s1", &json!({}));
    booked(dir.path(), "tern", "p1", &json!({}));
    booked(dir.path(), "tern", "n1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0s01", "LANE01"), ("tern", "s1"), 30);
    lane_on(&store, ("0p01", "LANE02"), ("tern", "p1"), 30);
    lane_on(&store, ("0n01", "LANE03"), ("tern", "n1"), 30);
    let skiff = started(dir.path(), &store);
    for gone in ["0s01", "0p01", "0n01"] {
        store.remove_presence(gone, "tern").expect("let go");
    }
    // Kestrel's stub of the first, the machine it lives on named,
    // and with a time after the going: one no link keeps so, since a
    // link takes a stub's time away, but a store left by a build
    // from before links did may hold. The time makes it no more a
    // machine's own word.
    let stub = json!({"session": "0s01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "relayedFrom": "tern",
                      "at": jiff::Timestamp::now().to_string()});
    store.start_elsewhere("0s01", "kestrel", stub);
    // Gull's own word of the third, whose time reads as none, so
    // nothing says it was written after the going.
    let timeless = json!({"session": "0n01", "addresses": ["LANE03"], "groups": [],
                          "state": "idle", "at": "soon"});
    store.start_elsewhere("0n01", "gull", timeless);
    // And heron's own word of the second, from an hour ago, before
    // it went from tern.
    let old = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(60);
    let parked = json!({"session": "0p01", "addresses": ["LANE02"], "groups": [],
                        "state": "idle", "at": old.to_string()});
    store.start_elsewhere("0p01", "heron", parked);
    looks_in(&skiff, 1);
    assert!(!keeps_a_move_on(dir.path()), "none is kept as a move on");
    // Past the ten minutes a going settles in, each still standing.
    looks_in(&skiff, 13);
    assert!(!keeps_a_move_on(dir.path()), "nor once each has settled");
    assert_eq!(told_lost(&store).len(), 0, "each is held back as it stands");

    store.remove_presence("0s01", "kestrel").expect("let go");
    store.remove_presence("0p01", "heron").expect("let go");
    store.remove_presence("0n01", "gull").expect("let go");
    looks_in(&skiff, 14);
    assert_eq!(told_lost(&store).len(), 0, "each is gone from then");
    looks_in(&skiff, 26);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding: {told:?}");
    assert!(
        ["held s1,", "held p1,", "held n1,"]
            .iter()
            .all(|lane| told[0].contains(lane)),
        "each is told as lost on tern once it stands nowhere: {told:?}"
    );
}

// Our council 000131, 8 December 2026: the case above stands a stub
// no link keeps. A link keeps a stub with no time, so the node reads
// it as no session at all: it is no move on, and it holds no telling
// back either, though the words of 8 December said it did. The lane
// is told ten minutes after its machine said it went, its stub
// standing or not.
#[tokio::test]
async fn a_stub_as_a_link_keeps_it_holds_no_telling_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "s1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0s01", "LANE01"), ("tern", "s1"), 30);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0s01", "tern").expect("let go");
    let stub = json!({"session": "0s01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "relayedFrom": "tern"});
    store.start_elsewhere("0s01", "kestrel", stub);
    looks_in(&skiff, 1);
    assert_eq!(told_lost(&store).len(), 0, "its going has not settled");
    looks_in(&skiff, 12);
    assert!(!keeps_a_move_on(dir.path()), "a stub is no move on");
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "told with its stub standing: {told:?}");
    assert!(told[0].contains("on tern, held s1,"), "of tern: {told:?}");
}

// A hand mutant of 8 December 2026 lived: nothing held that a lane
// standing again on the machine it went from is no move on, though
// its word there is written after it went. Our council 000131 asked
// that it end by who is told, not by what the file holds alone, and
// our council 000138 found no telling that differs: a lane wrongly
// kept so is still told once it goes again, since what is kept is
// of the going seen. So the file's line is what holds it, and the
// end holds only that a going again is judged afresh and told once.
#[tokio::test]
async fn a_lane_back_on_the_machine_it_went_from_is_no_move_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "r1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0r01", "LANE01"), ("tern", "r1"), 30);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0r01", "tern").expect("let go");
    lane_on(&store, ("0r01", "LANE01"), ("tern", "r1"), 0);
    looks_in(&skiff, 1);
    assert!(!keeps_a_move_on(dir.path()), "it went nowhere else");

    store.remove_presence("0r01", "tern").expect("let go");
    looks_in(&skiff, 2);
    looks_in(&skiff, 14);
    looks_in(&skiff, 15);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its going again is told once: {told:?}");
    assert!(told[0].contains("on tern, held r1,"), "of tern: {told:?}");
}

// Our council 000129 asked who is told of a lane that moved to this
// machine and is then killed here, its going from the room it left
// being told of no more. Its end here is judged as any lane's here
// is: where this machine's book names a cell for the hold it landed
// in, that cell is told once, of this machine. (An arrival the book
// charges to no cell and names no owner for is told to nobody, as
// any such hold here is.)
//
// Our council 000138, 8 December 2026: a landing that says what
// relayed it is kept as a move on since that day, so its end here is
// told of the machine it left no more. Killed here in a hold the
// book names a cell for, it is still told, of this machine: the half
// that shows the loss reaches someone.
#[tokio::test]
async fn a_lane_that_moved_here_and_is_killed_here_is_told_of_this_machine() {
    for relayed in [json!({}), json!({"relayedFrom": "tern"})] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        booked(dir.path(), "tern", "k1", &json!({}));
        booked(dir.path(), "skiff", "k2", &json!({}));
        let store = Memory::default();
        runs_here(&store, "OAR001");
        lane_on(&store, ("0k01", "LANE01"), ("tern", "k1"), 30);
        let skiff = started(dir.path(), &store);
        store.remove_presence("0k01", "tern").expect("let go");
        let here = |lives: bool| {
            let mut says = json!({"session": "0k01", "addresses": ["LANE01"], "groups": [],
                                  "state": "idle", "owner": {"pid": 4242},
                                  "at": jiff::Timestamp::now().to_string()});
            for (key, value) in relayed.as_object().into_iter().flatten() {
                says[key] = value.clone();
            }
            store.start_here("0k01", says, lives);
        };
        here(true);
        looks_in(&skiff, 1);
        assert!(keeps_a_move_on(dir.path()), "it moved on to skiff");
        assert_eq!(told_lost(&store).len(), 0, "it stands here");

        // Killed here, as the holder of the hold it landed in keeps.
        ended_here(dir.path(), "k2", 0, &json!({"signal": 9, "pid": 4242}));
        here(false);
        skiff.read_sessions();
        skiff.tell_idle();
        looks_in(&skiff, 14);
        let told = told_lost(&store);
        assert_eq!(told.len(), 1, "its starter is told once: {told:?}");
        assert!(
            told[0].contains("LANE01 on skiff, held k2,") && !told[0].contains("on tern"),
            "of this machine, where it was lost, and not of tern: {told:?}"
        );
    }
}

// The same council: a lane that left its room and stood on this
// node's own machine, carried here or brought back here by its
// notice's own words, was held back only while it stood. No store
// says a session of this machine went, so once it ended here, asked
// or not, its starter was told it was lost on the room it had left,
// with words to bring it back, for the week that room's last word of
// it is kept.
#[tokio::test]
async fn a_lane_that_went_on_to_this_machine_and_ended_here_is_no_loss_where_it_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "m1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0m01", "LANE01"), ("tern", "m1"), 30);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0m01", "tern").expect("let go");
    // A carry lands it here, written by this process so it can go.
    let here = json!({"session": "0m01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "owner": {"pid": std::process::id()},
                      "at": jiff::Timestamp::now().to_string()});
    store.start_here("0m01", here, true);
    looks_in(&skiff, 1);
    assert_eq!(told_lost(&store).len(), 0, "it stands here");

    store.remove_own_presence("0m01").expect("it ends here");
    looks_in(&skiff, 2);
    looks_in(&skiff, 14);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "where it left is no loss: {told:?}");

    // Nor to a node started again, which reads that it went on.
    let again = started(dir.path(), &store);
    looks_in(&again, 14);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "nor once the node starts again: {told:?}");

    // Back on tern and lost there, it is judged afresh: what is kept
    // is of the going it saw, not of every going from tern.
    lane_on(&store, ("0m01", "LANE01"), ("tern", "m1"), 0);
    looks_in(&again, 20);
    store.remove_presence("0m01", "tern").expect("let go");
    looks_in(&again, 21);
    looks_in(&again, 33);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "a later loss on tern is told: {told:?}");
}

// Our council 000131, 8 December 2026: whether a word was its
// machine's own was read off the word alone, so a session that
// landed on this machine and said `relayedFrom`, as whatever writes
// its presence here may have it say, was taken for a stub. Its move
// on was never kept, and once it ended here its starter was told it
// was lost on the room it had left, with words to bring it back
// there. A session under this machine's name is this machine's own
// word whatever it says relayed it.
#[tokio::test]
async fn a_lane_that_landed_here_went_on_whatever_its_word_says_relayed_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "m1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0m01", "LANE01"), ("tern", "m1"), 30);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0m01", "tern").expect("let go");
    let here = json!({"session": "0m01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "owner": {"pid": std::process::id()},
                      "relayedFrom": "tern",
                      "at": jiff::Timestamp::now().to_string()});
    store.start_here("0m01", here, true);
    looks_in(&skiff, 1);
    assert!(keeps_a_move_on(dir.path()), "it moved on to skiff");

    store.remove_own_presence("0m01").expect("it ends here");
    looks_in(&skiff, 2);
    looks_in(&skiff, 14);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "where it left is no loss: {told:?}");
}

// The same council: a move on is told from a word written before by
// the two times alone, each its own machine's clock. Where the word
// a lane lands with reads no later than the one it went with, a
// clock behind by as much as the move took or more, it is no move
// on: held back while it stands, and once it ends here its starter
// is told it was lost where it left. That is the cost of asking a
// later time at all, said here so a change to it is seen. Our
// council 000138: the case read the clock twice, five seconds apart,
// so a builder stalled that long between them failed it, and it
// never stood the very time. Each time is now one the case names:
// the time it went with, and five seconds before it.
#[tokio::test]
async fn a_landing_word_no_later_than_the_going_is_no_move_on() {
    let went = jiff::Timestamp::now();
    let before = went - jiff::SignedDuration::from_secs(5);
    for (landed, held) in [(went, "c1"), (before, "c2")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        booked(dir.path(), "tern", held, &json!({}));
        let store = Memory::default();
        runs_here(&store, "OAR001");
        let at = json!({"at": went.to_string()});
        lane_saying(&store, ("0c01", "LANE01"), ("tern", held), 0, &at);
        let skiff = started(dir.path(), &store);
        store.remove_presence("0c01", "tern").expect("let go");
        let here = json!({"session": "0c01", "addresses": ["LANE01"], "groups": [],
                          "state": "idle", "owner": {"pid": std::process::id()},
                          "at": landed.to_string()});
        store.start_here("0c01", here, true);
        looks_in(&skiff, 1);
        looks_in(&skiff, 13);
        assert!(
            !keeps_a_move_on(dir.path()),
            "a word of {landed} after a going of {went} reads as no move on"
        );
        assert_eq!(told_lost(&store).len(), 0, "held back as it stands here");

        store.remove_own_presence("0c01").expect("it ends here");
        looks_in(&skiff, 14);
        looks_in(&skiff, 26);
        looks_in(&skiff, 27);
        let told = told_lost(&store);
        assert_eq!(told.len(), 1, "told once: {told:?}");
        let of_tern = format!("on tern, held {held},");
        assert!(told[0].contains(&of_tern), "of tern: {told:?}");
    }
}

// Our council 000138, 8 December 2026: the other half of what the
// two clocks cost, and the worse one, since it is silent. A word of
// the lane from before it went, on a machine whose clock runs ahead,
// reads later than the going. So it reads as a move on, and the
// lane's loss where it went from is kept from its starter for the
// eight days a move on is kept. Said here so the cost is seen, and a
// mend of it fails this case and says so.
#[tokio::test]
async fn an_older_word_under_a_clock_ahead_reads_as_a_move_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "h1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let went = jiff::Timestamp::now();
    let at = json!({"at": went.to_string()});
    lane_saying(&store, ("0h01", "LANE01"), ("tern", "h1"), 0, &at);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0h01", "tern").expect("let go");
    // Heron's word of it, parked there before it was carried to
    // tern, by a clock two minutes ahead of tern's. It is stood
    // once tern's has gone: the store here keeps one word of a
    // session.
    let ahead = went + jiff::SignedDuration::from_mins(2);
    let parked = json!({"at": ahead.to_string(), "state": "parked"});
    lane_saying(&store, ("0h01", "LANE01"), ("heron", "h0"), 0, &parked);
    looks_in(&skiff, 1);
    assert!(keeps_a_move_on(dir.path()), "it reads as a move on");

    store.remove_presence("0h01", "heron").expect("let go");
    looks_in(&skiff, 2);
    looks_in(&skiff, 14);
    looks_in(&skiff, 15);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "its loss on tern reaches nobody: {told:?}");
}
