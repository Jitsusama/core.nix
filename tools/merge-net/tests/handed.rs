//! merge-net asked `ready`, run whole in a repository of the case's
//! own. Where origin's main holds another merge-net than the one it
//! was built from (`src/ready/handed.rs`), it builds main's and hands
//! it the ask, only in a checkout of the repository it watches, and
//! never where the ask was handed on four times by then. Asked of a head main
//! already holds, it says so, and a head that changes no file passes by
//! its own run (`src/ready/unchanged.rs`). And `needs`, asked of a change to a
//! module's source, names the tests that pin it by their subtests
//! (`must-run.txt`). The cases take turns ([`ONE`]), since
//! one writes a stand-in nix that is run by its name, and another
//! starting a program meanwhile would leave it busy.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;

/// Held by each case while it runs.
static ONE: Mutex<()> = Mutex::new(());

/// Git with no user's or system's config, and none of the names a hook
/// sets for its own repository.
fn plain_git() -> Command {
    let mut git = Command::new("git");
    for (name, value) in [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_AUTHOR_NAME", "t"),
        ("GIT_AUTHOR_EMAIL", "t@t"),
        ("GIT_COMMITTER_NAME", "t"),
        ("GIT_COMMITTER_EMAIL", "t@t"),
    ] {
        git.env(name, value);
    }
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        git.env_remove(name);
    }
    git
}

fn git(folder: &Path, arguments: &[&str]) {
    let ran = plain_git()
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output()
        .expect("git ran");
    assert!(ran.status.success(), "git {arguments:?}: {ran:?}");
}

/// merge-net in `tree`, with the stand-ins of `folder` first on the
/// path, watching `watched`, and told neither that the ask was handed
/// to it nor that `ready` asks.
fn merge_net(folder: &Path, tree: &Path, watched: &Path) -> Command {
    let path = std::env::var("PATH").expect("a path");
    let mut asked = Command::new(env!("CARGO_BIN_EXE_merge-net"));
    asked
        .current_dir(tree)
        .env("NO_COLOR", "1")
        .env("PATH", format!("{}:{path}", folder.join("bin").display()))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        // Nothing of the account's own is read: no record of a run, no
        // config.
        .env("HOME", folder)
        .env("XDG_STATE_HOME", folder.join("xdg"))
        .env("MERGE_NET_STATE", folder.join("state"))
        .env("MERGE_NET_REPOSITORY", watched)
        .env_remove("MERGE_NET_HANDED")
        .env_remove("MERGE_NET_HANDED_AT")
        .env_remove("MERGE_NET_ASKED_BY_READY")
        .stdin(Stdio::null());
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        asked.env_remove(name);
    }
    asked
}

/// What `ready HEAD` says and ends with in `tree`, as [`merge_net`]
/// runs it, and told of the ask's hand-overs what `handed` says, where
/// it says anything.
fn ready(folder: &Path, tree: &Path, watched: &Path, handed: Option<&OsStr>) -> Output {
    let mut asked = merge_net(folder, tree, watched);
    asked.args(["ready", "HEAD"]);
    if let Some(times) = handed {
        asked.env("MERGE_NET_HANDED", times);
    }
    asked.output().expect("merge-net ran")
}

/// What `needs` says and ends with in `tree`, as [`merge_net`] runs
/// it, and told that `ready` asks where `told`.
fn needs(folder: &Path, tree: &Path, watched: &Path, told: bool) -> Output {
    let mut asked = merge_net(folder, tree, watched);
    asked.arg("needs");
    if told {
        asked.env("MERGE_NET_ASKED_BY_READY", "1");
    }
    asked.output().expect("merge-net ran")
}

/// An origin whose main holds one file, in `folder` emptied first, and
/// a clone of it: the two, as a case asking `needs` begins.
fn origin_and_tree(folder: &Path) -> (PathBuf, PathBuf) {
    let _ = fs::remove_dir_all(folder);
    let (origin, tree) = (folder.join("origin"), folder.join("tree"));
    fs::create_dir_all(&origin).expect("the origin's folder");
    fs::write(origin.join("w"), "main's\n").expect("main's file");
    git(&origin, &["init", "-q", "-b", "main"]);
    git(&origin, &["add", "."]);
    git(&origin, &["commit", "-qm", "main"]);
    git(folder, &["clone", "-q", "origin", "tree"]);
    (origin, tree)
}

/// The lines `ran` said on stderr.
fn said(ran: &Output) -> Vec<String> {
    String::from_utf8_lossy(&ran.stderr)
        .lines()
        .map(str::to_owned)
        .collect()
}

/// What the stand-in nix in `folder` was asked, a line each ask.
fn builds(folder: &Path) -> String {
    // Nix never asked kept nothing, which reads as no lines.
    fs::read_to_string(folder.join("asks")).unwrap_or_default()
}

/// Ask `ready` in `tree`, whose main's merge-net nix was asked for with
/// `built` and can't build, as a merge-net the ask was handed to, and
/// give what nix was asked for by the end of it.
fn handed_again(folder: &Path, tree: &Path, origin: &Path, built: &str) -> String {
    // One handed the ask, and older too, builds main's as an older one
    // does: main moved merge-net while the head was weighed.
    let ran = ready(folder, tree, origin, Some(OsStr::new("1")));
    let lines = said(&ran);
    let twice = format!("{built}{built}");
    assert_eq!(
        (ran.status.code(), builds(folder)),
        (Some(1), twice.clone()),
        "one handed the ask once didn't build main's again, once: {lines:?}"
    );
    assert!(
        lines[0].ends_with("asked once more (hand-over 2 of 4)")
            && lines
                .last()
                .is_some_and(|line| line.contains("isn't the one origin's main")),
        "one handed the ask once doesn't say it hands it on again: {lines:?}"
    );
    // A value that is no count, or no text, reads as the most.
    for last in [
        OsStr::new("4"),
        OsStr::new("by hand"),
        OsStr::from_bytes(b"\xff"),
    ] {
        let ran = ready(folder, tree, origin, Some(last));
        let told = last.display();
        let lines = said(&ran);
        assert_eq!(
            (ran.status.code(), builds(folder)),
            (Some(1), twice.clone()),
            "the last one handed the ask ({told}) built again, or didn't refuse: {lines:?}"
        );
        assert!(
            lines.len() == 2
                && lines[0].contains("isn't the one origin's main")
                && lines[1].contains("is older than origin's main (")
                && lines[1].contains("ask merge-net ready again, which builds main's"),
            "the last one handed the ask ({told}) doesn't refuse as an older one did, then \
             say to ask again: {lines:?}"
        );
    }
    // One built at the main it finds itself older than builds nothing:
    // the same program would come of it.
    let mut asked = merge_net(folder, tree, origin);
    asked
        .args(["ready", "HEAD"])
        .env("MERGE_NET_HANDED", "1")
        .env("MERGE_NET_HANDED_AT", head_of(origin));
    let ran = asked.output().expect("merge-net ran");
    let lines = said(&ran);
    assert_eq!(
        (ran.status.code(), builds(folder)),
        (Some(1), twice.clone()),
        "one built at the main it is older than built again, or didn't refuse: {lines:?}"
    );
    assert!(
        lines.len() == 2
            && lines[0].contains("isn't the one origin's main")
            && lines[1].contains("which building it again wouldn't mend"),
        "one built at the main it is older than doesn't refuse and say why: {lines:?}"
    );
    twice
}

#[test]
fn an_older_merge_net_builds_mains_only_in_its_own_repository_and_not_without_end() {
    let _turn = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let folder = std::env::temp_dir().join(format!("merge-net-hands-on-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    let (origin, tree) = (folder.join("origin"), folder.join("tree"));
    fs::create_dir_all(origin.join("tools/merge-net/src")).expect("the origin's folders");
    fs::create_dir_all(folder.join("bin")).expect("the stand-in's folder");
    fs::write(
        origin.join("tools/merge-net/src/main.rs"),
        "another program\n",
    )
    .expect("main's merge-net");
    git(&origin, &["init", "-q", "-b", "main"]);
    git(&origin, &["add", "."]);
    git(&origin, &["commit", "-qm", "main"]);
    git(&folder, &["clone", "-q", "origin", "tree"]);
    let nix = folder.join("bin/nix");
    let asks = folder.join("asks");
    fs::write(
        &nix,
        format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 1\n", asks.display()),
    )
    .expect("the stand-in nix");
    fs::set_permissions(&nix, fs::Permissions::from_mode(0o755)).expect("it runs");
    let builds = || builds(&folder);

    // The clone's head is main's: git says so, whatever main's rules.
    let ran = ready(&folder, &tree, &origin, None);
    let lines = said(&ran);
    assert_eq!(
        (ran.status.code(), builds().as_str()),
        (Some(1), ""),
        "an older merge-net built main's to say main holds the head: {lines:?}"
    );
    assert!(
        lines.len() == 1 && lines[0].contains("already holds"),
        "an older merge-net doesn't say main holds the head, and only that: {lines:?}"
    );
    fs::write(tree.join("w"), "the head's\n").expect("the head's file");
    git(&tree, &["add", "."]);
    git(&tree, &["commit", "-qm", "head"]);

    let ran = ready(&folder, &tree, &origin, None);
    let lines = said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(1),
        "an ask whose build of main's failed didn't end as a refusal: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.contains("main's is built and asked in its place")),
        "an older merge-net in the repository it watches didn't hand the ask on: {lines:?}"
    );
    let built = builds();
    assert!(
        built.lines().count() == 1
            && built.starts_with("build --no-link --print-out-paths --expr ")
            && built.contains(&format!("git+file://{}?rev=", tree.display())),
        "nix wasn't asked once, purely, for main's merge-net of the checkout: {built:?}"
    );
    assert!(
        lines
            .last()
            .is_some_and(|line| line.contains("isn't the one origin's main")),
        "a build that failed doesn't end on the refusal an older merge-net gave: {lines:?}"
    );
    assert!(
        ran.stdout.is_empty(),
        "the hand-over spoke where ready's own answer goes: {:?}",
        String::from_utf8_lossy(&ran.stdout)
    );

    let twice = handed_again(&folder, &tree, &origin, &built);

    let ran = ready(&folder, &tree, &folder.join("another"), None);
    let lines = said(&ran);
    assert_eq!(
        (ran.status.code(), builds()),
        (Some(1), twice),
        "a checkout of a repository that isn't watched had its main built: {lines:?}"
    );
    assert!(
        lines[0].contains("not the repository merge-net watches")
            && lines
                .last()
                .is_some_and(|line| line.contains("isn't the one origin's main")),
        "a checkout of another repository isn't told why and then refused as before: {lines:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_head_main_already_holds_is_said_as_merged_and_one_it_lacks_is_not() {
    let _turn = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let folder = std::env::temp_dir().join(format!("merge-net-merged-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    let (origin, tree) = (folder.join("origin"), folder.join("tree"));
    fs::create_dir_all(&origin).expect("the origin's folder");
    fs::create_dir_all(folder.join("bin")).expect("the folder first on the path");
    // No merge-net in it, so the one asked is older than none.
    fs::write(origin.join("w"), "main's\n").expect("main's file");
    git(&origin, &["init", "-q", "-b", "main"]);
    git(&origin, &["add", "."]);
    git(&origin, &["commit", "-qm", "main"]);
    git(&folder, &["clone", "-q", "origin", "tree"]);

    let ran = ready(&folder, &tree, &origin, None);
    let lines = said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(1),
        "a head main already holds was told it may merge: {lines:?}"
    );
    assert!(
        lines.len() == 1 && lines[0].contains("already holds"),
        "a head main already holds isn't told that, and only that: {lines:?}"
    );

    // As on 7 December: main has moved past the head it took in.
    fs::write(origin.join("m"), "main's next\n").expect("main's next file");
    git(&origin, &["add", "."]);
    git(&origin, &["commit", "-qm", "next"]);
    let ran = ready(&folder, &tree, &origin, None);
    let lines = said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(1),
        "a head main has moved past was told it may merge: {lines:?}"
    );
    assert!(
        lines.len() == 1 && lines[0].contains("already holds"),
        "a head main has moved past isn't told main holds it, and only that: {lines:?}"
    );

    fs::write(tree.join("w"), "the head's\n").expect("the head's file");
    git(&tree, &["commit", "-qam", "head"]);
    let ran = ready(&folder, &tree, &origin, None);
    let lines = said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(1),
        "a head no run passed at was told it may merge: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.contains("no changed-checks run that built what it named passed"))
            && !lines.iter().any(|line| line.contains("already holds")),
        "a head main lacks isn't judged as before, by the run it lacks: {lines:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// The commit `tree` is at.
fn head_of(tree: &Path) -> String {
    let said = plain_git()
        .arg("-C")
        .arg(tree)
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("git ran");
    String::from_utf8_lossy(&said.stdout).trim().to_owned()
}

#[test]
fn a_head_that_changes_no_file_comes_to_its_own_steps_and_brings_no_branch() {
    let _turn = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let folder = std::env::temp_dir().join(format!("merge-net-unchanged-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    let (origin, tree) = (folder.join("origin"), folder.join("tree"));
    fs::create_dir_all(&origin).expect("the origin's folder");
    fs::create_dir_all(folder.join("bin")).expect("the folder first on the path");
    // GitHub is never asked: no pull request is open for any head.
    let gh = folder.join("bin/gh");
    fs::write(&gh, "#!/bin/sh\necho '[]'\n").expect("the stand-in gh");
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).expect("it runs");
    fs::write(origin.join("w"), "main's\n").expect("main's file");
    git(&origin, &["init", "-q", "-b", "main"]);
    git(&origin, &["add", "."]);
    git(&origin, &["commit", "-qm", "main"]);
    git(&folder, &["clone", "-q", "origin", "tree"]);
    fs::write(origin.join("m"), "main's next\n").expect("main's next file");
    git(&origin, &["add", "."]);
    git(&origin, &["commit", "-qm", "next"]);
    // The line a run that named nothing left on 8 December.
    let ran_at = |head: &str| {
        let brought = folder.join("state/passed-elsewhere");
        fs::create_dir_all(&brought).expect("the folder of records brought");
        let line = "{\"dir\":null,\"printed\":\"\",\"run\":[\"--system\",\"x86_64-linux\"]}\n";
        fs::write(brought.join(head), line).expect("the record");
    };
    let asked = |what: &str, lacks: &str, says: &str| {
        let ran = ready(&folder, &tree, &origin, None);
        let lines = said(&ran);
        assert!(
            ran.status.code() == Some(1)
                && lines.iter().any(|line| line.contains(says))
                && !lines.iter().any(|line| line.contains(lacks)),
            "{what}: {lines:?}"
        );
    };
    // The first of its own steps that speaks: no needs line is kept for
    // it, which ready asks of this program itself (`ready/own/asks.rs`).
    let (ungated, unasked) = (
        "no changed-checks run that built what it named passed",
        "so ready asks needs of it now",
    );

    git(&tree, &["commit", "-q", "--allow-empty", "-m", "nothing"]);
    asked(
        "with no run, it isn't refused as never gated",
        unasked,
        ungated,
    );
    ran_at(&head_of(&tree));
    // Past the gate, its own steps are asked of it as of any head.
    asked(
        "with its run, it didn't come to its own steps",
        ungated,
        unasked,
    );
    // The needs asked is this program's own, which answers and is said.
    asked(
        "what this program's needs answered wasn't said, or it was told to ask needs",
        "run merge-net needs there",
        "needs: no: nothing here needs its VM tests before merging",
    );

    git(&tree, &["checkout", "-q", "-b", "theirs", "HEAD~1"]);
    fs::write(tree.join("t"), "theirs\n").expect("their file");
    git(&tree, &["add", "."]);
    git(&tree, &["commit", "-qm", "theirs"]);
    git(&tree, &["checkout", "-q", "main"]);
    git(&tree, &["merge", "-q", "-s", "ours", "--no-edit", "theirs"]);
    ran_at(&head_of(&tree));
    asked(
        "a branch merged and kept none of isn't refused for that",
        unasked,
        "commits whose changes main lacks",
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_needs_told_ready_asks_keeps_who_asked_and_starts_no_evaluation() {
    // The round on this change: the unit cases hold each end with a
    // constant, so the program as built could ignore what it is told.
    let _turn = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let folder = std::env::temp_dir().join(format!("merge-net-told-{}", std::process::id()));
    let (origin, tree) = origin_and_tree(&folder);
    let kept = || {
        // None kept yet reads as no lines.
        let lines = fs::read_to_string(folder.join("state/needs.jsonl")).unwrap_or_default();
        lines.lines().map(str::to_owned).collect::<Vec<_>>()
    };

    // A change no area names: answered without an evaluation either
    // way, and the line kept says who asked.
    fs::write(tree.join("t"), "theirs\n").expect("the change's file");
    git(&tree, &["add", "."]);
    git(&tree, &["commit", "-qm", "theirs"]);
    for (told, key) in [(false, "\"ready\":false"), (true, "\"ready\":true")] {
        let ran = needs(&folder, &tree, &origin, told);
        let lines = kept();
        assert!(
            ran.status.success() && lines.last().is_some_and(|line| line.contains(key)),
            "a needs told that ready asks ({told}) didn't keep a line with {key}: {lines:?}, \
             {ran:?}"
        );
    }

    // A change in an area that names VM tests, with no passed run
    // kept: by hand it would evaluate; told that ready asks, it ends
    // saying it never does, and keeps nothing.
    fs::create_dir_all(tree.join("modules/nix-offload")).expect("the area's folder");
    fs::write(tree.join("modules/nix-offload/x"), "theirs\n").expect("the area's file");
    git(&tree, &["add", "."]);
    git(&tree, &["commit", "-qm", "the area"]);
    let before = kept().len();
    let ran = needs(&folder, &tree, &origin, true);
    assert!(
        !ran.status.success() && said(&ran).iter().any(|line| line.contains("never starts")),
        "a needs told that ready asks didn't end saying it starts no evaluation: {ran:?}"
    );
    assert_eq!(
        kept().len(),
        before,
        "a needs that couldn't answer kept a line all the same"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// A commit on the branch `tree` stands on that writes `file`, as a
/// change to it.
fn commit_of(tree: &Path, file: &str) {
    let file = tree.join(file);
    fs::create_dir_all(file.parent().expect("its folder")).expect("the change's folder");
    fs::write(&file, "fn rows() {}\n").expect("the change's file");
    git(tree, &["add", "."]);
    git(tree, &["commit", "-qm", "the change"]);
}

/// What `needs` says of the head of `tree`, and the line it keeps: a
/// gate's run that passed there, brought to `folder`, names what moved
/// from main, every desktop test, so none is evaluated.
fn needs_after_its_gate(folder: &Path, tree: &Path, origin: &Path) -> (String, String) {
    let brought = folder.join("state/passed-elsewhere");
    fs::create_dir_all(&brought).expect("the folder of records brought");
    let moved = "changed  vm-desktop-captures\\nchanged  vm-desktop-looks\\n\
                 changed  vm-desktop-launcher-finds-sessions\\n";
    let line = format!("{{\"dir\":null,\"printed\":\"{moved}\",\"run\":[]}}\n");
    fs::write(brought.join(head_of(tree)), line).expect("the record");
    let ran = needs(folder, tree, origin, false);
    assert!(ran.status.success(), "needs couldn't answer: {ran:?}");
    // None kept reads as no line, which each case then refuses.
    let kept = fs::read_to_string(folder.join("state/needs.jsonl")).unwrap_or_default();
    let kept = kept.lines().last().unwrap_or_default().to_owned();
    (String::from_utf8_lossy(&ran.stdout).into_owned(), kept)
}

#[test]
fn a_change_to_the_agents_source_is_told_the_tests_that_walk_its_rows_by_subtests() {
    // On 16 December #13451 moved the agents daemon's source, was told
    // no VM test and merged with none run, and the two that walk its
    // rows failed on main for three hours and twelve minutes.
    let _turn = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let folder = std::env::temp_dir().join(format!("merge-net-source-{}", std::process::id()));
    let (origin, tree) = origin_and_tree(&folder);
    let change = |file: &str| commit_of(&tree, file);
    let gated = || needs_after_its_gate(&folder, &tree, &origin);
    change("modules/agents/src/networks_place.rs");
    let both = ["vm-desktop-launcher-finds-sessions", "vm-desktop-looks"];
    // Asked what it touched while its gate runs, with no run kept yet,
    // it is told both at once, and nothing is evaluated.
    let mut asked = merge_net(&folder, &tree, &origin);
    let ran = asked
        .args(["needs", "--touched"])
        .output()
        .expect("merge-net ran");
    let early = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert!(
        ran.status.success()
            && early.contains(&format!(
                "  by the subtests that reach what it touched: {0} {1}\n    \
                 agents' rows names {0} {1}, for modules/agents/src/networks_place.rs\n",
                both[0], both[1]
            ))
            && !early.contains("whole:"),
        "asked what it touched, the daemon's source wasn't told both by their subtests, \
         under the area and file that named them: {early}"
    );
    assert!(
        !["yes:", "couldn't say which VM tests moved"]
            .iter()
            .any(|unsaid| early.contains(unsaid)),
        "asked what it touched, it went on to ask which moved: {early}"
    );
    let (source, kept) = gated();
    assert!(
        source.contains("named what moved, so none was evaluated"),
        "what moved wasn't read from the gate's run: {source}"
    );
    // Each is said under the area and the file that named it, since
    // neither owns a file of the change (the round on #13722).
    let run = |test: &&str| {
        source.contains(&format!(
            "    {test}\n      run-subtests --there {test}\n      \
             run-subtests --there {test} <words>\n"
        ))
    };
    assert!(
        source.contains(
            "yes:\nAn area of must-run.txt names these VM tests, by their subtests, for \
             files this change touched, and each moved from "
        ) && source.contains(":\n  agents' rows, for modules/agents/src/networks_place.rs:\n")
            && both.iter().all(run),
        "a change to the daemon's source wasn't told both tests under what named them: {source}"
    );
    assert!(
        ![
            "vm-desktop-captures",
            "the change touches",
            "VM tests whole",
            "runs whole",
            "that owns one of its files"
        ]
        .iter()
        .any(|unsaid| source.contains(unsaid)),
        "it was told a test no line names for it, one to run whole, or that one owns a file \
         of the change: {source}"
    );
    assert!(
        kept.contains(&format!("\"subtests\":[\"{}\",\"{}\"]", both[0], both[1]))
            && kept.contains("\"tests\":[]"),
        "the line ready holds a pass against doesn't keep both by their subtests: {kept}"
    );
    // A head that moves no file of the source names neither, whatever
    // of the daemon's else it moves.
    git(&tree, &["checkout", "-q", "-b", "beside", "origin/main"]);
    change("modules/agents/contract/rows.rs");
    let (beside, kept) = gated();
    assert!(
        beside.contains("no: nothing here needs its VM tests before merging")
            && kept.contains("\"subtests\":[]"),
        "a change beside the daemon's source was told a VM test: {beside}, kept as {kept}"
    );
    // The daemon is compiled from more than its own source: a crate it
    // reads names both as its source does.
    git(&tree, &["checkout", "-q", "-b", "served", "origin/main"]);
    change("modules/daemon-serve/src/serve/demand.rs");
    let (served, kept) = gated();
    assert!(
        served.contains("  agents' rows, for modules/daemon-serve/src/serve/demand.rs:\n")
            && kept.contains(&format!("\"subtests\":[\"{}\",\"{}\"]", both[0], both[1])),
        "a change to a crate the daemon reads wasn't told both: {served}, kept as {kept}"
    );
    // Read from the gate's run as the first was: an answer that fell to
    // an evaluation would name both too, by the line's own patterns.
    assert!(
        served.contains("named what moved, so none was evaluated"),
        "what moved wasn't read from the gate's run: {served}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_test_an_area_names_by_subtests_that_another_runs_whole_is_told_whole_alone() {
    // The round on #13843: with the tests said another way left
    // uncounted where the answer is put together, no case failed, and a
    // test told to run whole was given the commands for its subtests too.
    let _turn = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let folder = std::env::temp_dir().join(format!("merge-net-whole-{}", std::process::id()));
    let (origin, tree) = origin_and_tree(&folder);
    // The daemon's source, whose line names two tests by their subtests,
    // and the tool every VM test goes through, whose line names each.
    commit_of(&tree, "modules/agents/src/networks_place.rs");
    commit_of(&tree, "modules/nix-offload/offload/src/there.rs");
    let (said, kept) = needs_after_its_gate(&folder, &tree, &origin);
    let all = "vm-desktop-captures vm-desktop-launcher-finds-sessions vm-desktop-looks";
    let named = |test: &str| said.contains(&format!("\n{test}\n"));
    assert!(
        said.contains("run these VM tests whole before merging") && all.split(' ').all(named),
        "a change to what every VM test goes through wasn't told each whole: {said}"
    );
    assert!(
        !["An area of must-run.txt names", "run-subtests --there vm-"]
            .iter()
            .any(|unsaid| said.contains(unsaid)),
        "a test told to run whole was told by its subtests as well: {said}"
    );
    let whole = all.replace(' ', "\",\"");
    assert!(
        kept.contains("\"subtests\":[]") && kept.contains(&format!("\"tests\":[\"{whole}\"]")),
        "the line ready holds a pass against keeps one both ways, or not whole: {kept}"
    );
    let _ = fs::remove_dir_all(&folder);
}
