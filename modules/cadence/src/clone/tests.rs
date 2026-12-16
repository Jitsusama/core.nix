//! The clone is made inside the folder that stands, holds nothing git
//! would obey once kept, and no folder but a clone's own is ever swept.

use std::os::unix::fs::{MetadataExt, symlink};
use std::path::PathBuf;

use super::*;
use crate::axes::landings::mirror::tests::git;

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
        fs::read_to_string(empty.join("config")).ok().as_deref(),
        Some(CONFIG),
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
        fs::read_to_string(dir.join("config")).ok().as_deref(),
        Some(CONFIG),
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
                fs::read_to_string(dir.join("config")).ok().as_deref(),
                fs::read_to_string(other.join("theirs")).ok().as_deref(),
            ),
            (Some(CONFIG), Some("ref: refs/heads/main\n")),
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

// The tick and the hour each sweep and make, and a session may hold the
// folder's lock as well as they: one start waits for another, and where
// the wait runs out it reads a clone that stands as it stands rather than
// failing, and makes none.
#[test]
fn a_start_waits_for_another_s_and_reads_a_clone_held_past_the_wait_unswept() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, tip) = &origin(root.path());
    let short = Duration::from_millis(100);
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
    within(dir, url, short).expect("a clone that stands is read while another holds it");
    assert!(
        there(&dir.join("left")) && main_in(dir) == *tip,
        "a clone another held was swept under it, or no longer reads"
    );
    let refused = within(none, url, short).expect_err("no clone is made in a folder another holds");
    assert!(
        refused.to_string().contains("is held by another") && !there(&none.join(MAKING)),
        "a clone was begun in a folder another held, or the refusal names no holder: {refused}"
    );
    drop(holders);
    within(dir, url, short).expect("a clone is kept once the other lets go");
    within(none, url, short).expect("a clone is made once the other lets go");
    assert!(
        !there(&dir.join("left")) && main_in(none) == *tip,
        "once the other let go the clone was left unswept, or none was made"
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
