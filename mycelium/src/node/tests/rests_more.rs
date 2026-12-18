//! What more a node weighs before it says a link would rest: a start
//! on its way to the machine, a run the node handed on to it, a carry the
//! node asked that has it in hand, and an agents' machine that says none of
//! its runs by a name apart from one with a run; with the whole the
//! node says it weighs.

use super::rests::{itself, machines, others, untold, with_room};
use super::shown_alone::home;
use super::*;

/// The machines a node here links, in the order of their names.
pub(super) const MACHINES: [&str; 5] = ["gull", "heron", "kestrel", "tern", "wren"];

/// Skiff's node holding the claim of each of `names` as a link of its
/// own process would, each a worker that just said itself: no program
/// held, no run in hand, each naming every other, and a room of its
/// own with more memory free the earlier its name, so the first three
/// are ground. What is answered second holds the claims.
pub(super) fn linking(dir: &Path, names: &[&str]) -> (Shared<Memory>, Vec<store::Claim>) {
    let shared = made_for(dir, &[]);
    let mut claims = Vec::new();
    for (place, name) in names.iter().enumerate() {
        shared.store.mark_worker(name, true);
        let claim = shared.store.claim(name).expect("the claim is asked for");
        claims.push(claim.expect("no link holds it yet"));
        let said = itself(name, &others(names, name), Some(0), Duration::ZERO);
        let free = u64::try_from(names.len() - place).expect("a few") << 30;
        let link::Frame::Machine(mut said) = with_room(said, free, 0, false) else {
            panic!("a machine's word of itself");
        };
        said.worker = true;
        shared.store.put_machine(&said).expect("its word is kept");
    }
    (shared, claims)
}

/// What `shared` says of `machine` among the links it would let rest.
pub(super) fn row(shared: &Shared<Memory>, machine: &str) -> Value {
    let said = shared.rests();
    let row = said.machines.iter().find(|one| one.machine == machine);
    serde_json::to_value(row.expect("a row of it")).expect("a row said")
}

/// What `said`, a machine's word of itself, says where it says a room
/// of its own and none of the runs its harness has in hand: a room
/// the kernel feels, with no queue's record told.
fn quiet(said: link::Frame) -> link::Frame {
    let link::Frame::Machine(mut machine) = with_room(said, 1 << 30, 0, false) else {
        panic!("a machine's word of itself");
    };
    machine.room.as_mut().expect("a room said").in_hand = None;
    link::Frame::Machine(machine)
}

// Joel on 8 December 2026: «we should not be relying on my laptop, it
// is heavily loaded». Which links his node would let rest is judged
// and said before any rests by it: a room nothing weighed keeps, that
// a room whose link is kept names, but the few kept as ground. The
// whole names all the node weighed and what it weighs of none yet,
// so a reader holds a machine as empty of each thing named, and of
// nothing else.
#[tokio::test]
async fn a_machine_nothing_weighed_keeps_is_said_to_rest_with_each_thing_the_node_weighs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "kestrel", "osprey", "tern", "wren"];
    let (skiff, mut played) = home(dir.path(), &store, &names, &[]);
    for (machine, name) in played.iter_mut().zip(names) {
        machine.opens(&[]).await;
        let said = itself(name, &others(&names, name), Some(0), Duration::ZERO);
        machine.says(&[said]).await;
    }

    let said = machines(
        &skiff,
        json!([
            {"machine": "gull", "keeps": ["ground"], "named_by": 2},
            {"machine": "heron", "keeps": ["ground"], "named_by": 2},
            {"machine": "kestrel", "keeps": ["ground"], "named_by": 2},
            {"machine": "osprey", "rests": true, "named_by": 3},
            {"machine": "tern", "rests": true, "named_by": 3},
            {"machine": "wren", "rests": true, "named_by": 3},
        ]),
    )
    .await;

    assert_eq!(
        said["says"],
        "machines this node links itself: 6; links it would let rest: 3; kept as ground: \
         3; kept for what is there, or unknown of it: 0; unnamed by any room beside: 0; no \
         worker of its own: 0; not weighed yet: a carry asked back of it, a lend, a program \
         parked there, its own load; kept by nothing but saying none of its runs: 0",
        "and the whole in a line a person reads, with what is weighed of none yet"
    );
    assert_eq!(
        said["weighs"],
        json!([
            "lasting", "sessions", "parked", "unheard", "holds", "runs", "untold", "leaving",
            "tells", "starting", "handed", "carries", "unnamed", "ground"
        ]),
        "with all it weighed, so nothing else is read as weighed"
    );
}

// A room whose harness has a heavy run in hand is kept as `runs`. One
// that says none of its runs is kept too, by a name of its own: the
// loop that writes its queue's record may have ended while runs go
// on, or never run there (WT3NC4, 9 December 2026: 24 ready rooms
// said none, each for want of the loop). A reader then tells a room
// that wants less work from one that wants a word of its runs, and
// the line counts the second. Both shapes are played: a machine that
// says no room at all, and one that says the room its kernel feels
// with no runs in it, which is what a room sends (council 000013).
#[tokio::test]
async fn a_machine_that_says_none_of_its_runs_is_kept_by_a_name_apart_from_a_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "heron", "tern", "wren"];
    let (skiff, mut played) = home(dir.path(), &store, &names, &[]);
    for (machine, name) in played.iter_mut().zip(names) {
        machine.opens(&[]).await;
        let said = itself(name, &others(&names, name), Some(0), Duration::ZERO);
        let said = match name {
            "heron" => quiet(said),
            "tern" => with_room(said, 1 << 30, 1, false),
            "wren" => untold(said),
            _ => said,
        };
        machine.says(&[said]).await;
    }

    let whole = json!([
        {"machine": "gull", "keeps": ["ground"], "named_by": 3},
        {"machine": "heron", "keeps": ["untold"], "named_by": 3},
        {"machine": "tern", "keeps": ["runs"], "named_by": 3},
        {"machine": "wren", "keeps": ["untold"], "named_by": 3},
    ]);
    let said = machines(&skiff, whole).await;

    let says = said["says"].as_str().expect("a line");
    assert!(
        says.ends_with("; kept by nothing but saying none of its runs: 2"),
        "and the line counts those nothing else keeps: {says}"
    );
}

// A start the node placed on an agents' machine is on its way there before
// the machine shows it: nothing lives there yet, its node holds nothing,
// and a link let rest then would strand the start. The node counts it
// toward the machine's load for a while; for as long, the machine is kept.
#[tokio::test]
async fn a_machine_a_start_is_on_its_way_to_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _claims) = linking(dir.path(), &MACHINES);
    assert_eq!(
        row(&shared, "wren"),
        json!({"machine": "wren", "rests": true, "named_by": 3}),
        "an empty room past the ground would rest"
    );

    shared.lock().starts.placed("tern", jiff::Timestamp::now());

    assert_eq!(
        row(&shared, "tern"),
        json!({"machine": "tern", "keeps": ["starting"], "named_by": 3}),
        "one a start is on its way to is kept"
    );
}

// The r1 council (28 November), C1: a run handed on to a room is no
// held program there, so only its asker's node sees it. Its lines
// come back over the link, so the room is kept till the run ends.
#[tokio::test]
async fn a_machine_a_run_was_handed_on_to_is_kept_till_the_run_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _claims) = linking(dir.path(), &MACHINES);

    let running = shared.demand.running_on("tern");

    assert_eq!(
        row(&shared, "tern"),
        json!({"machine": "tern", "keeps": ["handed"], "named_by": 3}),
        "a run there keeps it"
    );
    drop(running);
    assert_eq!(
        row(&shared, "tern"),
        json!({"machine": "tern", "rests": true, "named_by": 3}),
        "and once it ends the room would rest"
    );
}

/// `shared` as a node that shares quests kept under `dir`, and where.
fn sharing(shared: &mut Shared<Memory>, dir: &Path) -> Arc<Places> {
    let places = Arc::new(Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state: dir.join("state"),
    });
    fs::create_dir_all(&places.state).expect("a folder for its marks");
    shared.shares = Some(Arc::clone(&places));
    places
}

// A carry the node asked and has no answer to is work in flight that
// a dropped link strands (G2E0EI, 9 December 2026): the room carried
// to and the room asked are both kept while its mark stands. A quest
// only shared with a room keeps none: nothing reads its copy there.
#[tokio::test]
async fn the_machines_a_carry_the_node_asked_names_are_kept_while_it_is_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, _claims) = linking(dir.path(), &MACHINES);
    let places = sharing(&mut shared, dir.path());
    let quest = "QEST-20261209-RESTED";
    assert_eq!(
        row(&shared, "tern"),
        json!({"machine": "tern", "rests": true, "named_by": 3}),
        "a node that shares quests and asked no carry keeps none for one"
    );

    (places.asking_a_carry("tern", quest, "wren", false)).expect("the carry is marked as asked");

    assert_eq!(
        row(&shared, "tern"),
        json!({"machine": "tern", "keeps": ["carries"], "named_by": 4}),
        "the room carried to is kept"
    );
    assert_eq!(
        row(&shared, "wren"),
        json!({"machine": "wren", "keeps": ["carries"], "named_by": 4}),
        "and the room asked"
    );
    places.asked_no_more("tern", quest).expect("its mark goes");
    assert_eq!(
        row(&shared, "wren"),
        json!({"machine": "wren", "rests": true, "named_by": 3}),
        "and neither once it is answered"
    );
}

// Marks that can't be listed say nothing of which machine a carry has in
// hand, so every machine reads as one that may: a node that can't read its
// own folder says no link would rest.
#[tokio::test]
async fn a_node_that_cant_list_its_carries_keeps_each_machine_for_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, _claims) = linking(dir.path(), &MACHINES);
    let places = sharing(&mut shared, dir.path());
    fs::write(places.state.join("asking"), "no folder").expect("a file where the marks go");

    for name in MACHINES {
        let said = row(&shared, name);
        assert_eq!(said["keeps"], json!(["carries"]), "{name} is kept: {said}");
    }
}

// A node at rest made 4.8 whole looks a link each minute, and
// nothing it kept said what made each one whole. What its links
// count of their looks, in memory alone, is said with its rests: of
// each machine its own process links whose link looked, and of no
// machine it links no more, whose counts are forgotten.
#[tokio::test]
async fn the_node_says_with_its_rests_the_looks_its_link_with_a_machine_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, _claims) = linking(dir.path(), &MACHINES);
    let places = sharing(&mut shared, dir.path());
    let looks = |shared: &Shared<Memory>| {
        let said = serde_json::to_value(shared.rests()).expect("its rests said");
        said["link_looks"].clone()
    };
    assert_eq!(
        looks(&shared),
        Value::Null,
        "no link looked, so none is said"
    );

    let (here, there) = ("skiff".to_owned(), "tern".to_owned());
    let mut link = crate::share::exchange::Exchange::new((*places).clone(), here, there);
    link.look().expect("its first look");

    let said = looks(&shared);
    assert_eq!(said["tern"]["whole"], json!(1), "its first look: {said}");
    assert_eq!(
        said["tern"]["by_unstood"],
        json!(1),
        "none had stood: {said}"
    );
    assert_eq!(
        said["wren"],
        Value::Null,
        "and none of a link that never looked"
    );

    let there = "osprey".to_owned();
    let mut gone = crate::share::exchange::Exchange::new((*places).clone(), "skiff".into(), there);
    gone.look().expect("its first look");
    let counted = || places.looks_counted("osprey");
    assert_eq!(counted().get("whole"), Some(&1), "osprey's is counted");
    let said = looks(&shared);
    assert_eq!(said["osprey"], Value::Null, "none it links: {said}");
    assert_eq!(said["tern"]["whole"], json!(1), "tern's stands: {said}");
    assert!(counted().is_empty(), "and osprey's are forgotten");
}
