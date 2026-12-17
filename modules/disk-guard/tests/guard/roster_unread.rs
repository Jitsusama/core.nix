//! What the hosts' rosters and the brokers' records say of the
//! sessions, hyphae and trees they hold where they don't read
//! whole: nothing, so what did read rules nothing out.

use disk_guard::parks::Parks;
use disk_guard::snapshots::Boot;
use disk_guard::workspaces::{
    Quests, held_trees, idle_trees, names_a_quest, session_trees, unheld_trees, worked_on,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Set where the case below runs again as a process of its own, which
/// may run out of open files without starving the suite's.
const STARVED: &str = "DISK_GUARD_TEST_ROSTERS_OUT_OF_OPEN_FILES";

/// Lays under `root` two hyphae going, a host's roster that names a
/// session on one, the records of a tree cut for that session and of
/// one cut for a session gone, a file and a link to a folder gone,
/// each to stand where a folder goes, and in the rosters' and the
/// records' folders a folder named as their files are: it is refused
/// for good, so it is left out and makes nothing short.
pub(crate) fn laid(root: &Path) {
    let at = |name: &str| root.join(name);
    let (quests, records, rosters, unnamed) =
        (at("quests"), at("cut"), at("rosters"), at("unnamed"));
    for (id, tree) in [("ABC123", "/t/lived"), ("DEF456", "/t/idle")] {
        fs::create_dir_all(quests.join(id)).unwrap();
        let front = format!("id: {id}\nstatus: active\ntrees:\n  - path: {tree}\n");
        let readme = format!("---\n{front}---\n\n# A Quest\n\nstatus: active\n");
        fs::write(quests.join(id).join("README.md"), readme).unwrap();
    }
    let strays = [records.join("stray.json"), rosters.join("stray.json")];
    for folder in [at("sessions"), unnamed.clone()].iter().chain(&strays) {
        fs::create_dir_all(folder).unwrap();
    }
    fs::write(at("a-file"), "a file\n").unwrap();
    std::os::unix::fs::symlink(at("nowhere"), at("a-link")).unwrap();
    for (key, session) in [("hosted", "s-hosted"), ("ended", "s-gone")] {
        let owners = r#""owners":[{"pid":200,"startedAt":1000000}]"#;
        let record = format!(r#"{{"path":"/r/{key}",{owners},"sessions":["{session}"]}}"#);
        fs::write(records.join(format!("{key}.json")), record).unwrap();
    }
    let hosted = r#"{"sessions":[{"sessionId":"s-hosted","quest":"ABC123"}]}"#;
    fs::write(rosters.join("host.json"), hosted).unwrap();
    fs::write(rosters.join("host.lock"), "").unwrap();
    let unnamed = unnamed.join("host.json");
    fs::write(unnamed, r#"{"sessions":[{"sessionId":"s"}]}"#).unwrap();
}

// A conversation whose host restarted lives by its host's roster
// alone: its record names the host's old process. A guard out of open
// files can list the rosters' folder and open none of them, and a
// roster it couldn't open read as holding no conversation: the
// hypha's trees were idle, its scratch went by age, and the tree cut
// for the session was nobody's. A roster unread so says nothing, as
// does a folder of them that is there and won't list, a link to a
// folder gone among them: no tree is idle or nobody's, any hypha
// may be worked on, every hypha going is lived on, and a tree a
// record names is held. A broker's record
// unread so may name any tree, so which are held is answered by why
// they aren't read. The case runs again in a process left one open
// file, which a folder's listing takes.
#[test]
fn a_roster_no_file_could_be_opened_for_rules_nothing_out() {
    if std::env::var_os(STARVED).is_none() {
        let case = "roster_unread::a_roster_no_file_could_be_opened_for_rules_nothing_out";
        crate::said_in(case, STARVED, "1");
        return;
    }
    let root = tempfile::tempdir().unwrap();
    laid(root.path());
    let at = |name: &str| root.path().join(name);
    let (sessions, quests, records) = (at("sessions"), at("quests"), at("cut"));
    let (rosters, unnamed) = (at("rosters"), at("unnamed"));
    let (unlisted, gone) = (at("a-file"), at("a-link"));
    let (read, parks) = (Quests::read(&quests, true), Parks::default());
    let boot = Boot {
        wall: 0.0,
        ticks: 100.0,
    };
    let found = |rosters: &Path, unnamed: &Path, records: &Path| {
        let rests = (Some(rosters), &parks);
        let idle = idle_trees(&read, &sessions, rests, "boot", |_, _| false);
        let worked = worked_on(&sessions, rests, &[], &boot);
        let lived = session_trees(&read, Some(&sessions), rests, "boot", |_, _| false);
        let made = names_a_quest(None, Some(unnamed));
        let unheld = unheld_trees(records, &read, rests, |_, _| false);
        let held = held_trees(records, rests, |_, _| false).map(|mut held| {
            held.sort();
            held
        });
        let lived = (lived.trees, lived.unlisted);
        (idle, worked, made, lived, (unheld, held))
    };
    let whole = found(&rosters, &unnamed, &records);
    let wont_list = found(&unlisted, &unlisted, &records);
    let gone_link = found(&gone, &gone, &gone);
    let starved = crate::left_one_descriptor(|| found(&rosters, &unnamed, &records));
    let tree = |tree: &str| PathBuf::from(tree);
    let going = || vec![tree("/t/idle"), tree("/t/lived")];
    let why = |folder: &Path, fault: &str| format!("{}: {fault}", disk_guard::quoted(folder));
    assert_eq!(
        whole,
        (
            vec![tree("/t/idle")],
            Some(HashSet::from(["ABC123".to_owned()])),
            false,
            (vec![tree("/t/lived")], None),
            (vec![tree("/r/ended")], Ok(vec![tree("/r/hosted")])),
        ),
        "read whole, a host's roster didn't keep its hypha's tree from the idle, name \
         the hypha as worked on and lived on, and hold the tree cut for its session; \
         or a roster on no hypha said one was made"
    );
    assert_eq!(
        wont_list,
        (
            vec![],
            None,
            true,
            (
                going(),
                Some(why(&unlisted, "Not a directory (os error 20)"))
            ),
            (vec![], Ok(vec![tree("/r/ended"), tree("/r/hosted")])),
        ),
        "with rosters that are there and won't list, a tree was idle or nobody's, or \
         the hyphae worked on or lived on were told from the rest, or no hypha was \
         taken as made, or a tree a record names wasn't held"
    );
    let missing = "No such file or directory (os error 2)";
    assert_eq!(
        gone_link,
        (
            vec![],
            None,
            true,
            (going(), Some(why(&gone, missing))),
            (vec![], Err(why(&gone, missing))),
        ),
        "with rosters and records that are a link to a folder gone, a tree was idle \
         or nobody's, or the hyphae worked on or lived on were told from the rest, \
         or no hypha was taken as made, or the trees held were told"
    );
    let open_files = "Too many open files (os error 24)";
    assert_eq!(
        starved,
        (
            vec![],
            None,
            true,
            (going(), Some(why(&rosters, open_files))),
            (vec![], Err(why(&records, open_files))),
        ),
        "with a roster no file could be opened for, a tree was idle or nobody's, or \
         the hyphae worked on or lived on were told from the rest, or no hypha was \
         taken as made, or why wasn't told by the folder alone, or the trees held \
         were told with a broker's record unread"
    );
}
