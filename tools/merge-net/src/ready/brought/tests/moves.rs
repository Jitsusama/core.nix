//! The cases of the move itself, of the settings that would steer it
//! and of a tree that moved before it, each in a repository of its
//! own where git itself is what is asked.

use super::*;

/// What taking main in left in `repo`: its head's parents, the files
/// git tracks and what isn't committed.
fn merge_of(repo: &Path) -> [String; 3] {
    [
        git_in(repo, &["log", "-1", "--format=%P"]),
        git_in(repo, &["ls-files"]),
        git_in(repo, &["status", "--porcelain"]),
    ]
}

#[test]
fn a_setting_that_asks_for_no_other_merge_makes_no_other_merge_of_it() {
    // The options ask only how a merge is told, in each spelling git
    // reads; the strategy is the plain one by its older name, or the
    // plain one first, which git keeps where it merges with no clash;
    // and a branch that says how it goes forward is heeded over a
    // tree that takes only fast-forwards, as git heeds it. The
    // branch's name holds what a setting written whole is cut at.
    let options = "branch.he=ad.mergeOptions";
    let rest = "--ff --no-squash --edit -e --log --no-log --stat --no-stat -n --no-summary \
                --quiet --verbose --progress --no-signoff --no-verify-signatures";
    let sets: [(&str, &[[&str; 2]]); 7] = [
        ("brought-strategy", &[["pull.twohead", "recursive"]]),
        ("brought-first", &[["pull.twohead", "ort ours"]]),
        ("brought-forward", &[["merge.ff", "false"]]),
        (
            "brought-forward-said",
            &[["merge.ff", "only"], [options, "--no-ff"]],
        ),
        ("brought-told", &[[options, "--no-ff  --no-edit"]]),
        (
            "brought-told-short",
            &[[options, "-q -v --log=20 --summary --no-progress --commit"]],
        ),
        ("brought-told-rest", &[[options, rest]]),
    ];
    for (name, settings) in sets {
        let (key, set) = (settings[0][0], settings[0][1]);
        let (repo, head, main) = tree(name, "ours", "theirs");
        git_in(&repo, &["branch", "-m", "he=ad"]);
        for [key, set] in settings {
            git_in(&repo, &["config", key, set]);
        }
        let (did, ran) = brought(&repo, &head, &main, [false, false]);
        let new = git_in(&repo, &["rev-parse", "HEAD"]);
        let made = merge_of(&repo);
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            made,
            [
                format!("{head} {main}"),
                "first\nours\ntheirs".to_owned(),
                String::new(),
            ],
            "{key} made another merge than the one weighed, or left the tree holding \
             less than both sides"
        );
        assert!(
            matches!(did, Brought::Taken { .. }),
            "a tree that sets {key} to {set} didn't have main taken in: {did:?}"
        );
        assert_eq!(
            ran,
            [new],
            "the run wasn't started at the head that took main in, under {key}"
        );
    }
}

#[test]
fn a_branch_whose_merge_options_ask_for_another_merge_is_left_to_its_writer() {
    let (repo, head, main) = tree("brought-steered", "ours", "theirs");
    git_in(&repo, &["branch", "-m", "he=ad"]);
    let options = "--no-ff -s ours --verify-signatures --log=all";
    git_in(&repo, &["config", "branch.he=ad.mergeOptions", options]);
    let (did, after) = tried(&repo, &head, &main, "ours");
    assert_eq!(
        (did, after),
        (
            Brought::Left(Some(
                "merge-net takes origin's main in itself only by the plain merge, and \
                 this branch's own merge options (branch.he=ad.mergeoptions) ask for \
                 -s ours --verify-signatures --log=all, which the merge made here \
                 wouldn't heed"
                    .to_owned()
            )),
            [head, "false".to_owned(), "ours\n".to_owned()]
        ),
        "a branch whose merge options ask for another merge, or a check before one, \
         had main taken in, or wasn't told which options"
    );
}

#[test]
fn a_tree_set_to_make_another_merge_or_none_is_left_to_its_writer() {
    // Another strategy first; one git doesn't know, and a name left
    // empty between two spaces, by each of which git makes no merge;
    // and a tree that takes only fast-forwards, alone and beside
    // branch options that say nothing of how it goes forward.
    let only = "merge-net takes origin's main in itself only by a merge, and merge.ff is \
                set to only in this tree, where git refuses a merge of main, so it is \
                taken in there by a rebase";
    let strategies = |named: &str| {
        format!(
            "merge-net takes origin's main in itself only by the plain merge, and this \
             tree's strategies for a merge of two heads (pull.twohead is {named}) name \
             another first, or one git doesn't know, which the merge made here wouldn't \
             heed"
        )
    };
    let sets: [(&str, &[[&str; 2]], String); 6] = [
        (
            "brought-nothing",
            &[["pull.twohead", ""]],
            strategies("nothing"),
        ),
        (
            "brought-ours",
            &[["pull.twohead", "ours ort"]],
            strategies("ours ort"),
        ),
        (
            "brought-unknown",
            &[["pull.twohead", "ort bogus"]],
            strategies("ort bogus"),
        ),
        (
            "brought-empty",
            &[["pull.twohead", "ort  ours"]],
            strategies("ort  ours"),
        ),
        ("brought-only", &[["merge.ff", "only"]], only.to_owned()),
        (
            "brought-only-told",
            &[
                ["merge.ff", "only"],
                ["branch.topic.mergeOptions", "--no-edit"],
            ],
            only.to_owned(),
        ),
    ];
    for (name, settings, said) in sets {
        let (repo, head, main) = tree(name, "ours", "theirs");
        for [key, set] in settings {
            git_in(&repo, &["config", key, set]);
        }
        let (did, after) = tried(&repo, &head, &main, "ours");
        assert_eq!(
            (did, after),
            (
                Brought::Left(Some(said)),
                [head, "false".to_owned(), "ours\n".to_owned()]
            ),
            "a tree set as {settings:?} had main taken in, or wasn't told the setting"
        );
    }
}

#[test]
fn a_tree_that_sets_neither_how_it_goes_forward_nor_a_strategy_has_main_taken_in() {
    // As nearly every tree stands: the fixture pins both, so they are
    // taken out here.
    let (repo, head, main) = tree("brought-unset", "ours", "theirs");
    git_in(&repo, &["config", "--unset", "merge.ff"]);
    git_in(&repo, &["config", "--unset", "pull.twohead"]);
    // What is asked here reads git's config as the machine has it, so
    // on a machine that sets either itself there is nothing to show.
    let machine_sets = |key: &str| {
        std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["config", "--get", key])
            .output()
            .is_ok_and(|asked| asked.status.success())
    };
    if machine_sets("merge.ff") || machine_sets("pull.twohead") {
        let _ = fs::remove_dir_all(&repo);
        return;
    }
    let (did, ran) = brought(&repo, &head, &main, [false, false]);
    let new = git_in(&repo, &["rev-parse", "HEAD"]);
    let made = merge_of(&repo);
    let _ = fs::remove_dir_all(&repo);
    assert!(
        matches!(did, Brought::Taken { .. }),
        "a tree that sets neither merge.ff nor pull.twohead didn't have main taken \
         in: {did:?}"
    );
    assert_eq!(
        (made, ran),
        (
            [
                format!("{head} {main}"),
                "first\nours\ntheirs".to_owned(),
                String::new(),
            ],
            vec![new]
        ),
        "the merge made with neither set wasn't the one weighed, or its run wasn't \
         started at it"
    );
}

#[test]
fn an_option_that_asks_for_another_merge_or_a_stop_is_never_heeded() {
    let asks = [
        "--ff-only",
        "--squash",
        "--no-commit",
        "-s",
        "ours",
        "--strategy=ours",
        "-X",
        "-Xtheirs",
        "--strategy-option=theirs",
        "--verify-signatures",
        "--signoff",
        "--autostash",
        "--allow-unrelated-histories",
        "-S",
        "--gpg-sign",
        "--no-gpg-sign",
        "--no-verify",
        "-m",
        "-F",
        "--log=",
        "--log=-1",
        "--log=all",
        "--logs",
        "\"--no-ff\"",
    ];
    let wrongly: Vec<&str> = asks.into_iter().filter(|asks| heeded(asks)).collect();
    let unheeded: Vec<&str> = HEEDED.into_iter().filter(|told| !heeded(told)).collect();
    assert_eq!(
        (wrongly, unheeded),
        (Vec::new(), Vec::new()),
        "a merge option that asks for another merge, a check or a stop was heeded, or \
         one that only says how a merge is told wasn't"
    );
}

#[test]
fn the_move_heeds_no_merge_option_or_strategy_however_its_asker_sets_them() {
    // The move asked directly, on a branch whose options make a merge
    // that keeps none of main, by a git whose environment carries the
    // strategy that does the same, as one a git alias ran carries it.
    let (repo, head, main) = tree("brought-inherited", "ours", "theirs");
    git_in(&repo, &["branch", "-m", "he=ad"]);
    git_in(
        &repo,
        &["config", "branch.he=ad.mergeOptions", "--no-ff -s ours"],
    );
    let Ok(merge) = weighed(&repo, &head, &main) else {
        panic!("git couldn't weigh a merge that clashes nowhere");
    };
    let asked = Asked {
        folder: &repo,
        commit: &head,
        main: &main,
        going: false,
        leaves: false,
        takes: true,
    };
    let carrying = || {
        let mut git = crate::gits::git();
        git.env("GIT_CONFIG_PARAMETERS", "'pull.twohead'='ours'")
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "pull.twohead")
            .env("GIT_CONFIG_VALUE_0", "ours");
        git
    };
    let did = merged(&asked, "he=ad", &merge.tree, &carrying);
    let new = git_in(&repo, &["rev-parse", "HEAD"]);
    let made = merge_of(&repo);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        (did, made),
        (
            Ok(new),
            [
                format!("{head} {main}"),
                "first\nours\ntheirs".to_owned(),
                String::new(),
            ]
        ),
        "the branch's merge options, or a strategy its asker's environment carries, \
         made another merge than the one weighed"
    );
}

#[test]
fn a_move_git_refuses_over_a_file_is_the_last_thing_said_and_the_file_kept() {
    // A file that wasn't there when the tree was read, as one made
    // between the reading and the move: the move is asked directly.
    let (repo, head, main) = tree("brought-gap", "ours", "theirs");
    let Ok(merge) = weighed(&repo, &head, &main) else {
        panic!("git couldn't weigh a merge that clashes nowhere");
    };
    write(&repo, "theirs", "nobody's\n");
    ignore(&repo, "theirs\n");
    let asked = Asked {
        folder: &repo,
        commit: &head,
        main: &main,
        going: false,
        leaves: false,
        takes: true,
    };
    let ran = RefCell::new(0);
    let did = moved(
        &|arguments| crate::git_at(&repo, arguments),
        &asked,
        "topic",
        &|| merged(&asked, "topic", &merge.tree, &crate::gits::git),
        &|_| {
            *ran.borrow_mut() += 1;
            (true, None)
        },
    );
    let after = [
        git_in(&repo, &["rev-parse", "HEAD"]),
        fs::read_to_string(repo.join("theirs")).unwrap_or_default(),
        git_in(&repo, &["status", "--porcelain"]),
    ];
    let _ = fs::remove_dir_all(&repo);
    let Brought::Stuck(said) = did else {
        panic!("a move git refused wasn't the last thing said: {did:?}");
    };
    let begins = "merge-net couldn't take origin's main in here itself, and this tree's \
                  head and the files git tracks are as they were: git made the merge of ";
    let ends = "); ask merge-net ready again once any file of this tree's that git names \
                there is moved away or committed, since a merge by hand before that may \
                lose it";
    assert!(
        said.starts_with(begins)
            && said.contains("wouldn't move this tree to it (")
            && said.contains("theirs")
            && said.ends_with(ends),
        "a move git refused over a file wasn't said as that, with git's words of the \
         file and, after them, what to do about it: {said}"
    );
    assert_eq!(
        (after, ran.into_inner()),
        ([head, "nobody's\n".to_owned(), String::new()], 0),
        "a move git refused left the tree off its head, the ignored file written \
         over or something uncommitted, or a run was started"
    );
}

#[test]
fn a_tree_that_verifies_what_it_merges_is_left_once_nothing_stands_in_the_way() {
    let (strict, at, onto) = tree("brought-verifies", "ours", "theirs");
    git_in(&strict, &["config", "merge.verifySignatures", "true"]);
    let (did, after) = tried(&strict, &at, &onto, "ours");
    assert_eq!(
        (did, after),
        (
            Brought::Left(Some(
                "merge-net takes origin's main in itself only where git isn't set to \
                 verify what it merges, and merge.verifySignatures is set in this tree, \
                 which the merge made here would pass in main's place"
                    .to_owned()
            )),
            [at, "false".to_owned(), "ours\n".to_owned()]
        ),
        "a tree that has git verify what it merges had main taken in, or wasn't told why"
    );
    // The same with a file in the way: a merge by hand loses it, so
    // it is what is said, and all that is.
    let (both, head, main) = tree("brought-verifies-way", "ours", "theirs");
    git_in(&both, &["config", "merge.verifySignatures", "true"]);
    write(&both, "theirs", "nobody's\n");
    ignore(&both, "theirs\n");
    let (did, after) = tried(&both, &head, &main, "theirs");
    assert_eq!(
        (did, after),
        (
            Brought::Stuck(in_the_way(&["theirs".to_owned()], None)),
            [head, "false".to_owned(), "nobody's\n".to_owned()]
        ),
        "a tree that verifies what it merges, with a file in the merge's way, was \
         sent to a merge by hand, or the file was written over"
    );
}

#[test]
fn a_tree_whose_settings_git_cant_read_is_left() {
    for (name, key, begins) in [
        (
            "brought-unsure",
            "commit.gpgsign",
            "merge-net couldn't take origin's main in here itself, and left this tree as \
             it was: git couldn't say whether commits are signed here: ",
        ),
        (
            "brought-unread",
            "merge.verifySignatures",
            "merge-net couldn't read this tree's config, so it takes origin's main in \
             for no one here: ",
        ),
    ] {
        let (repo, head, main) = tree(name, "ours", "theirs");
        git_in(&repo, &["config", key, "perhaps"]);
        let (did, after) = tried(&repo, &head, &main, "ours");
        assert_eq!(
            after,
            [head, "false".to_owned(), "ours\n".to_owned()],
            "a tree whose {key} git couldn't read had main taken in"
        );
        let Brought::Left(Some(said)) = did else {
            panic!("a tree whose {key} git couldn't read wasn't said as left: {did:?}");
        };
        assert!(
            said.starts_with(begins) && said.contains("perhaps"),
            "a {key} git couldn't read wasn't said with git's words: {said}"
        );
    }
}

#[test]
fn a_tree_that_moved_while_the_merge_was_weighed_is_moved_nowhere() {
    let (repo, head, main) = tree("brought-slipped", "ours", "theirs");
    // The head goes back to the commit before, as its writer's hand
    // does between the tree being read and the merge.
    git_in(&repo, &["reset", "-q", "--hard", "HEAD~1"]);
    let back = git_in(&repo, &["rev-parse", "HEAD"]);
    let Ok(merge) = weighed(&repo, &head, &main) else {
        panic!("git couldn't weigh a merge that clashes nowhere");
    };
    let holds = git_in(&repo, &["ls-tree", "--name-only", &merge.tree]);
    let asked = Asked {
        folder: &repo,
        commit: &head,
        main: &main,
        going: false,
        leaves: false,
        takes: true,
    };
    let merges = || merged(&asked, "topic", &merge.tree, &crate::gits::git);
    let git = |arguments: &[&str]| crate::git_at(&repo, arguments);
    let slipped = moved(&git, &asked, "topic", &merges, &|_| (true, None));
    let after = git_in(&repo, &["rev-parse", "HEAD"]);
    // The tree at the commit again, on another branch, then on none.
    git_in(&repo, &["reset", "-q", "--hard", &head]);
    git_in(&repo, &["switch", "-q", "-c", "spare"]);
    let switched = moved(&git, &asked, "topic", &merges, &|_| (true, None));
    git_in(&repo, &["switch", "-q", "--detach"]);
    let detached = moved(&git, &asked, "topic", &merges, &|_| (true, None));
    let stands = [
        git_in(&repo, &["rev-parse", "spare"]),
        git_in(&repo, &["rev-parse", "topic"]),
        git_in(&repo, &["rev-parse", "HEAD"]),
    ];
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        (holds.as_str(), merge.writes.as_slice()),
        ("first\nours\ntheirs", [PathBuf::from("theirs")].as_slice()),
        "the merge weighed wasn't of the commit asked of and main, whatever the \
         tree's head had become"
    );
    assert_eq!(
        (slipped, after),
        (
            Brought::Stuck(format!(
                "merge-net couldn't take origin's main in here itself, and this tree \
                 isn't as it was: it was at {} with nothing uncommitted, and git status \
                 says how it stands now; merge-net does nothing more here: this tree \
                 moved to {}, on topic, while the merge was weighed",
                short(&head),
                short(&back)
            )),
            back
        ),
        "a head that slipped back was carried forward to the merge, or its writer \
         was told anything but that the tree moved"
    );
    assert_eq!(
        ([switched, detached], stands),
        (
            ["spare", "no branch"].map(|on| Brought::Stuck(format!(
                "merge-net couldn't take origin's main in here itself, and this tree \
                 isn't as it was: it was at {at} with nothing uncommitted, and git \
                 status says how it stands now; merge-net does nothing more here: this \
                 tree moved to {at}, on {on}, while the merge was weighed",
                at = short(&head)
            ))),
            [head.clone(), head.clone(), head]
        ),
        "a tree switched to another branch at the same commit, or off any branch, \
         was moved, or its writer was sent to merge by hand where it then stood"
    );
}
