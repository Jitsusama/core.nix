//! What a lender was handed, held again by the lender its node makes as
//! it starts: kept in one file of the login's runtime folder, where that
//! folder is kept in memory, and read back only whole and only where
//! every check of it holds.

use std::os::unix::fs::PermissionsExt as _;

use super::*;

/// A day, in seconds.
const DAY: i64 = 24 * 60 * 60;

/// A login's runtime folder kept in memory, as a worker machine's is.
fn in_memory() -> tempfile::TempDir {
    tempfile::tempdir_in("/dev/shm").expect("a folder kept in memory")
}

/// Whether the system says `folder` is kept in memory: on a tmpfs or a
/// ramfs.
fn is_memory(folder: &Path) -> bool {
    let kind = rustix::fs::statfs(folder)
        .expect("the folder's filesystem answers")
        .f_type;
    kind == 0x0102_1994 || kind == 0x8584_58f6
}

/// A folder kept on disk: within `temporary`, or within `across` where
/// the first is kept in memory. None where `across` takes no folder of
/// this account's, or is kept in memory too. A `temporary` that takes
/// no folder is an error and no lack of disk: a case that read it as
/// one would pass having judged the side kept in memory alone.
fn disk_within(temporary: &Path, across: &Path) -> io::Result<Option<tempfile::TempDir>> {
    let folder = tempfile::tempdir_in(temporary)?;
    if !is_memory(folder.path()) {
        return Ok(Some(folder));
    }
    Ok(tempfile::tempdir_in(across)
        .ok()
        .filter(|folder| !is_memory(folder.path())))
}

/// A login's runtime folder kept on disk: within the temporary folder,
/// or within the one kept across a restart where the first is kept in
/// memory, as [`disk_within`] finds it. A case killed as it runs
/// leaves its folder behind, and one left in the second place stands
/// until it is removed by hand or the system's own tidying.
fn on_disk() -> Option<tempfile::TempDir> {
    disk_within(&std::env::temp_dir(), Path::new("/var/tmp"))
        .expect("the temporary folder takes a folder")
}

/// Says aloud that `case` holds nothing of a folder kept on disk here.
fn no_disk(case: &str) {
    eprintln!(
        "{case} judged nothing of a folder kept on disk: the temporary folder is kept in \
         memory, and /var/tmp is kept in memory too, is missing or is shut to this account"
    );
}

/// The lender a node whose login's runtime folder is `runtime` makes as
/// it starts.
fn started(runtime: &Path) -> Lender {
    Lender::handed_in(
        runtime.join("handed"),
        runtime.join("own"),
        Some(runtime.to_owned()),
    )
}

/// A node's lender started in `runtime` and handed a lend, then gone, as
/// its node stops.
fn handed_and_gone(runtime: &Path) {
    started(runtime)
        .hand(hands(&runtime.join("relay.sock"), "Bearer handed-key"))
        .expect("the lend is taken");
}

/// Where what was handed is kept within `runtime`.
fn kept(runtime: &Path) -> PathBuf {
    runtime.join("mycelium").join("handed.json")
}

/// Whether anything stands where what was handed is kept, a link too.
fn is_kept(runtime: &Path) -> bool {
    fs::symlink_metadata(kept(runtime)).is_ok()
}

/// Changes what is kept within `runtime` as `change` says, leaving its
/// mode as it was.
fn rewritten(runtime: &Path, change: impl FnOnce(&mut serde_json::Value)) {
    let text = fs::read(kept(runtime)).expect("what was handed is kept");
    let mut said: serde_json::Value = serde_json::from_slice(&text).expect("it is JSON");
    change(&mut said);
    fs::write(kept(runtime), said.to_string()).expect("it is written again");
}

/// Moves when what is kept within `runtime` says it was handed by
/// `seconds`.
fn handed_moved(runtime: &Path, seconds: i64) {
    rewritten(runtime, |said| {
        let handed = said["handed"].as_i64().expect("it says when it was handed");
        said["handed"] = json!(handed + seconds);
    });
}

/// Names `to` as the upstream of the budget [`hands`] hands, in what is
/// kept within `runtime`: the upstream it names already, so a budget
/// that isn't the one kept fails here and makes no budget of its own.
fn upstream_moved(runtime: &Path, to: &Path) {
    rewritten(runtime, |said| {
        let upstream = said
            .pointer_mut("/lend/budgets/agents/upstream")
            .expect("what is kept names the upstream of the budget handed");
        *upstream = json!(to);
    });
}

/// Puts what `from` keeps where `into` would keep it, in a folder of
/// this account alone, its upstream named within `into`: a lend there
/// in all but the folder it is found in.
fn put_in(from: &Path, into: &Path) {
    fs::DirBuilder::new()
        .mode(0o700)
        .create(into.join("mycelium"))
        .expect("a folder of this account alone");
    fs::copy(kept(from), kept(into)).expect("it is put there");
    upstream_moved(into, &into.join("relay.sock"));
}

/// Whether any file below `folder` holds `words`.
fn holds(folder: &Path, words: &str) -> bool {
    fs::read_dir(folder)
        .expect("the folder is read")
        .flatten()
        .any(|entry| {
            let path = entry.path();
            if path.is_dir() {
                holds(&path, words)
            } else {
                fs::read(&path).is_ok_and(|text| String::from_utf8_lossy(&text).contains(words))
            }
        })
}

/// The lines the log holds that say `words`.
fn said(words: &str) -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains(words))
        .collect()
}

#[test]
fn a_lend_handed_here_is_held_again_by_a_node_started_after_until_taken_back() {
    let runtime = in_memory();
    let runtime = runtime.path();
    handed_and_gone(runtime);

    let again = started(runtime);
    assert!(
        again.lends(),
        "a node started after holds what the last was handed"
    );
    assert_eq!(
        again.held().map(|hands| hands.key),
        Some(Key("Bearer handed-key".to_owned())),
        "with the key it came with"
    );
    assert_eq!(
        said("kept through its node's start").len(),
        1,
        "and its log says so: {:?}",
        crate::lines::said()
    );
    let mode = |path: &Path| {
        fs::symlink_metadata(path)
            .expect("it is there")
            .permissions()
            .mode()
            & 0o7777
    };
    assert_eq!(mode(&kept(runtime)), 0o600, "the file is its account's");
    assert_eq!(
        mode(&runtime.join("mycelium")),
        0o700,
        "and so is its folder"
    );

    again
        .hand(Hands::taken_back())
        .expect("a take-back is taken");
    assert!(!is_kept(runtime), "what is taken back is kept no more");
    assert!(
        !started(runtime).lends(),
        "so a node started after holds nothing"
    );
}

// A temporary folder that takes no folder fails the cases that want
// one kept on disk; only the folder kept across a restart may be
// missing, shut or kept in memory, and leave them the one side.
#[test]
fn a_temporary_folder_that_takes_no_folder_is_no_lack_of_disk() {
    let memory = in_memory();
    let missing = memory.path().join("missing");
    let Err(why) = disk_within(&missing, memory.path()) else {
        panic!("a temporary folder that isn't there is read as a lack of disk");
    };
    assert_eq!(why.kind(), io::ErrorKind::NotFound, "it says why: {why}");
    for across in [missing.as_path(), memory.path()] {
        let found = disk_within(memory.path(), across)
            .expect("a temporary folder kept in memory takes a folder");
        assert!(
            found.is_none(),
            "{} holds no folder kept on disk",
            across.display()
        );
    }
}

#[test]
fn a_lend_handed_here_is_kept_only_where_its_folder_is_kept_in_memory() {
    let (disk, memory) = (on_disk(), in_memory());
    if disk.is_none() {
        no_disk("a_lend_handed_here_is_kept_only_where_its_folder_is_kept_in_memory");
    }
    // The folder kept on disk was chosen by the same reading, so only
    // the other's kind is held here.
    assert!(
        is_memory(memory.path()),
        "{} is kept in memory",
        memory.path().display()
    );
    let unkept = || said("isn't kept through its node's start").len();
    let folders = [
        (Some(memory.path()), true),
        (disk.as_ref().map(tempfile::TempDir::path), false),
    ];
    for (runtime, memory) in folders {
        let Some(runtime) = runtime else { continue };
        let before = unkept();
        handed_and_gone(runtime);
        assert_eq!(
            unkept() - before,
            usize::from(!memory),
            "the log says where it isn't kept, and only there"
        );
        assert_eq!(
            runtime.join("mycelium").exists(),
            memory,
            "and no folder is made for it there"
        );
        let twice = started(runtime);
        for _ in 0..2 {
            twice
                .hand(hands(&runtime.join("relay.sock"), "Bearer handed-key"))
                .expect("the lend is taken");
        }
        assert_eq!(
            unkept() - before,
            2 * usize::from(!memory),
            "once a lender, however often it is handed"
        );
        assert_eq!(
            is_kept(runtime),
            memory,
            "kept in {} exactly where it is kept in memory",
            runtime.display()
        );
        assert_eq!(
            holds(runtime, "handed-key"),
            memory,
            "and its key is in no other file"
        );
        assert_eq!(
            started(runtime).lends(),
            memory,
            "so a node started after holds it only there"
        );
    }
}

#[test]
fn a_kept_lend_that_fails_a_check_is_removed_unread_and_the_log_says_which() {
    type Change = fn(&Path);
    let changes: [(&str, Change); 8] = [
        ("its mode is 644", |runtime| {
            fs::set_permissions(kept(runtime), fs::Permissions::from_mode(0o644))
                .expect("its mode is changed");
        }),
        ("it is a link", |runtime| {
            let elsewhere = runtime.join("elsewhere.json");
            fs::rename(kept(runtime), &elsewhere).expect("it is moved");
            std::os::unix::fs::symlink(&elsewhere, kept(runtime)).expect("a link is made");
        }),
        ("its folder is open to others", |runtime| {
            fs::set_permissions(runtime.join("mycelium"), fs::Permissions::from_mode(0o755))
                .expect("its folder's mode is changed");
        }),
        ("it was handed over a day ago", |runtime| {
            handed_moved(runtime, -DAY);
        }),
        ("it says it was handed after now", |runtime| {
            handed_moved(runtime, 60 * 60);
        }),
        ("it doesn't read as what was handed", |runtime| {
            fs::write(kept(runtime), "{\"lend\": {}, \"key\": \"Bearer ha")
                .expect("it is cut short");
        }),
        // The key where a reason quoting what didn't parse would say it.
        ("it doesn't read as what was handed", |runtime| {
            rewritten(runtime, |said| said["handed"] = json!("Bearer handed-key"));
        }),
        ("it is no lend", |runtime| {
            upstream_moved(runtime, Path::new("/elsewhere/relay.sock"));
        }),
    ];
    for (which, change) in changes {
        let runtime = in_memory();
        let runtime = runtime.path();
        handed_and_gone(runtime);
        assert!(is_kept(runtime), "what was handed is kept");
        change(runtime);

        let again = started(runtime);
        assert!(!again.lends(), "what {which} is not held again");
        assert!(!is_kept(runtime), "what {which} is removed");
        let lines = said("is removed unread");
        assert!(
            lines.last().is_some_and(|line| line.contains(which)),
            "the log says {which}: {lines:?}"
        );
        assert!(
            !crate::lines::said()
                .iter()
                .any(|line| line.contains("handed-key")),
            "and never its key"
        );
        if which == "it is a link" {
            assert!(
                runtime.join("elsewhere.json").exists(),
                "the link alone is removed, never what it names"
            );
        }
    }

    // A folder opened to others between two hands: the second isn't
    // kept, and neither is the first any more.
    let runtime = in_memory();
    let runtime = runtime.path();
    let lender = started(runtime);
    let hand = || {
        lender
            .hand(hands(&runtime.join("relay.sock"), "Bearer handed-key"))
            .expect("the lend is taken");
    };
    hand();
    assert!(is_kept(runtime), "what was handed is kept");
    fs::set_permissions(runtime.join("mycelium"), fs::Permissions::from_mode(0o755))
        .expect("its folder's mode is changed");
    hand();
    assert!(
        !is_kept(runtime),
        "what is handed into a folder open to others isn't kept, nor what was kept before it"
    );
    let lines = said("isn't kept through its node's start");
    assert!(
        lines
            .last()
            .is_some_and(|line| line.contains("its folder is open to others")),
        "which the log says: {lines:?}"
    );
    assert!(lender.lends(), "though it is held, and lent, all the same");
}

#[test]
fn a_kept_lend_found_where_nothing_is_kept_in_memory_is_removed_unread() {
    let handed = in_memory();
    handed_and_gone(handed.path());
    let unkept = || said("its folder isn't kept in memory").len();

    // Put in another folder kept in memory it is held as any kept
    // there is, so what is removed below is removed for its folder
    // and not for having been put.
    let memory = in_memory();
    put_in(handed.path(), memory.path());
    assert!(
        started(memory.path()).lends(),
        "what is put in a folder kept in memory is held"
    );
    assert!(is_kept(memory.path()), "and left where it is kept");
    assert_eq!(unkept(), 0, "with nothing said of its folder");

    let Some(disk) = on_disk() else {
        no_disk("a_kept_lend_found_where_nothing_is_kept_in_memory_is_removed_unread");
        return;
    };
    put_in(handed.path(), disk.path());
    assert!(
        !started(disk.path()).lends(),
        "what is found in a folder kept on disk is not held"
    );
    assert!(!is_kept(disk.path()), "and is removed");
    assert_eq!(unkept(), 1, "which the log says, once");
}

#[test]
fn a_kept_lend_stands_from_when_it_was_handed_and_not_from_its_nodes_start() {
    let runtime = in_memory();
    let runtime = runtime.path();
    handed_and_gone(runtime);
    handed_moved(runtime, -30 * 60);

    let again = started(runtime);
    assert!(
        !again.lends(),
        "handed half an hour ago, it has ended where a link reaches its lender"
    );
    assert!(is_kept(runtime), "though it is kept, being under a day old");
    again.sees("osprey", || false);
    assert!(again.lends(), "and stands on where no link reaches it");

    handed_moved(runtime, 31 * 60 - DAY);
    let nearly = started(runtime);
    nearly.sees("osprey", || false);
    assert!(
        nearly.lends(),
        "as it does a minute short of a day after it was handed"
    );

    let linked = started(runtime);
    linked.sees("osprey", || true);
    assert!(
        !linked.lends(),
        "where a link reaches its lender it has ended for good"
    );
    assert!(
        !is_kept(runtime),
        "and what has ended is kept no more, so no node started after holds it"
    );
}
