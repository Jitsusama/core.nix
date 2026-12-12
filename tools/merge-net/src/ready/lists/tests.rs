//! The cases of the counts' say: which ends of the script are a yes
//! and which are held, which heads are asked, what a head is told of
//! each beside what main itself is told, how the script is called,
//! and what main's copy says in a repository.

use std::fs;

use super::*;
use crate::tests::{commit, git_in, scratch};

/// A head's whole name, as `ready` is asked of it.
const HEAD: &str = "19d3faf735635eaed94dbe97c44b0450d4a92668";

/// Main's whole name.
const MAIN: &str = "414af48a954e7b837326d3226147aac810f8873b";

/// What the head lands as.
const LANDS: &str = "5f0c1d2e3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d";

/// A change to each of `files`.
fn change(files: &[&str]) -> Vec<String> {
    files.iter().map(|&file| file.to_owned()).collect()
}

#[test]
fn only_a_zero_with_its_line_is_a_yes_and_a_one_with_its_line_is_held() {
    let usage = "merge-gate: Name the commit by its whole sha: merge-gate.sh --after SHA";
    for (end, out, err, said) in [
        (
            Some(0),
            "fetching\nmerge-gate: it keeps the counts\n\n",
            "",
            Said::Yes("merge-gate: it keeps the counts".to_owned()),
        ),
        (Some(0), "", "", Said::Nothing("it ended 0".to_owned())),
        (
            Some(1),
            "",
            "merge-gate: a count rose\nnix said more\n",
            Said::Not("merge-gate: a count rose".to_owned()),
        ),
        (
            Some(1),
            "",
            "nix failed\n",
            Said::Nothing("it ended 1".to_owned()),
        ),
        (
            Some(1),
            "",
            usage,
            Said::Nothing(format!("it ended 1, saying «{usage}»")),
        ),
        (
            Some(4),
            "merge-gate: it keeps the counts\n",
            "merge-gate: judged nothing\n",
            Said::Nothing("it ended 4, saying «merge-gate: judged nothing»".to_owned()),
        ),
        (
            None,
            "",
            "",
            Said::Nothing("it ended by a signal".to_owned()),
        ),
    ] {
        assert_eq!(
            read(end, out, err),
            said,
            "a script that ended {end:?} having written {out:?} and said {err:?} was read \
             otherwise"
        );
    }
}

#[test]
fn a_head_that_moves_nothing_of_the_crates_is_asked_of_no_count() {
    assert_eq!(
        judged(
            HEAD,
            MAIN,
            &change(&["mycelium.md", "modules/mycelium/home.nix"]),
            &|| panic!("what a head lands as was made for a change the counts don't judge"),
            &|_| panic!("the script was asked of a change the counts don't judge"),
        ),
        Ok(None),
        "a head moving nothing under mycelium/ was asked of its counts"
    );
}

#[test]
fn a_yes_of_what_the_head_lands_as_is_told_and_main_is_asked_nothing() {
    let files = change(&["mycelium/nix/counts.sh"]);
    let yes = judged(HEAD, MAIN, &files, &|| Ok(LANDS.to_owned()), &|sha| {
        assert_eq!(sha, LANDS, "the script was asked of another commit");
        Said::Yes("merge-gate: it keeps the counts".to_owned())
    });
    assert_eq!(
        yes,
        Ok(Some(
            "main's copy of mycelium/scripts/merge-gate.sh says of what 19d3faf73563 lands \
             as: merge-gate: it keeps the counts"
                .to_owned()
        )),
        "a yes of what the head lands as wasn't told in the script's own line"
    );
    let unmade = judged(
        HEAD,
        MAIN,
        &files,
        &|| Err("it conflicts".to_owned()),
        &|_| panic!("the script was asked though nothing was made to ask it of"),
    );
    assert!(
        unmade
            .as_ref()
            .is_err_and(|why| why.ends_with("of it: it conflicts")),
        "a head whose landing couldn't be made wasn't refused with why: {unmade:?}"
    );
}

#[test]
fn an_end_that_is_no_yes_refuses_only_where_main_itself_is_judged_a_yes() {
    let files = change(&["mycelium/src/main.rs"]);
    let ask = |of_head: &Said, of_main: &Said| {
        judged(HEAD, MAIN, &files, &|| Ok(LANDS.to_owned()), &|sha| {
            if sha == MAIN {
                of_main.clone()
            } else {
                of_head.clone()
            }
        })
    };
    let rose = Said::Not("merge-gate: a count rose".to_owned());
    let lost = Said::Nothing("it ended 4".to_owned());
    for (of_head, ended) in [
        (
            &rose,
            "ended 1 of what 19d3faf73563 lands as, saying «merge-gate: a count rose»",
        ),
        (
            &lost,
            "judged nothing of what 19d3faf73563 lands as (it ended 4)",
        ),
    ] {
        let yes = Said::Yes("merge-gate: it keeps the counts".to_owned());
        assert_eq!(
            ask(of_head, &yes),
            Err(format!(
                "19d3faf73563 moves mycelium/, whose counts only fall, and main's copy of \
                 mycelium/scripts/merge-gate.sh {ended}, where it says yes of main itself, \
                 so that is of the head's change: mend what its line names, or where the \
                 line names nothing of the head's, ask once more"
            )),
            "a head the script says no yes of ({of_head:?}), where it says yes of main, \
             wasn't refused in the script's words"
        );
        for of_main in [&lost, &rose] {
            assert_eq!(
                ask(of_head, of_main),
                Ok(Some(format!(
                    "main's copy of mycelium/scripts/merge-gate.sh {ended}, and says no yes \
                     of main itself either, so that is no word of the head's change: the \
                     counts are unjudged here and hold nothing: say so where it lands"
                ))),
                "a script that said yes of neither the head ({of_head:?}) nor main \
                 ({of_main:?}) held the head, or wasn't said"
            );
        }
    }
}

#[test]
fn the_script_is_called_with_no_word_of_passes_and_a_bound_its_caller_may_set() {
    let set = |bounded: bool| {
        let call = call("exit 0", Path::new("."), HEAD, bounded);
        let words: Vec<_> = call
            .get_envs()
            .map(|(word, value)| (word.to_owned(), value.map(ToOwned::to_owned)))
            .collect();
        words
    };
    let passes = (PASSES.into(), None);
    let bound = (BOUND.0.into(), Some(BOUND.1.into()));
    assert_eq!(
        set(false),
        [bound, passes.clone()],
        "a caller that named no bound didn't have ready's set, with no word of passes"
    );
    assert_eq!(
        set(true),
        [passes],
        "a caller's own bound was written over, or the word of passes was left"
    );
}

/// A stand-in for the script: it answers `--lists SHA` by the word in
/// the crate's `verdict` at that commit, as the script reads a file of
/// the crate's from the folder it runs in.
const STAND_IN: &str = r#"[ "$1" = --lists ] || { echo "merge-gate: Name the commit by its whole sha: x" >&2; exit 1; }
case "$(git show "$2:./verdict")" in
  yes) echo "merge-gate: $2 keeps the counts" ;;
  no) echo "merge-gate: a count rose at $2" >&2; exit 1 ;;
  *) echo "merge-gate: judged nothing" >&2; exit 4 ;;
esac
"#;

#[test]
fn mains_copy_is_run_in_the_crates_folder_of_the_commit_the_head_lands_as() {
    let repo = scratch("lists-here");
    fs::create_dir_all(repo.join("mycelium/scripts")).unwrap();
    fs::write(repo.join("mycelium/scripts/merge-gate.sh"), STAND_IN).unwrap();
    fs::write(repo.join("mycelium/verdict"), "yes\n").unwrap();
    git_in(&repo, &["add", "mycelium"]);
    let main = commit(&repo, "main");
    // Each head says its own word, and brings a copy of the script that
    // would say yes of anything: main's copy is the one that runs.
    let head = |word: &str| {
        git_in(&repo, &["checkout", "-q", "-B", "head", &main]);
        fs::write(repo.join("mycelium/verdict"), format!("{word}\n")).unwrap();
        fs::write(
            repo.join("mycelium/scripts/merge-gate.sh"),
            "echo 'merge-gate: the head says yes'\n",
        )
        .unwrap();
        git_in(&repo, &["add", "mycelium"]);
        commit(&repo, word)
    };
    let files = change(&["mycelium/verdict", "mycelium/scripts/merge-gate.sh"]);
    let (kept, rose, odd) = (head("yes"), head("no"), head("odd"));
    // A main whose own copy of the script judges nothing of it.
    git_in(&repo, &["checkout", "-q", "-B", "lost", &main]);
    fs::write(repo.join("mycelium/verdict"), "odd\n").unwrap();
    git_in(&repo, &["add", "mycelium"]);
    let lost = commit(&repo, "lost");
    // And a head on it that the script ends 1 of.
    fs::write(repo.join("mycelium/verdict"), "no\n").unwrap();
    git_in(&repo, &["add", "mycelium"]);
    let over = commit(&repo, "over");
    let said = [
        here(&repo, &kept, &main, &files),
        here(&repo, &rose, &main, &files),
        here(&repo, &odd, &main, &files),
        // Over a main the script can't judge either, nothing is held.
        here(&repo, &lost, &lost, &files),
        here(&repo, &over, &lost, &files),
    ];
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        said[0],
        Ok(Some(format!(
            "main's copy of mycelium/scripts/merge-gate.sh says of what {} lands as: \
             merge-gate: {kept} keeps the counts",
            short(&kept)
        ))),
        "a head main's copy says yes of wasn't told so"
    );
    for (said, of) in said.iter().skip(1).zip([
        format!("saying «merge-gate: a count rose at {rose}», where it says yes of main"),
        "(it ended 4, saying «merge-gate: judged nothing»), where it says yes of main".to_owned(),
    ]) {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(&of)),
            "a head that should be refused as «{of}» was: {said:?}"
        );
    }
    for (said, ended) in said
        .iter()
        .skip(3)
        .zip(["judged nothing of what", "ended 1 of what"])
    {
        assert!(
            matches!(said, Ok(Some(told)) if told.contains(ended)
                && told.contains("are unjudged here and hold nothing")),
            "a script that says yes of neither the head («{ended}») nor main held the \
             head: {said:?}"
        );
    }
}
