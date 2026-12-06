//! A change that merges beside a run, case by case, each judged in a
//! repository of its own.

use std::fs;
use std::path::{Path, PathBuf};

use super::super::folder;
use super::super::tests::{aboard, based, git_in, root};
use super::*;
use crate::state::short;

mod evaluated;
mod unclosed;
mod unread;

/// Commit `writes`, each file with its words, and the removal of each
/// of `removes`, in `repo` on `from`, giving the commit.
fn commit(repo: &Path, from: &str, writes: &[(&str, &str)], removes: &[&str]) -> String {
    git_in(repo, &["checkout", "--quiet", "--detach", from]).unwrap();
    for (file, words) in writes {
        let file = repo.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, words).unwrap();
    }
    for file in removes {
        fs::remove_file(repo.join(file)).unwrap();
    }
    git_in(repo, &["add", "--all"]).unwrap();
    git_in(repo, &["commit", "--quiet", "-m", "a change"]).unwrap();
    git_in(repo, &["rev-parse", "HEAD"]).unwrap()
}

/// A repository of the case `name`, and its main.
fn repository(name: &str) -> (PathBuf, String) {
    let repo = root(name);
    let main = based(&repo);
    (repo, main)
}

// The train lands a candidate cut again on a main that moved, with no
// run again, where what moved stands apart from its riders' changes.
// A head that changes no file a rider changes is such a move, and one
// that changes a rider's file isn't: the run would be the train's to
// make again.
#[test]
fn a_head_sharing_no_file_with_a_rider_is_apart_and_one_sharing_a_file_isnt() {
    let (repo, main) = repository("beside-files");
    let rider = commit(&repo, &main, &[("rider.txt", "the rider's\n")], &[]);
    let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
    let same = commit(&repo, &main, &[("rider.txt", "another's\n")], &[]);
    let riders = [rider.clone()];
    assert_eq!(
        apart(&repo, &main, &own, &riders),
        Ok(()),
        "a head that shares no file with the one rider wasn't judged apart from it"
    );
    let shared = apart(&repo, &main, &same, &riders)
        .err()
        .unwrap_or_default();
    assert!(
        shared.contains("rider.txt") && shared.contains(short(&rider)),
        "a head changing a rider's file was judged apart, or the file and rider weren't \
         named: {shared:?}"
    );
    assert_eq!(
        apart(&repo, &main, &own, &[]),
        Ok(()),
        "a head beside no rider wasn't apart from them all"
    );
    let other = commit(&repo, &main, &[("other.txt", "another rider's\n")], &[]);
    let behind = apart(&repo, &main, &same, &[other, rider.clone()])
        .err()
        .unwrap_or_default();
    assert!(
        behind.contains(short(&rider)),
        "a head sharing a file with the second rider aboard was judged apart: {behind:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// The landing judges a move in a crate a rider's crate reads, or is
// read by, as the rider's own: no run saw the two together. So does
// this, for a head whose files no rider touches, and by each side's
// own manifests, as a crate one of them adds is in no other's.
#[test]
fn a_head_in_a_crate_beside_a_riders_isnt_apart() {
    let (repo, based) = repository("beside-crates");
    let crates = [
        ("a/Cargo.toml", "[package]\nname = \"a\"\n"),
        (
            "b/Cargo.toml",
            "[package]\nname = \"b\"\n\n[dependencies]\na = { path = \"../a\" }\n",
        ),
        ("c/Cargo.toml", "[package]\nname = \"c\"\n"),
    ];
    let main = commit(&repo, &based, &crates, &[]);
    let rider = commit(&repo, &main, &[("a/src/lib.rs", "pub fn a() {}\n")], &[]);
    let reads = commit(&repo, &main, &[("b/src/lib.rs", "pub fn b() {}\n")], &[]);
    let alone = commit(&repo, &main, &[("c/src/lib.rs", "pub fn c() {}\n")], &[]);
    let riders = [rider];
    let shared = apart(&repo, &main, &reads, &riders)
        .err()
        .unwrap_or_default();
    assert!(
        shared.contains("b/src/lib.rs"),
        "a head in a crate that reads a rider's was judged apart, or its file wasn't \
         named: {shared:?}"
    );
    assert_eq!(
        apart(&repo, &main, &alone, &riders),
        Ok(()),
        "a head in a crate no rider's crate reads wasn't judged apart"
    );
    let reading = |crate_: &str, read: &str| {
        let manifest = format!(
            "[package]\nname = \"{crate_}\"\n\n[dependencies]\n{read} = {{ path = \"../{read}\" }}\n"
        );
        let files = [
            (format!("{crate_}/Cargo.toml"), manifest),
            (format!("{crate_}/src/lib.rs"), String::new()),
        ];
        let files: Vec<(&str, &str)> = files
            .iter()
            .map(|(file, words)| (file.as_str(), words.as_str()))
            .collect();
        commit(&repo, &main, &files, &[])
    };
    let rider_adds = [reading("d", "c")];
    let shared = apart(&repo, &main, &alone, &rider_adds)
        .err()
        .unwrap_or_default();
    assert!(
        shared.contains("c/src/lib.rs"),
        "a head in a crate read by one a rider adds was judged apart: {shared:?}"
    );
    let head_adds = reading("e", "a");
    let shared = apart(&repo, &main, &head_adds, &riders)
        .err()
        .unwrap_or_default();
    assert!(
        shared.contains("e/"),
        "a head adding a crate that reads a rider's was judged apart: {shared:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// A file one side changed that names a path the other took away is
// shared, as it is where main moved beside a change: and a list of
// quarantined tests one side changed, where the other changed what
// judges it.
#[test]
fn a_head_naming_a_path_a_rider_took_away_or_judged_by_what_one_changed_isnt_apart() {
    let (repo, based) = repository("beside-named");
    let (list, judge) = (
        "tools/merge-net/quarantine/vm-a.json",
        "tools/merge-net/checks.nix",
    );
    let files = [
        ("old.sh", "echo\n"),
        ("run.txt", "nothing\n"),
        (list, "{}\n"),
        (judge, "{ }\n"),
    ];
    let main = commit(&repo, &based, &files, &[]);
    let took_away = commit(&repo, &main, &[], &["old.sh"]);
    let names = commit(&repo, &main, &[("run.txt", "./old.sh\n")], &[]);
    // `ready` judges in the folder it is asked from, which may be any
    // of the checkout's: git names a change's files from the top, so
    // read from a folder below it a file was listed as none, held no
    // words, and named nothing.
    for asked_in in [repo.clone(), repo.join("tools/merge-net")] {
        for (head, rider, which) in [
            (&names, &took_away, "a head naming a path a rider took away"),
            (
                &took_away,
                &names,
                "a head taking away a path a rider names",
            ),
        ] {
            let shared = apart(&asked_in, &main, head, std::slice::from_ref(rider))
                .err()
                .unwrap_or_default();
            assert!(
                shared.contains("run.txt"),
                "{which} was judged apart, asked in {}, or the file naming it wasn't \
                 named: {shared:?}",
                asked_in.display()
            );
        }
    }
    let judges = commit(&repo, &main, &[(judge, "{ a = 1; }\n")], &[]);
    let listed = commit(&repo, &main, &[(list, "{\"a\": 1}\n")], &[]);
    let shared = apart(&repo, &main, &listed, &[judges])
        .err()
        .unwrap_or_default();
    assert!(
        shared.contains(list),
        "a head changing the quarantine list beside a rider changing what judges it was \
         judged apart, or the list wasn't named: {shared:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// A rider boards from another checkout, so the asker's may not hold
// its head. It is fetched from the remote, and one that can't be had
// can't be judged: the change then does as it did before, and is
// told which rider.
#[test]
fn a_rider_the_checkout_lacks_is_fetched_and_one_that_cant_be_isnt_judged_apart() {
    let (remote, main) = repository("beside-remote");
    let asker = root("beside-asker");
    let (from, to) = (remote.display().to_string(), asker.display().to_string());
    git_in(&remote, &["clone", "--quiet", &from, &to]).unwrap();
    let rider = commit(&remote, &main, &[("rider.txt", "the rider's\n")], &[]);
    git_in(&remote, &["branch", "rider", &rider]).unwrap();
    let own = commit(&asker, &main, &[("own.txt", "its own\n")], &[]);
    assert_eq!(
        apart(&asker, &main, &own, std::slice::from_ref(&rider)),
        Ok(()),
        "a rider the remote holds wasn't fetched and judged"
    );
    assert!(
        git_in(&asker, &["cat-file", "-e", &rider]).is_ok(),
        "a rider judged apart was never in the checkout that judged it"
    );
    let nowhere = "0123456789abcdef0123456789abcdef01234567".to_owned();
    let unjudged = apart(&asker, &main, &own, std::slice::from_ref(&nowhere))
        .err()
        .unwrap_or_default();
    assert!(
        unjudged.contains(short(&nowhere)) && unjudged.contains("couldn't be fetched"),
        "a rider no checkout could have was judged apart, or wasn't named: {unjudged:?}"
    );
    // One fetch asks for every rider the checkout lacks, so the one
    // it names isn't known to be the one that couldn't be had.
    let neither = "fedcba9876543210fedcba9876543210fedcba98".to_owned();
    let unjudged = apart(&asker, &main, &own, &[nowhere, neither])
        .err()
        .unwrap_or_default();
    assert!(
        unjudged.contains("2 riders") && unjudged.contains("couldn't be fetched"),
        "two riders no checkout could have weren't said to be two: {unjudged:?}"
    );
    // A rider's file is read as it lies in the state folder, and its
    // head goes to git as a word: one that is no commit's name could
    // be read there as a flag, so it is never given. Forty bytes
    // that open with a dash aren't one, nor are 39 that are all hex.
    let (dashed, short_by_one) = (format!("-{}", "a".repeat(39)), "a".repeat(39));
    for strange in ["--upload-pack=false", &dashed, &short_by_one] {
        let unjudged = apart(&asker, &main, &own, &[strange.to_owned()])
            .err()
            .unwrap_or_default();
        assert!(
            unjudged.contains("is no commit's name") && unjudged.contains(strange),
            "a rider whose head is no commit's name was asked of git: {unjudged:?}"
        );
    }
    for folder in [remote, asker] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The train drops a rider's file it can't read, and one being
// written reads so for a moment: a rider nothing here would judge,
// though it may ride. So a run with such a file among its riders is
// one every change boards.
#[test]
fn a_run_with_a_rider_that_cant_be_read_takes_no_change_beside_it() {
    let root = root("beside-unread-rider");
    fs::create_dir_all(folder(&root)).unwrap();
    aboard(&root, "aaa");
    right_of_way::run_begins(&root, 100, &root.join("gate.log"));
    let half = folder(&root).join("riders/bbb.json");
    fs::write(&half, "{\"head\": \"bb").unwrap();
    assert_eq!(
        runs_beside(&root, 160),
        None,
        "a change merged beside a run with a rider aboard that couldn't be read"
    );
    fs::remove_file(&half).unwrap();
    assert_eq!(
        runs_beside(&root, 160),
        Some(vec!["aaa".to_owned()]),
        "a run whose riders can all be read wasn't one a change merges beside"
    );
    fs::remove_dir_all(&root).unwrap();
}

// A change merges beside a run only where the train says one may: by
// a mark of its own, written as its clear run begins and naming that
// run, with riders aboard. A train from a build before any such mark
// was kept writes none and keeps its run marked through its landing,
// and `ready` is main's build the minute a change to it merges while
// the train rides on as the build it began as: read by the absence
// of a landing's mark, that train's landing was a clear run, and a
// head apart merged between its merges, which it reverts. So a run
// with no mark is one every change boards, as is one whose mark names
// another run, left by a train that was killed, or can't be read.
// Under the right of way the train was given after a miss every
// change boards, as that is held because a move did cost a run. And
// the landing takes the mark away before it looks at main, which
// needs no room on a full disk, and ends the run.
#[test]
fn a_change_merges_beside_a_run_the_train_says_one_may_and_no_other() {
    let root = root("beside-runs");
    fs::create_dir_all(folder(&root)).unwrap();
    let log = root.join("gate.log");
    right_of_way::run_begins(&root, 100, &log);
    assert_eq!(
        runs_beside(&root, 160),
        None,
        "a change merged beside a run with no rider aboard"
    );
    right_of_way::run_ends(&root);
    aboard(&root, "aaa");
    assert_eq!(
        runs_beside(&root, 160),
        None,
        "a change merged beside a train that marked no run"
    );
    right_of_way::run_begins(&root, 100, &log);
    assert_eq!(
        runs_beside(&root, 160),
        Some(vec!["aaa".to_owned()]),
        "a clear run with a rider aboard wasn't one a change merges beside"
    );
    let mark = folder(&root).join("beside");
    let _ = fs::remove_file(&mark);
    assert_eq!(
        runs_beside(&root, 160),
        None,
        "a change merged beside the run of a train that never said one may"
    );
    for (names, why) in [
        ("90\n", "names another run"),
        ("\n", "names no run"),
        ("the run\n", "can't be read as a run"),
    ] {
        fs::write(&mark, names).unwrap();
        assert_eq!(
            runs_beside(&root, 160),
            None,
            "a change merged beside a run whose mark {why}"
        );
    }
    right_of_way::run_ends(&root);
    assert!(!mark.exists(), "the end of a run left its mark behind");
    assert!(
        closes(&root).is_ok() && !mark.exists(),
        "a run with no mark wasn't closed as it stood, or was left an empty one"
    );
    fs::create_dir(&mark).unwrap();
    right_of_way::run_begins(&root, 200, &log);
    assert_eq!(
        runs_beside(&root, 260),
        None,
        "a change merged beside a run whose mark couldn't be written"
    );
    fs::remove_dir(&mark).unwrap();
    right_of_way::run_begins(&root, 200, &log);
    assert_eq!(
        runs_beside(&root, 260),
        Some(vec!["aaa".to_owned()]),
        "a run begun after another's mark wasn't one a change merges beside"
    );
    assert_eq!(
        landing(&root, |_| (
            runs_beside(&root, 260),
            right_of_way::runs(&root, 260)
        )),
        Ok((None, Some(200))),
        "a change merged beside a train that lands, or its run didn't stand as it landed"
    );
    assert_eq!(
        right_of_way::runs(&root, 260),
        None,
        "a landing didn't end its run"
    );
    right_of_way::run_begins(&root, 300, &log);
    assert_eq!(
        runs_beside(&root, 360),
        Some(vec!["aaa".to_owned()]),
        "a landing kept the run after it closed to a change beside it"
    );
    right_of_way::give(&root, 360);
    assert_eq!(
        runs_beside(&root, 400),
        None,
        "a change merged beside a train holding the right of way"
    );
    fs::remove_dir_all(&root).unwrap();
}

// A mark that can't be taken away, as in a folder that takes no
// change, is emptied, and so names no run: the landing closes its run
// by either, and neither needs room on a full disk.
#[test]
fn a_mark_that_cant_be_taken_away_is_emptied_and_names_no_run() {
    use std::os::unix::fs::PermissionsExt;
    let root = root("beside-unremoved");
    let train = folder(&root);
    fs::create_dir_all(&train).unwrap();
    aboard(&root, "aaa");
    right_of_way::run_begins(&root, 100, &root.join("gate.log"));
    assert!(
        runs_beside(&root, 160).is_some(),
        "a clear run with a rider aboard wasn't one a change merges beside"
    );
    fs::set_permissions(&train, fs::Permissions::from_mode(0o555)).unwrap();
    let closed = closes(&root);
    fs::set_permissions(&train, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        closed.is_ok() && runs_beside(&root, 160).is_none(),
        "a mark that couldn't be taken away still said a change may merge beside: {closed:?}"
    );
    // Taken away after all, as by a user no folder's mode binds, it
    // showed nothing of the emptying.
    let left = fs::read_to_string(train.join("beside")).map_err(|why| why.kind());
    assert_eq!(
        left,
        Ok(String::new()),
        "the mark wasn't emptied where it stood: its folder's mode didn't keep it"
    );
    fs::remove_dir_all(&root).unwrap();
}

// A mark that can be neither taken away nor emptied still names its
// run, so `ready` goes on telling a change apart to merge: a disk
// gone read-only after an error, or a full one that writes nothing in
// place. The landing went ahead with a line in the train's own log,
// and a change merged between its merges had every one reverted. It
// lands nothing now, and says why. A mark no reader can read, as a
// folder in its place, or one that names no run, keeps no landing.
#[test]
fn a_run_that_cant_be_closed_to_a_change_beside_it_isnt_landed() {
    use std::os::unix::fs::PermissionsExt;
    let root = root("beside-unclosed");
    let (train, log) = (folder(&root), root.join("gate.log"));
    fs::create_dir_all(&train).unwrap();
    aboard(&root, "aaa");
    right_of_way::run_begins(&root, 100, &log);
    let mark = train.join("beside");
    let modes = |of_mark, of_train| {
        fs::set_permissions(&mark, fs::Permissions::from_mode(of_mark)).unwrap();
        fs::set_permissions(&train, fs::Permissions::from_mode(of_train)).unwrap();
    };
    modes(0o444, 0o555);
    let mut looked = false;
    let landed = landing(&root, |_| looked = true);
    modes(0o644, 0o755);
    assert!(
        runs_beside(&root, 160).is_some(),
        "the run didn't stay open: its folder's mode didn't keep the mark, so the case \
         showed nothing"
    );
    assert!(
        matches!(&landed, Err(why) if why.contains("landed nothing")) && !looked,
        "a train whose run stayed open to a change beside it looked at main to land, or \
         didn't say why it landed nothing: {landed:?}"
    );
    right_of_way::run_ends(&root);
    fs::create_dir(&mark).unwrap();
    right_of_way::run_begins(&root, 200, &log);
    assert_eq!(
        landing(&root, |_| true),
        Ok(true),
        "a mark that no reader can read kept the train from landing"
    );
    fs::remove_dir(&mark).unwrap();
    right_of_way::run_begins(&root, 300, &log);
    fs::write(&mark, "the run\n").unwrap();
    modes(0o444, 0o555);
    let landed = landing(&root, |_| true);
    modes(0o644, 0o755);
    assert_eq!(
        landed,
        Ok(true),
        "a mark that names no run, left as it stood, kept the train from landing"
    );
    fs::remove_dir_all(&root).unwrap();
}

// The mark is read before a change is judged, and the judging
// fetches each rider the asker's checkout lacks and reads them all:
// seconds, with riders aboard, in which the gate may pass and the
// landing begin, or a rider nothing here judged may board. The head
// was told to merge beside a run that was landing by then, and landed
// between the train's merges. The mark is read again once the
// judging is done, and a run that isn't as it was is boarded.
#[test]
fn a_run_that_closes_or_takes_a_rider_while_a_change_is_judged_isnt_merged_beside() {
    let (remote, main) = repository("beside-judged-remote");
    let asker = root("beside-judged-asker");
    let (from, to) = (remote.display().to_string(), asker.display().to_string());
    git_in(&remote, &["clone", "--quiet", &from, &to]).unwrap();
    let lacked = ["one.txt", "two.txt", "three.txt", "four.txt"]
        .map(|file| commit(&remote, &main, &[(file, "a rider's\n")], &[]));
    let own = commit(&asker, &main, &[("own.txt", "its own\n")], &[]);
    let root = root("beside-judged-state");
    let (train, log) = (folder(&root), root.join("gate.log"));
    fs::create_dir_all(&train).unwrap();
    // What the remote does as it is fetched from, which is while the
    // change is judged: `during`, then what it would have done.
    let fetched = |during: &str| {
        let serves = format!("{during}; git upload-pack");
        git_in(&asker, &["config", "remote.origin.uploadpack", &serves]).unwrap();
    };
    let decided = |now: u64| {
        let mut told = Vec::new();
        let boards = || Some("it boards".to_owned());
        let said = decided(
            &root,
            now,
            (&asker, &main),
            &own,
            &mut |line| told.push(line),
            boards,
        );
        (said, told.join("\n"))
    };
    let boarded = |(said, told): &(Option<String>, String)| {
        said.as_deref() == Some("it boards")
            && told.contains("while it was judged")
            && !told.contains("merges beside")
    };
    aboard(&root, &lacked[0]);
    right_of_way::run_begins(&root, 100, &log);
    fetched(&format!("rm '{}'", train.join("beside").display()));
    let closed = decided(160);
    assert!(
        boarded(&closed),
        "a change judged apart merged beside a run that closed while it was judged, or \
         wasn't told so: {closed:?}"
    );
    right_of_way::run_begins(&root, 200, &log);
    aboard(&root, &lacked[1]);
    aboard(&root, &lacked[2]);
    let (held, rides) = (
        root.join("held.json"),
        train.join("riders").join(format!("{}.json", lacked[2])),
    );
    fs::rename(&rides, &held).unwrap();
    fetched(&format!("mv '{}' '{}'", held.display(), rides.display()));
    let joined = decided(260);
    assert!(
        boarded(&joined),
        "a change judged apart merged beside a run that took aboard a rider nothing \
         judged, or wasn't told so: {joined:?}"
    );
    aboard(&root, &lacked[3]);
    fetched("true");
    let (said, told) = decided(260);
    assert!(
        said.is_none() && told.contains("merges beside") && told.contains("4 riders"),
        "a change judged apart beside a run that stood as it was didn't merge beside it: \
         {said:?}, {told:?}"
    );
    for folder in [remote, asker, root] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// What `ready` does with a change that would merge alone: beside a
// clear run it is judged, and apart it merges, told why, with the
// train asked nothing; not apart it is told what it shares and does
// as it did before; beside no run nothing is judged or said.
#[test]
fn a_change_apart_from_the_riders_merges_and_any_other_does_as_before() {
    let (repo, main) = repository("beside-decided");
    let rider = commit(&repo, &main, &[("rider.txt", "the rider's\n")], &[]);
    let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
    let same = commit(&repo, &main, &[("rider.txt", "another's\n")], &[]);
    let root = root("beside-decided-state");
    fs::create_dir_all(folder(&root)).unwrap();
    aboard(&root, &rider);
    let decided_as = |now: u64, head: &str, held: Option<&str>| {
        let mut told = Vec::new();
        let boards = || held.map(str::to_owned);
        let said = decided(
            &root,
            now,
            (&repo, &main),
            head,
            &mut |line| told.push(line),
            boards,
        );
        (said, told.join("\n"))
    };
    let decided = |now: u64, head: &str| decided_as(now, head, Some("it boards"));
    assert_eq!(
        decided(160, &own),
        (Some("it boards".to_owned()), String::new()),
        "a change beside no run was judged, or told something"
    );
    right_of_way::run_begins(&root, 100, &root.join("gate.log"));
    let (said, told) = decided(160, &own);
    assert!(
        said.is_none()
            && told.contains(short(&own))
            && told.contains("merges beside")
            && told.contains("1 rider"),
        "a change apart from the one rider didn't merge beside its run, or wasn't told \
         so: {said:?}, {told:?}"
    );
    let (said, told) = decided(160, &same);
    assert!(
        said.as_deref() == Some("it boards")
            && told.contains("rider.txt")
            && !told.contains("merges beside"),
        "a change sharing a file with a rider merged beside its run, or wasn't told what \
         it shares: {said:?}, {told:?}"
    );
    // A change the train doesn't hold after all merges alone, and is
    // told nothing of a run it never waited on.
    assert_eq!(
        decided_as(160, &same, None),
        (None, String::new()),
        "a change that merges alone was told of the run it doesn't merge beside"
    );
    // Each change told to merge beside a run is kept, with when: a
    // main that moved under a run is then somebody's to trace.
    let kept = fs::read_to_string(folder(&root).join("beside-log")).unwrap_or_default();
    assert_eq!(
        kept,
        format!("160 {own} merges beside a run of 1\n"),
        "what merged beside the run wasn't kept, once and with when"
    );
    for folder in [repo, root.clone()] {
        fs::remove_dir_all(folder).unwrap();
    }
}

/// `head` merged onto `onto` in `repo` as GitHub merges a pull
/// request, by a commit of its own, which it gives.
fn merged(repo: &Path, onto: &str, head: &str) -> String {
    git_in(repo, &["checkout", "--quiet", "--detach", onto]).unwrap();
    git_in(
        repo,
        &["merge", "--quiet", "--no-ff", "-m", "a merge", head],
    )
    .unwrap();
    git_in(repo, &["rev-parse", "HEAD"]).unwrap()
}

/// A landing of two riders on `main` with another change merged
/// between the train's own merges: the commit the train tested, its
/// two merges, and GitHub's merge of the other change.
struct Around {
    main: String,
    riders: [String; 2],
    tested: String,
    made: [String; 2],
    between: String,
}

impl Around {
    /// The riders `one` and `two` landed on `main` in `repo`, with
    /// `other` merged between the train's merges of them.
    fn of(repo: &Path, main: &str, [one, two]: [&str; 2], other: &str) -> Self {
        let first = merged(repo, main, one);
        let between = merged(repo, &first, other);
        Self {
            main: main.to_owned(),
            riders: [one.to_owned(), two.to_owned()],
            tested: merged(repo, &first, two),
            made: [first, merged(repo, &between, two)],
            between,
        }
    }

    /// What `moved_apart` makes of it in `repo`.
    fn judged(&self, repo: &Path) -> Result<String, String> {
        let made = self.made.each_ref().map(String::as_str);
        let riders = self.riders.each_ref().map(String::as_str);
        moved_apart(repo, (&self.main, &self.tested), &made, &riders)
    }
}

/// Take away what `repo` holds of `file` at `commit`, so git can name
/// it there and can't read it, as a checkout short of an object does.
fn unreadable(repo: &Path, commit: &str, file: &str) {
    let held = git_in(repo, &["rev-parse", &format!("{commit}:{file}")]).unwrap();
    let (folder, name) = held.split_at(2);
    fs::remove_file(repo.join(".git/objects").join(folder).join(name)).unwrap();
}

// What moves main between the train's merges reaches it as GitHub's
// merge of a pull request, whose files all came through its second
// parent: it is read against its first, so the whole change is
// judged, and the train's log names that merge and no other commit.
// And each rider is judged, the first as the last: every case shared
// with the last alone, and a judge of that one passed them all.
#[test]
fn a_change_merged_between_the_trains_merges_is_judged_whole_against_each_rider() {
    let (repo, main) = repository("beside-around");
    let one = commit(
        &repo,
        &main,
        &[("one.txt", "one, read beside shared\n")],
        &[],
    );
    let two = commit(&repo, &main, &[("two.txt", "two\n")], &[]);
    let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
    let apart = Around::of(&repo, &main, [&one, &two], &own);
    assert_eq!(
        apart.judged(&repo),
        Ok(format!(
            "{} moved main between the train's own merges and shares nothing with any rider",
            short(&apart.between)
        )),
        "a merge apart from both riders wasn't judged so, or wasn't named alone"
    );
    let takes = commit(&repo, &main, &[("own.txt", "its own\n")], &["shared"]);
    let shares = Around::of(&repo, &main, [&one, &two], &takes).judged(&repo);
    let told = format!("shares one.txt with the rider {}", short(&one));
    assert!(
        matches!(&shares, Err(why) if why.contains(&told)),
        "a merge taking away a path the first rider names was judged apart, or the file \
         and rider weren't named: {shares:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// The judge reads the crates at each side and the words of a file
// that may name a path the other took away. Read for `ready`, what
// git couldn't say was taken as nothing shared, at the cost of a run
// the landing would make again. Here the judge is the landing's last
// word, and a main no run saw stood on a read that failed: so what
// can't be read isn't apart, be it a file's words, the manifest of
// a crate the change between added or one a rider added. A file a
// change took away is no failed read: it holds nothing there, and
// names nothing.
#[test]
fn a_change_between_the_trains_merges_that_cant_be_read_isnt_apart() {
    let (repo, base) = repository("beside-around-unread");
    let main = commit(&repo, &base, &[("spare.txt", "spare\n")], &[]);
    let one = commit(&repo, &main, &[("one.txt", "one\n")], &[]);
    let two = commit(&repo, &main, &[("two.txt", "two\n")], &["shared"]);
    let manifest = "[package]\nname = \"theirs\"\n";
    let words = "words of its own\n";
    let other = commit(
        &repo,
        &main,
        &[("theirs/Cargo.toml", manifest), ("theirs/notes.txt", words)],
        &[],
    );
    let sheds = commit(&repo, &main, &[("kept.txt", "kept\n")], &["spare.txt"]);
    let shed = Around::of(&repo, &main, [&one, &two], &sheds).judged(&repo);
    assert!(
        shed.is_ok(),
        "a merge that took a file of its own away, beside a rider that took one away \
         too, wasn't judged apart: {shed:?}"
    );
    // A file's words are read only beside a rider that took a path
    // away, so the manifests are each read beside riders that took
    // none: their words aren't asked for, and only the crates' read
    // can say they went unread.
    let plain = commit(&repo, &main, &[("plain.txt", "plain\n")], &[]);
    let ours = "[package]\nname = \"ours\"\n";
    let crated = commit(&repo, &main, &[("ours/Cargo.toml", ours)], &[]);
    for (second, at, file, held, what) in [
        (&two, &other, "theirs/notes.txt", words, "words of its own"),
        (
            &plain,
            &other,
            "theirs/Cargo.toml",
            manifest,
            "its manifest",
        ),
        (
            &crated,
            &crated,
            "ours/Cargo.toml",
            ours,
            "a rider's manifest",
        ),
    ] {
        let around = Around::of(&repo, &main, [&one, second], &other);
        let whole = around.judged(&repo);
        assert!(
            whole.is_ok(),
            "a merge apart from both riders wasn't judged so: {whole:?}"
        );
        unreadable(&repo, at, file);
        let unread = around.judged(&repo);
        assert!(
            unread.is_err(),
            "a merge was judged apart with {what} unread: {unread:?}"
        );
        // Written again as it was, the file is the same object.
        fs::write(repo.join(".git/held"), held).unwrap();
        git_in(&repo, &["hash-object", "-w", ".git/held"]).unwrap();
    }
    fs::remove_dir_all(&repo).unwrap();
}
