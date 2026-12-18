//! What a node weighs before it says a link would rest, asked at its
//! socket: that only an agents' machine whose own link is kept and heard
//! names another, the ground laid first, a word ahead of its clock, a run
//! in hand or untold, a leaving, a telling, the verdict said in a
//! word, and what it held of the first cut without a test.

use super::rests::{itself, leaving, machines, others, with_room};
use super::shown_alone::{home, home_of, runs, tells, told};
use super::*;

// A link rests only where another road says the room is there, and
// that road runs through the namer's own link. Two empty rooms that
// name only each other would each rest on the other's word and both
// roads go at once (council 000011, four reviewers): so only a room
// whose own link is kept, for what is on it or as ground, names one.
#[tokio::test]
async fn a_machine_named_only_by_machines_whose_links_would_rest_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "kestrel", "tern", "wren"];
    let (skiff, mut played) = home(dir.path(), &store, &names, &[]);
    let ground = ["gull", "heron", "kestrel"];
    for (machine, name) in played.iter_mut().zip(names) {
        machine.opens(&[]).await;
        let stands = match name {
            "tern" => vec!["wren"],
            "wren" => vec!["tern"],
            _ => others(&ground, name),
        };
        machine
            .says(&[itself(name, &stands, Some(0), Duration::ZERO)])
            .await;
    }

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 2},
        {"machine": "heron", "keeps": ["ground"], "named_by": 2},
        {"machine": "kestrel", "keeps": ["ground"], "named_by": 2},
        {"machine": "tern", "keeps": ["unnamed"]},
        {"machine": "wren", "keeps": ["unnamed"]},
    ]);
    machines(&skiff, whole).await;
}

// One no machine names is kept, however empty, beside one a kept machine
// names, which would rest.
#[tokio::test]
async fn a_machine_that_no_worker_machine_names_is_kept_beside_one_that_would_rest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "kestrel", "tern", "wren"];
    let (skiff, mut played) = home(dir.path(), &store, &names, &[]);
    let ring = ["gull", "heron", "kestrel", "tern"];
    for (machine, name) in played.iter_mut().zip(names) {
        machine.opens(&[]).await;
        let stands = match name {
            "tern" | "wren" => Vec::new(),
            _ => others(&ring, name),
        };
        machine
            .says(&[itself(name, &stands, Some(0), Duration::ZERO)])
            .await;
    }

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 2},
        {"machine": "heron", "keeps": ["ground"], "named_by": 2},
        {"machine": "kestrel", "keeps": ["ground"], "named_by": 2},
        {"machine": "tern", "rests": true, "named_by": 3},
        {"machine": "wren", "keeps": ["unnamed"]},
    ]);
    machines(&skiff, whole).await;
}

// A machine that is no worker of the node's, as a person's other
// machine, is never one whose link rests, and is kept for that alone.
// Nor is its word of an agents' machine taken: home's way in releases no
// such machine, so a machine it alone names is named by nobody.
#[tokio::test]
async fn a_machine_that_is_no_worker_is_kept_and_its_word_names_no_worker_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machines_played = [
        ("gull", true),
        ("heron", true),
        ("kestrel", true),
        ("osprey", false),
        ("tern", true),
        ("wren", true),
    ];
    let (skiff, mut played) = home_of(dir.path(), &store, &machines_played, &[]);
    let ring = ["gull", "heron", "kestrel", "wren"];
    for (machine, (name, _)) in played.iter_mut().zip(machines_played) {
        machine.opens(&[]).await;
        let stands = match name {
            "osprey" => vec!["tern", "wren"],
            "tern" => vec!["osprey"],
            "wren" => Vec::new(),
            _ => others(&ring, name),
        };
        machine
            .says(&[itself(name, &stands, Some(0), Duration::ZERO)])
            .await;
    }

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 2},
        {"machine": "heron", "keeps": ["ground"], "named_by": 2},
        {"machine": "kestrel", "keeps": ["ground"], "named_by": 2},
        {"machine": "osprey", "keeps": ["lasting"]},
        {"machine": "tern", "keeps": ["unnamed"]},
        {"machine": "wren", "rests": true, "named_by": 3},
    ]);
    machines(&skiff, whole).await;
}

// A room's clock that runs far ahead says each word as newer than it
// is. Taken as far ahead as behind, such a word read as fresh for
// twice its time (council 000011): so a word more than a minute ahead
// of this node's clock is no fresh word, of the room or of a room it
// names.
#[tokio::test]
async fn a_machine_whose_word_is_far_ahead_of_this_nodes_clock_is_unheard() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["tern", "wren"], &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    let link::Frame::Machine(mut tern) = itself("tern", &["wren"], Some(0), Duration::ZERO) else {
        panic!("a machine's word of itself");
    };
    let ahead = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(90);
    tern.measured_at = ahead.to_string();
    played[0].says(&[link::Frame::Machine(tern)]).await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    played[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["unheard"], "named_by": 1},
        {"machine": "wren", "keeps": ["ground"]},
    ]);
    machines(&skiff, whole).await;
}

// A run its harness holds waiting for cores starts on that machine the
// moment they free, so an agents' machine with one waiting is kept as one
// with one running is.
#[tokio::test]
async fn a_machine_with_a_heavy_run_waiting_by_its_own_word_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["tern", "wren"], &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    let tern = itself("tern", &["wren"], Some(0), Duration::ZERO);
    let link::Frame::Machine(mut tern) = with_room(tern, 1 << 30, 0, false) else {
        panic!("a machine's word of itself");
    };
    let in_hand = tern
        .room
        .as_mut()
        .and_then(|machine| machine.in_hand.as_mut());
    in_hand.expect("a room that says its runs").waiting = 1;
    played[0].says(&[link::Frame::Machine(tern)]).await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    played[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["runs"], "named_by": 1},
        {"machine": "wren", "keeps": ["ground"], "named_by": 1},
    ]);
    machines(&skiff, whole).await;
}

// A machine that declares its leaving hands its work over as it goes,
// and the node that made it lets it go once none runs there: both
// read its link. So it is kept, however empty.
#[tokio::test]
async fn a_machine_that_declares_its_leaving_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["tern", "wren"], &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    let tomorrow = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24);
    let tern = itself("tern", &["wren"], Some(0), Duration::ZERO);
    let tern = leaving(tern, &tomorrow.to_string());
    played[0].says(&[tern]).await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    played[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["leaving"], "named_by": 1},
        {"machine": "wren", "keeps": ["ground"], "named_by": 1},
    ]);
    machines(&skiff, whole).await;
}

// What an agents' machine tells of a machine beside it hangs on the
// teller's link: the rows go as that link ends, and with them the only word
// this node has of sessions it links no machine of. So a machine that tells
// of any is kept, though nothing lives on it.
#[tokio::test]
async fn a_machine_that_tells_of_a_session_on_a_machine_beside_it_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["tern", "wren"], &["heron"]);
    played[0].opens(&["heron"]).await;
    played[1].opens(&[]).await;
    // Its word of itself says each machine it links, as an agents'
    // machine's does: what it told of one it links no longer would leave
    // the list.
    let link::Frame::Machine(mut tern) = itself("tern", &["wren"], Some(0), Duration::ZERO) else {
        panic!("a machine's word of itself");
    };
    tern.links = vec!["heron".to_owned()];
    played[0]
        .says(&[
            link::Frame::Machine(tern),
            tells("s-heron", "HERONA", "heron"),
        ])
        .await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    played[1].says(&[wren]).await;
    skiff.lists_one("s-heron").await;

    let whole = json!([
        {"machine": "tern", "keeps": ["tells"], "named_by": 1},
        {"machine": "wren", "keeps": ["ground"], "named_by": 1},
    ]);
    machines(&skiff, whole).await;
}

// Ground is where work placed from this node lands, so the machines kept as
// ground are those that say they have room: under their limits and not
// saturated before any that is, and the more memory free first.
#[tokio::test]
async fn the_machines_kept_as_ground_are_those_that_say_the_most_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "kestrel", "tern", "wren"];
    let (skiff, mut played) = home(dir.path(), &store, &names, &[]);
    for (machine, (name, gigabytes, saturated)) in played.iter_mut().zip([
        ("gull", 1, false),
        ("heron", 8, false),
        ("kestrel", 4, false),
        ("tern", 16, true),
        ("wren", 2, false),
    ]) {
        machine.opens(&[]).await;
        let said = itself(name, &others(&names, name), Some(0), Duration::ZERO);
        machine
            .says(&[with_room(said, gigabytes << 30, 0, saturated)])
            .await;
    }

    let whole = json!([
        {"machine": "gull", "rests": true, "named_by": 3},
        {"machine": "heron", "keeps": ["ground"], "named_by": 2},
        {"machine": "kestrel", "keeps": ["ground"], "named_by": 2},
        {"machine": "tern", "rests": true, "named_by": 3},
        {"machine": "wren", "keeps": ["ground"], "named_by": 2},
    ]);
    let said = machines(&skiff, whole).await;

    let says = said["says"].as_str().expect("a line");
    assert!(
        says.starts_with(
            "machines this node links itself: 5; links it would let rest: 2; kept as ground: \
             3; kept for what is there, or unknown of it: 0; unnamed by any room beside: 0; \
             no worker of its own: 0; "
        ),
        "and the whole in a line a person reads: {says}"
    );
}

// The line a person reads counts each machine once, by the first
// thing that keeps it: one that is no worker, one with a session,
// one no machine names, and the ground.
#[tokio::test]
async fn the_whole_in_a_line_counts_each_machine_by_what_keeps_it_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machines_played = [
        ("gull", true),
        ("heron", true),
        ("kestrel", true),
        ("osprey", false),
        ("tern", true),
        ("wren", true),
    ];
    let ring = ["gull", "heron", "kestrel", "tern"];
    let (skiff, mut played) = home_of(dir.path(), &store, &machines_played, &[]);
    for (machine, (name, _)) in played.iter_mut().zip(machines_played) {
        machine.opens(&[]).await;
        let said = itself(name, &others(&ring, name), Some(0), Duration::ZERO);
        machine.says(&[said]).await;
    }
    played[4].says(&[runs("s-one", "ONEAAA")]).await;

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 3},
        {"machine": "heron", "keeps": ["ground"], "named_by": 3},
        {"machine": "kestrel", "keeps": ["ground"], "named_by": 3},
        {"machine": "osprey", "keeps": ["lasting"]},
        {"machine": "tern", "keeps": ["sessions"], "named_by": 3},
        {"machine": "wren", "keeps": ["unnamed"]},
    ]);
    let said = machines(&skiff, whole).await;

    let says = said["says"].as_str().expect("a line");
    assert!(
        says.starts_with(
            "machines this node links itself: 6; links it would let rest: 0; kept as ground: \
             3; kept for what is there, or unknown of it: 1; unnamed by any room beside: 1; \
             no worker of its own: 1; not weighed yet: "
        ),
        "each counted once: {says}"
    );
}

// A room names another only while this node hears it. One unheard
// for over three minutes may have dropped each link it named, so a
// room it alone names is named by nobody (council 000012).
#[tokio::test]
async fn a_machine_this_node_has_not_heard_for_minutes_names_no_worker_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "kestrel", "tern", "wren"];
    let (skiff, mut played) = home(dir.path(), &store, &names, &[]);
    let ring = ["gull", "heron", "kestrel", "tern"];
    for (machine, name) in played.iter_mut().zip(names) {
        machine.opens(&[]).await;
        let (stands, ago) = match name {
            "tern" => (vec!["wren"], Duration::from_secs(210)),
            "wren" => (Vec::new(), Duration::ZERO),
            _ => (others(&ring, name), Duration::ZERO),
        };
        machine.says(&[itself(name, &stands, Some(0), ago)]).await;
    }

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 2},
        {"machine": "heron", "keeps": ["ground"], "named_by": 2},
        {"machine": "kestrel", "keeps": ["ground"], "named_by": 2},
        {"machine": "tern", "keeps": ["unheard"], "named_by": 3},
        {"machine": "wren", "keeps": ["unnamed"]},
    ]);
    machines(&skiff, whole).await;
}

// An agents' machine's word decides only while it is fresh. One whose own
// word of itself is minutes old is kept, since what it holds now is
// unknown, and names no machine beside it, since its links may have dropped
// since.
#[tokio::test]
async fn a_machine_whose_own_word_is_old_is_kept_and_its_word_names_no_worker_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "kestrel", "tern", "wren"];
    let (skiff, mut played) = home(dir.path(), &store, &names, &[]);
    let ring = ["gull", "heron", "kestrel", "tern"];
    for (machine, name) in played.iter_mut().zip(names) {
        machine.opens(&[]).await;
        let (stands, ago) = match name {
            "tern" => (vec!["wren"], Duration::from_secs(10 * 60)),
            "wren" => (Vec::new(), Duration::ZERO),
            _ => (others(&ring, name), Duration::ZERO),
        };
        machine.says(&[itself(name, &stands, Some(0), ago)]).await;
    }

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 2},
        {"machine": "heron", "keeps": ["ground"], "named_by": 2},
        {"machine": "kestrel", "keeps": ["ground"], "named_by": 2},
        {"machine": "tern", "keeps": ["unheard"], "named_by": 3},
        {"machine": "wren", "keeps": ["unnamed"]},
    ]);
    machines(&skiff, whole).await;
}

// An agents' machine heard within three minutes is heard, and its word
// names a machine beside it.
#[tokio::test]
async fn a_machine_heard_within_three_minutes_is_heard_and_names_a_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["gull", "tern"], &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    let gull = itself("gull", &["tern"], Some(0), Duration::from_secs(150));
    played[0].says(&[gull]).await;
    let tern = itself("tern", &["gull"], Some(0), Duration::ZERO);
    played[1].says(&[tern]).await;

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 1},
        {"machine": "tern", "keeps": ["ground"], "named_by": 1},
    ]);
    machines(&skiff, whole).await;
}

// Two machines' clocks differ by seconds as a matter of course: a
// word half a minute ahead of this node's clock is heard, and names
// an agents' machine, as one half a minute behind is.
#[tokio::test]
async fn a_machine_whose_word_is_a_little_ahead_of_this_nodes_clock_is_heard() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["tern", "wren"], &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    let link::Frame::Machine(mut tern) = itself("tern", &["wren"], Some(0), Duration::ZERO) else {
        panic!("a machine's word of itself");
    };
    let ahead = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(30);
    tern.measured_at = ahead.to_string();
    played[0].says(&[link::Frame::Machine(tern)]).await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    played[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["ground"], "named_by": 1},
        {"machine": "wren", "keeps": ["ground"], "named_by": 1},
    ]);
    machines(&skiff, whole).await;
}

// A provider that keeps a machine for good says so as a leaving far
// off, such as the start of the year 9999, and nothing reads that as
// a leaving: no handover, and no maker letting it go. So it keeps no
// link either (council 000012).
#[tokio::test]
async fn a_machine_its_provider_keeps_for_good_is_not_kept_as_leaving() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["tern", "wren"], &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    let tern = itself("tern", &["wren"], Some(0), Duration::ZERO);
    played[0]
        .says(&[leaving(tern, "9999-01-01T00:00:00Z")])
        .await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    played[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["ground"], "named_by": 1},
        {"machine": "wren", "keeps": ["ground"], "named_by": 1},
    ]);
    machines(&skiff, whole).await;
}

// What a room told of a machine this node has linked itself since
// hangs on that machine's own link now, and is listed no longer. It
// keeps the teller's link for nothing, so it is none of what it
// tells (council 000012).
#[tokio::test]
async fn a_worker_machine_that_tells_only_of_a_machine_this_node_links_is_not_kept_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["heron", "tern", "wren"];
    let (skiff, mut played) = home(dir.path(), &store, &names, &["heron"]);
    played[1].opens(&["heron"]).await;
    let link::Frame::Machine(mut tern) =
        itself("tern", &["heron", "wren"], Some(0), Duration::ZERO)
    else {
        panic!("a machine's word of itself");
    };
    tern.links = vec!["heron".to_owned()];
    played[1]
        .says(&[
            link::Frame::Machine(tern),
            tells("s-heron", "HERONA", "heron"),
        ])
        .await;
    skiff.lists_one("s-heron").await;
    played[0].opens(&[]).await;
    let heron = itself("heron", &["tern", "wren"], Some(0), Duration::ZERO);
    played[0].says(&[heron]).await;
    played[2].opens(&[]).await;
    let wren = itself("wren", &["heron", "tern"], Some(0), Duration::ZERO);
    played[2].says(&[wren]).await;

    let whole = json!([
        {"machine": "heron", "keeps": ["ground"], "named_by": 2},
        {"machine": "tern", "keeps": ["ground"], "named_by": 2},
        {"machine": "wren", "keeps": ["ground"], "named_by": 2},
    ]);
    machines(&skiff, whole).await;
}

// A parked session reads as ended and stands still for its address,
// to be woken where it is. Its room is kept for it, by a word of its
// own, though nothing lives there (council 000011: no test held it).
#[tokio::test]
async fn a_machine_with_a_parked_session_alone_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["tern", "wren"], &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    let parked = told(json!({
        "session": "s-two", "addresses": ["TWOAAA"], "groups": [], "state": "parked",
        "at": jiff::Timestamp::now().to_string(),
    }));
    let tern = itself("tern", &["wren"], Some(0), Duration::ZERO);
    played[0].says(&[tern, parked]).await;
    let wren = itself("wren", &["tern"], Some(0), Duration::ZERO);
    played[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["parked"], "named_by": 1},
        {"machine": "wren", "keeps": ["ground"], "named_by": 1},
    ]);
    machines(&skiff, whole).await;
}

// A row says each thing that keeps its link, in the order they are
// named as weighed, so a reader sees that an agents' machine would stay
// though its session ended.
#[tokio::test]
async fn a_row_says_each_thing_that_keeps_its_link_in_the_order_weighed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut played) = home(dir.path(), &store, &["tern", "wren"], &[]);
    played[0].opens(&[]).await;
    played[1].opens(&[]).await;
    let parked = told(json!({
        "session": "s-two", "addresses": ["TWOAAA"], "groups": [], "state": "parked",
        "at": jiff::Timestamp::now().to_string(),
    }));
    let tern = itself("tern", &["wren"], None, Duration::ZERO);
    played[0]
        .says(&[tern, runs("s-one", "ONEAAA"), parked])
        .await;
    let wren = itself("wren", &[], Some(0), Duration::ZERO);
    played[1].says(&[wren]).await;

    let whole = json!([
        {"machine": "tern", "keeps": ["sessions", "parked", "holds", "unnamed"]},
        {"machine": "wren", "keeps": ["ground"], "named_by": 1},
    ]);
    machines(&skiff, whole).await;
}

// A view may ask this over and over, and it reads every machine's
// record: answered on the node's one thread, every link's hearing and
// sending would wait behind it (council 000011: the word was named as
// read apart and nothing held it).
#[test]
fn which_links_would_rest_is_answered_apart_from_the_nodes_one_thread() {
    let asked: Request = serde_json::from_str("\"Rests\"").expect("a node takes the word");
    assert!(
        read_apart(&asked),
        "it is read apart, as what it has on its links is"
    );
}

// And its line is written with the node's lock free, as each other
// read's is.
#[test]
fn the_nodes_lock_is_free_as_which_links_would_rest_is_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[]);
    let free = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    AS_A_LINE_BEGINS.set(Some(Box::new({
        let (shared, free) = (shared.clone(), free.clone());
        move || free.borrow_mut().push(shared.inner.try_lock().is_ok())
    })));
    shared.line(Request::Rests).expect("a line");
    AS_A_LINE_BEGINS.set(None);
    assert_eq!(*free.borrow(), [true], "as its one line is written");
}
