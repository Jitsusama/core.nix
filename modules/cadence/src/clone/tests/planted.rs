//! What a config planted in the clone after its sweep has git run. Git
//! reads the clone's own config at every run, and until a fence holds
//! the folder a session's command can write one between the sweep and
//! the fetch. Each case lays what was seen to run a program on the Mac
//! with git 2.56.1 on 16 Dec, and shows by a git run as any other is
//! that what it laid does run one.

use std::process::Command;

use super::*;
use crate::clone;

/// A program at `name` in `folder`, and the file it leaves beside
/// itself whenever it runs.
fn program(folder: &Path, name: &str) -> (PathBuf, PathBuf) {
    let at = folder.join(name);
    let ran = folder.join(format!("{name}.ran"));
    fs::write(&at, format!("#!/bin/sh\n: > '{}'\n", ran.display())).expect("a program");
    fs::set_permissions(&at, fs::Permissions::from_mode(0o755)).expect("its bits");
    (at, ran)
}

/// What cadence's git on the clone at `dir` gave for `args`: whether it
/// ended well, what it printed and what it complained of.
fn asked(dir: &Path, args: &[&str]) -> (bool, String, String) {
    let out = clone::git(dir).args(args).output().expect("git starts");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).trim().to_owned(),
        String::from_utf8_lossy(&out.stderr).trim().to_owned(),
    )
}

/// A second commit on the origin's main, by its name.
fn another(theirs: &Path) -> String {
    git(theirs, &["commit", "-q", "--allow-empty", "-m", "another"]);
    git(theirs, &["rev-parse", "HEAD"])
}

const MAIN_TO_MAIN: &str = "+refs/heads/main:refs/heads/main";

// A fetch moves a ref, and git runs `reference-transaction` at each from
// whatever folder the config names for its hooks.
#[test]
fn a_folder_of_hooks_a_planted_config_names_is_run_from_by_no_fetch() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (theirs, url, _) = &origin(root.path());
    let dir = &clone_in(root.path(), "core.git", url);
    let hooks = root.path().join("hooks");
    fs::create_dir(&hooks).expect("a folder of hooks");
    let (_, ran) = program(&hooks, "reference-transaction");
    git(dir, &["config", "core.hooksPath", &hooks.to_string_lossy()]);
    let second = another(theirs);
    let (went, _, why) = asked(dir, &["fetch", "--quiet", url, MAIN_TO_MAIN]);
    assert!(went, "the fetch failed: {why}");
    assert_eq!(
        main_in(dir),
        second,
        "the fetch moved no ref, so no hook was there to run"
    );
    assert!(
        !there(&ran),
        "a fetch ran a hook from the folder a planted config named"
    );
    another(theirs);
    git(dir, &["fetch", "--quiet", url, MAIN_TO_MAIN]);
    assert!(
        there(&ran),
        "the hook laid is run by no fetch at all, so the case shows nothing"
    );
}

// An address is rewritten by the config before git picks its transport,
// and `ext::` names a program to run as one.
#[test]
fn an_address_a_planted_config_turns_into_a_program_is_fetched_by_none() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, _) = &origin(root.path());
    let dir = &clone_in(root.path(), "core.git", url);
    let (transport, ran) = program(root.path(), "transport");
    let turned = format!("url.ext::{} .insteadOf", transport.display());
    git(dir, &["config", &turned, url]);
    git(dir, &["config", "protocol.ext.allow", "always"]);
    let (went, _, why) = asked(dir, &["fetch", "--quiet", url, MAIN_TO_MAIN]);
    assert!(
        !went && why.contains("not allowed"),
        "a fetch of an address turned into a program wasn't refused as one: {why}"
    );
    assert!(
        !there(&ran),
        "a fetch ran the program a planted config turned its address into"
    );
    // Any other git's fetch fails too, having run it.
    let _ = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["fetch", "--quiet", url, MAIN_TO_MAIN])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");
    assert!(
        there(&ran),
        "the program laid is run by no fetch at all, so the case shows nothing"
    );
    assert_eq!(
        transports(false),
        "https",
        "a cadence built to run fetches by more than the one way core is reached"
    );
}

// Core's commits are signed, and a log told to show signatures runs
// whatever program the config names to check one.
#[test]
fn a_checker_of_signatures_a_planted_config_names_is_run_by_no_log() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (_, url, first) = &origin(root.path());
    let dir = &clone_in(root.path(), "core.git", url);
    let tree = git(dir, &["rev-parse", &format!("{first}^{{tree}}")]);
    let text = format!(
        "tree {tree}\nauthor a <a@b> 1700000000 +0000\ncommitter a <a@b> 1700000000 +0000\n\
         gpgsig -----BEGIN PGP SIGNATURE-----\n \n iQ==\n -----END PGP SIGNATURE-----\n\nsigned\n"
    );
    let file = root.path().join("signed");
    fs::write(&file, text).expect("a commit bearing a signature");
    let signed = &git(
        dir,
        &["hash-object", "-t", "commit", "-w", &file.to_string_lossy()],
    );
    let (checker, ran) = program(root.path(), "checker");
    git(dir, &["config", "log.showSignature", "true"]);
    git(dir, &["config", "gpg.program", &checker.to_string_lossy()]);
    let log = ["log", "--no-walk", "--format=%ct", signed];
    let (went, when, why) = asked(dir, &log);
    assert!(
        went && when == "1700000000",
        "the commit's time wasn't read: {when:?}: {why}"
    );
    assert!(
        !there(&ran),
        "a log ran the checker of signatures a planted config named"
    );
    git(dir, &log);
    assert!(
        there(&ran),
        "the checker laid is run by no log at all, so the case shows nothing"
    );
}
