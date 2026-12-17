//! The tests of which machines a node lists once a way in that named
//! one is kept no longer. A machine's record outlives the node, so one
//! whose way was taken out while no node ran to say it left read out of
//! reach for good: it is left out, its record kept, while each machine
//! something still names, or still holds, stays listed.

use super::*;

/// The words a provider's way to `machine` goes by past a restart.
fn way_to(machine: &str) -> String {
    format!("lend {machine}-place")
}

/// A provider's line a ways file names, going by the words of
/// `machine`'s way, its machine yet to say its name this run.
fn line_to(machine: &str) -> given::Line {
    given::Line {
        words: Some(way_to(machine)),
        by_file: true,
        pinned: Box::new(|| None),
        bulk: None,
    }
}

/// A line of an SSH file, which keeps no name past a restart, over
/// which a machine said the name `said` this run, where one has.
fn ssh_line(said: Option<&str>) -> given::Line {
    let said = said.map(str::to_owned);
    given::Line {
        words: None,
        by_file: true,
        pinned: Box::new(move || said.clone()),
        bulk: None,
    }
}

/// A node of the realm `work` on skiff, its book kept in `dir`, that
/// began two minutes ago.
fn two_minutes_in(dir: &Path) -> Shared<Memory> {
    let mut given = bare("/nowhere/steer".into(), None);
    given.book = Book::at(dir.join("made.jsonl")).of_realm("work");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (mut shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        given,
        to_dial,
    );
    shared.run.began -= 120_000;
    shared
}

/// Keeps `machine`'s record as a run before this one left it and,
/// where `named`, the name its way in kept for it.
fn left_by_an_earlier_run(shared: &Shared<Memory>, machine: &str, named: bool) {
    let said = placement::tests::machine(machine, "linux", 32, &["basin"]);
    shared.store.put_machine(&said).expect("its record is kept");
    if named {
        let way = way_to(machine);
        let kept = shared.store.keep_named_over(&way, machine);
        kept.expect("its way keeps its name");
    }
}

/// The other machines `shared` lists, by name.
fn listed(shared: &Shared<Memory>) -> Vec<String> {
    let mut names: Vec<String> = shared.others().into_iter().map(|one| one.name).collect();
    names.sort();
    names
}

// KP0L6A's ruling of 2026-12-07: rooms deleted at their provider, their
// lines taken out while no node ran, read out of reach on every run
// after, so a person's health read bad for machines that were gone and
// a start might wait on one that never comes.
#[test]
fn a_machine_no_way_names_any_more_is_listed_no_more_and_its_record_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = two_minutes_in(dir.path());
    left_by_an_earlier_run(&shared, "gull", true);
    assert_eq!(
        listed(&shared),
        Vec::<String>::new(),
        "no way the node keeps names gull and no link reached it this run"
    );
    let kept: Vec<String> = (shared.store.machines().into_iter())
        .map(|one| one.name)
        .collect();
    assert_eq!(kept, ["gull"], "its record is kept as it lay");
    assert!(
        shared.store.way_keeps("gull"),
        "and so is the name its way kept, for a line put back"
    );
}

// A way that is down, or whose machine is stopped, still names it.
#[test]
fn one_a_kept_way_still_names_stays_listed_and_leaves_as_the_way_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = two_minutes_in(dir.path());
    left_by_an_earlier_run(&shared, "gull", true);
    left_by_an_earlier_run(&shared, "tern", true);
    let line = shared.run.ways.keeping(line_to("tern"));
    let another = shared.run.ways.keeping(line_to("tern"));
    assert_eq!(listed(&shared), ["tern"], "a way kept now names tern");
    drop(line);
    assert_eq!(
        listed(&shared),
        ["tern"],
        "another line that goes by the same words still names it"
    );
    drop(another);
    assert_eq!(
        listed(&shared),
        Vec::<String>::new(),
        "nothing names tern once neither line is kept"
    );
    let _put_back = shared.run.ways.keeping(line_to("tern"));
    assert_eq!(
        listed(&shared),
        ["tern"],
        "a line put back lists it again at the next read"
    );
}

// Machines beside each other link over lines that keep no name, and a
// provider's line new to the node has kept none yet: either names the
// machine that said its name over it this run, and until one has, it
// may reach any of them. The node's own way, named for good, keeps no
// name and is never told which machine it reaches, so it holds none.
#[test]
fn a_line_that_has_reached_nobody_may_name_any_and_then_names_who_it_reached() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = two_minutes_in(dir.path());
    left_by_an_earlier_run(&shared, "gull", true);
    left_by_an_earlier_run(&shared, "tern", true);
    let unreached = shared.run.ways.keeping(ssh_line(None));
    assert_eq!(
        listed(&shared),
        ["gull", "tern"],
        "an SSH file's line that has reached nobody yet may name either"
    );
    drop(unreached);
    let new = shared.run.ways.keeping(line_to("wren"));
    assert_eq!(
        listed(&shared),
        ["gull", "tern"],
        "so may a provider's line that has kept no name yet"
    );
    drop(new);
    let _reached = shared.run.ways.keeping(ssh_line(Some("tern")));
    let _own = shared.run.ways.keeping(given::Line {
        by_file: false,
        ..ssh_line(None)
    });
    assert_eq!(
        listed(&shared),
        ["tern"],
        "tern said its name over a line this run; the node's own way holds none"
    );
}

// A ways file that can't be read names nothing, which is not its lines
// taken out: every machine it named would be listed no more.
#[test]
fn nothing_is_left_out_while_a_ways_file_cant_be_read() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = two_minutes_in(dir.path());
    left_by_an_earlier_run(&shared, "gull", true);
    let vias = dir.path().join("vias");
    shared.run.ways.read_from(vec![vias.clone()]);
    assert_eq!(listed(&shared), ["gull"], "the ways file isn't there");
    fs::write(&vias, "").expect("written");
    fs::set_permissions(&vias, fs::Permissions::from_mode(0o644)).expect("set");
    assert_eq!(
        listed(&shared),
        Vec::<String>::new(),
        "the file reads, and names nothing"
    );
}

// The person's own machine is reached by a way that keeps no name for
// it, and one that dials in by no way of this node's at all: neither
// was ever given by a way that could be taken out.
#[test]
fn one_no_way_ever_named_stays_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = two_minutes_in(dir.path());
    left_by_an_earlier_run(&shared, "gull", true);
    left_by_an_earlier_run(&shared, "wren", false);
    assert_eq!(
        listed(&shared),
        ["wren"],
        "wren, asleep across the restart, stays; gull is listed no more"
    );
}

// No session leaves the realm's sessions by this.
#[test]
fn one_a_session_is_kept_on_stays_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = two_minutes_in(dir.path());
    left_by_an_earlier_run(&shared, "gull", true);
    left_by_an_earlier_run(&shared, "tern", true);
    let at = jiff::Timestamp::now().to_string();
    let far = json!({"session": "s-far", "addresses": ["FARAWY"], "groups": [],
                     "busy": true, "state": "working", "at": at});
    let kept = shared.store.put_presence("s-far", "tern", &far);
    kept.expect("its presence is kept");
    assert_eq!(
        listed(&shared),
        ["tern"],
        "tern holds a session until that is let go; gull holds none"
    );
}

#[test]
fn one_a_link_reached_this_run_stays_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = two_minutes_in(dir.path());
    left_by_an_earlier_run(&shared, "gull", true);
    left_by_an_earlier_run(&shared, "tern", true);
    left_by_an_earlier_run(&shared, "osprey", true);
    let now = jiff::Timestamp::now().as_millisecond();
    let let_in = shared.store.mark_admitted("tern", now);
    let_in.expect("the mark is kept");
    // A link let in before the node began says nothing of this run.
    let before = shared.store.mark_admitted("osprey", shared.run.began - 1);
    before.expect("the mark is kept");
    assert_eq!(
        listed(&shared),
        ["tern"],
        "a link was let in with tern since the node began, with no other"
    );
}

#[test]
fn one_the_book_made_or_names_a_machine_stays_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = two_minutes_in(dir.path());
    for machine in ["gull", "tern", "osprey"] {
        left_by_an_earlier_run(&shared, machine, true);
    }
    let made = made_by("/nowhere/lend", "tern", a_day_out());
    shared.book.made(&made).expect("the make is booked");
    fs::write(dir.path().join(made::AGENTS), "osprey\n").expect("named a room");
    assert_eq!(
        listed(&shared),
        ["osprey", "tern"],
        "the book holds a make of tern and names osprey a room"
    );
}

// The ways files are read as the node starts, so until then no way is
// kept and every machine a way names would read as named by none.
#[test]
fn nothing_is_left_out_in_a_runs_first_minute() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = two_minutes_in(dir.path());
    shared.run.began += 90_000;
    left_by_an_earlier_run(&shared, "gull", true);
    assert_eq!(
        listed(&shared),
        ["gull"],
        "the node began half a minute ago"
    );
    shared.run.began -= 60_000;
    assert_eq!(
        listed(&shared),
        Vec::<String>::new(),
        "and a minute and a half ago"
    );
}
