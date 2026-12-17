//! What reading the machines costs the node. Its cells and its
//! networks are made of the machines' records and its `machine`
//! kind serves them, so a word that wakes the three has each built
//! of them: these hold the node to reading them once for the kinds
//! built as of one moment, and anew for all else.

use tokio::time::Instant;

use super::shared_once::made_anew;
use super::told_lost::started;
use super::*;

/// The kinds made of the machines' records, or serving them.
const OF_MACHINES: [&str; 3] = [cell::KIND, network::KIND, "machine"];

/// Skiff's node over `dir`, which knows tern beside itself.
fn knows_tern(dir: &Path) -> Shared<Memory> {
    let store = Memory::default();
    let tern = facts::measure("tern", &facts::Sources::nowhere());
    store.put_machine(&tern).expect("what it said is kept");
    started(dir, &store)
}

/// Has `skiff`'s store keep what `machine` says it is, as a link
/// that brought it would, with no word of it told to a watch.
fn comes_untold(skiff: &Shared<Memory>, machine: &str) {
    let said = facts::measure(machine, &facts::Sources::nowhere());
    let kept = skiff.store.put_machine(&said);
    kept.expect("what it said is kept");
}

/// The machines `skiff`'s `machine` kind names to a watch that
/// waited until `as_of`, or to any asker where none is given.
fn named(skiff: &Shared<Memory>, as_of: Option<Instant>) -> Vec<String> {
    let machines = daemon::Holds::records_at(skiff, "machine", as_of).expect("its machines");
    machines.into_keys().collect()
}

/// How many times `skiff` reads its store's machines while `read`
/// runs: its store tells each read as it begins and holds none.
fn store_read(skiff: &Shared<Memory>, read: impl FnOnce()) -> usize {
    let (begun, reads) = std::sync::mpsc::channel();
    drop(skiff.store.hold_machines(begun));
    read();
    reads.try_iter().count()
}

/// How many times `skiff` reads its store's machines for its cells,
/// its networks and its machines, the last built twice, each asked
/// as of `as_of`.
fn read_for_four(skiff: &Shared<Memory>, as_of: Option<Instant>) -> usize {
    store_read(skiff, || {
        for kind in OF_MACHINES.into_iter().chain(["machine"]) {
            drop(daemon::Holds::records_at(skiff, kind, as_of).expect("its records"));
        }
    })
}

/// What `skiff`'s `machine` kind says of tern where a watch that
/// waited until `as_of` asks, or any asker where none is given.
fn tern_said(skiff: &Shared<Memory>, as_of: Option<Instant>) -> Value {
    let machines = daemon::Holds::records_at(skiff, "machine", as_of).expect("its machines");
    machines["machine:tern"].value()
}

// A node of 37 links, as a profile reads it: each second a word
// wakes its cells', its networks' and its machines' watches, they
// wait to one moment and each kind is built there of its own
// reading of the machines, a moment apart: every row its store
// answers copied and marked, and each machine said as a record,
// three times over.
#[tokio::test]
async fn the_kinds_built_as_of_one_moment_read_the_machines_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knows_tern(dir.path());
    let anew = read_for_four(&skiff, None);
    let as_of = Some(Instant::now());
    assert_eq!(
        read_for_four(&skiff, as_of) + 3,
        anew,
        "four builds as of one moment share the reading that four waiting to none each make"
    );
    assert_eq!(
        tern_said(&skiff, as_of),
        tern_said(&skiff, None),
        "and say of tern what a reading made anew says"
    );
}

// A reading is shared by the kinds built as of one moment alone:
// a machine come since, of which a watch was told, is in what the
// next kind built as of that moment reads.
#[tokio::test]
async fn a_machine_told_of_since_is_read_as_of_the_same_moment() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knows_tern(dir.path());
    let as_of = Some(Instant::now());
    assert_eq!(named(&skiff, as_of), ["machine:tern"]);
    skiff.keep_measured(&skiff.measure());
    assert_eq!(
        named(&skiff, as_of),
        ["machine:skiff", "machine:tern"],
        "its own measure, told to the machines' watches, is read at once"
    );
}

// A machine's coming is counted by the link that brought it and
// not by the store that keeps it, so one may stand in the store
// with no word of it told yet: the kinds built as of the next
// moment read it, whatever was told.
#[tokio::test]
async fn a_machine_come_untold_is_read_as_of_the_next_moment() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knows_tern(dir.path());
    let as_of = Instant::now();
    assert_eq!(named(&skiff, Some(as_of)), ["machine:tern"]);
    comes_untold(&skiff, "osprey");
    let next = as_of + daemon::BETWEEN_SENDS;
    assert_eq!(
        named(&skiff, Some(next)),
        ["machine:osprey", "machine:tern"],
        "a watch that waited to a later moment reads the machines anew"
    );
}

// A get, a list and a watch's first answer wait to no moment, and
// read the machines as they stand.
#[tokio::test]
async fn an_asker_that_waited_to_no_moment_reads_the_machines_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knows_tern(dir.path());
    assert_eq!(named(&skiff, Some(Instant::now())), ["machine:tern"]);
    comes_untold(&skiff, "osprey");
    assert_eq!(
        named(&skiff, None),
        ["machine:osprey", "machine:tern"],
        "of a reading of its own"
    );
}

/// What tern says it is as it measures itself at `at`, some work
/// having waited on a processor for `busy` percent of the ten
/// seconds before, or with no word of its room where none is
/// given. What it has free on disk, which no cell and no network
/// reads, differs with each time.
fn tern_at(at: jiff::Timestamp, busy: Option<f64>) -> facts::Machine {
    let mut said = facts::measure("tern", &facts::Sources::nowhere());
    said.measured_at = at.to_string();
    said.disk_free = Some(at.as_second().unsigned_abs());
    said.room = busy.map(|cpu| {
        let room = json!({"said_at": said.measured_at, "memory_available": 0,
            "pressure": {"cpu": cpu, "memory": 0.0, "io": 0.0},
            "takes": {"builds": 1, "vm_tests": 0}, "over": []});
        serde_json::from_value(room).expect("a room said")
    });
    said
}

/// Has `skiff`'s store keep what `machine` says it is, as a link
/// that brought its minute's measure would.
fn measured(skiff: &Shared<Memory>, machine: &facts::Machine) {
    let kept = skiff.store.put_machine(machine);
    kept.expect("what it said is kept");
}

/// Skiff's node over `dir`, which knows tern as it measured itself
/// at `at`, `busy` percent busy, with its cells and its networks
/// asked for and how many models this thread had made by then.
fn tern_asked_of(dir: &Path, at: jiff::Timestamp, busy: Option<f64>) -> (Shared<Memory>, u32) {
    let skiff = knows_tern(dir);
    measured(&skiff, &tern_at(at, busy));
    cells_and_networks(&skiff, 0);
    cells_and_networks(&skiff, 0);
    (skiff, MODELS_MADE.get())
}

/// A minute after `at`, when a machine measures itself next.
fn next_measure(at: jiff::Timestamp) -> jiff::Timestamp {
    at + jiff::SignedDuration::from_mins(1)
}

// A count on a node of 35 machines: each brings its measure once a
// minute, so some machine's record moved every other second, and
// each made the model of every cell and every network again. The
// networks read of a machine its name, what it is called, how it
// stands and how busy it is, and its measure says much else: when
// it was made, what the machine has free and what it runs.
#[tokio::test]
async fn a_machines_measure_that_says_the_same_to_the_networks_makes_no_model() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = jiff::Timestamp::now();
    let (skiff, models) = tern_asked_of(dir.path(), first, Some(12.5));
    let again = next_measure(first);
    measured(&skiff, &tern_at(again, Some(12.5)));
    let (cells, networks, made) = cells_and_networks(&skiff, models);
    assert_eq!(made, 0, "what no cell reads of a machine makes no model");
    let heard = [
        cells["cell:tern"].heard(),
        networks["network:machines"].heard(),
    ];
    assert_eq!(
        heard,
        [again.as_millisecond(); 2],
        "its cell and the machines' network are heard when it was"
    );
    assert_eq!(
        (cells, networks),
        made_anew(&skiff),
        "and every record says what a making would"
    );
}

// How busy a machine is moves at nearly every measure, and only
// its own cell reads it: that cell is said again, and no model of
// every cell and network is made for it.
#[tokio::test]
async fn a_machines_measure_that_moves_how_busy_it_is_makes_no_model() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = jiff::Timestamp::now();
    let (skiff, models) = tern_asked_of(dir.path(), first, Some(12.5));
    measured(&skiff, &tern_at(next_measure(first), Some(40.0)));
    let (cells, networks, made) = cells_and_networks(&skiff, models);
    assert_eq!(made, 0, "what its own cell alone reads makes no model");
    let tern = cells["cell:tern"].value();
    assert_eq!(tern["busy"], json!(40.0), "its cell says it now: {tern}");
    assert_eq!(
        (cells, networks),
        made_anew(&skiff),
        "and every record says what a making would"
    );
}

// A machine whose measure says no room says nothing of how busy it
// is, and its cell says nothing of it either, whatever it said
// before.
#[tokio::test]
async fn a_machine_that_says_how_busy_it_is_no_longer_has_it_taken_from_its_cell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = jiff::Timestamp::now();
    let (skiff, models) = tern_asked_of(dir.path(), first, Some(12.5));
    measured(&skiff, &tern_at(next_measure(first), None));
    let (cells, networks, _) = cells_and_networks(&skiff, models);
    let tern = cells["cell:tern"].value();
    assert_eq!(tern.get("busy"), None, "its cell says none: {tern}");
    assert_eq!(
        (cells, networks),
        made_anew(&skiff),
        "and every record says what a making would"
    );
}

// What a machine is called is its cell's title, which the networks
// read: one called otherwise as how busy it is moves is said as a
// making says it, both words of it.
#[tokio::test]
async fn a_machine_called_otherwise_as_its_measure_moves_is_said_as_a_making_says_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = jiff::Timestamp::now();
    let (skiff, models) = tern_asked_of(dir.path(), first, Some(12.5));
    let mut said = tern_at(next_measure(first), Some(40.0));
    said.model_name = Some("A Tern of Another Feather".to_owned());
    measured(&skiff, &said);
    let (cells, networks, _) = cells_and_networks(&skiff, models);
    let tern = cells["cell:tern"].value();
    assert_eq!(
        (&tern["title"], &tern["busy"]),
        (&json!("A Tern of Another Feather"), &json!(40.0)),
        "its cell says what it is called and how busy it is now: {tern}"
    );
    assert_eq!(
        (cells, networks),
        made_anew(&skiff),
        "and every record says what a making would"
    );
}

// A machine come as another's measure moves is a cell and is named
// in the machines' network, beside the other said as it is now.
#[tokio::test]
async fn a_machine_come_as_anothers_measure_moves_is_in_the_cells_and_the_network() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = jiff::Timestamp::now();
    let (skiff, models) = tern_asked_of(dir.path(), first, Some(12.5));
    measured(&skiff, &tern_at(next_measure(first), Some(40.0)));
    comes_untold(&skiff, "osprey");
    let (cells, networks, _) = cells_and_networks(&skiff, models);
    let machines = networks["network:machines"].value();
    assert_eq!(
        (cells.contains_key("cell:osprey"), &machines["cells"]),
        (true, &json!(["osprey", "tern"])),
        "it is a cell, and the machines' network names it: {machines}"
    );
    assert_eq!(
        (cells, networks),
        made_anew(&skiff),
        "and every record says what a making would"
    );
}

// A session that says a word only its own cell reads as a machine's
// measure moves has its cell said again too, and each of the two
// says what a making would.
#[tokio::test]
async fn a_sessions_own_word_said_as_a_machines_measure_moves_is_in_its_cell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = jiff::Timestamp::now();
    let skiff = knows_tern(dir.path());
    let oar_says = |step: Option<&str>, at: jiff::Timestamp| {
        let mut said = json!({"session": "s-oar", "addresses": ["OAR001"], "groups": [],
            "busy": true, "state": "working", "title": "Rowing", "at": at.to_string()});
        said["step"] = step.into();
        skiff.store.start_here("s-oar", said, true);
        skiff.read_sessions();
    };
    oar_says(None, first);
    measured(&skiff, &tern_at(first, Some(12.5)));
    cells_and_networks(&skiff, 0);
    cells_and_networks(&skiff, 0);
    let again = next_measure(first);
    oar_says(Some("reading"), again);
    measured(&skiff, &tern_at(again, Some(40.0)));
    let (cells, networks, _) = cells_and_networks(&skiff, 0);
    let (oar, tern) = (cells["cell:OAR001"].value(), cells["cell:tern"].value());
    assert_eq!(
        (&oar["doing"], &tern["busy"]),
        (&json!("reading"), &json!(40.0)),
        "the session's cell says its step and the machine's how busy it is: {oar} {tern}"
    );
    assert_eq!(
        (cells, networks),
        made_anew(&skiff),
        "and every record says what a making would"
    );
}
