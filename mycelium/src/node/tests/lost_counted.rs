//! The line the node's log says where a machine's node said nothing
//! of the lanes asked of it: by how many of them a presence that
//! names this machine shuts out, by which machine's ask it is said
//! of, and by which way the ask came back with nothing. A lane shut
//! out is told on `ended` alone, so where its machine says nothing
//! it is told to nobody, and the line counts it apart.

use super::carried::{carried, heard, said};
use super::lost_asked::{
    Link, gone_from_tern, handed_nothing, looks_until, names_skiff, passes, skiff_linked, terns_end,
};
use super::told_lost::{booked, lane_on, looks_in, runs_here, told_lost};
use super::*;

/// The log's lines of a machine's node that said nothing of how
/// lanes stand there, sorted.
fn said_nothing() -> Vec<String> {
    let of_it = |line: &String| line.contains("said nothing of how");
    let mut said: Vec<String> = crate::lines::said().into_iter().filter(of_it).collect();
    said.sort();
    said
}

/// What tern's link answers `asked` where tern's node refuses it.
fn busy(asked: &Value, machine: &str) -> Value {
    json!({"ask": asked["ask"], "reply": {"Err": format!("{machine} is busy")}})
}

/// Skiff over `store`, as [`skiff_linked`] makes it, with the ends
/// of tern's link and of osprey's both carried before its first
/// look, and that look made.
async fn skiff_linked_to_both(dir: &Path, store: &Memory) -> (Shared<Memory>, Link, Link) {
    let first = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(48);
    let kept = json!({"first": first.to_string()});
    fs::write(dir.join("lost-asked-work.jsonl"), format!("{kept}\n")).expect("kept");
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.held = dir.join("held");
    let tern = carried(&skiff, &terns_end()).await;
    let ospreys_end = json!({"Carry": {"machine": "osprey", "reopens": true, "stands": true}});
    let osprey = carried(&skiff, &ospreys_end).await;
    looks_in(&skiff, 0);
    (skiff, tern, osprey)
}

// Our council on the count (000279, 10 December 2026): one case read
// it, at one lane shut out of two. Two of three are counted so, and
// the one lane left is told as before.
#[tokio::test]
async fn the_log_counts_two_lanes_shut_out_of_three_a_node_gave_no_answer_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    runs_here(&store, "OAR001");
    for (held, id, lane) in [
        ("w1", "0w01", "LANE01"),
        ("w2", "0w02", "LANE02"),
        ("w3", "0w03", "LANE03"),
    ] {
        booked(dir.path(), "tern", held, &json!({}));
        gone_from_tern(&store, (id, lane), held);
    }
    names_skiff(&store, ("0w01", "LANE01"));
    names_skiff(&store, ("0w02", "LANE02"));

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    said(&mut writing, &busy(&asked, "tern")).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    assert_eq!(
        said_nothing(),
        [
            "tern's node said nothing of how the sessions of 3 lanes stand there, so each is \
             told as before it was asked, saying so, but the 2 of them a presence that names \
             this machine shuts out, told to nobody: tern is busy"
        ],
        "the log counts the two apart"
    );
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding: {told:?}");
    assert!(
        told[0].contains("- LANE03 on ")
            && !told[0].contains("- LANE01 on ")
            && !told[0].contains("- LANE02 on "),
        "of the lane no word of here shuts out alone: {told:?}"
    );
}

// The same council: the lanes shut out are gathered over the whole
// look, every machine's, and each ask's line counts its own alone.
// One case asked one machine, where the look's count and the ask's
// are one number.
#[tokio::test]
async fn the_log_counts_each_machines_own_lanes_shut_out_and_no_others() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    runs_here(&store, "OAR001");
    for (held, id, lane) in [("x1", "0x01", "LANE01"), ("x2", "0x02", "LANE02")] {
        booked(dir.path(), "tern", held, &json!({}));
        gone_from_tern(&store, (id, lane), held);
    }
    names_skiff(&store, ("0x01", "LANE01"));
    for (held, id, lane) in [("x3", "0x03", "LANE03"), ("x4", "0x04", "LANE04")] {
        booked(dir.path(), "osprey", held, &json!({}));
        lane_on(&store, (id, lane), ("osprey", held), 11);
        store.remove_presence(id, "osprey").expect("let go");
    }

    let (skiff, mut tern, mut osprey) = skiff_linked_to_both(dir.path(), &store).await;
    let asked = heard(&mut tern.0).await;
    said(&mut tern.1, &busy(&asked, "tern")).await;
    let asked = heard(&mut osprey.0).await;
    said(&mut osprey.1, &busy(&asked, "osprey")).await;
    looks_until(&skiff, 1, || said_nothing().len() == 2).await;
    assert_eq!(
        said_nothing(),
        [
            "osprey's node said nothing of how the sessions of 2 lanes stand there, so each \
             is told as before it was asked, saying so: osprey is busy",
            "tern's node said nothing of how the sessions of 2 lanes stand there, so each is \
             told as before it was asked, saying so, but the 1 of them a presence that names \
             this machine shuts out, told to nobody: tern is busy",
        ],
        "tern's line counts tern's one, and osprey's none"
    );
}

// The same council: the page said the line of a refusal and of no
// answer in time alone. It is said wherever the ask comes back with
// a reason: of a silence past the link's wait, and of an end from
// before the ask, which is handed none, as of a refusal.
#[tokio::test]
async fn the_log_says_so_of_a_silence_and_of_an_end_that_carries_no_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = json!({"Carry": {"machine": "tern", "reopens": true}});
    for (case, carry, asked) in [("s1", terns_end(), true), ("s2", older, false)] {
        let dir = dir.path().join(case);
        fs::create_dir_all(&dir).expect("a folder of its own");
        booked(&dir, "tern", case, &json!({}));
        let store = Memory::default();
        runs_here(&store, "OAR001");
        gone_from_tern(&store, ("0s01", "LANE01"), case);
        let before = said_nothing().len();

        let (skiff, (mut lines, _writing)) = skiff_linked(&dir, &store, &carry).await;
        if asked {
            heard(&mut lines).await;
            // Past the thirty seconds a link gives an answer.
            passes(Duration::from_secs(31)).await;
        }
        looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
        let said = crate::lines::said();
        let of_it: Vec<&String> = (said.iter())
            .filter(|line| line.contains("said nothing of how"))
            .skip(before)
            .collect();
        assert_eq!(of_it.len(), 1, "{case}: the log says so once: {of_it:?}");
        assert!(
            of_it[0].starts_with(
                "tern's node said nothing of how the sessions of 1 lanes stand there, so each \
                 is told as before it was asked, saying so: "
            ),
            "{case}: in the words it says of a refusal: {of_it:?}"
        );
    }
}

// The same council: a lane shut out whose session's name its
// machine would refuse the whole ask for is asked of nobody, and
// unasked it is told to nobody as any shut out is. No case walked
// it, and telling such a lane as one that couldn't be asked, as a
// lane not shut out is told, left every case passing.
#[tokio::test]
async fn a_lane_shut_out_under_a_name_too_long_to_ask_of_is_told_to_nobody_unasked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "y1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let long = "0y".repeat(65);
    gone_from_tern(&store, (&long, "LANE01"), "y1");
    names_skiff(&store, (&long, "LANE01"));

    let (skiff, (mut lines, _writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let hushed = || {
        crate::lines::said()
            .into_iter()
            .filter(|line| line.ends_with("is told as ended to nobody"))
            .collect::<Vec<_>>()
    };
    looks_until(&skiff, 1, || !hushed().is_empty()).await;
    looks_in(&skiff, 2);
    assert_eq!(
        hushed(),
        [format!(
            "tern's node didn't say the session {long} ended there, and a presence that names \
             this machine keeps any other machine's word of it out, so its lane, held y1, is \
             told as ended to nobody"
        )],
        "the log says once why it is told to nobody"
    );
    assert!(handed_nothing(&mut lines).await, "tern is asked nothing");
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "and nobody is told of it"
    );
}

// The same council: where every lane asked is shut out the line
// said that each is told as before it was asked and then that all
// of them are told to nobody. It says the second alone.
#[tokio::test]
async fn the_log_says_none_is_told_where_every_lane_a_node_gave_no_answer_of_is_shut_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    runs_here(&store, "OAR001");
    for (held, id, lane) in [("z1", "0z01", "LANE01"), ("z2", "0z02", "LANE02")] {
        booked(dir.path(), "tern", held, &json!({}));
        gone_from_tern(&store, (id, lane), held);
        names_skiff(&store, (id, lane));
    }

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    said(&mut writing, &busy(&asked, "tern")).await;
    looks_until(&skiff, 1, || !said_nothing().is_empty()).await;
    looks_in(&skiff, 2);
    assert_eq!(
        said_nothing(),
        [
            "tern's node said nothing of how the sessions of 2 lanes stand there, and a \
             presence that names this machine shuts each of them out, so none is told to \
             anybody: tern is busy"
        ],
        "the log says of all of them what is so"
    );
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "and nobody is told of either"
    );
}

// Our councils on the count (000279 and 000282, December 2026): it
// was taken as the ask was put, and each lane judged at the look
// that reads what came back. A presence that comes to go by a
// lane's id while its ask is out shuts it out at that look, where
// the line said it was told as before it was asked.
#[tokio::test]
async fn the_log_counts_a_lane_shut_out_while_its_ask_was_out_as_shut_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "u1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0u01", "LANE01"), "u1");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    names_skiff(&store, ("0u01", "LANE01"));
    said(&mut writing, &busy(&asked, "tern")).await;
    looks_until(&skiff, 1, || !said_nothing().is_empty()).await;
    looks_in(&skiff, 2);
    assert_eq!(
        said_nothing(),
        [
            "tern's node said nothing of how the sessions of 1 lanes stand there, and a \
             presence that names this machine shuts each of them out, so none is told to \
             anybody: tern is busy"
        ],
        "the log says what the look that read it did"
    );
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "and nobody is told of it"
    );
}

// And one that goes while the ask is out: the lane's going is known
// anew and its ask let go, so nothing is told of it at that look,
// where the line said a presence shut it out.
#[tokio::test]
async fn the_log_says_nothing_is_told_of_a_lane_let_go_while_its_ask_was_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "v1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0v01", "LANE01"), "v1");
    names_skiff(&store, ("0v01", "LANE01"));

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    store.remove_presence("0v01", "skiff").expect("let go");
    said(&mut writing, &busy(&asked, "tern")).await;
    looks_until(&skiff, 1, || !said_nothing().is_empty()).await;
    looks_in(&skiff, 2);
    assert_eq!(
        said_nothing(),
        [
            "tern's node said nothing of how the sessions of 1 lanes stand there, and at \
             this look none of them is a lost lane to tell of: tern is busy"
        ],
        "the log says what the look that read it did"
    );
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "and nobody is told of it"
    );
}

// Our council on the mend of the look's two races (000286, 11
// December 2026): a lane a cell was told of, let go under such a
// presence, is asked once more when it goes. Where one comes to
// stand again while that ask is out and the ask comes back with a
// reason, the lane is let go again and told to nobody: the line
// said it was told as before it was asked. It is asked once more
// when that presence goes too, and the second cell told on that.
#[tokio::test]
async fn the_log_counts_a_told_lane_shut_out_again_while_asked_once_more_as_shut_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "w1", &json!({"owner": "OAR002"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0w01", "LANE01"), "w1");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    said(&mut writing, &busy(&asked, "tern")).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    names_skiff(&store, ("0w01", "LANE01"));
    runs_here(&store, "OAR002");
    looks_in(&skiff, 2);
    store.remove_presence("0w01", "skiff").expect("let go");
    // The look that finds it gone, and the first a settle past it.
    looks_in(&skiff, 3);
    looks_in(&skiff, 13);
    let again = heard(&mut lines).await;

    names_skiff(&store, ("0w01", "LANE01"));
    said(&mut writing, &busy(&again, "tern")).await;
    looks_until(&skiff, 14, || said_nothing().len() > 1).await;
    looks_in(&skiff, 15);
    assert_eq!(
        said_nothing(),
        [
            "tern's node said nothing of how the sessions of 1 lanes stand there, and a \
             presence that names this machine shuts each of them out, so none is told to \
             anybody: tern is busy",
            "tern's node said nothing of how the sessions of 1 lanes stand there, so each \
             is told as before it was asked, saying so: tern is busy"
        ],
        "the second line says what the look that read it did"
    );
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "nobody more is told under it: {told:?}");
    let hushed = "didn't say the session 0w01 ended there";
    let said_so = crate::lines::said();
    assert!(
        !said_so.iter().any(|line| line.contains(hushed)),
        "nor is the lane hushed: {said_so:?}"
    );

    store.remove_presence("0w01", "skiff").expect("let go");
    looks_in(&skiff, 16);
    looks_in(&skiff, 26);
    let third = heard(&mut lines).await;
    let ended = json!({"0w01": {"is": "ended", "since": "2026-12-10T07:00:00Z"}});
    let fresh = json!({"ask": third["ask"], "reply": {"Ok": {"Stands": ended}}});
    said(&mut writing, &fresh).await;
    looks_until(&skiff, 27, || told_lost(&store).len() > 1).await;
    looks_in(&skiff, 28);
    let told = told_lost(&store);
    assert_eq!(told.len(), 2, "the second cell is told once: {told:?}");
}

// Our council on the count at the look (000287, 11 December 2026):
// no case read N where only some of the lanes an ask named are
// lost lanes yet at the look. One of two is let go while the ask
// is out: the line counts the one left, which is told as before.
#[tokio::test]
async fn the_log_counts_only_the_lanes_lost_yet_at_the_look_of_those_an_ask_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    runs_here(&store, "OAR001");
    for (held, id, lane) in [("y1", "0y01", "LANE01"), ("y2", "0y02", "LANE02")] {
        booked(dir.path(), "tern", held, &json!({}));
        gone_from_tern(&store, (id, lane), held);
    }
    names_skiff(&store, ("0y02", "LANE02"));

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Stands": {"sessions": ["0y01", "0y02"]}}),
        "one ask names both"
    );
    store.remove_presence("0y02", "skiff").expect("let go");
    said(&mut writing, &busy(&asked, "tern")).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    assert_eq!(
        said_nothing(),
        [
            "tern's node said nothing of how the sessions of 1 lanes stand there, so each is \
             told as before it was asked, saying so: tern is busy"
        ],
        "the log counts the one lane left"
    );
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "which is told: {told:?}");
}
