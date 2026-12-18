use super::*;
use std::process::ExitStatus;

fn words(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

fn pushed() -> Tree {
    Tree {
        commit: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        lacks: Lacks::default(),
        origin: Some("https://github.com/o/r".to_owned()),
        pushed: true,
        folder: "modules/a".to_owned(),
    }
}

#[test]
fn everything_that_compiles_is_known_to() {
    // From 02:30 to 03:30 UTC on 18 December a named test, debug builds
    // and clippy all compiled on the machine they were asked on, and of
    // these only clippy would have gone to a lent builder had one stood.
    for line in [
        "test",
        "test reads_the_lease",
        "t -p net -- --exact a::b",
        "build",
        "b --release",
        "check --all-targets",
        "clippy --all-targets -- -D warnings",
        "doc --no-deps",
        "bench",
        "run --bin a -- b",
        "rustc -- -C opt-level=3",
        "+nightly miri test",
        "nextest run",
        "llvm-cov --html",
        "test --no-run --message-format=json",
        "--color never build",
    ] {
        assert_eq!(
            kind(&words(line)),
            Kind::Compiles,
            "cargo {line} wasn't read as compiling"
        );
    }
}

#[test]
fn what_compiles_nothing_is_light() {
    for line in [
        "fmt --check",
        "metadata --format-version 1",
        "tree -p a",
        "update -p serde",
        "add serde",
        "--version",
        "-V",
        "generate-lockfile",
        "clean",
        // Asked only what it is, a subcommand that compiles builds
        // nothing: one refused read as a tool that was missing.
        "clippy --version",
        "nextest -V",
        "build --help",
        "test -h",
        "fix --help",
        "watch --version",
        "run --bin a --help",
    ] {
        assert_eq!(
            kind(&words(line)),
            Kind::Light,
            "cargo {line} wasn't read as light"
        );
    }
    assert_eq!(kind(&[]), Kind::Light, "cargo with no words wasn't light");
    // Help asked of the program a run builds, and a version named to
    // build, each compile.
    for (line, compiles) in [
        ("run --bin a -- --help", Kind::Compiles),
        ("run serve --help", Kind::Compiles),
        ("test a_case -h", Kind::Compiles),
        ("install a --version 1.2.3", Kind::ChangesHere),
        ("install --version 1.2.3 a", Kind::ChangesHere),
    ] {
        assert_eq!(
            kind(&words(line)),
            compiles,
            "cargo {line} was taken for asking only what the subcommand is"
        );
    }
}

#[test]
fn what_changes_files_where_it_runs_is_told_apart() {
    for line in [
        "fix --allow-dirty",
        "install --path .",
        "clippy --fix",
        "clippy --fix --allow-dirty -- -D warnings",
        // Sent away, each ended 0 having written nothing here.
        "insta accept",
        "insta test --review",
        "fuzz run a",
    ] {
        assert_eq!(
            kind(&words(line)),
            Kind::ChangesHere,
            "cargo {line} wasn't read as changing files where it runs"
        );
    }
}

#[test]
fn what_runs_again_as_files_change_is_told_apart() {
    // Sent away it would see no change made here, and never end.
    assert_eq!(kind(&words("watch -x test")), Kind::Watches);
}

#[test]
fn a_subcommand_nothing_knows_is_neither() {
    for line in ["deny check", "audit", "mine --all"] {
        assert_eq!(
            kind(&words(line)),
            Kind::Unknown,
            "cargo {line} was taken for one nix-offload knows"
        );
    }
}

#[test]
fn a_tree_with_changes_goes_nowhere() {
    let changed = Tree {
        commit: None,
        ..pushed()
    };
    for (lent, through) in [(true, true), (true, false), (false, true)] {
        assert_eq!(
            road(lent, true, through, &changed),
            Road::Refused(
                "the tree has changes not committed, and only a commit is sent away",
                Some("commit them and ask again"),
            ),
            "a tree with changes went somewhere, lent {lent}, through {through}"
        );
    }
}

#[test]
fn with_nowhere_to_go_nothing_is_told_to_commit_or_push_first() {
    // Told to commit, then to push, a run on a machine with neither a
    // lent builder nor a program did both and was refused all the same.
    let unpushed = Tree {
        pushed: false,
        ..pushed()
    };
    for tree in [
        Tree {
            commit: None,
            ..pushed()
        },
        unpushed,
    ] {
        assert_eq!(
            road(false, true, false, &tree),
            Road::Refused(
                "no lent builder stands, and this machine names no program to hand it to",
                None,
            ),
            "a run with nowhere to go was told what to put right first: {tree:?}"
        );
        assert_eq!(
            road(true, false, false, &tree),
            Road::Refused(
                "its words would read differently in a lent builder's shell, and this machine \
                 names no program to hand it to",
                None,
            ),
            "a run no road takes was told what to put right first: {tree:?}"
        );
    }
}

#[test]
fn an_origin_is_handed_over_without_what_signs_in() {
    for (origin, handed) in [
        ("https://github.com/o/r", "https://github.com/o/r"),
        (
            "https://token@github.com/o/r.git",
            "https://github.com/o/r.git",
        ),
        (
            "https://one:secret@github.com/o/r",
            "https://github.com/o/r",
        ),
        ("http://one:se@cret@host:8080/o/r", "http://host:8080/o/r"),
        // A scheme reads the same in any case, and so does its token.
        ("HTTPS://token@github.com/o/r", "HTTPS://github.com/o/r"),
        // Without its user nothing answers an ssh URL, so it stays.
        ("ssh://git@github.com/o/r", "ssh://git@github.com/o/r"),
        (
            "ssh://git:secret@github.com/o/r",
            "ssh://git@github.com/o/r",
        ),
        ("ssh://:secret@github.com/o/r", "ssh://github.com/o/r"),
        // A helper named before the scheme leaves it what fetches.
        (
            "helper::https://token@github.com/o/r",
            "helper::https://github.com/o/r",
        ),
        (
            "helper::ssh://git@github.com/o/r",
            "helper::ssh://git@github.com/o/r",
        ),
        // An at in the path is the path's own.
        ("https://github.com/o/r@v1", "https://github.com/o/r@v1"),
        ("git@github.com:o/r", "git@github.com:o/r"),
        ("/srv/git/r.git", "/srv/git/r.git"),
    ] {
        assert_eq!(
            named(origin).as_deref(),
            Some(handed),
            "{origin} wasn't handed over as {handed}"
        );
    }
}

#[test]
fn an_origin_a_program_would_read_as_an_option_is_refused() {
    assert_eq!(named("--upload-pack=touch /tmp/owned"), None);
    let dashed = Tree {
        origin: Some("-oProxyCommand=x".to_owned()),
        ..pushed()
    };
    assert_eq!(
        road(false, true, true, &dashed),
        Road::Refused(
            "the tree's origin opens with a dash, which a program would read as an option",
            None,
        )
    );
}

#[test]
fn a_tree_that_names_no_commit_for_another_reason_isnt_told_to_commit() {
    // Told to commit, a run in no git tree, or one whose changes couldn't
    // be read, committed and was refused again with the same words.
    for (lacks, why) in [
        (
            Lacks::Tree,
            "this folder is at no commit of a git tree, and only a commit is sent away",
        ),
        (
            Lacks::Reading,
            "whether the tree has changes couldn't be read, and only a commit is sent away",
        ),
    ] {
        let tree = Tree {
            commit: None,
            lacks,
            ..pushed()
        };
        assert_eq!(road(true, true, true, &tree), Road::Refused(why, None));
    }
}

#[test]
fn a_commit_goes_to_a_lent_builder_while_one_stands() {
    let unpushed = Tree {
        pushed: false,
        origin: None,
        ..pushed()
    };
    for through in [true, false] {
        assert_eq!(
            road(true, true, through, &unpushed),
            Road::Lent,
            "a lent builder, which takes a commit no remote holds, wasn't sent it"
        );
    }
}

#[test]
fn with_no_lent_builder_a_pushed_commit_is_handed_to_the_machines_program() {
    assert_eq!(
        road(false, true, true, &pushed()),
        Road::Through {
            origin: "https://github.com/o/r".to_owned(),
            commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        }
    );
    // Words a lent builder's shell would read differently go as words to
    // the program, so they're handed over though a builder stands.
    assert!(
        matches!(road(true, false, true, &pushed()), Road::Through { .. }),
        "words a lent builder can't take weren't handed to the program"
    );
}

#[test]
fn a_commit_no_remote_holds_is_refused_saying_to_push_it() {
    let unpushed = Tree {
        pushed: false,
        ..pushed()
    };
    assert_eq!(
        road(false, true, true, &unpushed),
        Road::Refused(
            "its commit is on no branch of its origin, where a machine elsewhere fetches it",
            Some("push it and ask again"),
        )
    );
    let nowhere = Tree {
        origin: None,
        ..pushed()
    };
    assert_eq!(
        road(false, true, true, &nowhere),
        Road::Refused(
            "the tree names no origin for a machine elsewhere to fetch its commit from",
            None,
        )
    );
}

#[test]
fn with_no_builder_and_no_program_it_is_refused_and_never_runs_here() {
    assert_eq!(
        road(false, true, false, &pushed()),
        Road::Refused(
            "no lent builder stands, and this machine names no program to hand it to",
            None,
        )
    );
    assert_eq!(
        road(true, false, false, &pushed()),
        Road::Refused(
            "its words would read differently in a lent builder's shell, and this machine \
             names no program to hand it to",
            None,
        )
    );
}

#[test]
fn the_program_is_given_the_origin_the_commit_the_folder_and_the_dev_shells_cargo() {
    assert_eq!(
        handed(
            "https://github.com/o/r",
            "0123",
            "modules/a",
            &words("test -p a --locked")
        ),
        words("run https://github.com/o/r 0123 modules/a nix develop -c cargo test -p a --locked")
    );
    assert_eq!(
        handed("git@host:o/r", "0123", "", &words("build")),
        words("run git@host:o/r 0123 . nix develop -c cargo build"),
        "a run at the tree's top named no folder"
    );
    assert_eq!(
        handed("git@host:o/r", "0123", "-e/a", &words("build")),
        words("run git@host:o/r 0123 ./-e/a nix develop -c cargo build"),
        "a folder that opens with a dash was handed over as an option reads"
    );
}

#[test]
fn a_tree_says_its_commit_its_origin_and_whether_its_remote_holds_it() {
    let folder = tempfile::tempdir().expect("a folder");
    let (top, _) = crate::testing::planted_tree(folder.path());
    let scratch = folder.path().join("scratch");
    let git = |arguments: &[&str]| {
        let ran = Command::new("git")
            .arg("-C")
            .arg(&top)
            .args(arguments)
            .output()
            .expect("git runs");
        assert!(
            ran.status.success(),
            "git {arguments:?} failed: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        String::from_utf8_lossy(&ran.stdout).trim().to_owned()
    };
    let head = git(&["rev-parse", "HEAD"]);
    let read = tree(&top, &scratch);
    assert_eq!(
        (read.commit.as_deref(), read.pushed, read.folder.as_str()),
        (Some(head.as_str()), false, ""),
        "a commit no remote holds, at the tree's top, was misread"
    );
    git(&["remote", "add", "origin", "https://github.com/o/r"]);
    git(&["update-ref", "refs/remotes/other/a", &head]);
    assert!(
        !tree(&top, &scratch).pushed,
        "a commit only another remote's branch holds, which origin can't hand a machine \
         elsewhere, was read as pushed"
    );
    git(&["update-ref", "refs/remotes/origin/a", &head]);
    let read = tree(&top, &scratch);
    assert_eq!(
        (read.origin.as_deref(), read.pushed),
        (Some("https://github.com/o/r"), true),
        "a commit a remote's branch holds wasn't read as pushed"
    );
    std::fs::write(top.join("new"), "y").expect("a file new to git");
    let read = tree(&top, &scratch);
    assert_eq!(
        (read.commit, read.lacks),
        (None, Lacks::Changes),
        "a tree with a file new to git, which no copy elsewhere has, named a commit"
    );
    std::fs::remove_file(top.join("new")).expect("the new file goes");
    let no_scratch = folder.path().join("a-file");
    std::fs::write(&no_scratch, "").expect("a plain file where the scratch would be");
    let read = tree(&top, &no_scratch);
    assert_eq!(
        (read.commit, read.lacks),
        (None, Lacks::Reading),
        "a tree whose files couldn't be read was taken for one with changes"
    );
    let apart = folder.path().join("apart");
    std::fs::create_dir_all(&apart).expect("a folder in no tree");
    let read = tree(&apart, &scratch);
    assert_eq!(
        (read.commit, read.lacks),
        (None, Lacks::Tree),
        "a folder in no git tree was read as a tree with changes"
    );
}

/// How a run handed to `hand-over` is said to have ended, waited for a
/// minute at the most: the failure's code, what failed and why.
fn said_of(ended: Ended) -> (u8, String, String) {
    let away = Away {
        through: None,
        says: None,
    };
    let failed = through(
        Ok(ended),
        "cargo test",
        "hand-over",
        Duration::from_mins(1),
        &away,
    )
    .expect_err("a run that never came home is a failure");
    (
        failed.code(),
        failed.what.clone(),
        failed.why.unwrap_or_default(),
    )
}

// A program ended here for not heeding its stop was said as one that
// had stopped its run, the one end where the run surely goes on.
#[test]
fn a_program_ended_for_not_heeding_its_stop_is_said_as_a_run_still_going() {
    let (code, what, why) = said_of(Ended::Outlasted { heeded: None });
    assert_eq!(code, 69, "{what}");
    assert_eq!(
        (what.as_str(), why.as_str()),
        (
            "cargo test was handed to hand-over, which hadn't ended after 1 minute",
            "hand-over didn't heed the stop and was ended, so the run it started may still be \
             going where it went"
        )
    );
    let (code, what, why) = said_of(Ended::Deaf);
    assert_eq!(code, 69, "{what}");
    assert_eq!(
        (what.as_str(), why.as_str()),
        (
            "cargo test was stopped here, and hand-over hadn't ended 10 s after it was told",
            "hand-over was ended, so the run it started may still be going where it went"
        )
    );
    // What it ended with is the one word on whether the run was put
    // down, and was dropped: a 0 and a 69 read the same.
    let (code, _, why) = said_of(Ended::Outlasted { heeded: Some(3) });
    assert_eq!(code, 69);
    assert_eq!(
        why, "hand-over was told to stop, and ended 3; the run it started is its to stop too",
        "a program that heeded its stop was said as one that hadn't, or without its code"
    );
    let (code, what, why) = said_of(Ended::Held { outlasted: true });
    assert_eq!(code, 69, "{what}");
    assert_eq!(
        (what.as_str(), why.as_str()),
        (
            "cargo test was handed to hand-over, which hadn't ended after 1 minute and \
             couldn't be stopped from here",
            "hand-over goes on, no longer waited for, so the run it started may still be \
             going where it went"
        )
    );
    let (code, what, _) = said_of(Ended::Held { outlasted: false });
    assert_eq!(
        (code, what.as_str()),
        (
            69,
            "cargo test was stopped here, and hand-over couldn't be stopped from here"
        )
    );
}

// Read as a program that couldn't start, one whose end couldn't be read
// was said as a run that never was, and refused.
#[test]
fn a_program_whose_end_cant_be_read_is_said_as_a_run_that_may_still_be_going() {
    let (code, what, why) = said_of(Ended::Unread(std::io::Error::other("no child")));
    assert_eq!(code, 69, "{what}");
    assert_eq!(
        (what.as_str(), why.as_str()),
        (
            "cargo test was handed to hand-over, and how that ended couldn't be read",
            "no child, so the run it started may still be going where it went"
        )
    );
}

// Read as cargo's own, the code a program ends with once it has put its
// run down was said as a test that failed where it was handed.
#[test]
fn what_a_stopped_program_ends_with_is_said_as_its_word_on_the_stop() {
    let (code, what, _) = said_of(Ended::Stopped(ExitStatus::from_raw(143 << 8)));
    assert_eq!(
        (code, what.as_str()),
        (
            143,
            "cargo test was stopped here, and hand-over, told so, ended 143"
        )
    );
    // The low bits of a raw status are the signal that ended it.
    let (code, what, why) = said_of(Ended::Stopped(ExitStatus::from_raw(15)));
    assert_eq!(
        (code, what.as_str(), why.as_str()),
        (
            69,
            "cargo test was handed over by hand-over, which signal 15 ended before the run's \
             end came home",
            "the run it started may still be going where it went"
        )
    );
    let (code, what, _) = said_of(Ended::As(ExitStatus::from_raw(9)));
    assert_eq!(code, 69, "{what}");
    assert!(
        what.contains("which signal 9 ended"),
        "a program a kill ended wasn't said by its signal: {what}"
    );
    let away = Away {
        through: None,
        says: None,
    };
    let stopped = Ok(Ended::Stopped(ExitStatus::from_raw(0)));
    assert!(
        through(
            stopped,
            "cargo test",
            "hand-over",
            Duration::from_mins(1),
            &away
        )
        .is_ok(),
        "a run that ended done as the stop came was said as failed"
    );
}

// Every run waited for the default is told this, should it outlast it.
#[test]
fn the_longest_a_program_is_waited_for_is_said_in_minutes() {
    assert_eq!(spell(HANDED_LONGEST), "90 minutes");
    assert_eq!(spell(Duration::from_secs(45)), "45 s");
    assert_eq!(spell(Duration::from_secs(90)), "90 s");
}

#[test]
fn only_whole_seconds_of_one_or_more_change_how_long_the_program_is_waited_for() {
    assert_eq!(longest_of(None), (HANDED_LONGEST, true));
    assert_eq!(longest_of(Some("45")), (Duration::from_secs(45), true));
    for unread in ["", "0", "-1", "1.5", "ninety", "90m"] {
        assert_eq!(
            longest_of(Some(unread)),
            (HANDED_LONGEST, false),
            "{unread:?} was read as a count of seconds"
        );
    }
}
