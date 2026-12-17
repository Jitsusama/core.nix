//! What the unit tests share: stand-in programs they write and run, a
//! tree whose repository names some for git to start, and a wait for
//! what has no event to wait on.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, UNIX_EPOCH};

/// Whether `ask` is so within five seconds, stretched by the host's
/// pace, asked every few milliseconds. It is for a lock let go: a child
/// another test forks holds copies of this process's files, and their
/// locks, until it execs, so a lock given back may read as taken for
/// that instant, and nothing says when it no longer does.
pub fn soon(ask: impl Fn() -> bool) -> bool {
    let limit = test_pace::Timed::start().allowed(Duration::from_secs(5));
    let began = Instant::now();
    loop {
        if ask() {
            return true;
        }
        if began.elapsed() >= limit {
            return false;
        }
        // Polls: a lock let go has no event to wait on.
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Write a script to run through `cp`, so no thread of this process ever
/// holds it open for writing: a test forking meanwhile would keep that
/// handle until its child execs, and a script run then is refused as busy
/// (ETXTBSY), which failed a run on 31 October and another on 9 November.
pub fn executable(path: &Path, script: &str) {
    let draft = path.with_extension("draft");
    fs::write(&draft, script).expect("writing the draft");
    let copied = Command::new("cp")
        .arg(&draft)
        .arg(path)
        .status()
        .expect("running cp");
    assert!(copied.success(), "copying {}", path.display());
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("making it executable");
}

/// A program in `folder` that leaves `ran-ROLE` there when it's run, as
/// a repository's config can name one for git to start: its path. Each
/// setting takes a role of its own, so [`ran`] says which one git read.
pub fn planted(folder: &Path, role: &str) -> String {
    let program = folder.join(format!("planted-{role}"));
    let leaves = folder.join(format!("ran-{role}"));
    executable(
        &program,
        &format!("#!/bin/sh\ntouch {}\n", leaves.display()),
    );
    program.to_string_lossy().into_owned()
}

/// The roles of the programs [`planted`] in `folder` that ran, sorted.
pub fn ran(folder: &Path) -> Vec<String> {
    let mut ran: Vec<String> = fs::read_dir(folder)
        .expect("reading the folder of what was planted")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter_map(|name| name.strip_prefix("ran-").map(str::to_owned))
        .collect();
    ran.sort();
    ran
}

/// git's answer to `arguments` in the tree `top`, read with its own
/// config and no other, as one person: the test fails when git does.
pub fn git_in(top: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.org"])
        .arg("-C")
        .arg(top)
        .args(arguments)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("git didn't start");
    assert!(output.status.success(), "git {arguments:?}: {output:?}");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// A git tree in `folder` as a fenced session can leave one: its one
/// file is committed and then only touched, so git reads it again to
/// say whether it changed, and its config and its git folder name a
/// filter for every file, a watcher and a hook, each [`planted`] in
/// `folder`. The tree's top and its commit.
pub fn planted_tree(folder: &Path) -> (PathBuf, String) {
    let top = folder.join("tree");
    fs::create_dir_all(&top).expect("a folder for the tree");
    fs::write(top.join("file"), "x").expect("the tree's file");
    git_in(&top, &["init", "-q"]);
    git_in(&top, &["add", "."]);
    git_in(&top, &["commit", "-q", "-m", "files"]);
    let clean = format!("{}; cat", planted(folder, "clean"));
    git_in(&top, &["config", "filter.planted.clean", &clean]);
    let watcher = planted(folder, "watcher");
    git_in(&top, &["config", "core.fsmonitor", &watcher]);
    let hook = top.join(".git/hooks/post-index-change");
    fs::create_dir_all(top.join(".git/hooks")).expect("a folder for its hooks");
    executable(
        &hook,
        &format!("#!/bin/sh\nexec {}\n", planted(folder, "hook")),
    );
    fs::write(top.join(".git/info/attributes"), "* filter=planted\n")
        .expect("its git folder's attributes");
    fs::File::options()
        .write(true)
        .open(top.join("file"))
        .and_then(|file| file.set_modified(UNIX_EPOCH + Duration::from_secs(1_000_000_000)))
        .expect("the file touched");
    let head = git_in(&top, &["rev-parse", "HEAD"]);
    (top, head)
}

/// Fail unless nothing [`planted`] in `folder` ran in what was just
/// asked of `top`, and unless git's own status in the tree, asked after,
/// does run the filter and the watcher: a plant that never fires would
/// pass every case that says nothing ran.
pub fn ran_only_in_its_own(folder: &Path, top: &Path) {
    let before = ran(folder);
    assert!(before.is_empty(), "the repository's {before:?} ran");
    git_in(top, &["status", "--porcelain"]);
    let own = ran(folder);
    for role in ["clean", "watcher"] {
        assert!(
            own.iter().any(|one| one.as_str() == role),
            "git's own status in the tree never ran the {role} planted, only {own:?}"
        );
    }
}
