//! What a lender was handed, held again by the lender its node makes as
//! it starts: kept in one file of the login's runtime folder, where that
//! folder is kept in memory, and read back only whole and only where
//! every check of it holds.

use std::os::unix::fs::PermissionsExt as _;

use super::*;

/// A day, in seconds.
const DAY: i64 = 24 * 60 * 60;

/// A folder of these cases within `place`, named for them, so one a
/// killed case leaves behind says whose it is. A failure names the
/// path it tried, and so the place.
fn folder_in(place: &Path) -> io::Result<tempfile::TempDir> {
    tempfile::Builder::new()
        .prefix("lend-kept.")
        .tempdir_in(place)
}

/// A login's runtime folder kept in memory, the one of the two kinds
/// of folder a lend is kept in. Its kind is held here, once, so a case
/// fails naming `/dev/shm` where that is kept on disk.
fn in_memory() -> tempfile::TempDir {
    let folder = folder_in(Path::new("/dev/shm")).expect("/dev/shm takes a folder");
    assert!(
        is_memory(folder.path()),
        "/dev/shm is kept on disk here, and these cases want a folder kept in memory"
    );
    folder
}

/// Whether the system says `folder` is kept in memory: on a tmpfs or a
/// ramfs.
fn is_memory(folder: &Path) -> bool {
    let kind = rustix::fs::statfs(folder)
        .expect("the folder's filesystem answers")
        .f_type;
    kind == 0x0102_1994 || kind == 0x8584_58f6
}

/// Whether `why` says a place takes no folder of this account's: it is
/// missing, shut to the account or may not be written. Any other
/// failure says nothing of where a folder is kept.
fn takes_none(why: &io::Error) -> bool {
    matches!(
        why.kind(),
        io::ErrorKind::NotFound
            | io::ErrorKind::PermissionDenied
            | io::ErrorKind::ReadOnlyFilesystem
    )
}

/// A folder kept on disk: within `temporary`, or where that is kept in
/// memory within the first of `others` that keeps one on disk. None
/// where each of `others` is kept in memory too or takes no folder of
/// this account's. A `temporary` that takes no folder is an error and
/// no lack of disk, as is any other failure of one of `others`: a case
/// that read either as a lack of disk would pass having judged the
/// side kept in memory alone.
fn disk_within(temporary: &Path, others: &[&Path]) -> io::Result<Option<tempfile::TempDir>> {
    let folder = folder_in(temporary)?;
    if !is_memory(folder.path()) {
        return Ok(Some(folder));
    }
    for place in others {
        match folder_in(place) {
            Ok(folder) if !is_memory(folder.path()) => return Ok(Some(folder)),
            Ok(_) => {}
            Err(why) if takes_none(&why) => {}
            Err(why) => return Err(why),
        }
    }
    Ok(None)
}

/// The folder the test program stands in: a build's own, so on disk
/// wherever a build is kept there, and removed with the build.
fn beside_the_program() -> PathBuf {
    let program = std::env::current_exe().expect("the test program says where it stands");
    program
        .parent()
        .expect("the test program stands in a folder")
        .to_owned()
}

/// A login's runtime folder kept on disk: within the temporary folder,
/// or where that is kept in memory within the folder the test program
/// stands in, or last within the one kept across a restart, as
/// [`disk_within`] finds it. A case killed as it runs leaves its
/// folder behind, and one left in the last place stands until it is
/// removed by hand or the system's own tidying. Where none of the
/// three keeps a folder on disk the case fails, since it would else
/// pass having judged the side kept in memory alone.
fn on_disk() -> tempfile::TempDir {
    let (temporary, beside) = (std::env::temp_dir(), beside_the_program());
    match disk_within(&temporary, &[&beside, Path::new("/var/tmp")]) {
        Ok(Some(folder)) => folder,
        Ok(None) => panic!(
            "no folder is kept on disk here: {}, {} and /var/tmp are each kept in memory, \
             missing or shut to this account, and these cases want one of them on disk",
            temporary.display(),
            beside.display()
        ),
        Err(why) => panic!("a place a folder kept on disk is looked for in takes none: {why}"),
    }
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
// one kept on disk, as does a later place that fails in a way that
// says nothing of where it is kept; only a later place that is
// missing, shut or kept in memory is passed over.
#[test]
fn a_temporary_folder_that_takes_no_folder_is_no_lack_of_disk() {
    let memory = in_memory();
    let missing = memory.path().join("missing");
    let Err(why) = disk_within(&missing, &[memory.path()]) else {
        panic!("a temporary folder that isn't there is read as a lack of disk");
    };
    assert_eq!(why.kind(), io::ErrorKind::NotFound, "it says why: {why}");
    assert!(
        why.to_string().contains(&missing.display().to_string()),
        "and which place took no folder: {why}"
    );
    for later in [missing.as_path(), memory.path()] {
        let found = disk_within(memory.path(), &[later])
            .expect("a temporary folder kept in memory takes a folder");
        assert!(
            found.is_none(),
            "{} holds no folder kept on disk",
            later.display()
        );
    }
    let file = memory.path().join("file");
    fs::write(&file, "").expect("a file where a folder is looked for");
    let Err(why) = disk_within(memory.path(), &[&file]) else {
        panic!("a later place that is a file is read as a lack of disk");
    };
    assert_eq!(
        why.kind(),
        io::ErrorKind::NotADirectory,
        "it says why: {why}"
    );
}

// The folder kept on disk is the temporary one where that keeps one
// on disk, and else the first place after it that does, one missing
// or kept in memory passed over: so places with one on disk among
// them never leave a case judging the side kept in memory alone.
#[test]
fn a_folder_kept_on_disk_is_found_in_the_first_place_that_keeps_one() {
    let (disk, memory) = (on_disk(), in_memory());
    let missing = memory.path().join("missing");
    let within = |found: io::Result<Option<tempfile::TempDir>>| {
        found
            .expect("each place takes a folder or is passed over")
            .map(|folder| folder.path().parent().map(Path::to_owned))
    };
    assert_eq!(
        within(disk_within(disk.path(), &[&missing])),
        Some(Some(disk.path().to_owned())),
        "a temporary folder kept on disk is the one a folder is made in"
    );
    assert_eq!(
        within(disk_within(
            memory.path(),
            &[&missing, memory.path(), disk.path()]
        )),
        Some(Some(disk.path().to_owned())),
        "past one missing and one kept in memory, the place kept on disk is found"
    );
}

#[test]
fn a_lend_handed_here_is_kept_only_where_its_folder_is_kept_in_memory() {
    let (disk, memory) = (on_disk(), in_memory());
    let unkept = || said("isn't kept through its node's start").len();
    let folders = [(memory.path(), true), (disk.path(), false)];
    for (runtime, memory) in folders {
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

// What is kept is read as the object it is written as: a lend put as
// text under the one name the library's reader of a value takes for
// a word's text is a map of that name, which is no lend, and never
// the lend that text would read as.
#[test]
fn a_kept_lend_put_as_text_under_the_librarys_own_name_is_no_lend() {
    let runtime = in_memory();
    let runtime = runtime.path();
    handed_and_gone(runtime);
    rewritten(runtime, |said| {
        let lend = said["lend"].to_string();
        said["lend"] = json!({"$serde_json::private::RawValue": lend});
    });

    let again = started(runtime);
    assert_eq!(
        again.held().map(|hands| hands.key),
        None,
        "wanted nothing held of a lend put as text under that name"
    );
    assert_eq!(
        said("is removed unread"),
        [format!(
            "mycelium: what this machine was handed, kept in {}, is removed unread: it is no \
             lend",
            kept(runtime).display()
        )],
        "wanted the log told once that it is no lend"
    );
    assert_eq!(
        fs::symlink_metadata(kept(runtime))
            .map_err(|none| none.kind())
            .err(),
        Some(io::ErrorKind::NotFound),
        "wanted what was kept removed"
    );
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

    let disk = on_disk();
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
