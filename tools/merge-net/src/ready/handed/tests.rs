use std::cell::RefCell;
use std::fs;

use super::*;
use crate::ready::merged::tests::stand_in;

const REFUSAL: &str = "this merge-net isn't the one origin's main builds; build main's";

/// A folder of `name`'s own holding a merge-net that keeps what it
/// is asked and whether it was told the ask was handed, answers
/// `needs` with a line and as `needs` says, and ends `ready` as
/// `ready` says. It is read by sh rather than run itself, so no
/// test writing a program of its own can leave it busy as it starts.
fn mains(name: &str, needs: u8, ready: u8) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-handed-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("bin")).expect("the stand-in's folder");
    let at = folder.display();
    let script = format!(
        "printf '%s|%s\\n' \"$*\" \"${{{HANDED}-untold}}\" >> '{at}/asked'\n\
         case \"$1\" in\n\
         needs) echo \"${{{}-untold}}\" > '{at}/needs-told'; echo vm-one; exit {needs} ;;\n\
         *) exit {ready} ;;\n\
         esac\n",
        crate::gated::ASKED_BY_READY
    );
    fs::write(folder.join("bin/merge-net"), script).expect("the stand-in");
    folder
}

/// What the stand-in in `folder` was asked, a line each.
fn asked(folder: &Path) -> Vec<String> {
    // One never asked kept nothing, which reads as no lines.
    let kept = fs::read_to_string(folder.join("asked")).unwrap_or_default();
    kept.lines().map(str::to_owned).collect()
}

/// Hand an ask of `abc` on by the stand-in in `folder`, as a
/// merge-net the ask was handed on to `handed_here` times before, at a
/// commit `checked_out` or not, and give how it ended with what was
/// said.
fn hand_on(folder: &Path, handed_here: u8, checked_out: bool) -> (u8, Vec<String>) {
    hand_on_built(folder, (handed_here, None), checked_out)
}

/// [`hand_on`], as a merge-net `told` how many times the ask was handed
/// on and the main it was built at.
fn hand_on_built(folder: &Path, told: (u8, Option<&str>), checked_out: bool) -> (u8, Vec<String>) {
    let said = RefCell::new(Vec::new());
    let hand = Hand {
        handed: told.0,
        built_at: told.1.map(str::to_owned),
        elsewhere: None,
        unasked: unasked("abc", checked_out, true, "a run"),
        build: &|| Ok(folder.join("bin/merge-net")),
        run: &|program| {
            let mut sh = Command::new("sh");
            sh.arg(program);
            sh
        },
        say: &|line| said.borrow_mut().push(line.to_owned()),
    };
    let ended = handed("abc", "0123456789abcdef", REFUSAL, &hand);
    (ended, said.into_inner())
}

#[test]
fn an_older_merge_net_asks_mains_needs_then_ready_and_ends_as_it_ends() {
    for (ready, name) in [(0, "yes"), (1, "no"), (64, "wrongly")] {
        let folder = mains(name, 0, ready);
        let (ended, said) = hand_on(&folder, 0, true);
        assert_eq!(ended, ready, "the ask didn't end as main's did: {said:?}");
        assert_eq!(
            asked(&folder),
            ["needs|untold", "ready abc|1"],
            "main's wasn't asked needs and then ready of the commit, told it was handed"
        );
        // A needs never asked kept nothing, which reads as untold.
        let told = fs::read_to_string(folder.join("needs-told")).unwrap_or_default();
        assert_eq!(
            told, "1\n",
            "main's needs wasn't told that ready asks, so its line reads as its writer's"
        );
        assert!(
            said.iter()
                .any(|line| line.contains("main's is built and asked")),
            "nothing says the ask was handed on: {said:?}"
        );
        let ran = format!(
            "main's merge-net, built at 0123456789abcdef, is {}, which is run",
            folder.join("bin/merge-net").display()
        );
        assert!(
            said.contains(&ran),
            "the program run and the main it was built at aren't said whole: {said:?}"
        );
        assert!(
            said.iter()
                .any(|line| line == "main's merge-net needs: vm-one"),
            "what needs answered isn't said, or went where ready's one line goes: {said:?}"
        );
        assert!(
            !said.iter().any(|line| line == REFUSAL),
            "an ask handed on was refused too: {said:?}"
        );
        assert_eq!(
            said.last().map(String::as_str),
            Some("main's merge-net needs: vm-one"),
            "something is said after main's ready ends, over the one line a caller keeps"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}

#[test]
fn a_printed_path_that_leaves_the_store_is_no_program() {
    for printed in ["/store/a/../../home/bin", "/store/..", "/store/a/.."] {
        let found = program(printed, "/store/");
        assert!(
            found
                .as_ref()
                .is_err_and(|why| why.contains("leaves /store/")),
            "{printed} was taken as a path in the store: {found:?}"
        );
    }
}

#[test]
fn a_mains_ready_ended_by_a_signal_is_a_no_that_says_so_last() {
    let folder = mains("signalled", 0, 0);
    let script =
        "case \"$1\" in needs) printf 'a\\033b\\342\\200\\256c\\n' ;; *) kill -9 $$ ;; esac\n";
    fs::write(folder.join("bin/merge-net"), script).expect("the stand-in");
    let (ended, said) = hand_on(&folder, 0, true);
    assert_eq!(
        ended, 1,
        "a ready a signal ended was taken as its answer: {said:?}"
    );
    assert!(
        said.last().is_some_and(|line| {
            line.contains("ended with no answer") && line.ends_with("abc: ask again")
        }),
        "the last line doesn't say main's ended with no answer: {said:?}"
    );
    assert!(
        said.iter()
            .any(|line| line == "main's merge-net needs: a b c"),
        "what needs answered reached the terminal with its escape: {said:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_checkout_of_another_repository_is_refused_as_before_and_builds_nothing() {
    const WATCHED: &str = "https://github.com/Owner/core.nix";
    for same in [
        "https://github.com/Owner/core.nix",
        "https://GitHub.com/Owner/core.nix.git",
        "https://github.com/Owner/core.nix/",
        "git@github.com:Owner/core.nix.git",
        "ssh://git@github.com/Owner/core.nix",
    ] {
        assert_eq!(
            elsewhere(Some(same), WATCHED),
            None,
            "{same} isn't taken as the repository watched"
        );
    }
    assert_eq!(
        elsewhere(Some("/kept/core/"), "/kept/core.git"),
        None,
        "a folder isn't taken as itself"
    );
    for other in [
        "file://github.com/Owner/core.nix",
        "https://github.com/Other/core.nix",
        "https://github.com/Owner/core.nix.fork",
        "https://github.com/Owner/core.nix/fork",
        "https://github.com.elsewhere.example/Owner/core.nix",
        "https://elsewhere.example/github.com/Owner/core.nix",
        "http://github.com/Owner/core.nix",
        "git://github.com/Owner/core.nix",
        "/kept/github.com/Owner/core.nix",
        "",
    ] {
        assert!(
            elsewhere(Some(other), WATCHED).is_some_and(|why| why.contains(WATCHED)),
            "{other:?} is taken as the repository watched"
        );
    }
    assert!(
        elsewhere(None, WATCHED).is_some_and(|why| why.contains("names no origin")),
        "a checkout with no origin is taken as the repository watched"
    );
    let said = RefCell::new(Vec::new());
    let hand = Hand {
        handed: 0,
        built_at: None,
        elsewhere: Some("origin here is another's".to_owned()),
        unasked: None,
        build: &|| panic!("another repository's merge-net was built"),
        run: &|_| panic!("another repository's merge-net was run"),
        say: &|line| said.borrow_mut().push(line.to_owned()),
    };
    assert_eq!(
        (
            handed("abc", "0123456789abcdef", REFUSAL, &hand),
            said.take()
        ),
        (
            1,
            vec!["origin here is another's".to_owned(), REFUSAL.to_owned()]
        ),
        "a checkout of another repository isn't refused as before, with why first"
    );
}

#[test]
fn needs_is_asked_only_where_it_answers_from_what_a_passed_run_kept() {
    assert_eq!(
        unasked("abc", true, true, "{\"run\": []}\n"),
        None,
        "needs isn't asked of a clean, checked-out commit a run passed at"
    );
    for (checked_out, clean, record, why) in [
        (false, true, "a run", "abc isn't the commit checked out"),
        (true, false, "a run", "holds edits or files of its own"),
        (true, true, " \n", "no run is kept as passed at abc"),
    ] {
        let said = unasked("abc", checked_out, clean, record);
        assert!(
            said.as_ref().is_some_and(|said| said.contains(why)),
            "needs would be asked, or not for {why:?}: {said:?}"
        );
    }
}

#[test]
fn needs_is_asked_only_of_the_commit_checked_out_and_its_failure_still_asks_ready() {
    let folder = mains("elsewhere", 0, 0);
    let (ended, said) = hand_on(&folder, 0, false);
    assert_eq!(ended, 0, "the ask didn't end as main's did: {said:?}");
    assert_eq!(
        asked(&folder),
        ["ready abc|1"],
        "needs was asked of a commit that isn't checked out"
    );
    assert!(
        said.iter()
            .any(|line| line.contains("isn't the commit checked out")),
        "nothing says why needs wasn't asked: {said:?}"
    );
    let _ = fs::remove_dir_all(&folder);

    let folder = mains("needs-fails", 3, 1);
    let (ended, said) = hand_on(&folder, 0, true);
    assert_eq!(ended, 1, "ready's own end isn't the ask's: {said:?}");
    assert_eq!(
        asked(&folder),
        ["needs|untold", "ready abc|1"],
        "a needs that failed kept ready from being asked"
    );
    assert!(
        said.iter()
            .any(|line| line.contains("couldn't say what this head needs")),
        "a needs that failed isn't said: {said:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

// 8 December: three asks for one change ended "ask merge-net ready
// again", 1, 9 and 14 minutes in, as main moved merge-net under each,
// the last two after the whole-tree checks were built.
#[test]
fn a_merge_net_handed_the_ask_hands_it_on_again_and_refuses_past_the_most() {
    for before in 1..MOST {
        let folder = mains(&format!("again-{before}"), 0, 0);
        let (ended, said) = hand_on(&folder, before, true);
        assert_eq!(
            ended, 0,
            "an ask handed on {before} times didn't end as main's did: {said:?}"
        );
        assert_eq!(
            asked(&folder),
            [
                "needs|untold".to_owned(),
                format!("ready abc|{}", before + 1)
            ],
            "main's wasn't asked, or wasn't told how many times the ask was handed on"
        );
        let once_more = format!("asked once more (hand-over {} of {MOST})", before + 1);
        assert!(
            said.iter().any(|line| line.ends_with(&once_more)),
            "nothing says the ask was handed on again, and which time it is: {said:?}"
        );
        assert!(
            !said.iter().any(|line| line == REFUSAL),
            "an ask handed on again was refused too: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }
    let folder = mains("again", 0, 0);
    for most in [MOST, MOST + 1, 200] {
        let (ended, said) = hand_on(&folder, most, true);
        assert_eq!(
            (ended, said),
            (1, vec![REFUSAL.to_owned(), again("0123456789abcdef")]),
            "one handed an ask that was handed on {most} times didn't refuse as an older \
             one did, and say to ask again"
        );
        assert_eq!(
            asked(&folder),
            Vec::<String>::new(),
            "an ask handed on {most} times was handed on again"
        );
    }
    let _ = fs::remove_dir_all(&folder);
}

// Council 000069: a merge-net built at the main it finds itself older
// than built that same program three times more, and then blamed a
// main that never moved.
#[test]
fn a_merge_net_built_at_the_main_it_is_older_than_refuses_at_once() {
    let folder = mains("same-main", 0, 0);
    let (ended, said) = hand_on_built(&folder, (1, Some("0123456789abcdef")), true);
    assert_eq!(
        (ended, said),
        (1, vec![REFUSAL.to_owned(), unmended("0123456789abcdef")]),
        "one built at the main it is older than didn't refuse and say building again \
         mends nothing"
    );
    assert_eq!(
        asked(&folder),
        Vec::<String>::new(),
        "one built at the main it is older than built it again"
    );
    // Built at a main that has moved since, it hands the ask on, and
    // says which main the next one is built at.
    let script = format!(
        "echo \"$1 ${{{BUILT_AT}-untold}}\" >> '{}/built-at'\n",
        folder.display()
    );
    fs::write(folder.join("bin/merge-net"), script).expect("the stand-in");
    let (ended, said) = hand_on_built(&folder, (1, Some("fedcba9876543210")), true);
    // One never run kept nothing, which reads as told nothing.
    let told = fs::read_to_string(folder.join("built-at")).unwrap_or_default();
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(
        ended, 0,
        "one built at a main that moved since didn't hand on: {said:?}"
    );
    assert_eq!(
        told, "needs untold\nready 0123456789abcdef\n",
        "the merge-net handed the ask wasn't told the main it is built at, or needs was"
    );
}

#[test]
fn how_often_an_ask_was_handed_on_is_a_count_or_else_the_most() {
    assert_eq!(times(None), 0, "an ask nobody handed on reads as handed on");
    for (says, count) in [("1", 1), (" 2\n", 2), ("0", 0), ("200", 200)] {
        assert_eq!(
            times(Some(says)),
            count,
            "{says:?} isn't read as the count it is"
        );
    }
    for odd in ["", "yes", "-1", "300", "1 2", "1.0", "\u{fffd}"] {
        assert_eq!(
            times(Some(odd)),
            MOST,
            "{odd:?}, which is no count, lets a merge-net build again"
        );
    }
}

#[test]
fn a_merge_net_that_cant_be_built_or_run_refuses_with_why() {
    let said = RefCell::new(Vec::new());
    let unbuilt = Hand {
        handed: 0,
        built_at: None,
        elsewhere: None,
        unasked: None,
        build: &|| Err("nix ended with exit status: 1".to_owned()),
        run: &|_| panic!("nothing was built to run"),
        say: &|line| said.borrow_mut().push(line.to_owned()),
    };
    assert_eq!(
        handed("abc", "0123456789abcdef", REFUSAL, &unbuilt),
        1,
        "a build that failed didn't end the ask as a refusal"
    );
    let lines = said.take();
    assert_eq!(
        lines[1..],
        [
            "main's merge-net wasn't built here: nix ended with exit status: 1",
            REFUSAL
        ],
        "a build that failed doesn't say why and then refuse as before: {lines:?}"
    );
    let gone = Hand {
        build: &|| Ok(PathBuf::from("/nowhere/bin/merge-net")),
        run: &|program| Command::new(program),
        ..unbuilt
    };
    assert_eq!(
        handed("abc", "0123456789abcdef", REFUSAL, &gone),
        1,
        "a program that can't be run didn't end the ask as a refusal"
    );
    let lines = said.take();
    assert!(
        lines.iter().any(|line| line.contains("couldn't be run"))
            && lines.last().map(String::as_str) == Some(REFUSAL),
        "a program that can't be run doesn't say so and refuse as before: {lines:?}"
    );
}

#[test]
fn nix_builds_mains_package_for_this_machine_and_its_program_is_found() {
    let args = build_args("/repo", "0123456789abcdef", "a-system");
    assert_eq!(
        args[..4],
        ["build", "--no-link", "--print-out-paths", "--expr"],
        "nix isn't asked to build purely and print the path, leaving no link in the tree"
    );
    for part in [
        "git+file:///repo?rev=0123456789abcdef",
        "/tools/merge-net/package.nix",
        "legacyPackages.a-system.callPackage",
    ] {
        assert!(
            args[4].contains(part),
            "the build lacks {part:?}: {}",
            args[4]
        );
    }
    assert_eq!(
        build_args("/repo", "0123456789abcdef", "x86_64-linux")[4],
        expression("/repo", "0123456789abcdef", "x86_64-linux"),
        "nix isn't given the expression that leaves main's tests out where merges are gated"
    );
    assert!(
        [
            "x86_64-linux",
            "aarch64-linux",
            "aarch64-darwin",
            "x86_64-darwin"
        ]
        .contains(&system().as_str()),
        "{} is no system nix builds for",
        system()
    );
    let folder = mains("built", 0, 0);
    let store = format!("{}/", std::env::temp_dir().display());
    let printed = format!("{store}another\n{}\n/elsewhere\n", folder.display());
    assert_eq!(
        program(&printed, &store),
        Ok(folder.join("bin/merge-net")),
        "the program isn't the one in the last path of the store nix printed"
    );
    let nix = |script: &str| built(&mut stand_in(script), "/repo", "0123456789abcdef");
    assert_eq!(
        nix(&format!("echo '{}'", folder.display())),
        Err("nix built it and printed no path under /nix/store/".to_owned()),
        "a program outside nix's store was taken as the one built"
    );
    assert_eq!(
        nix("echo /nix/store/nowhere"),
        Err("nix built no program at /nix/store/nowhere/bin/merge-net".to_owned()),
        "a path holding no merge-net was taken as built"
    );
    assert_eq!(
        nix("exit 0"),
        Err("nix built it and printed no path under /nix/store/".to_owned()),
        "a nix that printed nothing was taken as built"
    );
    for root in ["/re\"po", "/re$po", "/re\\po", "/re\npo"] {
        let refused = built(
            &mut stand_in("echo ran > /dev/null"),
            root,
            "0123456789abcdef",
        );
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("nix would read as its own")),
            "a checkout at {root:?} was written into what nix evaluates: {refused:?}"
        );
    }
    assert_eq!(
        nix("echo /nowhere; exit 124"),
        Err(format!("nix was stopped, not done within {WITHIN} seconds")),
        "a build stopped at its limit isn't said as that"
    );
    let failed = nix(&format!("echo '{}'; exit 1", folder.display()));
    assert!(
        failed
            .as_ref()
            .is_err_and(|why| why.starts_with("nix ended with")),
        "a nix that failed was taken as built: {failed:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_nix_that_never_ran_is_said_as_timeouts_and_not_as_nixs() {
    for ended in ["exit 125", "exit 126", "exit 127"] {
        let unrun = built(&mut stand_in(ended), "/repo", "0123456789abcdef");
        assert!(
            unrun
                .as_ref()
                .is_err_and(|why| why.starts_with("timeout couldn't run nix (")),
            "a timeout that ran no nix ({ended}) is said as nix's own end: {unrun:?}"
        );
    }
    let mut nowhere = Command::new("/nowhere/merge-net-has-no-timeout");
    let unstarted = built(&mut nowhere, "/repo", "0123456789abcdef");
    assert!(
        unstarted
            .as_ref()
            .is_err_and(|why| why.starts_with("timeout, which bounds nix, couldn't be run: ")),
        "a timeout that isn't there is said as nix's: {unstarted:?}"
    );
}
