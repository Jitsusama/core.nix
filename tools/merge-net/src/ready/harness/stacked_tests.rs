//! The cases of a pass made early over an older main: which list
//! lines name a path, and which base, log and main let such a pass
//! stand once main holds what lay under the head.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::ready::harness as gate;
use crate::tests::{commit, git_in, scratch};

/// A repository where a head was cut on another that main has since
/// taken in, its list naming one folder and one file's name at any
/// depth.
struct Stack {
    repo: PathBuf,
    /// The main both heads were gated against.
    older: String,
    /// The head cut on the one main took in.
    head: String,
    /// Main, holding the head that lay under.
    main: String,
}

/// Such a repository, named for `case`.
fn stack(case: &str) -> Stack {
    stack_listing(
        case,
        "# What the gate judges by main's own copy.\n\n  harness/gates/**\nharness/**/biome.json\n",
    )
}

/// Such a repository, named for `case`, whose list holds `list`.
fn stack_listing(case: &str, list: &str) -> Stack {
    let repo = scratch(case);
    fs::write(repo.join("w"), "").unwrap();
    fs::create_dir_all(repo.join("harness/gates")).unwrap();
    fs::create_dir_all(repo.join("harness/lib/deep")).unwrap();
    fs::create_dir_all(repo.join("harness/scripts")).unwrap();
    fs::write(repo.join("harness/a.ts"), "a\n").unwrap();
    fs::write(repo.join("harness/gates/gate.sh"), "true\n").unwrap();
    fs::write(repo.join("harness/lib/deep/biome.json"), "{}\n").unwrap();
    fs::write(repo.join(LIST), list).unwrap();
    git_in(&repo, &["add", "w", "harness"]);
    let older = commit(&repo, "a");
    git_in(&repo, &["checkout", "-q", "-b", "under"]);
    fs::write(repo.join("harness/a.ts"), "the head's under\n").unwrap();
    commit(&repo, "b");
    git_in(&repo, &["checkout", "-q", "-b", "over"]);
    fs::write(repo.join("harness/c.ts"), "the head's\n").unwrap();
    git_in(&repo, &["add", "harness"]);
    let head = commit(&repo, "c");
    git_in(&repo, &["checkout", "-q", "-b", "trunk", &older]);
    git_in(&repo, &["merge", "-q", "--no-ff", "-m", "m", "under"]);
    let main = git_in(&repo, &["rev-parse", "HEAD"]);
    Stack {
        repo,
        older,
        head,
        main,
    }
}

impl Stack {
    /// Main after `write` changed the tree it is checked out in.
    fn moved(&self, write: &dyn Fn(&Path)) -> String {
        git_in(&self.repo, &["checkout", "-q", &self.main]);
        write(&self.repo);
        git_in(&self.repo, &["add", "-A", "harness"]);
        commit(&self.repo, "d")
    }

    /// Whether a pass over `base` whose log says the base was held
    /// nothing, where `unheld`, stands for the head on `main`.
    fn asked(&self, base: &str, unheld: bool, main: &str) -> Result<String, Option<String>> {
        let based = Based { name: base, unheld };
        stands(&self.repo, &based, main, &self.head)
    }
}

#[test]
fn a_lists_lines_are_its_paths_but_for_comments_and_blank_ones() {
    assert_eq!(
        listed("# a\n\n  harness/scripts/**  \nharness/**/biome.json\n   \n#b\n"),
        ["harness/scripts/**", "harness/**/biome.json"],
        "a comment or a blank line was read as a path, or a path was left out"
    );
    assert!(
        listed("# only\n\n").is_empty(),
        "a list of comments alone named a path"
    );
}

#[test]
fn an_early_pass_stands_once_main_holds_what_lay_under_and_moved_no_judge() {
    let stack = stack("stacked-stands");
    let stood = stack.asked(&stack.older, true, &stack.main);
    let under = {
        let based = Based {
            name: &stack.older,
            unheld: true,
        };
        stands(
            &stack.repo.join("harness/lib"),
            &based,
            &stack.main,
            &stack.head,
        )
    };
    fs::remove_dir_all(&stack.repo).unwrap();
    for said in [stood, under] {
        let how = said.expect("an early pass over an older main didn't stand");
        assert!(
            how.starts_with(&format!("over {}, an older main", short(&stack.older)))
                && how.contains("(harness/scripts/judged-by-main.txt)")
                && how.ends_with("its run held nothing against that base"),
            "how an early pass stands wasn't told with its base and main's list: {how}"
        );
    }
}

#[test]
fn an_early_pass_is_refused_by_its_log_its_base_or_a_judge_main_moved() {
    let stack = stack("stacked-not");
    let held = stack.asked(&stack.older, false, &stack.main);
    let regated = stack.moved(&|repo| {
        fs::write(repo.join("harness/gates/gate.sh"), "false\n").unwrap();
        fs::write(repo.join("harness/lib/deep/biome.json"), "{ }\n").unwrap();
    });
    let judges = stack.asked(&stack.older, true, &regated);
    // Asked from under the top, where a path read from there names none.
    let under = {
        let based = Based {
            name: &stack.older,
            unheld: true,
        };
        stands(
            &stack.repo.join("harness/lib"),
            &based,
            &regated,
            &stack.head,
        )
    };
    let longer = stack.moved(&|repo| {
        fs::write(repo.join(LIST), "harness/gates/**\nharness/x/**\n").unwrap();
    });
    let relisted = stack.asked(&stack.older, true, &longer);
    let bare = stack.moved(&|repo| fs::write(repo.join(LIST), "# none\n").unwrap());
    let pathless = stack.asked(&stack.older, true, &bare);
    let none = stack.moved(&|repo| fs::remove_file(repo.join(LIST)).unwrap());
    let unlisted = stack.asked(&stack.older, true, &none);
    // A commit beside the head's line: the head never left main at it.
    git_in(&stack.repo, &["checkout", "-q", &stack.older]);
    fs::write(stack.repo.join("harness/a.ts"), "a stray's\n").unwrap();
    let stray = commit(&stack.repo, "e");
    let beside = stack.asked(&stray, true, &stack.main);
    // On main's line past where the head left it, and on the head's
    // line alone.
    let later = stack.asked(&stack.main, true, &stack.main);
    let ahead = stack.asked(&stack.head, true, &stack.main);
    fs::remove_dir_all(&stack.repo).unwrap();
    assert_eq!(
        unlisted,
        Err(None),
        "a main with no list offered an early pass a reading, or said why not"
    );
    let older = short(&stack.older);
    let moved_two = format!(
        "origin's main has moved 2 path(s) its gate judges by main's own copy \
         (harness/scripts/judged-by-main.txt) since {older}, such as \
         harness/gates/gate.sh"
    );
    let not_left = |base: &str| {
        format!(
            "{} is no commit the head left origin's main at or before",
            short(base)
        )
    };
    for (said, of) in [
        (under, moved_two.clone()),
        (later, not_left(&stack.main)),
        (ahead, not_left(&stack.head)),
        (
            held,
            "its log holds no line «held against the base: nothing»".to_owned(),
        ),
        (judges, moved_two),
        (
            relisted,
            format!(
                "origin's main has moved 1 path(s) its gate judges by main's own copy \
                 (harness/scripts/judged-by-main.txt) since {older}, such as \
                 harness/scripts/judged-by-main.txt"
            ),
        ),
        (
            pathless,
            "origin's main's harness/scripts/judged-by-main.txt names no path".to_owned(),
        ),
        (beside, not_left(&stray)),
    ] {
        assert!(
            matches!(&said, Err(Some(why)) if why.contains(&of)),
            "an early pass that should be refused as {of} was: {said:?}"
        );
    }
}

#[test]
fn a_list_line_that_names_no_file_main_holds_lets_no_early_pass_stand() {
    let stack = stack_listing("stacked-unnamed", "harness/gates/**\nharness/gate/**\n");
    let said = stack.asked(&stack.older, true, &stack.main);
    fs::remove_dir_all(&stack.repo).unwrap();
    assert!(
        matches!(&said, Err(Some(why)) if why.contains(
            "holds the line harness/gate/**, which names no file origin's main holds"
        )),
        "an early pass stood over a list one line of which names nothing: {said:?}"
    );
}

#[test]
fn a_pass_beside_a_merged_run_is_held_to_mains_list_since_its_base() {
    let stack = stack("stacked-alike");
    let alike = judged_alike(&stack.repo, &stack.older, &stack.main);
    let regated = stack.moved(&|repo| {
        fs::write(repo.join("harness/gates/gate.sh"), "false\n").unwrap();
    });
    let moved = judged_alike(&stack.repo, &stack.older, &regated);
    let none = stack.moved(&|repo| fs::remove_file(repo.join(LIST)).unwrap());
    let unlisted = judged_alike(&stack.repo, &stack.older, &none);
    fs::remove_dir_all(&stack.repo).unwrap();
    assert_eq!(
        alike,
        Ok(()),
        "a pass over a base since which main moved no judge was refused"
    );
    for (said, of) in [
        (moved, "origin's main has moved 1 path(s) its gate judges"),
        (
            unlisted,
            "origin's main keeps no harness/scripts/judged-by-main.txt",
        ),
    ] {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(of)),
            "a pass beside a merged run that should be refused as {of} was: {said:?}"
        );
    }
}

#[test]
fn a_stacked_heads_early_pass_read_here_merges_it_once_the_head_under_it_is_main() {
    let stack = stack("stacked-here");
    let laid = |case: &str, line: &str| {
        let folder = std::env::temp_dir().join(format!(
            "merge-net-early-pass-{case}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the case's folder wasn't made");
        let log = format!(
            "head {} base {} tip none\n{} as 9c1e against 9c1e\n{line}rc=0\n",
            stack.head,
            stack.older,
            gate::JUDGES
        );
        let file = format!("gate-{}.log", stack.head.get(..8).unwrap());
        fs::write(folder.join(file), log).expect("the case's log wasn't written");
        folder
    };
    let folders = [
        laid("unheld", "held against the base: nothing\n"),
        laid("held", "held against the base: its own checkout was run\n"),
        laid("before", ""),
        laid("more", "held against the base: nothing more\n"),
    ];
    let files = vec!["harness/c.ts".to_owned()];
    let said: Vec<_> = folders
        .iter()
        .map(|folder| {
            gate::here(&stack.repo, &stack.head, &stack.main, &files, &|word| {
                (word == gate::FOLDER).then(|| folder.clone().into_os_string())
            })
        })
        .collect();
    for folder in &folders {
        fs::remove_dir_all(folder).unwrap();
    }
    fs::remove_dir_all(&stack.repo).unwrap();
    let told = said[0]
        .clone()
        .expect("an early pass whose run held nothing against its base was refused")
        .expect("an early pass that stands wasn't told");
    assert!(
        told.starts_with(&format!(
            "the harness's gate passed at {}, over {}, an older main, since which",
            short(&stack.head),
            short(&stack.older)
        )) && told.ends_with("that main's copy of the gate ran is its writer's word"),
        "an early pass that stands wasn't told as one: {told}"
    );
    for said in said.iter().skip(1) {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(
                "so it is a pass over a harness main no longer has; nor does it stand as \
                 a pass made early over an older main, since its log holds no line «held \
                 against the base: nothing»"
            )),
            "an early pass whose log doesn't say its run held nothing stood: {said:?}"
        );
    }
}
