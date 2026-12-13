//! The cases of the counts' say: which ends of the script are a yes
//! and which are held, which heads are asked, what a head is told of
//! each beside what main itself is told, what a main that moved under
//! the ask comes to, how the script is called, and what main's copy
//! says in a repository.

use std::cell::RefCell;
use std::ffi::OsStr;
use std::fs;

use super::*;
use crate::tests::{commit, git_in, scratch};

/// A head's whole name, as `ready` is asked of it.
const HEAD: &str = "19d3faf735635eaed94dbe97c44b0450d4a92668";

/// Main's whole name.
const MAIN: &str = "414af48a954e7b837326d3226147aac810f8873b";

/// What the head lands as.
const LANDS: &str = "5f0c1d2e3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d";

/// The script's yes.
const KEEPS: &str = "merge-gate: it keeps the counts";

/// A change to each of `files`.
fn change(files: &[&str]) -> Vec<String> {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// An end 1 on `line`, with nothing said above it.
fn not(line: &str) -> Said {
    Said::Not {
        line: line.to_owned(),
        above: String::new(),
    }
}

#[test]
fn only_a_zero_whose_last_line_is_the_scripts_is_a_yes_and_a_one_with_its_line_is_held() {
    let usage = "merge-gate: Name the commit by its whole sha: merge-gate.sh --after SHA";
    let rise = "merge-gate: a.txt lets b rise from 1 to 2";
    for (end, out, err, said) in [
        (
            Some(0),
            "fetching\nmerge-gate: it keeps the counts\n\n",
            "",
            Said::Yes(KEEPS.to_owned()),
        ),
        // Each line of its own is told, as its yes speaks of rises
        // «said above».
        (
            Some(0),
            "merge-gate: a.txt lets b rise from 1 to 2\nmerge-gate: it keeps the counts\n",
            "",
            Said::Yes(format!("{rise} {KEEPS}")),
        ),
        (Some(0), "", "", Said::Nothing("it ended 0".to_owned())),
        // A last line that isn't the script's is no yes of its.
        (
            Some(0),
            "merge-gate: it keeps the counts\nyes\n",
            "",
            Said::Nothing("it ended 0".to_owned()),
        ),
        (
            Some(1),
            "",
            "nix/a.txt: 3 lines, 2 on main\n\nmerge-gate: above says why\nnix said more\n",
            Said::Not {
                line: "merge-gate: above says why".to_owned(),
                above: "«nix/a.txt: 3 lines, 2 on main»".to_owned(),
            },
        ),
        (
            Some(1),
            "",
            "merge-gate: a count rose\n",
            not("merge-gate: a count rose"),
        ),
        // Where it said no line of its own, what ended it did.
        (
            Some(128),
            "",
            "fatal: unable to access origin\n",
            Said::Nothing("it ended 128, saying «fatal: unable to access origin»".to_owned()),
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
    let many = (0..SAID + 2)
        .map(|n| format!("line {n}\n"))
        .collect::<Vec<_>>()
        .concat();
    let Said::Not { above, .. } = read(Some(1), "", &format!("{many}merge-gate: no\n")) else {
        panic!("an end 1 with the script's line wasn't read as its no");
    };
    assert!(
        above.starts_with("«line 2» ") && above.ends_with(&format!("«line {}»", SAID + 1)),
        "the lines above the script's last weren't its last {SAID}: {above}"
    );
}

#[test]
fn a_line_said_of_one_commit_reads_as_the_same_line_said_of_another() {
    let of = |sha: &str| format!("merge-gate: main's nix/counts.sh refuses {sha}; above says");
    assert_eq!(
        unnamed(&of(&HEAD[..NAMED])),
        unnamed(&of(&MAIN[..NAMED])),
        "the same line of two commits read as two lines"
    );
    assert_eq!(
        unnamed(&of(HEAD)),
        unnamed(&of(&MAIN[..NAMED])),
        "a commit named whole and one named short read as two lines"
    );
    assert_ne!(
        unnamed("merge-gate: a list rose, added by cafe"),
        unnamed("merge-gate: a list rose, added by face"),
        "a word shorter than a commit's name was taken out as one"
    );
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
            true,
        ),
        Ok(None),
        "a head moving nothing under mycelium/ was asked of its counts"
    );
}

#[test]
fn a_yes_of_what_the_head_lands_as_is_told_and_main_is_asked_nothing() {
    let told = |files: &[&str]| {
        judged(
            HEAD,
            MAIN,
            &change(files),
            &|| Ok(LANDS.to_owned()),
            &|sha| {
                assert_eq!(sha, LANDS, "the script was asked of another commit");
                Said::Yes(KEEPS.to_owned())
            },
            true,
        )
    };
    let yes = "main's copy of mycelium/scripts/merge-gate.sh says of what 19d3faf73563 lands \
               as: merge-gate: it keeps the counts";
    assert_eq!(
        told(&["mycelium/src/main.rs"]),
        Ok(Some(yes.to_owned())),
        "a yes of what the head lands as wasn't told in the script's own line"
    );
    // The script judges by main's rule, so its yes reads no move of it.
    for rule in RULE {
        let said = told(&[rule]).unwrap().unwrap();
        assert!(
            said.starts_with(&format!("{yes}; 19d3faf73563 moves {rule}, which"))
                && said.contains("that yes is no reading of the move"),
            "a yes of a head that moves {rule} didn't say it reads nothing of the move: {said}"
        );
    }
    let unmade = judged(
        HEAD,
        MAIN,
        &change(&["mycelium/src/main.rs"]),
        &|| Err("it conflicts".to_owned()),
        &|_| panic!("the script was asked though nothing was made to ask it of"),
        true,
    );
    assert!(
        unmade
            .as_ref()
            .is_err_and(|no| no.judged && no.why.ends_with("of it: it conflicts")),
        "a head whose landing couldn't be made wasn't refused with why: {unmade:?}"
    );
}

/// What a head is told where the script answers each ask of what it
/// lands as with the next of `of_head` and each ask of main with the
/// next of `of_main`, the last of each standing for every ask after,
/// on a machine that `builds` or doesn't; and how many asks were made
/// of each.
fn weighed(
    of_head: &[&Said],
    of_main: &[&Said],
    builds: bool,
) -> (Result<Option<String>, No>, (usize, usize)) {
    let asks = RefCell::new((0, 0));
    let next = |of: &[&Said], at: usize| of[at.min(of.len() - 1)].clone();
    let told = judged(
        HEAD,
        MAIN,
        &change(&["mycelium/src/main.rs"]),
        &|| Ok(LANDS.to_owned()),
        &|sha| {
            let mut asks = asks.borrow_mut();
            if sha == MAIN {
                asks.1 += 1;
                next(of_main, asks.1 - 1)
            } else {
                asks.0 += 1;
                next(of_head, asks.0 - 1)
            }
        },
        builds,
    );
    (told, asks.into_inner())
}

/// How a refusal opens.
const MOVES: &str = "19d3faf73563 moves mycelium/, whose counts only fall, and main's copy of \
                     mycelium/scripts/merge-gate.sh";

#[test]
fn a_line_of_the_heads_is_refused_where_main_is_a_yes_or_ends_on_another_line() {
    let yes = Said::Yes(KEEPS.to_owned());
    let rose = Said::Not {
        line: format!(
            "merge-gate: {} raises a list, above main's",
            &LANDS[..NAMED]
        ),
        above: "«nix/a.txt: 3 lines»".to_owned(),
    };
    let ended = format!(
        "ended 1 of what 19d3faf73563 lands as, saying «merge-gate: {} raises a list, above \
         main's», and above it «nix/a.txt: 3 lines»",
        &LANDS[..NAMED]
    );
    assert_eq!(
        weighed(&[&rose], &[&yes], true),
        (
            Err(No {
                why: format!(
                    "{MOVES} {ended}, where it says yes of main itself, so that is of the \
                     head's change: mend what it names"
                ),
                judged: true,
            }),
            (1, 1)
        ),
        "a head the script ends 1 of, where it says yes of main, wasn't refused in the \
         script's words, as judged, by one ask of each"
    );
    // Asking main builds nothing, so it is no control for a build on a
    // machine that builds none of the checks' system.
    let (elsewhere, _) = weighed(&[&rose], &[&yes], false);
    assert!(
        elsewhere.as_ref().is_err_and(|no| !no.judged
            && no
                .why
                .ends_with("where it names a build, ask from a machine that does")),
        "a machine that builds none of the checks refused as if it had judged: {elsewhere:?}"
    );
    let mains = not(&format!("merge-gate: counts.sh refuses {}", &MAIN[..NAMED]));
    let (other, asks) = weighed(&[&rose], &[&mains], true);
    assert!(
        other.as_ref().is_err_and(|no| no.judged
            && no.why.contains(&ended)
            && no.why.contains(
                "where of main itself it ends 1 on another line, «merge-gate: \
                 counts.sh refuses 414af48a954e»"
            )),
        "a head's own line, where main itself ends on another, wasn't refused: {other:?}"
    );
    assert_eq!(asks, (1, 1), "a main that was judged was asked again");
}

#[test]
fn mains_own_line_and_an_end_that_judged_neither_hold_nothing() {
    let refuses = |sha: &str| not(&format!("merge-gate: counts.sh refuses {}", &sha[..NAMED]));
    let lost = Said::Nothing("it ended 4".to_owned());
    let (own, asks) = weighed(&[&refuses(LANDS)], &[&refuses(MAIN)], true);
    assert_eq!(
        own,
        Ok(Some(
            "main's copy of mycelium/scripts/merge-gate.sh ended 1 of what 19d3faf73563 \
             lands as, saying «merge-gate: counts.sh refuses 5f0c1d2e3a4b», and ends on the \
             same line of main itself, so that is main's own and no word of the head's \
             change: the counts hold nothing until main is mended: say so where it lands"
                .to_owned()
        )),
        "a head that ends on the line main itself ends on was held for main's own red"
    );
    assert_eq!(asks, (1, 1), "main's own red was asked of more than once");
    let (neither, asks) = weighed(&[&lost], &[&lost], true);
    assert!(
        matches!(&neither, Ok(Some(told))
            if told.contains("judged nothing of what 19d3faf73563 lands as (it ended 4), and")
                && told.contains("judged nothing of main itself (it ended 4)")
                && told.ends_with("the counts are unjudged here and hold nothing: say so \
                     where it lands")),
        "a script that judged nothing of the head or of main held the head, or didn't say \
         how main's ask ended: {neither:?}"
    );
    assert_eq!(
        asks,
        (1, 1),
        "an ask that could tell nothing more was made again"
    );
}

#[test]
fn nothing_judged_of_the_head_beside_mains_own_line_is_asked_once_more_and_gets_no_yes() {
    let refuses = |sha: &str| not(&format!("merge-gate: counts.sh refuses {}", &sha[..NAMED]));
    let yes = Said::Yes(KEEPS.to_owned());
    let rose = not("merge-gate: a count rose");
    let lost = Said::Nothing("it ended 4".to_owned());
    // A head whose second ask judges is told what that ask said.
    let (told, asks) = weighed(&[&lost, &yes], &[&refuses(MAIN)], true);
    assert!(
        matches!(&told, Ok(Some(told)) if told.ends_with(KEEPS)),
        "a head the script says yes of at its second ask, beside main's own line, wasn't \
         told so: {told:?}"
    );
    assert_eq!(asks, (2, 1), "the head wasn't asked of exactly once more");
    let (told, _) = weighed(&[&lost, &rose], &[&refuses(MAIN)], true);
    assert!(
        told.as_ref().is_err_and(|no| no.judged
            && no
                .why
                .contains("where of main itself it ends 1 on another line")),
        "a rise at the head's second ask, beside another line of main's, wasn't refused \
         as judged: {told:?}"
    );
    let (told, _) = weighed(&[&lost, &refuses(LANDS)], &[&refuses(MAIN)], true);
    assert!(
        matches!(&told, Ok(Some(told)) if told.contains("so that is main's own")),
        "a head that ends on main's own line at its second ask was held for it: {told:?}"
    );
    // A head that can end the script with nothing judged gets no yes
    // by it while main is red by its own counts.
    let (told, asks) = weighed(&[&lost], &[&refuses(MAIN)], true);
    assert_eq!(
        told,
        Err(No {
            why: format!(
                "{MOVES} judged nothing of what 19d3faf73563 lands as (it ended 4), twice, \
                 where it ended 1 of main itself, saying «merge-gate: counts.sh refuses \
                 414af48a954e»: nothing is judged of the head, and main's own line is no \
                 yes of it, so ask once more, from another machine or once main is mended"
            ),
            judged: false,
        }),
        "a head the script twice judged nothing of, beside main's own line, was let by \
         unjudged or refused as judged"
    );
    assert_eq!(asks, (2, 1), "the head wasn't asked of exactly twice");
}

#[test]
fn the_ask_that_judged_nothing_beside_one_that_judged_is_made_once_more() {
    let yes = Said::Yes(KEEPS.to_owned());
    let rose = not("merge-gate: a count rose");
    let lost = Said::Nothing("it ended 128".to_owned());
    // Nothing of the head beside a yes of main: the head once more.
    let (told, asks) = weighed(&[&lost, &yes], &[&yes], true);
    assert!(
        matches!(&told, Ok(Some(told)) if told.ends_with(KEEPS)),
        "a head the script says yes of at its second ask wasn't told so: {told:?}"
    );
    assert_eq!(asks, (2, 1), "the head wasn't asked of exactly once more");
    let (told, _) = weighed(&[&lost, &rose], &[&yes], true);
    assert!(
        told.as_ref().is_err_and(|no| no.judged
            && no
                .why
                .contains("saying «merge-gate: a count rose», where it says yes of main")),
        "a head the script ends 1 of at its second ask wasn't refused as judged: {told:?}"
    );
    let (told, asks) = weighed(&[&lost], &[&yes], true);
    assert_eq!(
        told,
        Err(No {
            why: format!(
                "{MOVES} judged nothing of what 19d3faf73563 lands as (it ended 128), twice, \
                 where it says yes of main itself: nothing is judged of the head, so ask \
                 once more, and where it ends so again, the head's change is what ends it"
            ),
            judged: false,
        }),
        "a head the script twice judged nothing of, beside a yes of main, wasn't given a \
         no that learnt nothing of it"
    );
    assert_eq!(asks, (2, 1), "the head wasn't asked of exactly twice");
    // A line of the head's beside nothing of main: main once more.
    let (told, asks) = weighed(&[&rose], &[&lost, &yes], true);
    assert!(
        told.as_ref()
            .is_err_and(|no| no.judged && no.why.contains("where it says yes of main itself")),
        "a rise wasn't refused once main's second ask said yes: {told:?}"
    );
    assert_eq!(asks, (1, 2), "main wasn't asked of exactly once more");
    let (told, asks) = weighed(&[&rose], &[&lost], true);
    assert_eq!(
        told,
        Err(No {
            why: format!(
                "{MOVES} ended 1 of what 19d3faf73563 lands as, saying «merge-gate: a count \
                 rose», and twice judged nothing of main itself (it ended 128), so whose \
                 that line is is unjudged: ask once more"
            ),
            judged: false,
        }),
        "a rise passed, or was laid to the head, where main's ask twice judged nothing"
    );
    assert_eq!(asks, (1, 2), "main wasn't asked of exactly twice");
}

/// A main that moved from under `MAIN`.
const NEWER: &str = "7a1b2c3d4e5f60718293a4b5c6d7e8f901234567";

/// What a head is told where the script answers `of_head` of what it
/// lands as and `of_main` of main itself, and main as the script
/// fetched it has `moved` since or hasn't.
fn told_over(of_head: &Said, of_main: &Said, moved: bool) -> Result<Option<String>, No> {
    over(
        HEAD,
        MAIN,
        &change(&["mycelium/src/main.rs"]),
        &|| Ok(LANDS.to_owned()),
        &|sha| {
            if sha == MAIN {
                of_main.clone()
            } else {
                of_head.clone()
            }
        },
        &|| moved.then(|| NEWER.to_owned()),
        true,
    )
}

#[test]
fn what_is_said_over_a_main_that_moved_is_told_as_that_and_never_as_mains_own_red() {
    // How the script ends of a commit that doesn't hold main as it
    // fetched it, the landing and the older main alike: 4, on its line.
    let behind = |sha: &str| {
        Said::Nothing(format!(
            "it ended 4, saying «merge-gate: {} doesn't hold main as it is now, {}»",
            short(sha),
            short(NEWER)
        ))
    };
    // A line of the script's that main itself ends 1 on.
    let refuses = |sha: &str| not(&format!("merge-gate: counts.sh refuses {}", short(sha)));
    for (of_head, of_main) in [
        (behind(LANDS), behind(MAIN)),
        (refuses(LANDS), refuses(MAIN)),
    ] {
        let gone = told_over(&of_head, &of_main, true);
        assert!(
            matches!(&gone, Ok(Some(told)) if told.contains("main has since moved to 7a1b2c3d4e5f")
                && told.contains("is of a main that is gone and holds nothing")
                && !told.contains("main's own")),
            "what was said over a main that moved wasn't told as that: {gone:?}"
        );
    }
    // The one line of both over a main that stands is main's own.
    let stood = told_over(&refuses(LANDS), &refuses(MAIN), false);
    assert!(
        matches!(&stood, Ok(Some(told)) if told.contains("so that is main's own")),
        "a line main itself ends on, over a main that didn't move, wasn't told as its own: \
         {stood:?}"
    );
}

#[test]
fn a_yes_of_the_head_and_a_refusal_stand_as_said_whether_main_moved_or_not() {
    let yes = Said::Yes(KEEPS.to_owned());
    let rose = not("merge-gate: a.txt lets b rise from 1 to 2");
    for moved in [false, true] {
        let kept = told_over(&yes, &yes, moved);
        assert!(
            matches!(&kept, Ok(Some(told)) if told.ends_with(KEEPS)),
            "a yes of the head wasn't told as said, main having moved {moved}: {kept:?}"
        );
        let refused = told_over(&rose, &yes, moved);
        assert!(
            refused
                .as_ref()
                .is_err_and(|no| no.judged && no.why.contains("lets b rise from 1 to 2")),
            "a rise wasn't refused as the head's, main having moved {moved}: {refused:?}"
        );
    }
    let unasked = over(
        HEAD,
        MAIN,
        &change(&["tools/merge-net/src/main.rs"]),
        &|| panic!("a landing was made for a head that moves nothing of the crate's"),
        &|_| panic!("the script was asked of a head that moves nothing of the crate's"),
        &|| panic!("main was read for a head that moves nothing of the crate's"),
        true,
    );
    assert_eq!(
        unasked,
        Ok(None),
        "a head that moves nothing of the crate's was told something"
    );
}

#[test]
fn the_script_is_called_with_no_word_of_passes_and_a_bound_its_caller_may_set() {
    let set = |bounded: bool| {
        let call = call("exit 0", Path::new("."), HEAD, bounded, Some(900));
        let words: Vec<_> = call
            .get_envs()
            .map(|(word, value)| (word.to_owned(), value.map(ToOwned::to_owned)))
            .collect();
        words
    };
    let quiet = ("GIT_TERMINAL_PROMPT".into(), Some("0".into()));
    let passes = (PASSES.into(), None);
    let bound = (BOUND.0.into(), Some(BOUND.1.to_string().into()));
    assert_eq!(
        set(false),
        [quiet.clone(), bound, passes.clone()],
        "a caller that named no bound didn't have ready's set, with no word of passes and \
         git asking nothing"
    );
    assert_eq!(
        set(true),
        [quiet, passes],
        "a caller's own bound was written over, or the word of passes was left"
    );
    for (set, bounds) in [(None, false), (Some(""), false), (Some("60"), true)] {
        assert_eq!(
            bounded(set.map(OsStr::new)),
            bounds,
            "a bound's word holding {set:?} was read otherwise"
        );
    }
    // The ask ends five minutes past the build's bound, whoever set it.
    for (set, seconds) in [
        (None, 900),
        (Some(""), 900),
        (Some("60"), 360),
        (Some("1800"), 2100),
        // No count to the script, which takes digits alone, the
        // first of them above 0.
        (Some("soon"), 900),
        (Some("0"), 900),
        (Some("060"), 900),
        (Some("+60"), 900),
        (Some(" 60"), 900),
    ] {
        assert_eq!(
            limit(set.map(OsStr::new)),
            seconds,
            "an ask whose bound's word holds {set:?} was given other seconds"
        );
    }
    let program = |limited: Option<u64>| {
        let call = call("exit 0", Path::new("."), HEAD, false, limited);
        let mut words = vec![call.get_program().to_owned()];
        words.extend(call.get_args().take(4).map(ToOwned::to_owned));
        words
    };
    assert_eq!(
        program(Some(2100)),
        ["timeout", "-k", "5", "2100", "bash"],
        "a limited call wasn't bash under the program that ends it"
    );
    assert_eq!(
        program(None),
        ["bash", "-c", "exit 0", "merge-gate.sh", "--lists"],
        "a call with no limit wasn't bash with the script and its words"
    );
}

/// A stand-in for the script: it answers `--lists SHA` by the word in
/// the crate's `verdict` at that commit, as the script reads a file of
/// the crate's from the folder it runs in, and only of a commit that
/// holds origin's main where the checkout names one: of another it
/// judges nothing and ends 4, as the script does of main as it
/// fetched it.
const STAND_IN: &str = r#"usage="merge-gate: Name the commit by its whole sha: x"
[ "$1" = --lists ] || { echo "$usage" >&2; exit 1; }
main=$(git rev-parse -q --verify refs/remotes/origin/main) || main=
if [ -n "$main" ] && ! git merge-base --is-ancestor "$main" "$2"; then
  echo "merge-gate: $2 doesn't hold main as it is now, $main" >&2
  exit 4
fi
case "$(git show "$2:./verdict")" in
  yes) echo "merge-gate: $2 keeps the counts" ;;
  no) echo "verdict: no" >&2; echo "merge-gate: a count rose at $2" >&2; exit 1 ;;
  *) echo "merge-gate: judged nothing" >&2; exit 4 ;;
esac
"#;

/// A repository whose main holds the stand-in and the word `yes`, and
/// main's name.
fn stood(name: &str) -> (std::path::PathBuf, String) {
    let repo = scratch(name);
    fs::create_dir_all(repo.join("mycelium/scripts")).unwrap();
    fs::write(repo.join("mycelium/scripts/merge-gate.sh"), STAND_IN).unwrap();
    fs::write(repo.join("mycelium/verdict"), "yes\n").unwrap();
    git_in(&repo, &["add", "mycelium"]);
    let main = commit(&repo, "main");
    (repo, main)
}

#[test]
fn mains_copy_is_run_in_the_crates_folder_of_the_checkout() {
    let (repo, main) = stood("lists-here");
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
    let said = [
        here(&repo, &kept, &main, &files),
        here(&repo, &rose, &main, &files),
        here(&repo, &odd, &main, &files),
        // Over a main the script can't judge either, nothing is held.
        here(&repo, &lost, &lost, &files),
    ];
    // A checkout with no folder of the crate's runs nothing.
    git_in(&repo, &["checkout", "-q", &main]);
    fs::remove_dir_all(repo.join("mycelium")).unwrap();
    let bare = here(&repo, &rose, &main, &files);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        matches!(&said[0], Ok(Some(told)) if told.starts_with(&format!(
            "main's copy of mycelium/scripts/merge-gate.sh says of what {} lands as: \
             merge-gate: {kept} keeps the counts; ",
            short(&kept)
        ))),
        "a head main's copy says yes of wasn't told so: {:?}",
        said[0]
    );
    for (said, of) in said.iter().skip(1).zip([
        format!(
            "saying «merge-gate: a count rose at {rose}», and above it «verdict: no», where \
             it says yes of main"
        ),
        "(it ended 4, saying «merge-gate: judged nothing»), twice, where it says yes of main"
            .to_owned(),
    ]) {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(&of)),
            "a head that should be refused as «{of}» was: {said:?}"
        );
    }
    for (said, why) in [
        (&said[3], "judged nothing of what"),
        (&bare, "holds no mycelium/"),
    ] {
        assert!(
            matches!(said, Ok(Some(told)) if told.contains(why)
                && told.contains("are unjudged here and hold nothing")),
            "a script that says yes of neither the head nor main («{why}») held the head: \
             {said:?}"
        );
    }
}

#[test]
fn a_head_behind_main_is_asked_of_the_merge_it_lands_as() {
    let (repo, old) = stood("lists-behind");
    // Main moves a file beside the crate's; the head is cut from the
    // main before, so what it lands as is a merge no ref names.
    fs::write(repo.join("beside.txt"), "moved\n").unwrap();
    git_in(&repo, &["add", "beside.txt"]);
    let main = commit(&repo, "main moves");
    git_in(&repo, &["checkout", "-q", "-B", "head", &old]);
    fs::write(repo.join("mycelium/verdict"), "no\n").unwrap();
    git_in(&repo, &["add", "mycelium"]);
    let head = commit(&repo, "rises");
    git_in(&repo, &["checkout", "-q", &main]);
    let said = here(&repo, &head, &main, &change(&["mycelium/verdict"]));
    fs::remove_dir_all(&repo).unwrap();
    let why = said.expect_err("a head behind main that raises a count was let by");
    let at = why
        .find("a count rose at ")
        .expect("the refusal held no line of the script's");
    let asked: String = why[at + "a count rose at ".len()..]
        .chars()
        .take(40)
        .collect();
    assert!(
        asked.len() == 40 && asked.chars().all(|letter| letter.is_ascii_hexdigit()),
        "the script's line named no commit: {why}"
    );
    assert!(
        asked != head && asked != main,
        "the script was asked of the head or of main, not of what the head lands as: {why}"
    );
}

#[test]
fn a_head_asked_over_a_main_that_moved_is_told_so_and_judged_over_the_main_it_moved_to() {
    let (repo, read) = stood("lists-moved");
    // Main moves a file beside the crate's after `ready` read it, and
    // the script's fetch, stood in for here, names where it moved to.
    fs::write(repo.join("beside.txt"), "moved\n").unwrap();
    git_in(&repo, &["add", "beside.txt"]);
    let main = commit(&repo, "main moves");
    git_in(&repo, &["update-ref", "refs/remotes/origin/main", &main]);
    let head = |word: &str| {
        git_in(&repo, &["checkout", "-q", "-B", "head", &read]);
        fs::write(repo.join("mycelium/verdict"), format!("{word}\n")).unwrap();
        fs::write(repo.join("mycelium/change"), format!("{word}\n")).unwrap();
        git_in(&repo, &["add", "mycelium"]);
        commit(&repo, word)
    };
    let (rose, kept) = (head("no"), head("yes"));
    git_in(&repo, &["checkout", "-q", &main]);
    let files = change(&["mycelium/verdict"]);
    // Asked over the main read, each ends on the script's line of a
    // commit that doesn't hold main, as that main itself does; asked
    // over the main it moved to, as the weighing made again asks, each
    // is judged.
    let gone = [
        here(&repo, &rose, &read, &files),
        here(&repo, &kept, &read, &files),
    ];
    let judged = [
        here(&repo, &rose, &main, &files),
        here(&repo, &kept, &main, &files),
    ];
    // Main moved only from a main that the one fetched holds and is
    // past: not from itself, and not from one the fetched lies behind.
    let from_read = moved(&repo, &read);
    let from_itself = moved(&repo, &main);
    git_in(&repo, &["update-ref", "refs/remotes/origin/main", &read]);
    let from_ahead = moved(&repo, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        (from_read, from_itself, from_ahead),
        (Some(main.clone()), None, None),
        "main wasn't read as moved from the main before it alone"
    );
    let moved = format!(
        "on main as it was, {}, and main has since moved to {}, which the script judges by",
        short(&read),
        short(&main)
    );
    for gone in &gone {
        assert!(
            matches!(gone, Ok(Some(told)) if told.contains(&moved)
                && !told.contains("main's own")),
            "a head asked over a main that moved wasn't told that main moved: {gone:?}"
        );
    }
    assert!(
        judged[0]
            .as_ref()
            .is_err_and(|why| why.contains("a count rose at ")
                && why.contains("where it says yes of main itself")),
        "a head that raises a count wasn't refused over the main that main moved to: {:?}",
        judged[0]
    );
    assert!(
        matches!(&judged[1], Ok(Some(told)) if told.contains(" keeps the counts")),
        "a head that keeps the counts wasn't told so over the main that main moved to: {:?}",
        judged[1]
    );
}
