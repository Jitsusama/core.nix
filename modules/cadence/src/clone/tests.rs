//! The clone is made inside the folder that stands, holds nothing git
//! would obey once kept, and no folder but a clone's own is ever swept.

use std::os::unix::fs::symlink;
use std::path::PathBuf;

use super::*;
use crate::axes::landings::mirror::tests::git;

mod planted;

/// A repository in `root` with one commit on main, giving its place, its
/// address and that commit.
fn origin(root: &Path) -> (PathBuf, String, String) {
    let dir = root.join("origin");
    fs::create_dir(&dir).expect("the origin's folder");
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "first"]);
    let tip = git(&dir, &["rev-parse", "HEAD"]);
    let url = format!("file://{}", dir.display());
    (dir, url, tip)
}

/// Which file or folder stands at `at`, a link counted as itself.
fn inode(at: &Path) -> u64 {
    fs::symlink_metadata(at).expect("it stands").ino()
}

/// Whether anything stands at `at`, a link that leads nowhere too.
fn there(at: &Path) -> bool {
    fs::symlink_metadata(at).is_ok()
}

/// What main names in the clone at `dir`.
fn main_in(dir: &Path) -> String {
    git(dir, &["rev-parse", "refs/heads/main"])
}

/// A clone of `url` made at `name` in `root`.
fn clone_in(root: &Path, name: &str, url: &str) -> PathBuf {
    let dir = root.join(name);
    kept(&dir, url).expect("a clone made");
    dir
}

/// What the file at `at` says, where it can be read.
fn says(at: &Path) -> Option<String> {
    fs::read_to_string(at).ok()
}

/// A folder outside any clone holding a file `theirs`, whose text is
/// `text`, as something of Joel's a link in a clone may lead to.
fn outside(root: &Path, name: &str, text: &str) -> PathBuf {
    let dir = root.join(name);
    fs::create_dir(&dir).expect("a folder outside the clone");
    fs::write(dir.join("theirs"), text).expect("a file outside the clone");
    dir
}

// A fence that names the clone's place read-only makes it an empty folder
// before any clone is: the clone goes into the folder as it stands.
// Renamed over, the fence's hold would come off it for every session
// running, with no word said; made beside it, the making is outside the
// hold.
#[test]
fn a_clone_is_made_inside_the_folder_that_stands_where_it_goes() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, tip) = &origin(root.path());
    let empty = &root.path().join("empty.git");
    fs::create_dir(empty).expect("an empty folder");
    let stood = inode(empty);
    // A file where a making beside the folder would go: one made there
    // would fail over it, or take it.
    let beside = empty.with_extension("making");
    fs::write(&beside, "his").expect("a file beside the folder");
    kept(empty, url).expect("a clone made in an empty folder, of nothing beside it");
    assert_eq!(main_in(empty), *tip, "the clone made reads another main");
    assert_eq!(
        inode(empty),
        stood,
        "the clone was put in place of the folder that stood"
    );
    assert!(
        !there(&empty.join(MAKING)) && fs::read_to_string(&beside).is_ok_and(|his| his == "his"),
        "the folder the clone was made in was left in it, or it was made beside it"
    );
    let left: Vec<_> = ["hooks", "info", "description"]
        .into_iter()
        .filter(|name| there(&empty.join(name)))
        .collect();
    assert!(
        left.is_empty(),
        "what git makes and no clone needs was moved in: {left:?}"
    );
    assert_eq!(
        fs::read_to_string(empty.join("config")).ok(),
        Some(settings(url)),
        "the clone's config is git's, not cadence's own"
    );
    // One killed while it was made, or while its parts moved in, holds
    // some of a clone and no `HEAD`: made again inside it, over that.
    let part = &root.path().join("part.git");
    fs::create_dir_all(part.join("objects").join("left")).expect("a part of a clone");
    fs::create_dir_all(part.join(MAKING).join("objects")).expect("a clone half made");
    fs::write(part.join("config"), "left").expect("a part of a clone");
    let stood = inode(part);
    kept(part, url).expect("a clone left part made is made whole");
    assert_eq!(
        (main_in(part), inode(part)),
        (tip.clone(), stood),
        "a clone left part made wasn't made whole, or another was put in its place"
    );
    assert!(
        !there(&part.join("objects").join("left")) && !there(&part.join(MAKING)),
        "what a clone left part made held was kept in the one made"
    );
    // A clone that fails leaves the folder standing, holding nothing
    // that reads as a clone, for the next start to make one in.
    let failed = &root.path().join("failed.git");
    let nowhere = format!("file://{}", root.path().join("nowhere").display());
    assert!(
        kept(failed, &nowhere).is_err(),
        "a clone of nothing was taken as made"
    );
    assert!(
        failed.is_dir() && !stands(failed) && !there(&failed.join(MAKING)),
        "a clone that failed took its folder away, or left what it had made"
    );
    let stood = inode(failed);
    kept(failed, url).expect("a clone made where one failed");
    assert_eq!(
        (main_in(failed), inode(failed)),
        (tip.clone(), stood),
        "the folder a clone failed in wasn't cloned into as it stood"
    );
}

// Git obeys what it finds in a repository's folder, so whatever a
// session's command left there before a fence held it would run as Joel
// at the next fetch. None of it is run here: each is only laid and looked
// for.
#[test]
fn what_git_would_obey_is_swept_from_a_clone_that_stands() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (theirs, url, tip) = &origin(root.path());
    let dir = &root.path().join("core.git");
    kept(dir, url).expect("a clone made");
    let other = outside(root.path(), "other", "theirs");
    let objects = inode(&dir.join("objects"));
    let lay = |name: &str, text: &str| {
        let at = dir.join(name);
        fs::create_dir_all(at.parent().expect("it lies in the clone")).expect("its folder");
        fs::write(at, text).expect("it is laid in the clone");
    };
    let elsewhere = theirs.join(".git").to_string_lossy().into_owned();
    // Another repository named as this one's own, twice over; programs
    // to run; another store to read; and what no clone needs.
    lay("commondir", &elsewhere);
    lay(".git", &format!("gitdir: {elsewhere}"));
    lay("hooks/reference-transaction", "#!/bin/sh\n");
    lay("objects/info/alternates", &elsewhere);
    lay("objects/info/http-alternates", "/elsewhere");
    lay("info/attributes", "* filter=theirs");
    lay("description", "left");
    lay("FETCH_HEAD", "left");
    lay("making/HEAD", "left");
    lay(
        "config",
        "[core]\n\tfsmonitor = /theirs\n\thooksPath = /theirs\n",
    );
    // Links git would follow out of the clone, to a folder and to a file.
    symlink(&other, dir.join("objects").join("linked")).expect("a link in its objects");
    symlink(
        other.join("theirs"),
        dir.join("refs").join("heads").join("linked"),
    )
    .expect("a link among its refs");
    symlink(&other, dir.join("worktrees")).expect("a link beside its parts");
    kept(dir, url).expect("a clone that stands is kept");
    let left: Vec<_> = [
        "commondir",
        ".git",
        "hooks",
        "objects/info/alternates",
        "objects/info/http-alternates",
        "info",
        "description",
        "FETCH_HEAD",
        "making",
        "objects/linked",
        "refs/heads/linked",
        "worktrees",
    ]
    .into_iter()
    .filter(|name| there(&dir.join(name)))
    .collect();
    assert!(
        left.is_empty(),
        "git would still obey or follow what was left in the clone: {left:?}"
    );
    assert_eq!(
        fs::read_to_string(dir.join("config")).ok(),
        Some(settings(url)),
        "a config naming programs to run was left as the clone's"
    );
    assert_eq!(
        fs::read_to_string(other.join("theirs")).ok().as_deref(),
        Some("theirs"),
        "what a link in the clone led to was removed or written with it"
    );
    assert_eq!(
        (main_in(dir), inode(&dir.join("objects"))),
        (tip.clone(), objects),
        "a clone that stood was made again to sweep it, or no longer reads"
    );
}

// A part that is a link reads through to wherever it leads, and a config
// that is another file's second name would be written through to it.
#[test]
fn a_part_that_is_a_link_is_no_part_of_a_clone_and_nothing_is_written_through_one() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, tip) = &origin(root.path());
    let other = outside(root.path(), "other", "ref: refs/heads/main\n");
    for (part, folder) in KEPT {
        if part == "packed-refs" {
            continue;
        }
        let dir = &root.path().join(format!("{part}.git"));
        kept(dir, url).expect("a clone made");
        removed(&dir.join(part)).expect("its part taken out");
        let to = if folder {
            other.clone()
        } else {
            other.join("theirs")
        };
        symlink(&to, dir.join(part)).expect("a link laid as its part");
        kept(dir, url).expect("a clone whose part is a link is made again");
        assert!(
            is(&dir.join(part), folder) && main_in(dir) == *tip,
            "{part} that is a link was kept as the clone's own, or the clone no longer reads"
        );
        assert_eq!(
            fs::read_to_string(other.join("theirs")).ok().as_deref(),
            Some("ref: refs/heads/main\n"),
            "what a link laid as {part} led to was removed or written with it"
        );
    }
    // A config that is a link, and one that is a second name of a file
    // of Joel's: each is replaced, and his file is as it was.
    let dir = &root.path().join("config.git");
    kept(dir, url).expect("a clone made");
    for linked in [true, false] {
        fs::remove_file(dir.join("config")).expect("its config taken out");
        if linked {
            symlink(other.join("theirs"), dir.join("config")).expect("a link laid as its config");
        } else {
            fs::hard_link(other.join("theirs"), dir.join("config")).expect("a second name laid");
        }
        kept(dir, url).expect("a clone whose config is another's file is kept");
        assert_eq!(
            (
                fs::read_to_string(dir.join("config")).ok(),
                fs::read_to_string(other.join("theirs")).ok().as_deref(),
            ),
            (Some(settings(url)), Some("ref: refs/heads/main\n")),
            "a config that was another's file (a link: {linked}) was kept, or written through"
        );
    }
}

// A sweep removes all but a clone's parts, so one of a folder that isn't
// cadence's clone would take what is Joel's.
#[test]
fn a_folder_that_is_no_clone_s_own_is_never_swept() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (theirs, url, _) = &origin(root.path());
    fs::write(theirs.join("his"), "his").expect("a file of his");
    let linked = root.path().join("linked.git");
    symlink(theirs, &linked).expect("a link named as a clone");
    for (case, dir) in [
        ("a checkout", theirs.clone()),
        ("a checkout's own repository", theirs.join(".git")),
        ("a link named as a clone", linked),
    ] {
        assert!(
            kept(&dir, url).is_err(),
            "{case} was taken as cadence's clone"
        );
        assert!(
            theirs.join("his").exists() && theirs.join(".git").join("logs").exists(),
            "{case} was swept"
        );
    }
}

// A fence holds no folder a link leads to: with a link standing where
// cadence's state goes, a fenced command takes the link away and lays a
// folder and a clone of its own. A clone in such a folder is refused
// before anything is made or swept through the link.
#[test]
fn a_clone_whose_folder_lies_in_a_link_is_neither_made_nor_swept() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, tip) = &origin(root.path());
    let state = root.path().join("state");
    let dir = clone_in(&state, "core.git", url);
    fs::write(dir.join("left"), "").expect("a stray file");
    let empty = root.path().join("empty");
    fs::create_dir(&empty).expect("a folder with no clone");
    for (case, aim) in [("a clone that stands", &state), ("no clone", &empty)] {
        let linked = root.path().join("linked");
        symlink(aim, &linked).expect("a link where the state goes");
        let refused = kept(&linked.join("core.git"), url)
            .expect_err("a clone reached through a link was kept");
        assert!(
            refused
                .to_string()
                .contains("lies in a folder that is a link"),
            "{case}: the refusal names no link: {refused}"
        );
        fs::remove_file(&linked).expect("the link taken away");
    }
    assert!(
        there(&dir.join("left")) && !there(&empty.join("core.git")),
        "a clone was swept through a link, or a folder made through one"
    );
    // A state folder not there yet is made with the clone's own.
    let fresh = root.path().join("fresh").join("core.git");
    kept(&fresh, url).expect("a clone made in a folder not there yet");
    assert_eq!(main_in(&fresh), *tip, "a clone made so doesn't read");
}

// The tick and the hour each sweep and make, and a session may hold the
// folder's lock as well as they: one start waits for another, and where
// the wait runs out it sweeps a clone that stands all the same rather
// than failing or reading what the holder left there, and makes none.
#[test]
fn a_start_waits_for_another_s_and_sweeps_a_clone_held_past_the_wait_all_the_same() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, tip) = &origin(root.path());
    let short = Duration::from_millis(100);
    let out = &AtomicBool::new(false);
    let dir = &root.path().join("core.git");
    kept(dir, url).expect("a clone made");
    let none = &root.path().join("none.git");
    fs::create_dir(none).expect("an empty folder");
    fs::write(dir.join("left"), "").expect("a stray file");
    let holders = [dir, none].map(|at| {
        let holder = File::open(at).expect("the folder opens");
        holder.lock().expect("another holds the folder");
        holder
    });
    within(dir, url, short, out).expect("a clone that stands is read while another holds it");
    assert!(
        !there(&dir.join("left")) && main_in(dir) == *tip,
        "a clone another held past the wait was read unswept, or no longer reads"
    );
    // The hour asks once for each change it weighs: a wait that ran out
    // is waited once a run, and each ask after it tries the lock once.
    assert_eq!(
        (
            out.load(Ordering::Relaxed),
            wait(out),
            wait(&AtomicBool::new(false))
        ),
        (true, Duration::ZERO, WAIT),
        "a wait that ran out is waited whole again at the run's next ask"
    );
    let refused =
        within(none, url, short, out).expect_err("no clone is made in a folder another holds");
    assert!(
        refused.to_string().contains("is held by another") && !there(&none.join(MAKING)),
        "a clone was begun in a folder another held, or the refusal names no holder: {refused}"
    );
    drop(holders);
    fs::write(dir.join("left"), "").expect("a stray file");
    within(dir, url, short, out).expect("a clone is kept once the other lets go");
    within(none, url, short, out).expect("a clone is made once the other lets go");
    assert!(
        !there(&dir.join("left")) && main_in(none) == *tip,
        "once the other let go the clone was left unswept, or none was made"
    );
    // One that lets go inside the wait is waited for, and the clone swept.
    fs::write(dir.join("left"), "").expect("a stray file");
    let holder = File::open(dir).expect("the folder opens");
    holder.lock().expect("another holds the folder");
    let waited = &AtomicBool::new(false);
    thread::scope(|scope| {
        scope.spawn(move || {
            thread::sleep(Duration::from_millis(150));
            drop(holder);
        });
        within(dir, url, Duration::from_secs(30), waited).expect("a clone is kept after a wait");
    });
    assert!(
        !there(&dir.join("left")) && !waited.load(Ordering::Relaxed),
        "a start gave up on a holder that let go inside its wait, and read the clone unswept"
    );
}

// The lock is on the folder that was opened and the sweep goes by its
// name: a holder that moves the folder aside while it is waited for, and
// lays a link under its name, would have the sweep run through the link.
#[test]
fn a_folder_replaced_while_its_lock_was_waited_for_is_never_swept() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, _) = &origin(root.path());
    let dir = &root.path().join("core.git");
    kept(dir, url).expect("a clone made");
    let other = &outside(root.path(), "other", "theirs");
    let aside = &root.path().join("aside");
    let holder = File::open(dir).expect("the folder opens");
    holder.lock().expect("another holds the folder");
    let refused = thread::scope(|scope| {
        scope.spawn(move || {
            thread::sleep(Duration::from_millis(300));
            fs::rename(dir, aside).expect("the clone moved aside");
            symlink(other, dir).expect("a link laid under its name");
            drop(holder);
        });
        within(dir, url, Duration::from_secs(30), &AtomicBool::new(false))
    })
    .expect_err("a folder replaced by a link was taken as the clone");
    assert!(
        refused.to_string().contains("moved or replaced"),
        "the refusal doesn't say the folder was replaced: {refused}"
    );
    assert_eq!(
        fs::read_to_string(other.join("theirs")).ok().as_deref(),
        Some("theirs"),
        "the folder a link led to was swept as the clone"
    );
    assert!(
        !there(&other.join("config")) && aside.join(HEAD).exists(),
        "a config was written through the link, or the clone moved aside was swept"
    );
}

// A sweep without the lock goes by the folder's name as one with it
// does: a holder that never lets go, moves the clone aside and lays a
// link under its name would have the sweep run through the link.
#[test]
fn a_folder_replaced_by_one_holding_its_lock_past_the_wait_is_never_swept() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, _) = &origin(root.path());
    let dir = &root.path().join("core.git");
    kept(dir, url).expect("a clone made");
    let aside = &root.path().join("aside.git");
    let holder = File::open(dir).expect("the folder opens");
    holder.lock().expect("another holds the folder");
    let refused = thread::scope(|scope| {
        scope.spawn(move || {
            thread::sleep(Duration::from_millis(100));
            fs::rename(dir, aside).expect("the clone moved aside");
            fs::write(aside.join("left"), "").expect("a stray file");
            symlink(aside, dir).expect("a link laid under its name");
        });
        within(dir, url, Duration::from_secs(1), &AtomicBool::new(false))
    })
    .expect_err("a link to a clone that stands was taken as the clone");
    drop(holder);
    assert!(
        refused.to_string().contains("moved or replaced") && there(&aside.join("left")),
        "the clone moved aside was swept through the link, or the refusal says no move: {refused}"
    );
}

// A barred folder is given its owner's bits by its path, which follows a
// link: one exchanged for a link since it was listed once gave a folder
// of Joel's, and each folder in it, the owner's bits alone.
#[test]
fn a_link_laid_where_a_barred_folder_was_listed_gets_no_bits_and_is_listed_through_by_none() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let other = outside(root.path(), "other", "theirs");
    let inner = other.join("in");
    fs::create_dir(&inner).expect("a folder inside it");
    let bits = |at: &Path| fs::metadata(at).expect("it stands").mode() & 0o777;
    for at in [&inner, &other] {
        fs::set_permissions(at, fs::Permissions::from_mode(0o750)).expect("its bits set");
    }
    let linked = root.path().join("linked");
    symlink(&other, &linked).expect("a link to the folder");
    unbarred(&linked);
    assert_eq!(
        (bits(&other), bits(&inner)),
        (0o750, 0o750),
        "a folder a link led to, or one inside it, was given the owner's bits alone"
    );
    let barred = root.path().join("barred");
    fs::create_dir_all(barred.join("in")).expect("a folder to bar");
    fs::set_permissions(&barred, fs::Permissions::from_mode(0o000)).expect("a folder barred");
    unbarred(&barred);
    assert_eq!(
        (bits(&barred), bits(&barred.join("in"))),
        (0o700, 0o700),
        "a folder of its own barred, or one inside it, kept its bits"
    );
}

// Below a clone's own names the sweep's walk reaches what git would
// follow or stall on: links where packs and the hour's own ref lie, a
// lock git never clears, a pipe git would wait on for good, a folder
// barred, and refs deeper than any fetch here makes. One such left by a
// single write once failed every tick whole, or pinned main for good.
#[test]
fn what_git_would_follow_or_wait_on_goes_from_under_a_clone_s_objects_and_refs() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, tip) = &origin(root.path());
    let dir = &clone_in(root.path(), "core.git", url);
    let other = outside(root.path(), "other", "theirs");
    let deep = format!("refs/{}", "d/".repeat(REFS_DEEP as usize + 1));
    let within_reach = format!("refs/{}", "d/".repeat(REFS_DEEP as usize));
    let folders = [
        "objects/pack",
        "refs/remotes/cadence",
        "refs/barred/in",
        "refs/heads/next.lock/in",
        "barred/in",
        &deep,
    ];
    for folder in folders {
        fs::create_dir_all(dir.join(folder)).expect("a folder in the clone");
    }
    symlink(&other, dir.join("objects/pack/linked")).expect("a link among its packs");
    symlink(
        other.join("theirs"),
        dir.join("refs/remotes/cadence/linked"),
    )
    .expect("a link where the hour's own ref lies");
    fs::write(dir.join("refs/heads/main.lock"), "").expect("a lock left on main");
    let piped = std::process::Command::new("mkfifo")
        .arg(dir.join("refs/heads/piped"))
        .status()
        .expect("mkfifo starts");
    assert!(piped.success(), "no pipe was laid as a ref");
    fs::write(dir.join("barred/in/left"), "").expect("a file in a folder to bar");
    for (barred, bits) in [("barred/in", 0o500), ("refs/barred", 0o000)] {
        fs::set_permissions(dir.join(barred), fs::Permissions::from_mode(bits))
            .expect("a folder barred");
    }
    kept(dir, url).expect("a clone holding what won't be read or removed as it stands is kept");
    let left: Vec<_> = [
        "objects/pack/linked",
        "refs/remotes/cadence/linked",
        "refs/heads/main.lock",
        "refs/heads/next.lock",
        "refs/heads/piped",
        "refs/barred",
        "barred",
        &deep,
    ]
    .into_iter()
    .filter(|name| there(&dir.join(name)))
    .collect();
    assert!(
        left.is_empty(),
        "git would still follow, wait on or be stopped by what was left: {left:?}"
    );
    assert!(
        there(&dir.join(within_reach)) && says(&other.join("theirs")).as_deref() == Some("theirs"),
        "refs within git's own depth were removed, or what a link led to went with it"
    );
    // Held to what the sweep keeps, so a name it comes to spare shows.
    let mut more: Vec<String> = fs::read_dir(dir)
        .expect("the clone lists")
        .map(|entry| entry.expect("an entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| name != "config" && KEPT.iter().all(|(kept, _)| kept != name))
        .collect();
    more.sort();
    assert!(
        more.is_empty() && main_in(dir) == *tip,
        "a clone kept holds more than its parts and its config, or no longer reads: {more:?}"
    );
}

// `packed-refs` is kept on its kind alone, and the files naming other
// stores are removed by their path under `objects/info`: a link laid as
// either is removed itself, and nothing it leads to is read or removed.
#[test]
fn a_link_laid_as_packed_refs_or_over_the_names_of_other_stores_is_never_followed() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, tip) = &origin(root.path());
    let dir = &clone_in(root.path(), "core.git", url);
    let other = outside(root.path(), "other", "theirs");
    fs::write(other.join("alternates"), "his").expect("a file of his named as git's");
    for (part, to) in [
        ("packed-refs", other.join("theirs")),
        ("objects/info", other.clone()),
    ] {
        removed(&dir.join(part)).expect("its part taken out");
        symlink(to, dir.join(part)).expect("a link laid as its part");
    }
    kept(dir, url).expect("a clone whose packed refs are a link is kept");
    assert!(
        !there(&dir.join("packed-refs")) && !there(&dir.join("objects/info")),
        "a link laid as packed-refs, or as the folder naming other stores, was kept"
    );
    assert_eq!(
        (says(&other.join("theirs")), says(&other.join("alternates"))),
        (Some("theirs".to_owned()), Some("his".to_owned())),
        "what a link in the clone led to was removed or written with it"
    );
    // Its refs went with the link, so main is fetched anew, as each tick
    // fetches it.
    git(
        dir,
        &["fetch", "-q", url, "+refs/heads/main:refs/heads/main"],
    );
    assert_eq!(main_in(dir), *tip, "the clone no longer takes a fetch");
}

// Git takes a folder as a repository only where its `HEAD` names a ref
// or a commit. A clone standing on any other was a clone to cadence and
// none to git: never made again, and every read of it failed. One longer
// than any name a clone here holds is read as none too, unopened.
#[test]
fn a_head_git_would_not_read_is_no_clone_s_and_the_clone_is_made_again() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, tip) = &origin(root.path());
    let rows = [
        ("odd.git", "of no meaning", "x".to_owned()),
        ("empty.git", "that is empty", String::new()),
        (
            "long.git",
            "of any size",
            format!("ref: refs/heads/{}\n", "a".repeat(600)),
        ),
        (
            "words.git",
            "naming a ref of two words",
            "ref: refs/heads/a b\n".to_owned(),
        ),
        ("bare.git", "naming no ref", "ref: refs/\n".to_owned()),
        (
            "letters.git",
            "of forty letters that name no commit",
            "z".repeat(40),
        ),
    ];
    // Each asked before any is judged, so one run names every kind taken.
    let taken: Vec<&str> = rows
        .iter()
        .filter(|(name, _, text)| {
            let dir = &clone_in(root.path(), name, url);
            fs::write(dir.join(HEAD), text).expect("its HEAD written over");
            stands(dir)
        })
        .map(|(_, case, _)| *case)
        .collect();
    assert!(
        taken.is_empty(),
        "a HEAD git would not read was taken as a clone's, each one {taken:?}"
    );
    for (name, case, _) in rows {
        let dir = &root.path().join(name);
        kept(dir, url).expect("a clone git won't read is made again");
        assert!(
            main_in(dir) == *tip && says(&dir.join(HEAD)).is_some_and(|head| heads_ref(&head)),
            "a clone whose HEAD was {case} wasn't made again"
        );
    }
    let dir = &clone_in(root.path(), "core.git", url);
    for text in ["ref: refs/heads/main\n".to_owned(), format!("{tip}\n")] {
        fs::write(dir.join(HEAD), &text).expect("its HEAD written");
        assert!(stands(dir), "a HEAD git reads was taken as none: {text:?}");
    }
}

/// Whether `head` names a ref, as a clone made here does.
fn heads_ref(head: &str) -> bool {
    head.starts_with("ref: refs/heads/")
}

// The sweep keeps refs and objects, so a replace ref left among them
// stays: git as cadence runs it on the clone reads each commit as itself
// all the same, names the clone as the repository so it looks in no
// folder above, and the config names the origin for an older cadence.
#[test]
fn the_clone_s_git_reads_each_commit_as_itself_and_looks_in_no_folder_above() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (theirs, url, first) = &origin(root.path());
    fs::write(theirs.join("file"), "more").expect("a file in the origin");
    git(theirs, &["add", "file"]);
    git(theirs, &["commit", "-q", "-m", "second"]);
    let second = &git(theirs, &["rev-parse", "HEAD"]);
    let dir = &clone_in(root.path(), "core.git", url);
    git(
        dir,
        &["fetch", "-q", url, "+refs/heads/main:refs/heads/main"],
    );
    git(dir, &["replace", first, second]);
    let tree = format!("{first}^{{tree}}");
    let read = super::git(dir)
        .args(["rev-parse", &tree])
        .output()
        .expect("git starts");
    assert_eq!(
        String::from_utf8_lossy(&read.stdout).trim(),
        git(theirs, &["rev-parse", &tree]),
        "a replace ref left in the clone had a commit's name read as another commit"
    );
    assert_ne!(
        git(dir, &["rev-parse", &tree]),
        git(theirs, &["rev-parse", &tree]),
        "the replace ref laid turns no read, so the case shows nothing"
    );
    let above = root.path().join("above");
    let inside = above.join("none.git");
    fs::create_dir_all(&inside).expect("a folder that is no repository");
    git(&above, &["init", "-q"]);
    let found = super::git(&inside)
        .args(["rev-parse", "--git-dir"])
        .output()
        .expect("git starts");
    assert!(
        !found.status.success(),
        "git asked of a folder that is no repository read the one above it"
    );
    assert_eq!(
        git(dir, &["config", "--get", "remote.origin.url"]),
        *url,
        "an older cadence, fetching origin by name, finds no origin named"
    );
    let odd = root.path().join("odd.git");
    let refused = kept(&odd, "file:///a#b").expect_err("an address a config can't name is kept");
    assert!(
        refused.to_string().contains("can't name") && !there(&odd),
        "an address git's config would cut short was written into one: {refused}"
    );
}

// A clone killed while its parts move in must not read as one finished.
#[test]
fn a_clone_s_head_is_the_last_of_its_parts_to_be_moved_in() {
    assert_eq!(
        KEPT.map(|(name, _)| name).last(),
        Some(&HEAD),
        "a clone killed part way would hold its HEAD before all it names"
    );
}
