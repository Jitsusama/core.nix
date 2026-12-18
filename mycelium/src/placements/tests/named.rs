//! Cases of what a line keeps of a placement whose work needs a
//! machine by name, and of what replay says of the line read back
//! beside what it says of the placement as it was made.

use std::fs;

use crate::facts::Machine;
use crate::guarded::Guarded;
use crate::placement::tests::{KEEPS_ONE, machine, needing, placed};
use crate::placement::{Load, Loads, Need, Weights, Work, decide_as};
use crate::placements::{Log, Record};
use crate::replay::replay;

/// When each placement here is made, half a minute after its machines
/// said what they have free.
const AT: &str = "2026-10-29T06:00:30Z";

/// Skiff, tern and wren, each with memory free, tern the least.
pub(super) fn realm() -> Vec<Machine> {
    vec![
        machine("skiff", "linux", 48, &[]),
        machine("tern", "linux", 8, &[]),
        machine("wren", "linux", 32, &[]),
    ]
}

/// Work that needs the machine tern by name.
fn naming_tern() -> Work {
    needing(vec![Need::Machine("tern".to_owned())])
}

/// The placement of `work` at [`AT`] among `machines`, each carrying a
/// session and measured half a minute before, as the starting weights
/// decide it: a start where `start`.
pub(super) fn weighed(work: Work, start: bool, mut machines: Vec<Machine>) -> Record {
    for machine in &mut machines {
        "2026-10-29T06:00:00Z".clone_into(&mut machine.measured_at);
    }
    let carrying = Load {
        sessions: 1,
        ..Load::default()
    };
    let loads: Loads = (machines.iter())
        .map(|machine| (machine.name.clone(), carrying))
        .collect();
    let decision = decide_as(
        &work,
        &machines,
        &loads,
        &[],
        AT.parse().expect("a time"),
        &Weights::STARTING,
        &Guarded::of(&[]),
    );
    Record {
        at: AT.to_owned(),
        start,
        work,
        machines,
        loads,
        refused: Vec::new(),
        decision,
    }
}

/// The line `record` is kept as, read back, and how many bytes it
/// and the facts said for it are.
fn read_back(record: &Record) -> (Record, usize) {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let kept = folder.path().join("placements");
    let log = Log::at(kept.clone());
    let day = jiff::civil::date(2026, 10, 29);
    log.keep_each(record, day).expect("kept");
    let said = fs::read_to_string(kept.join("2026-10-29.jsonl")).expect("the day's file");
    let (mut read, _) = crate::placements::read(&kept, day).expect("the log reads");
    assert_eq!(read.len(), 1, "the one placement kept reads back");
    (read.remove(0), said.len())
}

#[test]
fn work_that_names_no_machine_is_kept_whole() {
    let whole = weighed(needing(Vec::new()), false, realm());
    assert_eq!(
        read_back(&whole).0,
        whole,
        "any machine could be given it, so its line says every machine as it was weighed"
    );
}

#[test]
fn work_that_would_only_rather_a_machine_is_kept_whole() {
    // A preference ranks and never narrows where work may go.
    let mut work = needing(Vec::new());
    work.prefers = vec![Need::Machine("tern".to_owned())];
    let whole = weighed(work, false, realm());
    assert_eq!(
        read_back(&whole).0,
        whole,
        "skiff and wren could be given it too, so its line says them as they were weighed"
    );
}

#[test]
fn a_placement_kept_naming_its_machine_replays_as_it_did_whole() {
    // Replay decides each kept answer again from its line: over a
    // line that left the named machine out it would place nothing,
    // and count the answer as one the rules no longer give.
    for start in [false, true] {
        let whole = weighed(naming_tern(), start, realm());
        assert_eq!(
            placed(&whole.decision.placement),
            Some("tern"),
            "the work goes to the machine it names"
        );
        let kept = read_back(&whole).0;
        let said = |records: &[Record]| replay(records, &[], &KEEPS_ONE, &Guarded::of(&[]));
        let as_made = said(std::slice::from_ref(&whole));
        assert_eq!(
            (as_made.starts, as_made.asks, as_made.stale),
            (usize::from(start), usize::from(!start), 0),
            "made whole it is answered again, as a start or as an ask"
        );
        assert_eq!(
            said(&[kept]),
            as_made,
            "read back from its line it replays as it did whole, a start: {start}"
        );
    }
}

/// The names of `machines`, in their order.
fn names(machines: &[Machine]) -> Vec<&str> {
    (machines.iter())
        .map(|machine| machine.name.as_str())
        .collect()
}

#[test]
fn a_run_that_names_its_machine_is_kept_saying_that_machine_alone() {
    // A node that runs work where its asker names keeps a line each
    // time. Whole, each says every machine's facts, though no other
    // machine could be given the work whatever weighs them.
    let whole = weighed(naming_tern(), false, realm());
    let tern = (whole.decision.judged.iter())
        .find(|judged| judged.machine == "tern")
        .expect("tern was judged");
    let kept = read_back(&whole).0;
    assert_eq!(
        names(&kept.machines),
        ["tern"],
        "the line says the facts of the machine named alone"
    );
    assert_eq!(
        kept.loads.keys().collect::<Vec<_>>(),
        ["tern"],
        "and the load of that machine alone"
    );
    assert_eq!(
        kept.decision.judged,
        std::slice::from_ref(tern),
        "and how that machine alone was judged, as it was"
    );
    assert_eq!(
        kept.decision.placement,
        crate::placement::Placement::Placed {
            machine: "tern".to_owned(),
            passed: Vec::new(),
        },
        "it went to tern, and no machine passed for not being tern is said"
    );
}

#[test]
fn a_start_that_names_its_machine_keeps_how_every_machine_was_judged() {
    let whole = weighed(naming_tern(), true, realm());
    let kept = read_back(&whole).0;
    assert_eq!(
        names(&kept.machines),
        ["tern"],
        "the line says the facts of the machine named alone"
    );
    assert_eq!(
        kept.decision, whole.decision,
        "how skiff and wren were judged stays, which hindsight reads of a start"
    );
}

#[test]
fn a_line_that_names_its_machine_is_no_longer_for_the_machines_beside_it() {
    // The one tern in both, so the machines beside are all that differs.
    let realm = realm();
    let among = |beside: usize| {
        let mut machines = realm.clone();
        machines.extend((0..beside).map(|n| machine(&format!("heron-{n}"), "linux", 16, &[])));
        read_back(&weighed(naming_tern(), false, machines)).1
    };
    assert_eq!(
        among(40),
        among(0),
        "forty more machines in the realm add no byte to the line of a run that names tern"
    );
}
