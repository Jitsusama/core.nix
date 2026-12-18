//! A presence that names the machine reading it, as the node lists
//! it. A link carries what another machine says of its sessions, so
//! the hold, the starter and the holder's count such a presence's
//! body says are no machine's word of it: the node lists it held by
//! nobody, started by nobody and counted by nobody, where one that
//! names another machine is listed as its link wrote it. Nor is the
//! host its body says read, or any other word of its body: the node
//! lists it with an empty presence, so a look easing the machine, an
//! agents' machine's or home's, chooses no such session. Held by nobody and
//! hosted by nobody, whether it is on a person's screen can't be told
//! whatever it says of its screen, and where it says it is parked it reads
//! as ended and no more: a look weighs no such session at all.

use super::carries_itself::skiff_worker_machine;
use super::run_whole::QUEST;
use super::worker_machine_eases::{as_a_machine_beside, shares_its_quest};
use super::*;

/// A presence as a link writes one it carried from `machine`: held
/// as `held`, started by `starter` and joined by no terminal, as its
/// body says.
pub(super) fn carried(
    session: &str,
    address: &str,
    (machine, held, starter): (&str, &str, &str),
) -> Value {
    json!({"session": session, "addresses": [address], "groups": [],
           "busy": false, "state": "idle", "machine": machine,
           "at": jiff::Timestamp::now().to_string(),
           "heldAs": held, "startedByAs": starter, "joinedAs": {"joined": 0}})
}

/// What the node lists of `session`: its machine, its hold, its
/// starter and how many terminals are joined to it.
fn listed_of(
    node: &Shared<Memory>,
    session: &str,
) -> (String, Option<String>, Option<String>, Option<u32>) {
    let found = (node.lock().state.sessions().into_iter())
        .find(|one| one.id == session)
        .expect("the session is listed");
    (found.machine, found.held, found.started_by, found.joined)
}

// Read through the store and the node's own listing, where the harm
// was: a presence standing under skiff's own name on skiff claimed
// the hold its body named, and with it that hold's starter.
#[tokio::test]
async fn a_node_lists_no_hold_starter_or_count_of_a_presence_naming_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [("s-kelp", "KELP01", json!({}), true)];
    let (skiff, store) = skiff_woven(dir.path(), &present);
    let reed = carried("s-reed", "REED01", ("skiff", "5e551011", "HARBOR"));
    store.start_elsewhere("s-reed", "skiff", reed);
    let wren = carried("s-wren", "WREN01", ("tern", "7e4a0b12", "QUAY"));
    store.start_elsewhere("s-wren", "tern", wren);
    skiff.read_sessions();
    assert_eq!(
        listed_of(&skiff, "s-reed"),
        ("skiff".to_owned(), None, None, None),
        "one naming skiff says none of the three on skiff"
    );
    assert_eq!(
        listed_of(&skiff, "s-wren"),
        (
            "tern".to_owned(),
            Some("7e4a0b12".to_owned()),
            Some("QUAY".to_owned()),
            Some(0)
        ),
        "and tern's is listed as its link wrote it, by its own words"
    );
}

// Our council on the host's mend (000256, 10 December 2026): a
// hosted session here is joined by the words its own presence says
// view it, which a launcher opens a window with. One that names
// its reader says no host, so none of its words is given as how to
// join it, where skiff's own session is joined by its own.
#[tokio::test]
async fn a_node_gives_no_words_to_join_a_presence_naming_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let view = ["node", "host-join.ts", "--view", "--session", "s-kelp"];
    let hosted = json!({"host": "work-attended", "conversation": "c-kelp", "view": view});
    let present = [("s-kelp", "KELP01", json!({"hosted": hosted.clone()}), true)];
    let (skiff, store) = skiff_woven(dir.path(), &present);
    let mut reed = carried("s-reed", "REED01", ("skiff", "5e551011", "HARBOR"));
    reed["hosted"] = hosted;
    store.start_elsewhere("s-reed", "skiff", reed);
    skiff.read_sessions();
    let joined_by = |session: &str| {
        let found = (skiff.lock().state.sessions().into_iter())
            .find(|one| one.id == session)
            .expect("the session is listed");
        skiff.attach(&found)
    };
    assert_eq!(
        joined_by("s-kelp"),
        Some(view.map(str::to_owned).to_vec()),
        "skiff's own is joined by the words its presence says view it"
    );
    assert_eq!(
        joined_by("s-reed"),
        None,
        "one naming skiff is given no words, its own or the node's"
    );
}

// Our councils on that listing (000253 and 000255, 10 December
// 2026): the look keeps a park that no holder or host would wake,
// and the host was the body's own word, whatever machine the
// presence named. So one naming its reader that said a background
// host passed what keeps a session here for its hold and its
// screen. A reading of the mend that shut that, the same day,
// found the body's `screen` read ahead of any host: saying its
// window out of focus since the day before, such a session was told
// off the person's screen by its own word. It is listed with an
// empty presence now, so the look keeps it whatever its body claims:
// a fence, the wake of a hold the node said fenced, a host in the
// background or on a screen, a window long out of focus. Parked, the
// look's line is what a room with no such presence says, so each
// case holds first that the node lists it, on skiff.
#[tokio::test]
async fn a_machines_look_chooses_no_presence_naming_it_whatever_host_it_says() {
    let unsaid = "whether REED01 is on the person's screen can't be told";
    let cases = [
        ("idle", false, unsaid),
        ("idle", true, unsaid),
        ("parked", false, "no session runs on skiff"),
    ];
    for host in ["lantern-background", "lantern"] {
        for (state, unwatched, why) in cases {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let store = Memory::default();
            let machine = skiff_worker_machine(dir.path(), &store);
            shares_its_quest(dir.path());
            let mut says = claiming(state, QUEST, "fence");
            says["wake"] = json!(hold::wake(&machine.held, "5e551011"));
            says["hosted"] = json!({"host": host});
            if unwatched {
                says["screen"] = long_out_of_focus();
            }
            store.start_elsewhere("s-reed", "skiff", says);
            machine.read_sessions();
            assert_eq!(
                listed_of(&machine, "s-reed"),
                ("skiff".to_owned(), None, None, None),
                "{state} in {host}, it is listed, held by nobody"
            );
            over_its_processor(&dir.path().join("work.sock"));
            let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
            assert_eq!(
                (&line["choice"], &line["why"]),
                (&json!("nothing"), &json!(why)),
                "{state} in {host}, unwatched {unwatched}, it stays: {line}"
            );
        }
    }
}

/// What a presence naming skiff says to be chosen by a look there:
/// its `state`, its quest and the fence it claims, that the person
/// never wrote in it, and that it runs in the background.
fn claiming(state: &str, quest: &str, fence: &str) -> Value {
    let mut says = carried("s-reed", "REED01", ("skiff", "5e551011", "HARBOR"));
    says["state"] = json!(state);
    says["quest"] = json!(quest);
    says["fence"] = json!(fence);
    says["driven"] = json!(false);
    says["leases"] = json!({"background": true});
    says
}

/// A window as a presence says one out of focus since a day ago.
fn long_out_of_focus() -> Value {
    let since = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24);
    json!({"focused": false, "since": since.to_string()})
}

/// The lines of thirteen looks of a home node that serves the
/// quests' record and is over its processor, with `says` standing
/// as a presence that names it.
async fn home_looks_with(says: Value) -> Vec<Value> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let home = easing_skiff_shared(&socket, &json!({})).await;
    over_its_processor(&socket);
    let mut easing = Easing::after(&[], Vec::new(), 1);
    home.store.start_elsewhere("s-reed", "skiff", says);
    home.read_sessions();
    assert_eq!(
        listed_of(&home, "s-reed"),
        ("skiff".to_owned(), None, None, None),
        "it is listed, held by nobody"
    );
    let began = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(12);
    looks_from(&home, &mut easing, began, (0, 13), true).await
}

// The same council asked what a node that serves the quests' record
// does with such a presence, and it chose it: there a session's
// fence is what its body claims unless the node saw it run in a
// stricter one, and one it never saw run shows as unfenced, so a
// claim of the fence the machine beside runs stood, and with a
// background host nothing kept it. The carry was refused as it was
// asked, before anything was kept, and the node then asked no carry
// of any session for five minutes. Skiff's own session, listening
// where no screen can be told, stays as it did.
#[tokio::test]
async fn a_look_at_home_chooses_no_presence_naming_home_that_claims_a_fence() {
    let mut says = claiming("parked", "QEST-20261115-HARBOR", "strict");
    says["hosted"] = json!({"host": "work-background", "conversation": "c-reed"});
    let lines = home_looks_with(says).await;
    let last = lines.last().expect("a line");
    assert_eq!(
        (&last["choice"], &last["why"]),
        (
            &json!("nothing"),
            &json!("whether harbor is on the person's screen can't be told")
        ),
        "parked by its own word alone, it reads as ended and is weighed by no look: {last}"
    );
    assert!(
        lines.iter().all(|line| line["choice"] != "carry"),
        "and no look on the way chose a carry: {lines:?}"
    );
}

// The road the host's mend left (see the machine's case above): idle, no
// host said, its window out of focus since the day before by its own word.
// Home chose it, and its carry was refused as the other's was.
#[tokio::test]
async fn a_look_at_home_chooses_no_presence_naming_home_by_what_it_says_of_its_screen() {
    let mut says = claiming("idle", "QEST-20261115-HARBOR", "strict");
    says["screen"] = long_out_of_focus();
    let lines = home_looks_with(says).await;
    let last = lines.last().expect("a line");
    assert_eq!(
        (&last["choice"], &last["why"]),
        (
            &json!("nothing"),
            &json!(
                "whether harbor is on the person's screen can't be told; whether REED01 \
                 is on the person's screen can't be told"
            )
        ),
        "its word of its screen is no machine's: {last}"
    );
    assert!(
        lines.iter().all(|line| line["choice"] != "carry"),
        "and no look on the way chose a carry: {lines:?}"
    );
}

// What the whole library said of that mend as it was first written:
// a node telling of lost lanes read a presence gone from under this
// machine's own name as a stub only by its body's `relayedFrom`
// (`lost_moved.rs` holds that case), and with no body read it took
// the stub for a later going of its lane, so the loss on tern went
// untold. One listed with an empty presence says nothing of where its
// session went, whatever it said: a word of the lane gone from
// under skiff's own name, later than its going from tern and saying
// no `relayedFrom`, carries no lane on either. On main it did, and
// kept that loss from the cell that started the lane.
#[tokio::test]
async fn a_word_gone_under_this_machines_own_name_carries_no_lane_on() {
    use super::told_lost::{booked, lane_saying, looks_in, runs_here, started, told_lost};
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "m1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let went = jiff::Timestamp::now();
    let at = json!({"at": went.to_string()});
    lane_saying(&store, ("0m01", "LANE01"), ("tern", "m1"), 0, &at);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0m01", "tern").expect("let go");
    let later = went + jiff::SignedDuration::from_mins(2);
    let word = json!({"session": "0m01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "at": later.to_string()});
    store.start_elsewhere("0m01", "skiff", word);
    store.remove_presence("0m01", "skiff").expect("let go");
    looks_in(&skiff, 1);
    looks_in(&skiff, 13);
    looks_in(&skiff, 14);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its going from tern is told once: {told:?}");
    assert!(told[0].contains("on tern, held m1,"), "of tern: {told:?}");
}

// Our council on that mend (000260, 10 December 2026): it read a
// word already gone as a stub, but one that still stood at a look
// was asked first whose machine it stood under, and under skiff's
// own it read as skiff's own word of the lane moved on. So the
// going from tern was kept as a move on, for good, by one look at a
// file that named skiff, and the loss was never told though the
// file went a minute later. It was so before that mend too. One
// listed with its presence emptied is no machine's word while it
// stands either. Where the lane's machine can't be asked, as here,
// the telling waits until it goes.
#[tokio::test]
async fn a_word_standing_under_this_machines_own_name_keeps_no_move_on() {
    use super::told_lost::{booked, lane_saying, looks_in, runs_here, started, told_lost};
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "m1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let went = jiff::Timestamp::now();
    let at = json!({"at": went.to_string()});
    lane_saying(&store, ("0m01", "LANE01"), ("tern", "m1"), 0, &at);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0m01", "tern").expect("let go");
    let later = went + jiff::SignedDuration::from_mins(2);
    let word = json!({"session": "0m01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "at": later.to_string()});
    store.start_elsewhere("0m01", "skiff", word);
    looks_in(&skiff, 1);
    let kept = fs::read_to_string(dir.path().join("lost-asked-work.jsonl")).expect("its file");
    assert!(
        !kept.contains("\"session\""),
        "a look at it standing keeps no going as a move on: {kept}"
    );
    assert_eq!(
        told_lost(&store),
        [""; 0],
        "and tells nothing while it stands"
    );
    store.remove_presence("0m01", "skiff").expect("let go");
    looks_in(&skiff, 2);
    looks_in(&skiff, 13);
    looks_in(&skiff, 14);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "gone, tern's loss is told once: {told:?}");
    assert!(told[0].contains("on tern, held m1,"), "of tern: {told:?}");
}

// Our council on that second mend (000263, 10 December 2026): the
// case above takes the file away itself, and nothing in a running
// node does. And our council on the mend that then passed the file
// over (000265, the same day): while it stands the store takes no
// other machine's word of the lane's id, so the lane may run where
// it landed and nothing here can say so. Where the lane's machine
// can't be asked, as here where no link reaches tern, the going is
// told to nobody while the file stays: past the settle, and on.
// `lost_asked.rs` holds what is told where tern's node answers.
#[tokio::test]
async fn a_word_staying_under_this_machines_own_name_holds_a_loss_none_can_confirm() {
    use super::told_lost::{booked, lane_saying, looks_in, runs_here, started, told_lost};
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "m1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let went = jiff::Timestamp::now();
    let at = json!({"at": went.to_string()});
    lane_saying(&store, ("0m01", "LANE01"), ("tern", "m1"), 0, &at);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0m01", "tern").expect("let go");
    let later = went + jiff::SignedDuration::from_mins(2);
    let word = json!({"session": "0m01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "at": later.to_string()});
    store.start_elsewhere("0m01", "skiff", word);
    for minutes in [1, 9, 13, 14, 90] {
        looks_in(&skiff, minutes);
        assert_eq!(
            told_lost(&store),
            [""; 0],
            "{minutes} minutes on, nothing is told while it stands"
        );
    }
}

// Our council on the mend that asks such a lane's machine (000269,
// 10 December 2026): it counted the going's settle from when the
// lane went, so where the file stood past the settle and was then
// taken away, with no link to ask tern by, the loss was told at the
// very next look. While the file stands the store takes no other
// machine's word of the id (but that of one the file says it was
// relayed from), so a word that the session stands elsewhere can
// land only once the file is gone: the going is known anew at the
// look that finds it gone, and settles from there, as it did while
// the file counted as the session standing.
#[tokio::test]
async fn a_word_gone_from_under_this_machines_own_name_lets_its_lanes_going_settle_anew() {
    use super::told_lost::{booked, lane_saying, looks_in, runs_here, started, told_lost};
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "m1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let went = jiff::Timestamp::now();
    let at = json!({"at": went.to_string()});
    lane_saying(&store, ("0m01", "LANE01"), ("tern", "m1"), 0, &at);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0m01", "tern").expect("let go");
    let later = went + jiff::SignedDuration::from_mins(2);
    let word = json!({"session": "0m01", "addresses": ["LANE01"], "groups": [],
                      "state": "idle", "at": later.to_string()});
    store.start_elsewhere("0m01", "skiff", word);
    for minutes in [1, 13] {
        looks_in(&skiff, minutes);
    }
    store.remove_presence("0m01", "skiff").expect("let go");
    for minutes in [14, 20] {
        looks_in(&skiff, minutes);
        assert_eq!(
            told_lost(&store),
            [""; 0],
            "{minutes} minutes on, the going known anew has yet to settle"
        );
    }
    looks_in(&skiff, 25);
    looks_in(&skiff, 26);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "settled, tern's loss is told once: {told:?}");
    assert!(told[0].contains("on tern, held m1,"), "of tern: {told:?}");
}
