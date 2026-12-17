//! What a session's record says of the hyphae lived on where a fault
//! of the moment keeps it from being read: nothing, so the records
//! that did read rule none out.

use disk_guard::parks::Parks;
use disk_guard::snapshots::Boot;
use disk_guard::workspaces::{Quests, idle_trees, names_a_quest, session_trees, worked_on};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

/// Set where the case below runs again as a process of its own, which
/// may run out of open files without starving the suite's.
const STARVED: &str = "DISK_GUARD_TEST_RECORDS_OUT_OF_OPEN_FILES";

// A guard out of open files can list the folder of records and open
// none of them. Each then read as no session's: a session parked or
// running was nobody's for that survey, so its hypha's trees were
// idle, their builds cleared with the last session's, and its scratch
// went by age; and an account whose one record named a hypha read as
// having made none. A record unread so says nothing, so no tree is
// idle by the rest, any hypha may be worked on, and one may have been
// made. The case runs again in a process left one open file, which
// the folder's listing takes.
#[test]
fn a_record_no_file_could_be_opened_for_rules_no_hypha_out() {
    if std::env::var_os(STARVED).is_none() {
        let case = "session_unread::a_record_no_file_could_be_opened_for_rules_no_hypha_out";
        crate::said_in(case, STARVED, "1");
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let (sessions, quests) = (root.path().join("sessions"), root.path().join("quests"));
    let unnamed = root.path().join("unnamed");
    for (id, tree) in [("ABC123", "/t/lived"), ("DEF456", "/t/idle")] {
        fs::create_dir_all(quests.join(id)).unwrap();
        let front = format!("id: {id}\nstatus: active\ntrees:\n  - path: {tree}\n");
        let readme = format!("---\n{front}---\n\n# A Quest\n\nstatus: active\n");
        fs::write(quests.join(id).join("README.md"), readme).unwrap();
    }
    fs::create_dir_all(&sessions).unwrap();
    fs::create_dir_all(&unnamed).unwrap();
    let process = r#""process":{"pid":1,"bootToken":"boot","startTicks":1}"#;
    let parked = format!(r#"{{"quest":"ABC123",{process}}}"#);
    fs::write(sessions.join("s-parked.json"), parked).unwrap();
    // A record that can't be read for good is no session's, as ever.
    fs::create_dir(sessions.join("a-folder.json")).unwrap();
    fs::write(unnamed.join("s.json"), format!("{{{process}}}")).unwrap();
    let read = Quests::read(&quests, true);
    let parks = Parks {
        sessions: HashSet::from(["s-parked".to_owned()]),
        ..Parks::default()
    };
    let boot = Boot {
        wall: 0.0,
        ticks: 100.0,
    };
    let found = || {
        let rests = (None, &parks);
        let idle = idle_trees(&read, &sessions, rests, "boot", |_, _| false);
        let worked = worked_on(&sessions, rests, &[], &boot);
        let lived = session_trees(&read, Some(&sessions), rests, "boot", |_, _| false);
        let made = names_a_quest(Some(&unnamed), None);
        (idle, worked, made, (lived.trees, lived.unlisted))
    };
    let whole = found();
    let starved = crate::left_one_descriptor(found);
    let (lived, tree) = (HashSet::from(["ABC123".to_owned()]), PathBuf::from);
    assert_eq!(
        whole,
        (
            vec![tree("/t/idle")],
            Some(lived),
            false,
            (vec![tree("/t/lived")], None)
        ),
        "read whole, a parked session's record didn't keep its hypha's tree from \
         the idle and name it as worked on and lived on, or a record on no hypha \
         said one was made"
    );
    // The why names the folder, and no record: which record fails
    // is another at each try, and the line is said as its why changes.
    let why = disk_guard::quoted(&sessions) + ": Too many open files (os error 24)";
    assert_eq!(
        starved,
        (
            vec![],
            None,
            true,
            (vec![tree("/t/idle"), tree("/t/lived")], Some(why))
        ),
        "with a record no file could be opened for, a tree was idle by the records \
         that read, or the hyphae worked on or lived on were told from them, or no \
         hypha was taken as made, or why wasn't told by the folder alone"
    );
}
