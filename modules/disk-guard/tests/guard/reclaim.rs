use disk_guard::activity::Use;
use disk_guard::anchor::Dir;
use disk_guard::pass::Outcome;
use disk_guard::plan::{Candidate, Class};
use disk_guard::reclaim::{Looker, entry, handed, left_unemptied, remove_in_place, target};
use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Answers each judgement and waiter check from a script, in turn.
#[derive(Default)]
pub(crate) struct Script {
    pub(crate) uses: VecDeque<Use>,
    pub(crate) waiters: VecDeque<Vec<i32>>,
    pub(crate) asked_waiters_for: Vec<Vec<u64>>,
    /// What it was asked or told, in order.
    pub(crate) heard: Vec<&'static str>,
    /// Whether the machine's guard empties what it's handed.
    pub(crate) hands: bool,
}

impl Looker for Script {
    fn judge(&mut self, _target: &Path, _checkout: Option<&Path>) -> io::Result<Use> {
        self.heard.push("judge");
        Ok(self.uses.pop_front().unwrap_or(Use::Free))
    }

    fn moved(&mut self) {
        self.heard.push("moved");
    }

    fn waiters(&mut self, inodes: &[u64]) -> io::Result<Vec<i32>> {
        self.heard.push("waiters");
        self.asked_waiters_for.push(inodes.to_vec());
        Ok(self.waiters.pop_front().unwrap_or_default())
    }

    fn hand(&mut self, _folder: &Path) -> bool {
        self.heard.push("hand");
        self.hands
    }
}

/// A built target under a root, with cargo's lock and a benchmark baseline.
pub(crate) fn built(root: &Path) -> PathBuf {
    let target = root.join("app/target");
    for dir in [
        "debug/deps",
        "debug/.fingerprint/app-0123",
        "criterion/base",
    ] {
        fs::create_dir_all(target.join(dir)).unwrap();
    }
    fs::write(target.join("debug/.cargo-lock"), "").unwrap();
    fs::write(
        target.join("debug/deps/app-0123456789abcdef"),
        vec![0u8; 4096],
    )
    .unwrap();
    fs::write(target.join("criterion/base/estimates.json"), "{}").unwrap();
    fs::write(
        target.join("CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n",
    )
    .unwrap();
    target
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn candidate(path: &Path, occupied: bool) -> Candidate {
    Candidate {
        path: path.to_owned(),
        class: Class::Target,
        idle: 0.0,
        size: 0,
        occupied,
        session_keeps: None,
        spent: false,
        checkout: None,
    }
}

fn reclaimed(script: &mut Script, occupied: bool) -> (tempfile::TempDir, PathBuf, Outcome) {
    let root = tempfile::tempdir().unwrap();
    let path = built(root.path());
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = target(
        &anchor,
        root.path(),
        &candidate(&path, occupied),
        None,
        script,
        &mut || {},
    );
    (root, path, outcome)
}

#[test]
fn an_idle_target_is_emptied_but_for_its_benchmarks() {
    let mut script = Script::default();
    let (_root, path, outcome) = reclaimed(&mut script, false);
    assert_eq!(outcome, Outcome::Reclaimed);
    assert_eq!(names(&path), ["criterion"]);
    // The lock was held while the waiters were checked.
    assert_eq!(script.asked_waiters_for.len(), 1);
    assert_eq!(script.asked_waiters_for[0].len(), 1);
    // Told of the move before judging again, so it looks afresh.
    assert_eq!(script.heard, ["judge", "moved", "waiters", "judge"]);
}

/// A trash an earlier pass left in a target, as one whose hand-over the
/// machine's guard refused that once, goes with the next pass: nothing
/// else looks for it, and moving aside never takes it.
#[test]
fn a_trash_an_earlier_pass_left_in_a_target_goes_with_the_next() {
    let root = tempfile::tempdir().unwrap();
    let path = built(root.path());
    let left = path.join(".disk-guard-trash-1-1");
    fs::create_dir_all(left.join("debug")).unwrap();
    fs::write(left.join("debug/old"), "left").unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let mut script = Script::default();
    let candidate = candidate(&path, false);
    let outcome = target(
        &anchor,
        root.path(),
        &candidate,
        None,
        &mut script,
        &mut || {},
    );
    assert_eq!(outcome, Outcome::Reclaimed);
    assert_eq!(names(&path), ["criterion"]);
    assert!(!script.heard.contains(&"hand"), "nothing was refused");
}

#[test]
fn a_target_judged_busy_is_never_touched() {
    for judged in [Use::Busy(7), Use::Unknown(7)] {
        let mut script = Script {
            uses: [judged].into(),
            ..Default::default()
        };
        let (_root, path, outcome) = reclaimed(&mut script, false);
        assert!(matches!(outcome, Outcome::Kept(_)), "{outcome:?}");
        assert_eq!(names(&path), ["CACHEDIR.TAG", "criterion", "debug"]);
    }
}

#[test]
fn a_target_someone_sat_down_in_goes_only_if_planned_as_occupied() {
    let mut script = Script {
        uses: [Use::Occupied(7)].into(),
        ..Default::default()
    };
    let (_root, path, outcome) = reclaimed(&mut script, false);
    assert!(matches!(outcome, Outcome::Kept(_)), "{outcome:?}");
    assert_eq!(names(&path), ["CACHEDIR.TAG", "criterion", "debug"]);
    let mut script = Script {
        uses: [Use::Occupied(7), Use::Occupied(7)].into(),
        ..Default::default()
    };
    assert_eq!(reclaimed(&mut script, true).2, Outcome::Reclaimed);
}

#[test]
fn a_target_whose_lock_cargo_holds_is_kept() {
    use rustix::fs::{FlockOperation, flock};
    let root = tempfile::tempdir().unwrap();
    let path = built(root.path());
    let lock = fs::File::open(path.join("debug/.cargo-lock")).unwrap();
    flock(&lock, FlockOperation::LockShared).unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = target(
        &anchor,
        root.path(),
        &candidate(&path, false),
        None,
        &mut Script::default(),
        &mut || {},
    );
    assert!(matches!(outcome, Outcome::Kept(_)), "{outcome:?}");
    assert_eq!(names(&path), ["CACHEDIR.TAG", "criterion", "debug"]);
}

#[test]
fn a_build_waiting_on_the_lock_gets_its_target_back_intact() {
    let mut script = Script {
        waiters: [vec![4242]].into(),
        ..Default::default()
    };
    let (_root, path, outcome) = reclaimed(&mut script, false);
    assert!(matches!(outcome, Outcome::Kept(_)), "{outcome:?}");
    assert_eq!(names(&path), ["CACHEDIR.TAG", "criterion", "debug"]);
    assert_eq!(
        fs::read(path.join("debug/deps/app-0123456789abcdef"))
            .unwrap()
            .len(),
        4096
    );
}

#[test]
fn a_build_starting_as_the_target_moved_gets_it_back() {
    let mut script = Script {
        uses: [Use::Free, Use::Busy(9)].into(),
        ..Default::default()
    };
    let (_root, path, outcome) = reclaimed(&mut script, false);
    assert!(matches!(outcome, Outcome::Kept(_)), "{outcome:?}");
    assert_eq!(names(&path), ["CACHEDIR.TAG", "criterion", "debug"]);
}

/// The work broker clones each tree as a Btrfs subvolume, a device of its
/// own, and a guard that wouldn't open one failed every build in them,
/// 198 GiB of them on one machine, "opening it: another filesystem".
#[test]
fn a_target_in_a_cloned_subvolume_is_emptied() {
    let root = tempfile::tempdir().unwrap();
    if !crate::pool::on_btrfs(root.path()) {
        eprintln!("skipped: {} isn't on Btrfs", root.path().display());
        return;
    }
    crate::pool::subvolume(root.path(), "tree");
    let path = built(&root.path().join("tree"));
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = target(
        &anchor,
        root.path(),
        &candidate(&path, false),
        None,
        &mut Script::default(),
        &mut || {},
    );
    assert_eq!(outcome, Outcome::Reclaimed);
    assert_eq!(names(&path), ["criterion"]);
}

/// The harness makes each quest's scratch a Btrfs subvolume of its own,
/// and a guard that wouldn't open one left every finished quest's scratch,
/// "on another filesystem".
#[test]
fn an_entry_that_is_a_subvolume_of_its_own_goes_whole() {
    let root = tempfile::tempdir().unwrap();
    if !crate::pool::on_btrfs(root.path()) {
        eprintln!("skipped: {} isn't on Btrfs", root.path().display());
        return;
    }
    crate::pool::subvolume(root.path(), "scratch");
    let scratch = root.path().join("scratch");
    fs::create_dir_all(scratch.join("tmp/run")).unwrap();
    fs::write(scratch.join("tmp/run/log"), "spent").unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = entry(
        &anchor,
        root.path(),
        &candidate(&scratch, false),
        &mut Script::default(),
        &mut || {},
    );
    assert_eq!(outcome, Outcome::Reclaimed);
    assert!(!scratch.exists(), "gone, subvolume and all");
}

/// An earlier pass's trash holding what this account can't remove, as
/// root's files that a session run as root left in a quest's scratch, is
/// kept and says why, rather than failing every pass as it did on 14
/// November. A test's account owns all it makes, which the guard empties
/// anyway, so the refusal is handed in as the walk would meet it.
#[test]
fn a_trash_holding_what_the_account_cannot_remove_is_kept() {
    let refused = io::Error::from(io::ErrorKind::PermissionDenied);
    let outcome = left_unemptied(&refused);
    assert!(
        matches!(&outcome, Outcome::Kept(why) if why.contains("may not remove")),
        "failed rather than kept: {outcome:?}"
    );
}

/// A trash holding what the account can't remove is handed to the
/// machine's guard, and is emptied once that says so. One it didn't
/// empty, or couldn't be asked of, stays refused as it was, and any
/// other trouble is never handed over: root is asked only for what only
/// root can do.
#[test]
fn a_trash_the_account_cannot_empty_is_handed_to_the_machines_guard() {
    let folder = Path::new("/scratch/QEST-1");
    let refused = || Err(io::Error::from(io::ErrorKind::PermissionDenied));
    let mut emptying = Script {
        hands: true,
        ..Script::default()
    };
    let emptied = handed(refused(), folder, &mut emptying);
    assert!(emptied.is_ok(), "root emptied it, yet: {emptied:?}");
    assert_eq!(emptying.heard, ["hand"]);
    let mut unheard = Script::default();
    let kept = handed(refused(), folder, &mut unheard).unwrap_err();
    assert_eq!(kept.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(unheard.heard, ["hand"]);
    let broken = Err(io::Error::from(io::ErrorKind::Other));
    let failed = handed(broken, folder, &mut emptying).unwrap_err();
    assert_eq!(
        failed.kind(),
        io::ErrorKind::Other,
        "any other trouble stays"
    );
    let whole = handed(Ok(()), folder, &mut emptying);
    assert!(whole.is_ok(), "nothing was refused, yet: {whole:?}");
    assert_eq!(emptying.heard, ["hand"], "asked for what it could do");
}

/// Any other trouble emptying an earlier pass's trash still fails the
/// entry, so a disk that's failing is never taken for a keep.
#[test]
fn a_trash_that_cannot_be_emptied_otherwise_fails() {
    let broken = io::Error::from(io::ErrorKind::Other);
    let outcome = left_unemptied(&broken);
    assert!(
        matches!(&outcome, Outcome::Failed(why) if why.starts_with("emptying what an earlier")),
        "kept rather than failed: {outcome:?}"
    );
}

#[test]
fn a_target_reached_through_a_symlink_fails_untouched() {
    let root = tempfile::tempdir().unwrap();
    let real = built(root.path());
    std::os::unix::fs::symlink(root.path().join("app"), root.path().join("link")).unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let through = root.path().join("link/target");
    let outcome = target(
        &anchor,
        root.path(),
        &candidate(&through, false),
        None,
        &mut Script::default(),
        &mut || {},
    );
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert_eq!(names(&real), ["CACHEDIR.TAG", "criterion", "debug"]);
}

#[test]
fn deleting_in_place_that_fails_part_way_has_taken_the_fingerprints() {
    // On a tree too deep to remove, what's left is rebuilt rather than
    // trusted, since every profile's fingerprints are gone, a triple's too.
    let root = tempfile::tempdir().unwrap();
    let path = built(root.path());
    let mut deep = path.join("debug/deps/deep");
    for _ in 0..300 {
        deep.push("d");
    }
    fs::create_dir_all(&deep).unwrap();
    fs::create_dir_all(path.join("x86_64-unknown-linux-gnu/release/.fingerprint/app")).unwrap();
    let anchor = Dir::open(&path).unwrap();
    remove_in_place(&anchor, &["criterion"]).expect_err("a tree too deep was removed");
    assert!(
        !path.join("debug/.fingerprint").exists(),
        "debug's fingerprints are left"
    );
    assert!(
        !path.join("x86_64-unknown-linux-gnu").exists(),
        "the triple's profile is left"
    );
    assert!(
        path.join("criterion/base/estimates.json").exists(),
        "what it was told to keep is gone"
    );
}

#[test]
fn deleting_in_place_keeps_what_it_is_told_to() {
    let root = tempfile::tempdir().unwrap();
    let path = built(root.path());
    remove_in_place(&Dir::open(&path).unwrap(), &["criterion"]).unwrap();
    assert_eq!(names(&path), ["criterion"]);
}

/// A target kept inside one being emptied is judged and reclaimed on its
/// own, so it's left whole.
#[test]
fn a_target_kept_inside_is_left_whole() {
    let mut script = Script::default();
    let root = tempfile::tempdir().unwrap();
    let path = built(root.path());
    let run = path.join("run-1");
    fs::create_dir_all(run.join("debug/deps")).unwrap();
    fs::write(run.join("CACHEDIR.TAG"), crate::discover::CARGO_TAG).unwrap();
    let anchor = Dir::open(root.path()).unwrap();
    let outcome = target(
        &anchor,
        root.path(),
        &candidate(&path, false),
        None,
        &mut script,
        &mut || {},
    );
    assert_eq!(outcome, Outcome::Reclaimed, "the outer target is emptied");
    assert_eq!(
        names(&path),
        ["criterion", "run-1"],
        "its benchmarks and the run's target stay"
    );
    assert!(
        run.join("debug/deps").is_dir(),
        "the run's target is left whole"
    );
}
