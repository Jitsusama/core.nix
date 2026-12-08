//! Whether a VM test's pass carries to the merge, case by case: what
//! nix is asked, what each way it can fail to say comes to, and which
//! pass stands though main moved what its test is built from.

use std::process::Command;

use super::*;

fn named(whole: &[&str], subtests: &[&str]) -> Named {
    let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    Named {
        whole: owned(whole),
        subtests: owned(subtests),
    }
}

/// A nix that runs `script` in its place.
fn stand_in(script: &str) -> impl Fn(&str) -> Command + Sync {
    move |_| {
        let mut shell = Command::new("sh");
        shell.args(["-c", script, "nix"]);
        shell
    }
}

#[test]
fn a_pass_carries_where_the_merge_builds_each_test_as_the_head_does() {
    use crate::ready::merged::tests::apart;
    let (repo, main, head) = apart("carried", ("m", "main's\n"), ("h", "the head's\n"));
    // A nix that gives one derivation at the commit named and
    // another at any other: the flake asked of is its third word.
    let apart_at = |rev: &str| {
        format!(
            "case \"$3\" in *rev={rev}#*) echo '[\"/nix/store/a.drv\"]';; \
             *) echo '[\"/nix/store/b.drv\"]';; esac"
        )
    };
    let carried = |script: &str, commit: &str| {
        let top = repo.display().to_string();
        let named = named(&["vm-a"], &[]);
        // Asked long after main's merge, so no pass stands by its age.
        let nix = stand_in(script);
        at_the_merge_by(
            &nix,
            (&repo, &top),
            (commit, &main),
            &named,
            (&repo.join(".git").join("weighed"), u64::MAX),
        )
    };
    let same = "echo '[\"/nix/store/a.drv\"]'";
    assert_eq!(
        carried(same, &head),
        Ok(None),
        "a test the merge builds as the head does carried no pass"
    );
    let moved = carried(&apart_at(&head), &head);
    assert!(
        moved.as_ref().is_err_and(|said| !said.again
            && said
                .why
                .contains("built from: vm-a; a revert comes too late for vm-a, ")
            && said.why.ends_with("passes only at a head that holds main")),
        "a test built otherwise away from the head carried its pass, so nix wasn't \
         asked of what the head lands as: {moved:?}"
    );
    assert_eq!(
        carried(&apart_at(&main), &head),
        Ok(None),
        "nix was asked of main, which isn't what the head lands as"
    );
    let unmerged = carried(same, "no-such-commit");
    assert!(
        unmerged.is_err(),
        "a head git couldn't merge into main carried a pass: {unmerged:?}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn each_vm_test_needs_named_is_asked_of_once_whole_or_by_subtests() {
    assert_eq!(
        tests(&named(&["vm-b", "vm-a"], &["vm-c", "vm-a"])),
        ["vm-a", "vm-b", "vm-c"],
        "the VM tests asked of aren't each one needs named, once"
    );
}

#[test]
fn nix_is_asked_each_tests_derivation_at_the_commit_in_one_evaluation() {
    assert_eq!(
        drv_args("/a tree", "c1", &["vm-a", "vm-b"]),
        [
            "eval",
            "--json",
            "git+file:///a tree?rev=c1#checks.x86_64-linux",
            "--apply",
            "checks: map (name: checks.${name}.drvPath) [ \"vm-a\" \"vm-b\" ]",
        ],
        "what nix is asked for the VM tests' derivations isn't what reads them"
    );
}

#[test]
fn what_nix_doesnt_say_plainly_carries_nothing() {
    let two = &["vm-a", "vm-b"][..];
    let both = r#"echo '["/nix/store/a-vm-a.drv","/nix/store/b-vm-b.drv"]'"#;
    assert_eq!(
        drvs(&stand_in(both), "/a", "c1", two),
        Ok(vec![
            "/nix/store/a-vm-a.drv".to_owned(),
            "/nix/store/b-vm-b.drv".to_owned()
        ]),
        "the derivations nix said weren't read"
    );
    // What nix does, what was asked, and some of why nothing is read.
    let unsaid = [
        (
            "fails",
            "echo evaluating >&2; echo 'error: no vm-b' >&2; exit 1",
            two,
            "error: no vm-b",
        ),
        ("fails-silent", "exit 1", two, "it failed with no word"),
        (
            "marks",
            "printf 'error: \\033[31mred\\n\\033\\342\\200\\213\\n' >&2; exit 1",
            two,
            "error:  [31mred",
        ),
        (
            "stopped",
            "exit 124",
            two,
            "stopped, not done within 360 seconds, which says nothing of them: ask \
             merge-net ready again, or take origin's main in and pass each VM test at \
             that head, which asks nix nothing",
        ),
        ("killed-late", "exit 137", two, "stopped, not done within"),
        (
            "unrun",
            "exit 127",
            two,
            "didn't run here, which says nothing",
        ),
        (
            "killed",
            "kill -9 $$",
            two,
            "ended by a signal, which says nothing",
        ),
        (
            "one-short",
            r#"echo '["/nix/store/a-vm-a.drv"]'"#,
            two,
            "a derivation for each",
        ),
        (
            "no-path",
            r#"echo '["/nix/store/a.drv","vm-b"]'"#,
            two,
            "a derivation for each",
        ),
        (
            "off-store",
            r#"echo '["/nix/store/a.drv","/tmp/b.drv"]'"#,
            two,
            "a derivation for each",
        ),
        ("no-json", "echo /nix/store/a.drv", two, "doesn't read"),
        (
            "odd-name",
            both,
            &["vm-a", "vm\" b"][..],
            "can't be handed as a name",
        ),
        (
            "no-name",
            both,
            &["vm-a", ""][..],
            "can't be handed as a name",
        ),
    ];
    // Only a nix that was stopped, killed or never ran has the ask
    // made again: of any other, main taken in is the cure.
    let again = ["stopped", "killed-late", "unrun", "killed"];
    for (name, script, tests, why) in unsaid {
        let said = drvs(&stand_in(script), "/a", "c1", tests);
        assert!(
            said.as_ref().is_err_and(|said| said.why.contains(why)),
            "{name}: an answer nix didn't give plainly was read, or not said: {said:?}"
        );
        assert_eq!(
            said.is_err_and(|said| said.again),
            again.contains(&name),
            "{name}: whether the ask is made again was misread"
        );
    }
    let unstarted = drvs(&|_| Command::new("/no/such/timeout"), "/a", "c1", two);
    assert!(
        unstarted
            .as_ref()
            .is_err_and(|said| said.again && said.why.contains("didn't run here (")),
        "a nix that couldn't be started wasn't told to be asked again: {unstarted:?}"
    );
}

#[test]
fn only_a_nix_that_said_nothing_is_given_on_as_that() {
    let unsaid = Uncarried {
        why: "nix was stopped: ask again".to_owned(),
        again: true,
        cause: Cause::Unsaid,
    };
    let moved = Uncarried::owed("main reached vm-a".to_owned());
    assert_eq!(
        (
            carried("c1", Ok(None)),
            carried("c1", Ok(Some("vm-a's pass stands".to_owned()))),
            carried("c1", Err(moved)),
            carried("c1", Err(unsaid.clone()))
        ),
        (Ok(true), Ok(true), Ok(false), Err(unsaid)),
        "tests built the same, or whose pass stands, carried no pass, one built \
         otherwise wasn't owed, or a nix that said nothing was read as either"
    );
}

/// When the main `dated` makes made the first merge its head lacks.
const PARTED: u64 = 1_700_000_500;

/// A repository whose head lacks four commits of a main made at
/// times long gone: the first on main's own line at `PARTED`, a
/// side branch's made before it, one more of main's own and the
/// side branch's merge, each later. Only the committer's time is
/// set, so git has each written at the time the test runs. The
/// repository, main's commit and the head's.
fn dated(name: &str) -> (std::path::PathBuf, String, String) {
    use crate::ready::merged::tests::apart;
    use crate::tests::git_in;
    let (repo, _, head) = apart(name, ("m", "main's\n"), ("h", "the head's\n"));
    // Git made at the time said, which only its environment sets,
    // kept from any repository a hook names, as `git_in` is.
    let made = |when: &str, arguments: &[&str]| {
        let mut git = Command::new("git");
        let git = git.arg("-C").arg(&repo).args(["-c", "user.name=t"]);
        let git = git.args(["-c", "user.email=t@t"]).args(arguments);
        let git = git.env("GIT_CONFIG_GLOBAL", "/dev/null");
        let git = git.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE");
        let git = git.env_remove("GIT_INDEX_FILE");
        let ran = git.env("GIT_COMMITTER_DATE", when).output().unwrap();
        assert!(ran.status.success(), "git {arguments:?}: {ran:?}");
    };
    let empty = ["commit", "-q", "--allow-empty", "-m", "empty"];
    let base = git_in(&repo, &["merge-base", "main", "head"]);
    git_in(&repo, &["checkout", "-q", "-b", "trunk", &base]);
    made(&format!("{PARTED} +0000"), &empty);
    git_in(&repo, &["checkout", "-q", "-b", "side"]);
    made("1700000000 +0000", &empty);
    git_in(&repo, &["checkout", "-q", "trunk"]);
    made("1700001000 +0000", &empty);
    made("1700002000 +0000", &["merge", "-q", "-m", "merge", "side"]);
    let main = git_in(&repo, &["rev-parse", "HEAD"]);
    (repo, main, head)
}

#[test]
fn only_the_pace_tests_pass_stands_and_only_while_its_head_is_known_to_be_close() {
    let (repo, main, head) = dated("stood");
    let top = repo.display().to_string();
    // A nix that gives each test one derivation at the head and
    // another anywhere else, for one test and for two.
    let apart_at = |drvs: [&str; 2]| {
        format!(
            "case \"$3\" in *rev={head}#*) echo '{}';; *) echo '{}';; esac",
            drvs[0], drvs[1]
        )
    };
    let one = apart_at(["[\"/nix/store/a.drv\"]", "[\"/nix/store/b.drv\"]"]);
    let two = apart_at([
        "[\"/nix/store/a.drv\",\"/nix/store/c.drv\"]",
        "[\"/nix/store/b.drv\",\"/nix/store/d.drv\"]",
    ]);
    // Each head's first weighing is kept under a folder of `kept`'s
    // name, so one case's doesn't count for the next.
    let weighed = |tests: &[&str], script: &str, kept: &str, now: u64| {
        let (nix, named) = (stand_in(script), named(tests, &[]));
        let root = repo.join(".git").join(kept);
        at_the_merge_by(&nix, (&repo, &top), (&head, &main), &named, (&root, now))
    };
    let pace = ["vm-desktop-keeps-pace"];
    let half = weighed(&pace, &one, "half", PARTED + 30 * 60);
    assert!(
        matches!(&half, Ok(Some(said)) if said.contains("is 30 minutes behind origin's main")),
        "the pace test's pass at a head half an hour behind main didn't stand, or the \
         time wasn't counted from the first merge the head lacks: {half:?}"
    );
    // 8 December: 63 minutes behind at the first weighing, 93 at the
    // third, half an hour on.
    let first = weighed(&pace, &one, "third", PARTED + 63 * 60);
    let third = weighed(&pace, &one, "third", PARTED + 93 * 60);
    let lapsed = weighed(&pace, &one, "third", PARTED + 63 * 60 + STANDS_FOR + 60);
    let unkept = weighed(&pace, &one, "unkept", PARTED + 93 * 60);
    let kept = repo.join(".git").join("third").join("first-weighed");
    let kept = std::fs::read_to_string(kept.join(&head)).ok();
    assert!(
        matches!(&first, Ok(Some(said)) if said.contains("is 63 minutes behind"))
            && matches!(&third, Ok(Some(said)) if said.contains(
                "was 63 minutes behind origin's main, counted from the first merge it lacks, \
                 when ready first weighed it, 30 minutes ago"
            ))
            && kept == Some(format!("{}\n", PARTED + 63 * 60)),
        "a head inside ninety minutes at its first weighing was held to how far behind \
         main a later one found it, or that weighing wasn't kept by the head's name: \
         {first:?} {third:?} {kept:?}"
    );
    assert!(
        lapsed.as_ref().is_err_and(|said| !said.again
            && said
                .why
                .contains("91 minutes ago, past the 90 that weighing holds for"))
            && unkept
                .as_ref()
                .is_err_and(|said| !said.again && said.why.contains("is 93 minutes behind")),
        "a first weighing held past its ninety minutes, or a head first weighed 93 \
         minutes behind main stood: {lapsed:?} {unkept:?}"
    );
    let early = weighed(&["vm-a", "vm-desktop-keeps-pace"], &two, "early", PARTED);
    assert!(
        early.as_ref().is_err_and(
            |said| !said.again && said.why.contains("a revert comes too late for vm-a, ")
        ),
        "a test a revert comes too late for stood on its pass behind main: {early:?}"
    );
    let drifted = weighed(&pace, &one, "drifted", PARTED - AHEAD);
    let ahead = weighed(&pace, &one, "ahead", PARTED - AHEAD - 1);
    // The clock set right a minute on: what it kept while wrong is
    // no weighing.
    let righted = weighed(&pace, &one, "ahead", PARTED + 60);
    assert!(
        matches!(&drifted, Ok(Some(said)) if said.contains("is 0 minutes behind"))
            && ahead
                .as_ref()
                .is_err_and(|said| !said.again && said.why.contains("isn't known"))
            && matches!(&righted, Ok(Some(said)) if said.contains("is 1 minutes behind")),
        "a merge dated minutes ahead of the clock wasn't read as made now, one dated \
         further ahead let a pass stand, or what was kept then held the head for good: \
         {drifted:?} {ahead:?} {righted:?}"
    );
    let stopped = weighed(&pace, "exit 124", "stopped", PARTED);
    assert!(
        stopped.as_ref().is_err_and(|said| said.again),
        "a nix that was stopped let a pass stand, or sent its head to take main in: \
         {stopped:?}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn an_ask_that_weighs_no_pace_pass_keeps_no_first_weighing() {
    let (repo, main, head) = dated("unweighed");
    let top = repo.display().to_string();
    let root = repo.join(".git").join("kept");
    let asked = |tests: &[&str], script: &str, now: u64| {
        let (nix, named) = (stand_in(script), named(tests, &[]));
        at_the_merge_by(&nix, (&repo, &top), (&head, &main), &named, (&root, now))
    };
    let pace = ["vm-desktop-keeps-pace"];
    let moved = format!(
        "case \"$3\" in *rev={head}#*) echo '[\"/nix/store/c.drv\"]';; \
         *) echo '[\"/nix/store/d.drv\"]';; esac"
    );
    // An hour behind main, three asks that weigh no pace pass: nix is
    // stopped, main's moves reach nothing, and a revert comes too
    // late for the test they reach.
    let hour = PARTED + 60 * 60;
    let stopped = asked(&pace, "exit 124", hour);
    let carried = asked(&pace, "echo '[\"/nix/store/c.drv\"]'", hour);
    let early = asked(&["vm-a"], &moved, hour);
    let unkept = !root.join("first-weighed").exists();
    // Forty minutes on the pace test's pass is weighed, for the first
    // time: the head is as far behind as it is then.
    let weighed = asked(&pace, &moved, hour + 40 * 60);
    std::fs::remove_dir_all(&repo).unwrap();
    assert!(
        stopped.as_ref().is_err_and(|said| said.again)
            && carried == Ok(None)
            && early.as_ref().is_err_and(|said| !said.again)
            && unkept,
        "an ask that weighed no pace pass kept a first weighing, or didn't come to what \
         it should: {stopped:?} {carried:?} {early:?}"
    );
    assert!(
        weighed
            .as_ref()
            .is_err_and(|said| said.why.contains("is 100 minutes behind")),
        "a head's first weighing was counted from an ask that weighed nothing: {weighed:?}"
    );
}

#[test]
fn a_head_is_behind_main_from_the_first_merge_main_made_that_it_lacks() {
    use crate::tests::git_in;
    let (repo, main, head) = dated("lacked");
    assert_eq!(
        parted_at(&repo, &head, &main),
        Some(PARTED),
        "a head wasn't behind main from when main made the first merge it lacks, on \
         main's own line, by the time it was committed"
    );
    git_in(&repo, &["checkout", "-q", "head"]);
    git_in(&repo, &["merge", "-q", "-m", "main in", &main]);
    assert_eq!(
        (
            parted_at(&repo, "HEAD", &main),
            parted_at(&repo, &head, "none")
        ),
        (None, None),
        "a head that holds main, or a main git doesn't hold, was said to be behind"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_pass_stands_ninety_minutes_behind_main_and_is_owed_past_that() {
    // 7 December: a test of 26 minutes never passed at the main of
    // the minute for a change nearly every crate reads.
    let moved = "main reaches vm-a";
    let weighed = |behind: Option<u64>, weighing: u64| match stands("c1", moved, behind, weighing) {
        Ok(Some(said)) => (true, said),
        Ok(None) => (true, String::new()),
        Err(Uncarried { why, again, .. }) => (again, format!("owed: {why}")),
    };
    let came = |behind: Option<u64>| weighed(behind, 59);
    let (within, past, unsaid) = (
        came(Some(STANDS_FOR + 59)),
        came(Some(STANDS_FOR + 60)),
        came(None),
    );
    assert_eq!(
        within,
        (
            true,
            "main reaches vm-a; c1 is 90 minutes behind origin's main, counted from the \
             first merge it lacks, within the 90 a VM test's pass at the head stands \
             for, so each one's pass there stands, and the net runs them after the merge"
                .to_owned()
        ),
        "a pass ninety minutes behind main didn't stand, or wasn't said to"
    );
    assert!(
        !past.0 && past.1.starts_with("owed: ") && past.1.contains("is 91 minutes behind"),
        "a pass more than ninety minutes behind main stood, or sent its writer to ask \
         again: {past:?}"
    );
    assert!(
        !unsaid.0 && unsaid.1.starts_with("owed: ") && unsaid.1.contains("isn't known"),
        "a pass stood where git didn't say how far behind main its head is: {unsaid:?}"
    );
    // The first weighing's answer holds for ninety minutes of
    // weighings and asks after it, and no longer.
    let (held, lapsed) = (
        weighed(Some(60 * 60), STANDS_FOR + 59),
        weighed(Some(60 * 60), STANDS_FOR + 60),
    );
    assert_eq!(
        held,
        (
            true,
            "main reaches vm-a; c1 was 60 minutes behind origin's main, counted from the \
             first merge it lacks, when ready first weighed it, 90 minutes ago, within \
             the 90 a VM test's pass at the head stands for, so each one's pass there \
             stands, and the net runs them after the merge"
                .to_owned()
        ),
        "a pass that stood at its head's first weighing didn't stand ninety minutes on"
    );
    assert!(
        !lapsed.0
            && lapsed.1.starts_with("owed: ")
            && lapsed
                .1
                .contains("91 minutes ago, past the 90 that weighing holds for"),
        "a first weighing held for more than ninety minutes, or sent its writer to ask \
         again: {lapsed:?}"
    );
}

#[test]
fn a_heads_first_weighing_is_kept_and_read_by_those_after() {
    let root = std::env::temp_dir().join(format!("merge-net-weighed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let head = "0123abcd";
    let times = [
        first_weighed(&root, head, 0, 1000),
        first_weighed(&root, head, 0, 4000),
        // A clock set back since reads no weighing ahead of it.
        first_weighed(&root, head, 0, 400),
        first_weighed(&root, "4567cdef", 0, 4000),
        // No commit's name: nothing is kept under it.
        first_weighed(&root, "../elsewhere", 0, 5000),
        first_weighed(&root, "../elsewhere", 0, 6000),
    ];
    let kept = std::fs::read_to_string(root.join("first-weighed").join(head));
    let beside = root.join("elsewhere").exists();
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        (times, kept.ok().as_deref(), beside),
        ([1000, 1000, 400, 4000, 5000, 6000], Some("1000\n"), false),
        "a head's first weighing wasn't kept for the next, was read as later than now, \
         was another head's, or a name that is no commit's was written under"
    );
}

#[test]
fn a_first_weighing_that_says_nothing_is_made_again_and_one_long_past_goes() {
    let root = std::env::temp_dir().join(format!("merge-net-reweighed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let folder = root.join("first-weighed");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("89ab"), "soon\n").unwrap();
    // Another ask's file, not yet written, and a folder: neither is
    // a time, and each stays.
    std::fs::write(folder.join("ffff.1-0.partial"), "").unwrap();
    std::fs::create_dir_all(folder.join("a-folder")).unwrap();
    std::fs::write(root.join("a-file"), "").unwrap();
    let times = [
        // A file that holds no time, as one half written.
        first_weighed(&root, "89ab", 0, 7000),
        first_weighed(&root, "89ab", 0, 7500),
        // A time kept before the merge the head lacks was made, by
        // more than clocks drift, was kept by a clock that was wrong.
        first_weighed(&root, "0123", 0, 1000),
        first_weighed(&root, "0123", 1000 + AHEAD, 8000),
        first_weighed(&root, "0123", 1000 + AHEAD + 1, 8000),
        // A state folder that is no folder keeps nothing.
        first_weighed(&root.join("a-file"), "0123", 0, 9000),
    ];
    let read = |head: &str| std::fs::read_to_string(folder.join(head)).ok();
    let rewritten = (read("89ab"), read("0123"));
    // Twice ninety minutes past the newer of them, and a second: both
    // are past any ask's use, and go as the next head's is kept.
    first_weighed(&root, "4567", 0, 8000 + 2 * STANDS_FOR);
    let stay = (read("89ab").is_some(), read("0123").is_some());
    first_weighed(&root, "cdef", 0, 8000 + 2 * STANDS_FOR + 1);
    let mut left: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        (times, rewritten),
        (
            [7000, 7000, 1000, 1000, 8000, 9000],
            (Some("7000\n".to_owned()), Some("8000\n".to_owned()))
        ),
        "a file that held no time, or a time from before the merge its head lacks, \
         wasn't taken as no weighing and written anew, or a folder that keeps nothing \
         didn't count from now"
    );
    assert_eq!(
        (stay, left),
        (
            (false, true),
            ["4567", "a-folder", "cdef", "ffff.1-0.partial"]
                .map(str::to_owned)
                .to_vec()
        ),
        "a first weighing twice ninety minutes old stayed, one a second newer went, \
         or what holds no time went"
    );
}

#[test]
fn only_a_nix_that_said_nothing_ends_the_ask_on_asking_again() {
    let unsaid = Uncarried {
        why: "nix was stopped: ask again".to_owned(),
        again: true,
        cause: Cause::Unsaid,
    };
    assert_eq!(
        (
            unsaid.ends_the_ask(),
            Uncarried::owed("a manifest moved".to_owned()).ends_the_ask()
        ),
        (true, false),
        "a head sent to take main in ended its ask there, or one to ask again went on"
    );
}

// A reason that is the change's is said as the head is turned from the
// merge; one that asks nothing of the writer isn't, and ends no ask.
#[test]
fn a_reason_that_asks_nothing_of_the_writer_is_not_said() {
    let owed = Cause::Manifest.turns("a manifest moved".to_owned());
    assert_eq!(
        owed.said().as_deref(),
        Some("what main moved isn't weighed at the merge, as a manifest moved"),
        "a reason that is the change's wasn't said as the head was turned from the merge"
    );
    for cause in Cause::ALL {
        let turned = cause.turns("why".to_owned());
        let machines = matches!(cause, Cause::BuildsNone | Cause::NoNames);
        assert_eq!(
            (turned.said().is_none(), turned.ends_the_ask()),
            (machines, false),
            "{}: a reason that is the machine's was said, one that is the change's \
             wasn't, or either ended the ask",
            cause.name()
        );
    }
}

// A run again keeps the cause's name, and each is counted by it: two
// that shared a name would count as one, and a name with anything but
// small letters and dashes in it reads as more than a name.
#[test]
fn each_cause_is_kept_under_a_plain_name_of_its_own() {
    let names: Vec<&str> = Cause::ALL.iter().map(|cause| cause.name()).collect();
    let plain = |name: &&str| {
        !name.is_empty()
            && name
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || letter == '-')
    };
    assert!(
        names.iter().all(plain),
        "a cause's name is more than small letters and dashes: {names:?}"
    );
    let mut apart = names.clone();
    apart.sort_unstable();
    apart.dedup();
    assert_eq!(
        apart.len(),
        names.len(),
        "two causes are kept under one name: {names:?}"
    );
}

#[test]
fn a_test_built_otherwise_at_the_merge_is_named_and_carries_no_pass() {
    let drvs = |names: &[&str]| -> Vec<String> {
        names
            .iter()
            .map(|name| format!("/nix/store/{name}.drv"))
            .collect()
    };
    let tests = ["vm-a", "vm-b", "vm-c"];
    assert_eq!(
        moved(&tests, &drvs(&["a", "b", "c"]), &drvs(&["a", "b", "c"])),
        Vec::<&str>::new(),
        "VM tests built the same at the merge as at the head carried no pass"
    );
    assert_eq!(
        moved(&tests, &drvs(&["a", "b", "c"]), &drvs(&["a", "x", "y"])),
        ["vm-b", "vm-c"],
        "a VM test built otherwise at the merge wasn't named, or one built the same was"
    );
}

#[test]
fn a_vm_test_stands_before_the_merge_unless_needs_was_heard_to_name_none() {
    let heard = |named: Option<Named>| Heard {
        head: "h".to_owned(),
        named,
    };
    // What is owed behind main where the merge builds a named test
    // otherwise, behind main where each is carried, and on main,
    // where each named test's pass at the head is asked for.
    let owed = [
        ("never heard", None, (true, true, true)),
        (
            "heard with no names kept",
            Some(heard(None)),
            (true, true, true),
        ),
        (
            "heard to name one whole",
            Some(heard(Some(named(&["vm-a"], &[])))),
            (true, false, false),
        ),
        (
            "heard to name subtests",
            Some(heard(Some(named(&[], &["vm-b"])))),
            (true, false, false),
        ),
        (
            "heard to name none",
            Some(heard(Some(named(&[], &[])))),
            (false, false, false),
        ),
    ];
    for (name, heard, owes) in owed {
        // Nix is asked only of a head behind main, and of names.
        let asked = std::cell::Cell::new(0);
        let carried = |carried: bool| {
            let asked = &asked;
            move |named: &Named| {
                asked.set(asked.get() + 1);
                assert!(
                    !named.whole.is_empty() || !named.subtests.is_empty(),
                    "{name}: nix was asked of no VM test"
                );
                Ok(carried)
            }
        };
        let unasked = |_: &Named| panic!("{name}: nix was asked of a head on main");
        assert_eq!(
            (
                owes_vm(heard.as_ref(), true, &carried(false)),
                owes_vm(heard.as_ref(), true, &carried(true)),
                owes_vm(heard.as_ref(), false, &unasked)
            ),
            (Ok(owes.0), Ok(owes.1), Ok(owes.2)),
            "whether a VM test stands before the merge of a head behind main, of one \
             whose tests the merge builds the same, and of one on main, was misread \
             for a needs {name}"
        );
        assert_eq!(
            asked.get(),
            if owes.0 == owes.1 { 0 } else { 2 },
            "{name}: nix was asked where no VM test was named, or not asked where one was"
        );
    }
    let unsaid = Uncarried {
        why: "nix was stopped".to_owned(),
        again: true,
        cause: Cause::Unsaid,
    };
    let one = heard(Some(named(&["vm-a"], &[])));
    assert_eq!(
        owes_vm(Some(&one), true, &|_| Err(unsaid.clone())),
        Err(unsaid.clone()),
        "a nix that said nothing of a named VM test was read as saying it is owed or not"
    );
}

// On 8 December nix took 488 seconds to say 32 VM tests, under one
// limit of 300 whatever their count, so no ask of them could end.
#[test]
fn many_tests_are_asked_in_parts_at_once_each_given_longer_the_more_it_holds() {
    // A nix that names each test's derivation by the commit asked of,
    // and fails where its ask holds another count of tests than those
    // it is told to take, or its limit isn't that count's.
    let script = r#"names=$(printf '%s' "$5" | sed 's/.*\[ //; s/ \]//; s/"//g')
set -- "$3" $names
commit=${1#*rev=}; commit=${commit%%#*}; shift
case " $SIZES " in *" $# "*) ;; *) exit 1;; esac
[ "$WITHIN" = $((300 + 30 * $#)) ] || exit 1
out=; for name in "$@"; do out="$out,\"/nix/store/$commit-$name.drv\""; done
echo "[${out#,}]""#;
    let nix = |sizes: &'static str| {
        move |within: &str| {
            let mut shell = Command::new("sh");
            shell.args(["-c", script, "nix"]);
            shell.env("SIZES", sizes).env("WITHIN", within);
            shell
        }
    };
    // Five go as four and one, no part smaller than four where more
    // are left; seventeen go in four parts, five to each but the last.
    for (count, sizes) in [(5, "4 1"), (17, "5 2"), (2, "2")] {
        let names: Vec<String> = (0..count).map(|n| format!("vm-{n:02}")).collect();
        let tests: Vec<&str> = names.iter().map(String::as_str).collect();
        let at = |rev: &str| -> Vec<String> {
            let drv = |test: &&str| format!("/nix/store/{rev}-{test}.drv");
            tests.iter().map(drv).collect()
        };
        assert_eq!(
            at_both(&nix(sizes), "/a", ("h", "m"), &tests),
            Ok((at("h"), at("m"))),
            "{count} tests weren't said in their order at each commit, in parts of \
             {sizes}, each given its own limit"
        );
    }
    assert_eq!(
        [within(2), within(32)],
        ["360", "1260"],
        "the seconds nix has don't grow with the tests asked of"
    );
}
