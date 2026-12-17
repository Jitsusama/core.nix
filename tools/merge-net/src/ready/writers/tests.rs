//! The cases of the writers' gate's pass: which heads are asked for
//! one, what a folder must hold to be one, and what a head is told.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;

/// A head's whole name, as `ready` is asked of it.
const HEAD: &str = "19d3faf735635eaed94dbe97c44b0450d4a92668";

/// The log's line of a run at `head` with `tip` laid over it, as the
/// gate writes it.
pub(super) fn line(head: &str, tip: &str) -> String {
    format!(
        "head {head} base 414af48a954e7b837326d3226147aac810f8873b tip {tip} targets under /b\n"
    )
}

/// What a run that ended `rc` left, its log holding `log` and closed
/// by that end, as the gate closes it.
pub(super) fn left(rc: &str, log: &str) -> Left {
    Left {
        log: Some(format!(
            "2026-12-12T13:00:00Z\n{log}the tests passed\nseconds=612\n{rc}\n"
        )),
    }
}

/// A change to each of `files`.
pub(super) fn change(files: &[&str]) -> Vec<String> {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// A folder of this case's own, named for `case`, emptied.
pub(super) fn folder(case: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-writers-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the case's folder wasn't made");
    folder
}

/// No copy of the file asked for, for a case whose log names none.
fn no_copies(_: &str) -> Vec<String> {
    Vec::new()
}

/// A repository of this case's own, named for `case`, and what lays a
/// copy of `file` on the line it stands on, as a commit of its own,
/// and gives the id git reads of that copy.
fn kept(case: &str, file: &'static str) -> (PathBuf, impl Fn(&str) -> String) {
    use crate::tests::{commit, git_in, scratch};
    let repo = scratch(case);
    let path = repo.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let within = repo.clone();
    let copy = move |words: &str| {
        fs::write(&path, words).unwrap();
        git_in(&within, &["add", "mycelium"]);
        let at = commit(&within, words);
        crate::git_at(&within, &["rev-parse", &format!("{at}:{file}")]).unwrap()
    };
    (repo, copy)
}

/// A head cut from where `repo` stands that moves nothing of the
/// crate's, the line it was cut from stood on again after.
fn head_cut(repo: &Path) -> String {
    use crate::tests::{commit, git_in};
    git_in(repo, &["checkout", "-q", "-b", "topic"]);
    fs::write(repo.join("w"), "").unwrap();
    git_in(repo, &["add", "w"]);
    let head = commit(repo, "topic");
    git_in(repo, &["checkout", "-q", "-"]);
    head
}

#[test]
fn only_a_change_under_the_crates_folder_is_asked_for_its_writers_gate() {
    assert!(
        asked_of(&change(&["docs/net.md", "mycelium/src/main.rs"])),
        "a change to a file under mycelium/ wasn't asked for the writers' gate"
    );
    assert!(
        !asked_of(&change(&["modules/mycelium/checks.nix", "mycelium.md"])),
        "a change to the module's folder, or to a file named like the crate's, was asked \
         for the writers' gate"
    );
}

#[test]
fn a_run_at_the_head_that_ended_zero_with_no_tip_is_its_pass() {
    assert_eq!(
        passed(HEAD, &left("rc=0", &line(HEAD, "none")), &[]),
        Ok(false),
        "a run at the head, ended 0 with no tip, wasn't its pass, or was said to name \
         the gate's copy"
    );
}

#[test]
fn a_log_whose_run_has_not_ended_zero_is_no_pass() {
    let log = |end: &str| Left {
        log: Some(format!("{}the tests ran\n{end}", line(HEAD, "none"))),
    };
    assert_eq!(
        passed(HEAD, &log("seconds=40\nrc=1\n"), &[]),
        Err("its log ends this head's own run with rc=1, not rc=0".to_owned()),
        "a run that ended 1 read as a pass"
    );
    assert_eq!(
        passed(HEAD, &log(""), &[]),
        Err(
            "its log holds no line `rc=N`, which the gate writes last, so this head's \
             own run is still going or was stopped"
                .to_owned()
        ),
        "a run with no end written read as a pass"
    );
}

#[test]
fn a_runs_end_is_the_last_line_of_its_log_that_says_one() {
    let log = |end: &str| Left {
        log: Some(format!("{}a case printed\nrc=1\n{end}", line(HEAD, "none"))),
    };
    assert_eq!(
        passed(
            HEAD,
            &log("seconds=40\n  rc=0  \nthe folder was carried home\n"),
            &[]
        ),
        Ok(false),
        "a run that ended 0 was refused for an earlier line of its log, for spaces \
         round its end, or for a line written after it"
    );
    assert!(
        passed(HEAD, &log("rc=0\nrc=2\n"), &[]).is_err(),
        "a log whose last end says 2 passed on an earlier one"
    );
}

#[test]
fn a_log_of_another_head_or_of_none_is_no_pass() {
    let other = "7a1ace7d1d180e51337cd99888cadedd741d3c3a";
    assert_eq!(
        passed(HEAD, &left("rc=0", &line(other, "none")), &[]),
        Err("its log is a run's at 7a1ace7d1d18, another head".to_owned()),
        "a run at another head read as this one's pass"
    );
    assert_eq!(
        passed(HEAD, &left("rc=0", &line(&HEAD[..12], "none")), &[]),
        Err("its log is a run's at 19d3faf73563, another head".to_owned()),
        "a log naming the head by its first letters read as naming it whole"
    );
    assert_eq!(
        passed(HEAD, &left("rc=0", ""), &[]),
        Err(
            "its log holds no line that reads `head SHA base SHA tip none`, as the \
             gate writes once its head is laid"
                .to_owned()
        ),
        "a log that names no head read as a pass"
    );
    assert_eq!(
        passed(HEAD, &Left::default(), &[]),
        Err("it holds no gate-19d3faf7.log".to_owned()),
        "a folder with no log for the head read as a pass"
    );
}

#[test]
fn a_run_with_a_tip_laid_over_the_head_is_no_pass_of_the_head() {
    let tip = "942918abbf04170e02c6a40fdb30e2c9ae971917";
    assert_eq!(
        passed(HEAD, &left("rc=0", &line(HEAD, tip)), &[]),
        Err(
            "its run laid the tip 942918abbf04 over the head, so it judged that tip and \
             not the head as itself"
                .to_owned()
        ),
        "a run that judged a tip read as the head's own pass"
    );
}

#[test]
fn a_log_the_harnesss_gate_left_is_no_pass_of_the_writers() {
    let harnesss = Left {
        log: Some(format!(
            "head {HEAD} base 414af48a954e7b837326d3226147aac810f8873b tip none\nthe folder \
             harness, judged as 9c1e against 9c1e\nrc=0\n"
        )),
    };
    let said = passed(HEAD, &harnesss, &no_copies(PROGRAM));
    assert!(
        said.as_ref()
            .is_err_and(|why| why.contains("so it is that gate's run and not the writers'")),
        "the harness's gate's log read as the writers' gate's pass: {said:?}"
    );
}

#[test]
fn a_log_that_names_the_gates_copy_is_held_to_mains() {
    let named = format!("{}program abc123\n", line(HEAD, "none"));
    let mains = ["0ld".to_owned(), "abc123".to_owned()];
    assert_eq!(
        passed(HEAD, &left("rc=0", &named), &mains),
        Ok(true),
        "a run as one of main's copies of the gate wasn't a pass said to be main's"
    );
    assert_eq!(
        passed(HEAD, &left("rc=0", &named), &mains[..1]),
        Err("its log says the gate ran as abc123, which is no copy of \
             mycelium/scripts/writers-gate.sh that main has held from the head's merge \
             base on"
            .to_owned()),
        "a run as a copy of the gate main never held read as a pass"
    );
}

#[test]
fn mains_copies_are_each_its_own_line_held_from_the_heads_merge_base_on() {
    use crate::tests::git_in;
    // Main's line holds four copies in turn, and the head leaves it at
    // the second: the first is from before it, and a branch merged in
    // after brings one more that main's own line never held.
    let (repo, copy) = kept("writers-copies", PROGRAM);
    let before = copy("one");
    let base = copy("two");
    let head = head_cut(&repo);
    let between = copy("three");
    git_in(&repo, &["checkout", "-q", "-b", "side"]);
    let side = copy("side");
    let last = copy("four");
    git_in(&repo, &["checkout", "-q", "-"]);
    git_in(&repo, &["merge", "-q", "--no-ff", "-m", "m", "side"]);
    let main = crate::git_at(&repo, &["rev-parse", "HEAD"]).unwrap();
    let taken = copies(&repo, &head, &main, PROGRAM);
    fs::remove_dir_all(&repo).unwrap();
    for (copy, of) in [
        (&base, "at the merge base"),
        (&between, "between"),
        (&last, "now"),
    ] {
        assert!(
            taken.contains(copy),
            "main's copy {of} wasn't among those a pass may have run as: {taken:?}"
        );
    }
    for (copy, of) in [
        (&before, "from before the merge base"),
        (&side, "a branch's own"),
    ] {
        assert!(
            !taken.contains(copy),
            "a copy {of}, which main's line never held since, was taken: {taken:?}"
        );
    }
}

#[test]
fn a_head_that_shares_no_commit_with_main_is_held_to_mains_copy_now_alone() {
    use crate::tests::{commit, git_in};
    // Main's line holds two copies in turn, and the head is a line of
    // its own that main's never met.
    let (repo, copy) = kept("writers-lone", PROGRAM);
    let before = copy("one");
    let now = copy("two");
    let main = crate::git_at(&repo, &["rev-parse", "HEAD"]).unwrap();
    git_in(&repo, &["checkout", "-q", "--orphan", "lone"]);
    let head = commit(&repo, "lone");
    let taken = copies(&repo, &head, &main, PROGRAM);
    fs::remove_dir_all(&repo).unwrap();
    assert_ne!(before, now, "the case's two copies read as one");
    assert_eq!(
        taken,
        [now],
        "a head with no merge base wasn't held to main's own copy alone"
    );
}

#[test]
fn a_head_that_moves_nothing_of_the_crates_is_asked_for_no_folder() {
    let unread = |_: &str| -> Vec<String> {
        unreachable!("main's copies were read for a head not asked for the gate")
    };
    assert_eq!(
        judged(HEAD, &change(&["docs/net.md"]), None, &unread),
        Ok(None),
        "a head that moves nothing under mycelium/ was asked for its writers' gate"
    );
}

#[test]
fn a_head_with_no_folder_named_is_told_how_a_pass_comes_here() {
    assert_eq!(
        judged(HEAD, &change(&["mycelium/src/main.rs"]), None, &no_copies),
        Err(format!(
            "19d3faf73563 moves mycelium/, which merges on its writers' gate passed at \
             the head, and WRITERS_GATE_OUT names no folder here to read that pass \
             from; run main's copy of mycelium/scripts/writers-gate.sh at {HEAD}, with \
             no tip, on a machine lent for builds, and once the folder it left is \
             carried back here ask again as `WRITERS_GATE_OUT=THAT-FOLDER merge-net \
             ready {HEAD}`"
        )),
        "a head moving mycelium/ with no folder named wasn't refused in these words"
    );
}

/// Write `left`'s log into `folder`, as a gate at `HEAD` names it.
fn keep(folder: &Path, left: &Left) {
    let log = left.log.as_deref().expect("the case keeps a log");
    fs::write(folder.join("gate-19d3faf7.log"), log).expect("the log wasn't written");
}

#[test]
fn a_head_passes_on_its_own_logs_end_whatever_end_the_folder_keeps() {
    for (case, folders) in [("another", Some("rc=1\n")), ("none", None)] {
        let folder = folder(&format!("folders-end-{case}"));
        keep(&folder, &left("rc=0", &line(HEAD, "none")));
        let shown = folder.display().to_string();
        if let Some(end) = folders {
            // What a later run of another head, ended 1, leaves in the
            // folder this head's run passed in.
            fs::write(folder.join("rc.txt"), end).expect("the folder's end wasn't written");
        }
        let said = judged(
            HEAD,
            &change(&["mycelium/src/main.rs"]),
            Some(&folder),
            &no_copies,
        );
        assert_eq!(
            said,
            Ok(Some(format!(
                "the writers' gate passed at 19d3faf73563 ({shown}); its log doesn't say \
                 which copy of the gate ran, so that it was main's is its writer's word"
            ))),
            "a head whose own log ended 0 wasn't told as passed where the folder's rc.txt \
             held {folders:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}

#[test]
fn a_pass_in_the_folder_named_is_told_and_lets_the_head_merge() {
    let folder = folder("passed");
    keep(&folder, &left("rc=0", &line(HEAD, "none")));
    let shown = folder.display();
    assert_eq!(
        judged(
            HEAD,
            &change(&["mycelium/src/main.rs"]),
            Some(&folder),
            &no_copies
        ),
        Ok(Some(format!(
            "the writers' gate passed at 19d3faf73563 ({shown}); its log doesn't say \
             which copy of the gate ran, so that it was main's is its writer's word"
        ))),
        "a pass kept in the folder named didn't let the head merge, or wasn't told so"
    );
    let program = format!("{}program abc123\n", line(HEAD, "none"));
    keep(&folder, &left("rc=0", &program));
    assert_eq!(
        judged(
            HEAD,
            &change(&["mycelium/src/main.rs"]),
            Some(&folder),
            &|_: &str| vec!["abc123".to_owned()]
        ),
        Ok(Some(format!(
            "the writers' gate passed at 19d3faf73563, run as main's copy ({shown}); its \
             log names no copy of the rule the head's address is judged by, so none is \
             held to main's"
        ))),
        "a pass naming main's copy of the gate and no address rule wasn't told as run \
         by that copy with no rule held"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_named_that_holds_no_pass_is_refused_with_what_is_wrong_in_it() {
    let folder = folder("empty");
    let shown = folder.display();
    let said = judged(
        HEAD,
        &change(&["mycelium/Cargo.toml"]),
        Some(&folder),
        &no_copies,
    )
    .expect_err("an empty folder read as a pass");
    assert!(
        said.contains(&format!(
            "and the folder WRITERS_GATE_OUT names, {shown}, is no pass of it: it holds \
             no gate-19d3faf7.log; the folder is there, and its rc.txt says no run's \
             end; run main's copy"
        )),
        "an empty folder's refusal didn't name the folder and what it lacks: {said}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_with_no_log_of_the_heads_is_told_from_one_that_is_not_there() {
    let folder = folder("no-log");
    let files = change(&["mycelium/Cargo.toml"]);
    // What a run of another head that ended 1 leaves beside no log of
    // this head's.
    fs::write(folder.join("rc.txt"), "rc=1\n").expect("the folder's end wasn't written");
    let ended = judged(HEAD, &files, Some(&folder), &no_copies)
        .expect_err("a folder with no log of the head's read as a pass");
    assert!(
        ended.contains(
            "is no pass of it: it holds no gate-19d3faf7.log; the last run into that \
             folder, whichever head's it was, ended rc=1; run main's copy"
        ),
        "a folder whose last run ended 1 wasn't told so beside the log it lacks: {ended}"
    );
    fs::remove_dir_all(&folder).expect("the case's folder wasn't removed");
    let gone = judged(HEAD, &files, Some(&folder), &no_copies)
        .expect_err("a folder that isn't there read as a pass");
    assert!(
        gone.contains(
            "is no pass of it: it holds no gate-19d3faf7.log, and no folder is there; run \
             main's copy"
        ),
        "a folder that isn't there wasn't told apart from one with no log: {gone}"
    );
}

#[test]
fn an_empty_word_names_no_folder() {
    let said = here(
        HEAD,
        "main",
        &change(&["mycelium/src/main.rs"]),
        Some(std::ffi::OsStr::new("")),
    )
    .expect_err("an empty word for the folder read as a pass");
    assert!(
        said.contains("WRITERS_GATE_OUT names no folder here"),
        "an empty word for the folder wasn't told as naming none: {said}"
    );
}

/// The rule a head's address is judged by, as the tree keeps it:
/// typed here as well, so a slip in the program's word of it is met.
const ADDRESS_RULE: &str = "mycelium/scripts/writers-gate-address.sh";

/// What a head is told whose folder, shown as `shown`, holds a log
/// that is no pass for the reason `wrong`.
fn refused(shown: &str, wrong: &str) -> String {
    refused_as(shown, &format!("is no pass of it: {wrong}"))
}

#[test]
fn a_log_that_names_the_address_rule_is_held_to_mains_copies_of_it() {
    let folder = folder("ruled");
    let shown = folder.display().to_string();
    let files = change(&["mycelium/src/main.rs"]);
    let log = format!("{}program abc123\nrule def456\n", line(HEAD, "none"));
    keep(&folder, &left("rc=0", &log));
    // Main's copies as each ask is given them: one of the gate, and
    // `rules` of the rule.
    let said = |rules: &[&str]| {
        judged(HEAD, &files, Some(&folder), &|file: &str| match file {
            PROGRAM => vec!["abc123".to_owned()],
            ADDRESS_RULE => rules.iter().map(|&rule| rule.to_owned()).collect(),
            _ => Vec::new(),
        })
    };
    assert_eq!(
        said(&["0ld", "def456"]),
        Ok(Some(format!(
            "the writers' gate passed at 19d3faf73563, run as main's copy, the head's \
             address judged by main's copy of the rule ({shown})"
        ))),
        "a pass judged by one of main's copies of the address rule wasn't told so"
    );
    assert_eq!(
        said(&["0ld"]),
        Err(refused(
            &shown,
            "its log says the head's address was judged by the rule def456, which is \
             no copy of mycelium/scripts/writers-gate-address.sh that main has held \
             from the head's merge base on"
        )),
        "a run that judged the head's address by a rule main never held read as a pass"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn the_address_rules_copies_are_mains_from_the_heads_merge_base_on() {
    // Main's line holds three copies of the rule in turn, and the head
    // leaves it at the second.
    let (repo, copy) = kept("writers-rules", ADDRESS_RULE);
    let before = copy("one");
    let base = copy("two");
    let head = head_cut(&repo);
    let last = copy("three");
    let main = crate::git_at(&repo, &["rev-parse", "HEAD"]).unwrap();
    let folder = folder("rules-copies");
    let shown = folder.display().to_string();
    // A pass of the head's whose log names `rule` and no copy of the
    // gate, held to what git reads of main's line.
    let said = |rule: &str| {
        let log = format!("head {head} base {base} tip none targets under /b\nrule {rule}\nrc=0\n");
        let name = format!("gate-{}.log", head.get(..8).unwrap());
        fs::write(folder.join(name), log).expect("the log wasn't written");
        judged(
            &head,
            &change(&["mycelium/src/main.rs"]),
            Some(&folder),
            &|file: &str| copies(&repo, &head, &main, file),
        )
    };
    let told = [&base, &last, &before].map(|rule| said(rule));
    fs::remove_dir_all(&repo).unwrap();
    let _ = fs::remove_dir_all(&folder);
    let passed = Ok(Some(format!(
        "the writers' gate passed at {}, the head's address judged by main's copy of \
         the rule ({shown}); its log doesn't say which copy of the gate ran, so that \
         it was main's is its writer's word",
        short(&head)
    )));
    assert_eq!(
        told[0], passed,
        "main's copy of the address rule at the merge base wasn't one a pass may name"
    );
    assert_eq!(
        told[1], passed,
        "main's copy of the address rule now wasn't one a pass may name"
    );
    assert!(
        told[2]
            .as_ref()
            .is_err_and(|why| why.contains("is no pass of it: its log says the head's address")),
        "a copy of the address rule from before the merge base read as a pass: {:?}",
        told[2]
    );
}

/// A pass at the head whose log holds `more` besides, kept in `folder`.
fn pass_saying(folder: &Path, more: &str) {
    keep(
        folder,
        &left("rc=0", &format!("{}{more}", line(HEAD, "none"))),
    );
}

#[test]
fn a_pass_is_held_to_the_librarys_build_only_where_checks_are_left_to_it() {
    let folder = folder("library");
    let shown = folder.display().to_string();
    let told = || "the writers' gate passed".to_owned();
    assert_eq!(
        built_whole(HEAD, told(), &folder, false),
        Ok(Some(told())),
        "a pass no check is left to was asked for the library's build"
    );
    pass_saying(&folder, "lib-build-rc=0 seconds=430 ended 15:46:30\n");
    let unnamed = built_whole(HEAD, told(), &folder, true)
        .expect_err("a log that names no copy of the gate read as having built the library");
    assert_eq!(
        unnamed,
        refused_as(
            &shown,
            "is a pass that says too little: its log doesn't say which copy of the gate \
             ran, and only main's is red where the library's build compiled nothing of the \
             head's, so nothing says that run built the library, and changed-checks leaves \
             to it the checks tools/merge-net/left-to-the-gate.txt names"
        ),
        "a pass by a copy unnamed wasn't refused in words that say so"
    );
    pass_saying(
        &folder,
        "program 0f\nrest-build-rc=0 seconds=141 ended 15:41:41\n",
    );
    let unbuilt = built_whole(HEAD, told(), &folder, true)
        .expect_err("a run that built no library read as having built it");
    assert_eq!(
        unbuilt,
        refused_as(
            &shown,
            "is a pass that says too little: its log holds no line opening \
             «lib-build-rc=0», so that run didn't build the library, and changed-checks \
             leaves to it the checks tools/merge-net/left-to-the-gate.txt names"
        ),
        "a run that built no library wasn't refused in words that say so"
    );
    pass_saying(
        &folder,
        "program 0f\nlib-build-rc=0 seconds=430 ended 15:46:30\n",
    );
    // What a later run, of whichever head, left in the folder is none
    // of this head's pass.
    fs::write(
        folder.join("lib-build.out"),
        "    Finished `test` profile\n",
    )
    .expect("a later run's words weren't written");
    assert_eq!(
        built_whole(HEAD, told(), &folder, true),
        Ok(Some(
            "the writers' gate passed; that run built the library, which the checks \
             changed-checks left to it stand on"
                .to_owned()
        )),
        "a pass whose run compiled the crate wasn't told as having built the library"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// What a head is told whose folder, shown as `shown`, `falls` short
/// as a pass, in the words after the folder's name.
fn refused_as(shown: &str, falls: &str) -> String {
    format!(
        "19d3faf73563 moves mycelium/, which merges on its writers' gate passed at the \
         head, and the folder WRITERS_GATE_OUT names, {shown}, {falls}; run main's copy of \
         mycelium/scripts/writers-gate.sh at {HEAD}, with no tip, on a machine lent for \
         builds, and once the folder it left is carried back here ask again as \
         `WRITERS_GATE_OUT=THAT-FOLDER merge-net ready {HEAD}`"
    )
}

#[test]
fn checks_are_left_to_the_gate_only_where_the_heads_merge_base_lists_one() {
    use crate::tests::{commit, git_in, scratch};
    assert!(
        !names_one("# why\n\n  # more\n"),
        "a list of comments and blank lines read as naming a check"
    );
    assert!(
        names_one("# why\n  mycelium  \n"),
        "a list with a check's name read as naming none"
    );
    let repo = scratch("writers-leaves");
    fs::write(repo.join("w"), "").unwrap();
    git_in(&repo, &["add", "w"]);
    commit(&repo, "before any list");
    let cut = |name: &str| {
        git_in(&repo, &["checkout", "-q", "-b", name]);
        let head = commit(&repo, name);
        git_in(&repo, &["checkout", "-q", "main"]);
        head
    };
    let list = |words: &str| {
        let path = repo.join(LEFT);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, words).unwrap();
        git_in(&repo, &["add", "tools"]);
        commit(&repo, words);
    };
    let early = cut("early");
    list("# no check yet\n");
    let unnamed = cut("unnamed");
    list("# the crate's tests\nmycelium\n");
    let listed = cut("listed");
    let left = [&early, &unnamed, &listed].map(|head| leaves(&repo, head, "main"));
    let unknown = leaves(&repo, "0000000000000000000000000000000000000000", "main");
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        left,
        [false, false, true],
        "a head cut before the list, one cut from a list of comments, and one cut from a \
         list that names a check: only the last has checks left to its gate"
    );
    assert!(
        !unknown,
        "a head git can't find a merge base for read as having checks left to its gate"
    );
}

/// The part of the gate that watches its steps, typed here as well.
const WATCHED_PART: &str = "mycelium/scripts/writers-gate-watched.sh";

#[test]
fn a_log_is_held_to_mains_copies_of_the_part_that_watched_its_steps() {
    let folder = folder("watched");
    let shown = folder.display().to_string();
    let told = || "the writers' gate passed".to_owned();
    let mains = ["0ld".to_owned(), "fed789".to_owned()];
    let why = "main held no part at the head's merge base";
    let said = |copies: &[String], owed: bool| {
        watched_whole(HEAD, &told(), &folder, copies, (!owed).then_some(why))
    };
    pass_saying(&folder, "program abc123\nrule def456\nwatched fed789\n");
    assert_eq!(
        [said(&mains, true), said(&mains, false)],
        [(); 2].map(|()| Ok(format!(
            "{}; its steps watched by main's copy of \
             mycelium/scripts/writers-gate-watched.sh",
            told()
        ))),
        "a pass watched by one of main's copies of that part wasn't told so, whether or \
         not its log owed the line"
    );
    assert_eq!(
        [said(&mains[..1], true), said(&mains[..1], false)],
        [(); 2].map(|()| Err(refused(
            &shown,
            "its log says its steps were watched by fed789, which is no copy of \
             mycelium/scripts/writers-gate-watched.sh that main has held from the head's \
             merge base on"
        ))),
        "a run watched by a part main never held read as a pass, whether or not its log \
         owed the line"
    );
    pass_saying(&folder, "program abc123\nrule def456\n");
    assert_eq!(
        said(&mains, true),
        Err(refused(
            &shown,
            "its log names no copy of mycelium/scripts/writers-gate-watched.sh, which main \
             holds at the head's merge base, so the gate that ran read none of main's"
        )),
        "a log naming no part, of a head cut from a main that holds one, read as a pass"
    );
    assert_eq!(
        said(&mains, false),
        Ok(format!("{}; {why}, so its log owes no line of one", told())),
        "a log naming no part, where none is owed, wasn't told as owing none with its why"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn the_watched_part_is_owed_from_the_first_merge_base_that_holds_it() {
    use crate::tests::{commit, git_in};
    let (repo, copy) = kept("writers-part", WATCHED_PART);
    fs::write(repo.join("w"), "").unwrap();
    git_in(&repo, &["add", "w"]);
    commit(&repo, "before the part");
    let cut = |name: &str| {
        git_in(&repo, &["checkout", "-q", "-b", name]);
        let head = commit(&repo, name);
        git_in(&repo, &["checkout", "-q", "main"]);
        head
    };
    let early = cut("early");
    let first = copy("one");
    let late = cut("late");
    let last = copy("two");
    let unknown = "0000000000000000000000000000000000000000";
    let heads = [early.as_str(), late.as_str(), unknown];
    let mut owed = heads
        .map(|head| unowed(&repo, head, "main", WATCHED_PART))
        .to_vec();
    let held = [&early, &late].map(|head| copies(&repo, head, "main", WATCHED_PART));
    // What `at` joins, for a head git knows no merge base of, whose
    // base is main as it is: what is told, or the refusal.
    let folder = folder("part-here");
    let moved = change(&["mycelium/src/lib.rs"]);
    let asked = || {
        at(&repo, HEAD, "main", &moved, Some(folder.as_os_str()))
            .map_or_else(|why| why, Option::unwrap_or_default)
    };
    pass_saying(&folder, &format!("watched {last}\n"));
    let named = asked();
    pass_saying(&folder, "");
    let unnamed = asked();
    git_in(&repo, &["rm", "-q", WATCHED_PART]);
    commit(&repo, "the part is taken back");
    owed.push(unowed(&repo, &late, "main", WATCHED_PART));
    let dropped = asked();
    fs::remove_dir_all(&repo).unwrap();
    let _ = fs::remove_dir_all(&folder);
    let held_none = format!("main held no {WATCHED_PART} at the head's merge base");
    let said = [named, unnamed, dropped];
    let each = [
        format!("; its steps watched by main's copy of {WATCHED_PART}"),
        format!(" names no copy of {WATCHED_PART}, which main holds "),
        format!("; {held_none}, so its log owes no line of one"),
    ];
    assert!(
        said.iter()
            .zip(&each)
            .all(|(said, each)| said.contains(each.as_str())),
        "a pass in the folder named wasn't held to main's copy of the part, one naming \
         none wasn't refused, or one wasn't let be once main took the part back: {said:?}"
    );
    let holds_none = Some(format!("main holds no {WATCHED_PART} now"));
    assert_eq!(
        owed,
        [Some(held_none), None, None, holds_none],
        "a head cut before main held the part, one cut after, one git finds no merge base \
         for, and the second once main took the part back: owed of the middle two alone"
    );
    assert!(
        held.iter()
            .all(|copies| [&first, &last].iter().all(|copy| copies.contains(copy))),
        "main's copies of the part since each head's merge base weren't both ones a pass \
         may name: {held:?}"
    );
}
