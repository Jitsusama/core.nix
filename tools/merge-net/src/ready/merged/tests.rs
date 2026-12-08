//! What `ready` weighs at the merge, case by case: what a head lands
//! as, what is built there and what each way a build ends is said as.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

use super::*;
use crate::tests::git_in;

/// A repository whose main holds `first`, with a branch `head` cut
/// there, and what the commit of each is.
fn repo(name: &str) -> (PathBuf, String) {
    let repo = std::env::temp_dir().join(format!("merge-net-merged-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    fs::create_dir_all(&repo).unwrap();
    git_in(&repo, &["init", "-q", "-b", "main"]);
    let first = add(&repo, "first", "first\n");
    git_in(&repo, &["branch", "head"]);
    (repo, first)
}

/// Commits `words` as `file` on the branch checked out, and gives
/// the commit.
pub(in crate::ready) fn add(repo: &Path, file: &str, words: &str) -> String {
    fs::write(repo.join(file), words).unwrap();
    git_in(repo, &["add", file]);
    git_in(repo, &["commit", "-qm", file]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// A main that gained `on_main` and a head, cut before it, that
/// gained `on_head`: the repository, main's commit and the head's.
pub(in crate::ready) fn apart(
    name: &str,
    on_main: (&str, &str),
    on_head: (&str, &str),
) -> (PathBuf, String, String) {
    let (repo, _) = repo(name);
    let main = add(&repo, on_main.0, on_main.1);
    git_in(&repo, &["checkout", "-q", "head"]);
    let head = add(&repo, on_head.0, on_head.1);
    (repo, main, head)
}

/// Each build asked for: its commit and its checks.
type Asked = Vec<(String, Vec<String>)>;

/// What `weighed_by` answers for `head` on `main`, with each build
/// it asked for of what the head lands as, `build` answering each.
/// Main's own build, asked once that fails, passes.
fn weighed_with(
    repo: &Path,
    head: &str,
    main: &str,
    build: &Result<(), String>,
) -> (Result<(), String>, Asked) {
    let asked = RefCell::new(Vec::new());
    let weighed = weighed_by(repo, head, main, &[], &|lands, checks| {
        if lands == main {
            return Ok(());
        }
        let checks = checks.iter().map(|check| (*check).to_owned()).collect();
        asked.borrow_mut().push((lands.to_owned(), checks));
        build.clone().map_err(|said| Unbuilt {
            said,
            ended: Ended::Itself,
        })
    });
    (weighed.map(drop), asked.into_inner())
}

#[test]
fn a_head_behind_main_is_weighed_at_the_merge_of_the_two() {
    // On 7 December two changes each under the held count of
    // repeated lines merged over it together: each was weighed at
    // its own tree, which lacked the other's lines.
    let (repo, main, head) = apart("behind", ("m", "main's\n"), ("h", "the head's\n"));
    let (weighed, asked) = weighed_with(&repo, &head, &main, &Ok(()));
    assert_eq!(weighed, Ok(()), "a merge whose checks pass was refused");
    let [(lands, checks)] = asked.as_slice() else {
        panic!("the checks were built other than once: {asked:?}");
    };
    assert!(
        checks.contains(&"no-change-raises-a-held-count".to_owned()),
        "the held counts weren't among the checks built: {checks:?}"
    );
    assert_eq!(
        git_in(&repo, &["ls-tree", "--name-only", lands]),
        "first\nh\nm",
        "the checks weren't built at a tree holding both sides"
    );
    assert_eq!(
        git_in(&repo, &["rev-list", "--parents", "-1", lands]),
        format!("{lands} {main} {head}"),
        "what was built isn't main with the head merged into it"
    );
    assert_eq!(
        git_in(&repo, &["show", "-s", "--format=%an %at %cn %ct", lands]),
        "merge-net 946684800 merge-net 946684800",
        "the merge is written as made by another, or at another time, at each ask"
    );
    assert_eq!(
        lands_as(&repo, &main, &head).as_ref(),
        Ok(lands),
        "asked of again, the same merge was written as another commit"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_merge_whose_checks_fail_refuses_the_head_with_what_nix_said() {
    let (repo, main, head) = apart("fails", ("m", "main's\n"), ("h", "the head's\n"));
    let why = "duplicated-lines: 10753 now, held at 10750";
    let (weighed, _) = weighed_with(&repo, &head, &main, &Err(why.to_owned()));
    let said = weighed.expect_err("a merge whose checks fail passed");
    let (first, last) = said.split_once('\n').unwrap_or((&said, ""));
    assert!(
        first.contains(&format!(
            "{} merged into origin's main, {}, lands as: {why}",
            short(&head),
            short(&main)
        )),
        "the refusal doesn't name the merge and what nix said: {said}"
    );
    // lock-follows keeps only the last line of what ready said.
    assert!(
        last.starts_with(&format!("{} can't merge as it stands: ", short(&head)))
            && last.contains("failed, take origin/main in, mend it there and ask again;")
            && last.ends_with("where nix itself failed, ask again once it builds"),
        "the refusal's last line doesn't say what to do on its own: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_head_that_holds_main_is_weighed_as_itself() {
    // Its merge is its own tree, which its gate built the checks at.
    let (repo, main) = repo("on-main");
    git_in(&repo, &["checkout", "-q", "head"]);
    let head = add(&repo, "h", "the head's\n");
    let (weighed, asked) = weighed_with(&repo, &head, &main, &Err("red".to_owned()));
    assert_eq!(
        asked.iter().map(|(lands, _)| lands).collect::<Vec<_>>(),
        [&head],
        "a head on main was weighed at another commit than itself"
    );
    let said = weighed.expect_err("a head whose checks fail passed");
    assert!(
        said.contains(&format!("at what {} lands as: red\n", short(&head)))
            && said.contains("failed, mend it and ask again;"),
        "a head on main was told to take main in, or wasn't named: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_head_that_conflicts_with_main_is_refused_and_nothing_is_built() {
    let (repo, main, head) = apart("conflicts", ("first", "main's\n"), ("first", "its\n"));
    let (weighed, asked) = weighed_with(&repo, &head, &main, &Ok(()));
    assert_eq!(
        asked,
        Vec::new(),
        "checks were built for a merge that can't be made"
    );
    let said = weighed.expect_err("a head that conflicts with main passed");
    assert!(
        said.contains("conflicts in first, so it can't merge as it stands: take origin/main in"),
        "the refusal doesn't say the two conflict, or in which file: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_conflict_in_many_files_names_the_first_few_and_counts_the_rest() {
    // The refusal is one line, which five paths would bury.
    let (repo, _) = repo("conflicts-many");
    let files = ["a", "b", "c", "d", "e"];
    let mut main = String::new();
    for file in files {
        main = add(&repo, file, "main's\n");
    }
    git_in(&repo, &["checkout", "-q", "head"]);
    let mut head = String::new();
    for file in files {
        head = add(&repo, file, "its\n");
    }
    let said = lands_as(&repo, &main, &head).expect_err("a merge that conflicts was written");
    assert!(
        said.contains("conflicts in a, b, c and 2 more, so it can't merge as it stands"),
        "a conflict in five files doesn't name three and count two: {said}"
    );
    assert_eq!(
        said.lines().count(),
        1,
        "a conflict's refusal runs past one line: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_conflict_names_each_path_from_the_top_as_the_repository_holds_it() {
    // git names a path from the folder it is asked in, and quotes one
    // holding a byte it won't print: asked in `folder`, these read
    // `inner`, `../gone` and `"../odd\033[2Jname"`.
    let (repo, _) = repo("conflicts-named");
    let odd = "odd\x1b[2Jname";
    fs::create_dir_all(repo.join("folder")).unwrap();
    for file in ["folder/inner", "gone", odd] {
        add(&repo, file, "first\n");
    }
    git_in(&repo, &["branch", "-f", "head"]);
    let mut main = String::new();
    for file in ["folder/inner", "gone", odd] {
        main = add(&repo, file, "main's\n");
    }
    git_in(&repo, &["checkout", "-q", "head"]);
    add(&repo, "folder/inner", "its\n");
    add(&repo, odd, "its\n");
    // One side deleting what the other changed conflicts too.
    git_in(&repo, &["rm", "-q", "gone"]);
    git_in(&repo, &["commit", "-qm", "gone"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    let said = lands_as(&repo.join("folder"), &main, &head)
        .expect_err("a merge that conflicts was written");
    assert!(
        said.contains("conflicts in folder/inner, gone, odd [2Jname, so it can't merge"),
        "a path isn't named from the top, or one deleted or holding an escape isn't named \
         plainly: {said:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn what_git_says_after_the_names_is_never_read_as_one() {
    assert_eq!(
        conflicting("0123abcd\0\x001\0first\0CONFLICT (contents)\0Merge conflict in first\n\0"),
        "",
        "words git says after the names' end were read as conflicting files"
    );
    assert_eq!(
        conflicting("0123abcd\0a\0b\0c\0d\0\x001\0a\0Auto-merging\0"),
        " in a, b, c, d",
        "one file past the few named was counted, which names it no shorter"
    );
    let long = "n".repeat(NAME_AT_MOST + 40);
    assert_eq!(
        conflicting(&format!("0123abcd\0{long}\0\0")),
        format!(" in {}...", "n".repeat(NAME_AT_MOST)),
        "a name past what the refusal says of one wasn't cut there"
    );
}

#[test]
fn a_commit_git_doesnt_hold_is_said_and_nothing_is_built() {
    let (repo, main) = repo("unheld");
    let gone = "0123456789abcdef0123456789abcdef01234567";
    let (weighed, asked) = weighed_with(&repo, gone, &main, &Ok(()));
    assert_eq!(asked, Vec::new(), "checks were built at no commit");
    let said = weighed.expect_err("a head git doesn't hold passed");
    assert!(
        said.contains("rev-parse --verify") && said.contains(gone),
        "the refusal doesn't say what git couldn't read: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn the_merge_is_written_unsigned_where_every_commit_is_to_be_signed() {
    // A key asked for here would hold ready on a prompt.
    let (repo, main, head) = apart("unsigned", ("m", "main's\n"), ("h", "the head's\n"));
    git_in(&repo, &["config", "commit.gpgsign", "true"]);
    git_in(&repo, &["config", "gpg.program", "/nonexistent/gpg"]);
    let lands = lands_as(&repo, &main, &head);
    assert!(
        lands.as_ref().is_ok_and(|lands| *lands != head),
        "the merge wasn't written where commits are signed: {lands:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn each_check_is_asked_of_the_checkouts_own_flake_at_the_commit() {
    assert_eq!(
        build_args("/a/checkout", "abc", &["one", "two"]),
        [
            "build",
            "--no-link",
            "git+file:///a/checkout?rev=abc#checks.x86_64-linux.one",
            "git+file:///a/checkout?rev=abc#checks.x86_64-linux.two",
        ],
        "nix is asked for other than each check at the commit"
    );
}

#[test]
fn the_list_names_each_check_and_no_comment() {
    assert_eq!(
        named_in("# What is built.\n\n  one  \n#two\nthree\n"),
        ["one", "three"],
        "a blank line or a comment was read as a check, or a check wasn't"
    );
    let checks = checks();
    assert!(
        checks.len() >= 5 && checks.contains(&"every-long-file-says-why"),
        "the list built into the program reads as other than its checks: {checks:?}"
    );
}

/// A shell that runs `script` in nix's place, with what nix would
/// be given after it.
pub(in crate::ready) fn stand_in(script: &str) -> Command {
    let mut shell = Command::new("sh");
    shell.args(["-c", script, "nix"]);
    shell
}

#[test]
fn only_a_machine_that_builds_the_checks_system_weighs() {
    // A Mac's nix has no builder for them unless one is lent, and
    // every head asked of there would be refused for it.
    assert_eq!(
        built_elsewhere("linux", "x86_64"),
        None,
        "a machine that builds the checks' system weighs nothing"
    );
    for (os, arch) in [("macos", "aarch64"), ("linux", "aarch64")] {
        let unweighed = built_elsewhere(os, arch).unwrap_or_default();
        assert!(
            unweighed.contains(&format!("this machine is {arch}-{os}, so the net")),
            "a machine of {arch}-{os} builds checks it can't, or doesn't say: {unweighed}"
        );
    }
}

/// What nix says of a flake that lacks the check `named`.
pub(super) fn lacking(named: &str) -> String {
    format!(
        "error: flake 'git+file:///a/checkout?rev=abc' does not provide attribute \
         'packages.x86_64-linux.checks.x86_64-linux.{named}', \
         'legacyPackages.x86_64-linux.checks.x86_64-linux.{named}' or \
         'checks.x86_64-linux.{named}'"
    )
}

#[test]
fn a_check_the_merge_doesnt_have_is_left_out_and_the_rest_built() {
    // A change that renames or drops a listed check is asked of by
    // the program main builds, whose list still names it.
    let kept = std::env::temp_dir().join(format!("merge-net-lacks-{}", std::process::id()));
    let script = format!(
        "echo \"$*\" >> {}; case \"$*\" in *linux.two*) echo \"{}\" >&2; exit 1;; esac",
        kept.display(),
        lacking("two")
    );
    let _ = fs::remove_file(&kept);
    let built = built(
        &|_| stand_in(&script),
        "/a/checkout",
        "abc",
        &["one", "two", "three"],
    );
    let asked = fs::read_to_string(&kept).unwrap_or_default();
    let _ = fs::remove_file(&kept);
    assert_eq!(built, Ok(()), "a merge lacking one check was refused");
    let asked: Vec<&str> = asked.lines().collect();
    let [whole, rest] = asked.as_slice() else {
        panic!("nix was asked other than twice: {asked:?}");
    };
    assert!(
        whole.contains("linux.two") && whole.contains("linux.three"),
        "the first ask left a check out: {whole}"
    );
    assert_eq!(
        *rest,
        "build --no-link git+file:///a/checkout?rev=abc#checks.x86_64-linux.one \
         git+file:///a/checkout?rev=abc#checks.x86_64-linux.three",
        "the second ask isn't for each check the merge has"
    );
}

#[test]
fn a_merge_with_none_of_the_checks_passes_and_another_lack_refuses() {
    // nix's words for it aren't always the last it says.
    let lacks_it = format!(
        "echo \"{}\" >&2; echo 'warning: the tree is dirty' >&2; exit 1",
        lacking("one")
    );
    assert_eq!(
        built(&|_| stand_in(&lacks_it), "/a/checkout", "abc", &["one"]),
        Ok(()),
        "a merge that has none of the checks was refused"
    );
    // A name the list doesn't hold, or one a listed name begins,
    // is some other fault of the flake's.
    for other in ["one-more", "an-one"] {
        let script = format!("echo \"{}\" >&2; exit 1", lacking(other));
        let said = built(&|_| stand_in(&script), "/a/checkout", "abc", &["one"])
            .expect_err("a flake lacking something else passed")
            .said;
        assert!(
            said.starts_with("exit status: 1, saying:\nerror: flake "),
            "a flake lacking {other} isn't refused with what nix said: {said}"
        );
    }
    assert!(
        !lacks("error: checks.x86_64-linux.one failed", "one")
            && !lacks(&lacking("one").replace("does not provide", "lacks"), "one"),
        "words that aren't nix's for a missing check were read as them"
    );
}

#[test]
fn a_failed_checks_own_words_arent_read_as_nixs_for_a_lack() {
    // A check that fails echoes its log, which the tree's text
    // writes: nix's sentence in it read the check as missing, and
    // the head it failed at passed.
    // However little it is indented: the lone space holds off a
    // reading that trims the line first, and the mark with no indent
    // one that looks for nix's sentence anywhere in the line.
    for before in ["       > ", " ", "> "] {
        let script = format!(
            "echo \"error: Cannot build '/nix/store/abc-one.drv'.\" >&2; \
             echo \"{before}{}\" >&2; exit 1",
            lacking("one")
        );
        let said = built(&|_| stand_in(&script), "/a/checkout", "abc", &["one"])
            .expect_err("a check that failed, echoing nix's words for a lack, passed")
            .said;
        assert!(
            said.starts_with("exit status: 1, saying:\nerror: Cannot build "),
            "the failure, echoed after {before:?}, isn't refused with what nix said: {said}"
        );
    }
}

#[test]
fn a_head_that_passes_is_built_once_and_main_not_at_all() {
    // Main's build is the price of a refusal alone.
    let (repo, main, head) = apart("passes-once", ("m", "main's\n"), ("h", "the head's\n"));
    let asked = RefCell::new(Vec::new());
    let weighed = weighed_by(&repo, &head, &main, &[], &|lands, _| {
        asked.borrow_mut().push(lands.to_owned());
        Ok(())
    });
    let asked = asked.into_inner();
    assert!(
        weighed.is_ok() && asked.len() == 1 && asked[0] != main,
        "a head that passes was refused, or main was built for it: {weighed:?}, {asked:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_build_stopped_at_its_limit_isnt_built_again_at_main() {
    // Main was built after every failure, so a build stopped at its
    // fifteen minutes was followed by a second fifteen at main, and the
    // head then told that main fails the checks too.
    let (repo, main, head) = apart("stopped", ("m", "main's\n"), ("h", "the head's\n"));
    let asked = RefCell::new(Vec::new());
    let weighed = weighed_by(&repo, &head, &main, &[], &|lands, _| {
        asked.borrow_mut().push(lands.to_owned());
        built(&|_| stand_in("exit 124"), "/a", lands, &["one"])
    });
    let said = weighed.expect_err("a merge whose build was stopped passed");
    let asked = asked.into_inner();
    assert!(
        asked.len() == 1 && !said.contains("either"),
        "a build stopped at its limit was followed by one at main, or main was said to \
         fail too: {asked:?}, {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

/// What `weighed_by` answers a head whose own build runs `at_merge`
/// in nix's place and main's `at_main`, with how many builds it asked.
fn weighed_running(name: &str, at_merge: &str, at_main: &str) -> (String, usize, String) {
    let (repo, main, head) = apart(name, ("m", "main's\n"), ("h", "the head's\n"));
    let asked = RefCell::new(0);
    let weighed = weighed_by(&repo, &head, &main, &[], &|lands, _| {
        *asked.borrow_mut() += 1;
        let script = if lands == main { at_main } else { at_merge };
        built(&|_| stand_in(script), "/a", lands, &["one"])
    });
    fs::remove_dir_all(&repo).unwrap();
    let said = weighed.expect_err("a merge whose checks weren't built passed");
    (said, asked.into_inner(), short(&main).to_owned())
}

#[test]
fn a_main_whose_build_is_stopped_isnt_said_to_fail_the_checks() {
    // The head's own build failed by itself, so main was built, and
    // stopped at its limit there: the last line said main fails them
    // and every head behind it waits, for what was a slow machine.
    let (said, asked, main) = weighed_running("main-stopped", "exit 1", "exit 124");
    let last = said.lines().last().unwrap_or_default();
    assert!(
        asked == 2
            && last.ends_with(&format!(
                "Whether origin's main, {main}, builds them isn't known: its build there \
                 didn't end by itself"
            )),
        "a main whose build was stopped is said to fail the checks: {said}"
    );
    // The head failed by itself all the same, and the last line is
    // all some readers keep.
    assert!(
        last.contains(
            "can't merge as it stands: where one of the checks failed, take origin/main in, \
             mend it there and ask again;"
        ),
        "the last line lost the head's own way out: {said}"
    );
}

#[test]
fn a_nix_that_timeout_couldnt_run_or_a_signal_ended_says_nothing_of_main() {
    // Under `timeout` a nix that isn't there ends 127, one that can't
    // be run 126, and a `timeout` that fails itself 125; a signal
    // leaves no code at all. Each read as nix failing by itself, so
    // main was built and said to fail the checks.
    let unrun = "can't merge as it stands: nix didn't run here, so nothing is known of the \
                 checks; ask again once it does";
    let killed = "can't merge as it stands: the build was ended by a signal, so nothing is \
                  known of the checks; ask again";
    let ends = [
        ("exit 125", unrun),
        ("exit 126", unrun),
        ("exit 127", unrun),
        ("kill -9 $$", killed),
    ];
    for (index, (script, way_out)) in ends.into_iter().enumerate() {
        let (said, asked, _) = weighed_running(&format!("no-word-{index}"), script, "exit 1");
        let last = said.lines().last().unwrap_or_default();
        assert!(
            asked == 1 && last.ends_with(way_out),
            "a build that ended by `{script}` was followed by one at main, or its last \
             line doesn't say how it ended: {said}"
        );
    }
}

#[test]
fn a_build_stopped_at_its_limit_says_so_on_the_last_line() {
    // The last line is all some readers keep, and it offered a failed
    // check or a failed nix, neither of which a build cut short is.
    let (said, _, _) = weighed_running("stopped-last", "exit 124", "exit 0");
    let last = said.lines().last().unwrap_or_default();
    assert!(
        last.ends_with(
            "can't merge as it stands: the build was stopped at its limit, so nothing is \
             known of the checks; ask again, and where it is stopped again look in what it \
             said for a check that doesn't end at this head"
        ),
        "the last line doesn't say the build was stopped: {said}"
    );
}

#[test]
fn a_nix_that_doesnt_run_isnt_asked_for_again_at_main() {
    // What didn't run for the merge doesn't run for main, and the
    // refusal then said main fails the checks.
    let (repo, main, head) = apart("unrun", ("m", "main's\n"), ("h", "the head's\n"));
    let asked = RefCell::new(0);
    let weighed = weighed_by(&repo, &head, &main, &[], &|lands, _| {
        *asked.borrow_mut() += 1;
        built(&|_| Command::new("/nonexistent/nix"), "/a", lands, &["one"])
    });
    fs::remove_dir_all(&repo).unwrap();
    let said = weighed.expect_err("a merge nothing built passed");
    let last = said.lines().last().unwrap_or_default();
    assert!(
        asked.into_inner() == 1
            && last.ends_with(
                "can't merge as it stands: nix didn't run here, so nothing is known of the \
                 checks; ask again once it does"
            ),
        "a nix that didn't run was asked for again at main, or isn't said: {said}"
    );
}

#[test]
fn what_a_build_said_is_quoted_with_no_mark_a_terminal_obeys() {
    // A check's log is written by the tree's text, and quoted as it
    // came it reached the terminal of whoever asked.
    // The last mark is one past ASCII: a terminal reads it as it does
    // an escape and a bracket.
    let script = "printf 'one\\033[2Jtwo\\rthree\\tfour\\302\\233five\\n' >&2; exit 1";
    let said = built(&|_| stand_in(script), "/a", "abc", &["one"])
        .expect_err("a build that failed passed")
        .said;
    assert_eq!(
        said, "exit status: 1, saying:\none [2Jtwo three four five",
        "what the build said is quoted with marks a terminal obeys"
    );
}

#[test]
fn a_main_that_fails_them_together_and_none_alone_is_quoted_and_said_as_unknown() {
    // The refusal said main fails them with none of what main's build
    // said, so its reader couldn't tell a check failing there from nix
    // failing on the machine. Here a builder fails at main with the
    // checks together, and each alone passes.
    let (repo, main, head) = apart("main-quoted", ("m", "main's\n"), ("h", "the head's\n"));
    let asked = RefCell::new(Vec::new());
    let weighed = weighed_by(&repo, &head, &main, &[], &|lands, checks| {
        asked.borrow_mut().push((lands == main, checks.len()));
        let script = if lands == main && checks.len() == 1 {
            "exit 0"
        } else if lands == main {
            "printf \"error: Cannot build '/nix/store/a.drv'.\n  Reason: builder failed with \
             exit code 1.\n  > main's own words\n\" >&2; exit 1"
        } else {
            "echo at the merge >&2; exit 1"
        };
        built(&|_| stand_in(script), "/a", lands, &["one"])
    });
    let said = weighed.expect_err("a merge whose checks fail passed");
    let all = checks().len();
    let mut each = vec![(false, all), (true, all), (true, all)];
    each.extend(vec![(true, 1); all]);
    assert_eq!(
        asked.into_inner(),
        each,
        "the merge, where nix failed of itself, wasn't asked once for the checks, then \
         main twice for them, a builder failing there, then for each alone"
    );
    assert!(
        said.contains(&format!(
            "lands as: exit status: 1, saying:\nat the merge\nand they weren't built at \
             origin's main, {}, either: exit status: 1, saying:\nerror: Cannot build",
            short(&main)
        )) && said.contains("\n  > main's own words\n")
            && said.ends_with("isn't known: they failed there together, and none alone"),
        "the refusal doesn't say what main's build said, after the merge's, and that \
         no check was found to fail alone there: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn what_an_earlier_pass_named_is_built_at_the_merge_beside_the_rest_once_each() {
    // A pass main's moves left stale sent its head to take main in and
    // run everything again: the checks it named are built here instead,
    // at what the head lands as, and at main once that fails.
    let (repo, main, head) = apart("also", ("m", "main's\n"), ("h", "the head's\n"));
    let also = [
        "a-crates-own".to_owned(),
        "every-long-file-says-why".to_owned(),
    ];
    let asked = RefCell::new(Vec::new());
    let weighed = weighed_by(&repo, &head, &main, &also, &|lands, checks| {
        asked.borrow_mut().push((lands == main, checks.join(" ")));
        Err(Unbuilt {
            said: "a-crates-own failed".to_owned(),
            ended: Ended::Itself,
        })
    });
    let said = weighed.expect_err("a merge whose named check fails passed");
    let listed = [checks(), vec!["a-crates-own"]].concat().join(" ");
    assert_eq!(
        asked.into_inner(),
        [(false, listed.clone()), (true, listed)],
        "what an earlier pass named wasn't built beside the whole tree's checks, each \
         once, at the merge and then at main"
    );
    assert!(
        said.starts_with(
            "the checks that judge the whole tree, and those this change's earlier pass \
             named or main has added since, weren't built at what "
        ),
        "the refusal doesn't say whose checks weren't built: {said}"
    );
    let gated = "; or take origin/main in and gate that head, which is weighed without what \
                 the earlier pass named";
    let plain = weighed_by(&repo, &head, &main, &[], &|_, _| {
        Err(Unbuilt {
            said: "one failed".to_owned(),
            ended: Ended::Itself,
        })
    });
    assert_eq!(
        (
            said.ends_with(gated),
            plain.is_err_and(|said| said.contains(gated))
        ),
        (true, false),
        "a head refused for what its earlier pass named isn't told the way round them as \
         its last word, or one with no such pass is: {said}"
    );
    // A head that holds main has nothing to take in.
    git_in(&repo, &["merge", "-q", "--no-edit", "main"]);
    let on_main = git_in(&repo, &["rev-parse", "HEAD"]);
    let said = weighed_by(&repo, &on_main, &main, &also, &|_, _| {
        Err(Unbuilt {
            said: "a-crates-own failed".to_owned(),
            ended: Ended::Stopped,
        })
    })
    .expect_err("a head on main whose named check was stopped passed");
    assert!(
        said.ends_with(
            "; or run changed-checks at this head, which is then weighed without what the \
             earlier pass named"
        ) && !said.contains("take origin/main in"),
        "a head on main refused for what its earlier pass named was told to take main in: \
         {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn the_check_that_holds_the_list_is_on_it() {
    // It judges the whole tree as the rest do: one change renaming a
    // check and another adding its old name to the list each pass it.
    let checks = checks();
    assert!(
        checks.contains(&"every-check-weighed-at-the-merge-exists"),
        "the check that holds the list to the flake's checks isn't built at the merge: \
         {checks:?}"
    );
}

#[test]
fn a_build_is_allowed_what_its_count_of_checks_needs() {
    // 7 December: 387 checks named by a change to the terminal kit
    // weren't built in the fifteen minutes six are given.
    let allowed: Vec<u64> = [0, 6, 100, 101, 387, 400, 401, usize::MAX]
        .into_iter()
        .map(within)
        .collect();
    assert_eq!(
        allowed,
        [900, 900, 900, 909, 3483, 3600, 3600, 3600],
        "a build's limit isn't fifteen minutes at the least, nine seconds a check, and an \
         hour at the most"
    );
}

#[test]
fn nix_is_run_in_the_foreground_and_stopped_at_its_limit() {
    let nix = bounded(2322);
    let given: Vec<_> = nix.get_args().map(|word| word.to_string_lossy()).collect();
    assert_eq!(
        (
            nix.get_program().to_string_lossy().as_ref(),
            given.as_slice()
        ),
        (
            "timeout",
            ["--foreground", "-k", "10", "2322", "nix"]
                .map(Into::into)
                .as_slice()
        ),
        "nix isn't run under its limit, or a Ctrl-C at ready's terminal can't reach it"
    );
}

#[test]
fn a_build_killed_past_its_limit_says_so() {
    // One that doesn't end at the limit is killed ten seconds on,
    // and that ends otherwise than one that did.
    let said = built(&|_| stand_in("exit 137"), "/a", "abc", &["one"])
        .expect_err("a build that was killed passed")
        .said;
    assert!(
        said.starts_with("stopped, not done within 900 seconds"),
        "a build killed past its limit isn't said to be stopped: {said}"
    );
}

#[test]
fn a_build_stopped_for_taking_too_long_says_so() {
    let said = built(
        &|_| stand_in("echo waiting >&2; exit 124"),
        "/a",
        "abc",
        &["one"],
    )
    .expect_err("a build that was stopped passed")
    .said;
    assert_eq!(
        said, "stopped, not done within 900 seconds, saying:\nwaiting",
        "a build stopped at its limit isn't said to be"
    );
}

#[test]
fn a_build_that_fails_says_how_it_ended_and_its_last_lines() {
    let script = "echo \"$@\" >&2; i=0; while [ $i -lt 40 ]; do echo \"line $i\" >&2; \
                  i=$((i+1)); done; exit 3";
    let built = built(&|_| stand_in(script), "/a/checkout", "abc", &["one"]);
    let said = built.expect_err("a build that failed passed").said;
    assert!(
        said.starts_with("exit status: 3, saying:\nline 25\n") && said.ends_with("\nline 39"),
        "the failure doesn't say how the build ended, then its last fifteen lines: {said}"
    );
}

#[test]
fn a_build_is_given_each_check_and_passes_where_it_does() {
    let script = "[ \"$*\" = 'build --no-link \
                  git+file:///a/checkout?rev=abc#checks.x86_64-linux.one' ]";
    assert_eq!(
        built(&|_| stand_in(script), "/a/checkout", "abc", &["one"]),
        Ok(()),
        "a build that passed was refused, or was given other than the check"
    );
    let nix = |_| Command::new("/nonexistent/nix");
    let said = built(&nix, "/a/checkout", "abc", &["one"])
        .expect_err("a program that isn't there passed")
        .said;
    assert!(
        said.starts_with("/nonexistent/nix didn't run: "),
        "a program that didn't run isn't said to: {said}"
    );
}
