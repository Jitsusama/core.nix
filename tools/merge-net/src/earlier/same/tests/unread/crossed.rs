//! The tests of a head that meets main at more than one commit: one
//! stacked on a change that landed after the head took main in. Git
//! names whichever it likes as the base, and from the lower change's
//! own commit what the head kept over main's reads as no change, so
//! such a head is judged by what it lands.

use std::fs;
use std::path::PathBuf;

use super::super::super::*;
use super::super::{round, unmerged};
use super::{committed, main_moves, taken, taken_past};
use crate::tests::{git_in, scratch};

/// How ready takes one head.
type Taken = Result<Option<String>, String>;

/// Whether `taken` is held with the way out of a head that crosses
/// main, saying `why` of what it lands.
fn sent_to_take_main_in(taken: &Taken, why: &str) -> bool {
    taken.as_ref().is_err_and(|said| {
        said.contains("meets main at 2 commits, and ")
            && said.contains(why)
            && said.ends_with(
                "take origin's main in by a merge, which leaves it meeting main at one \
                 commit, push, and ask merge-net ready of that head, which then waits for \
                 a round where it pins, as any head does",
            )
    })
}

/// The change below the branch `pin` of `repo` lands on main, by a
/// merge, as main takes them, with `pin` checked out again.
fn lands(repo: &Path, lower: &str) {
    git_in(repo, &["checkout", "-q", "main"]);
    git_in(
        repo,
        &["merge", "-q", "--no-ff", "-m", "the lower lands", lower],
    );
    git_in(repo, &["checkout", "-q", "pin"]);
}

/// The branch `pin` of `repo` takes main in, by a merge.
fn takes_main_in(repo: &Path) {
    git_in(
        repo,
        &["merge", "-q", "--no-ff", "-m", "take main in", "main"],
    );
}

/// A repo named for `name` whose main pins by pin.nix, and whose
/// branch `pin` holds a change below that pins nothing and has since
/// taken in a main that moved the pin: the repo, and that change.
fn stacked(name: &str) -> (PathBuf, String) {
    let repo = scratch(name);
    fs::write(repo.join("pin.nix"), "{ url = \"https://old\"; }\n").unwrap();
    committed(&repo, "base");
    git_in(&repo, &["checkout", "-q", "-b", "pin"]);
    fs::write(repo.join("lower.txt"), "ours\n").unwrap();
    let lower = committed(&repo, "the lower");
    main_moves(&repo, "pin.nix", "{ url = \"https://new\"; }\n");
    takes_main_in(&repo);
    (repo, lower)
}

// From the lower change's own commit the pin main moved reads as the
// head's, and from main's the head's change is the lower one and a
// note. It lands the note alone, and main's pin stays as main has
// since moved it again.
#[test]
fn a_head_that_meets_main_at_two_commits_and_lands_no_pin_goes_on() {
    let (repo, lower) = stacked("crossed-plain");
    fs::write(repo.join("notes.txt"), "a note\n").unwrap();
    let head = committed(&repo, "a note");
    let once = under::crossed(&repo, "main", &head);
    lands(&repo, &lower);
    main_moves(&repo, "pin.nix", "{ url = \"https://newer\"; }\n");
    let twice = under::base(&repo, "main", &head);
    let crossed = under::crossed(&repo, "main", &head);
    let goes = taken(&repo, (&head, "main", &["notes.txt"]), &unmerged());
    let told = format!(
        "{}; {} meets main at more than one commit and lands nothing that pins or judges \
         (GitHub has refused such a head as a conflict where git merges it with none: if \
         it refuses this one, take origin's main in by a merge, push, and ask ready of \
         that head); it merges on its green gate all the same",
        seen::unread(short(&head)),
        short(&head)
    );
    let read = taken_past(&repo, &head, &[round(&head, None)], &[], false);
    // A pin in a file git names in quotes can't be looked for.
    fs::write(repo.join("q\"x.nix"), "{ url = \"https://x\"; }\n").unwrap();
    let quoted = committed(&repo, "a quoted name");
    let unsure = taken(&repo, (&quoted, "main", &["notes.txt"]), &unmerged());
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        twice
            .as_ref()
            .is_err_and(|why| why.ends_with("at one commit alone")),
        "the head meets main at one commit, so the case shows nothing: {twice:?}"
    );
    assert_eq!(
        (once, crossed),
        (Ok(false), Ok(true)),
        "a head wasn't told to meet main at one commit before the lower change landed, \
         or at two, landing no pin, after"
    );
    assert!(
        matches!(&goes, Ok(Some(said)) if said.starts_with(&told)),
        "a head of ours that meets main at two commits and lands no pin didn't merge on \
         its gate with its round beside it, told first why no round counts, then which \
         head crosses and, aside, what GitHub may do: {goes:?}"
    );
    assert_eq!(
        read,
        Ok(None),
        "a round that read such a head didn't count, or the head was told a line"
    );
    assert!(
        sent_to_take_main_in(&unsure, "what it lands can't be read ("),
        "a head that meets main at two commits, landing a pin git names in quotes, \
         went on: {unsure:?}"
    );
}

// The head puts the pin back as it was before main moved it. From the
// lower change's own commit, which never held main's move, that reads
// as no change, and merged it undoes main's move.
#[test]
fn a_head_that_meets_main_at_two_commits_and_lands_a_pin_takes_main_in() {
    let (repo, lower) = stacked("crossed-back");
    fs::write(repo.join("pin.nix"), "{ url = \"https://old\"; }\n").unwrap();
    let head = committed(&repo, "the pin put back");
    lands(&repo, &lower);
    let from_lower = git_in(&repo, &["diff", "--name-only", &lower, &head]);
    let unread = taken(&repo, (&head, "main", &["notes.txt"]), &unmerged());
    let read = taken_past(&repo, &head, &[round(&head, None)], &[], false);
    // Once it takes main in it meets main at one commit, the pin kept
    // as the head had it, and waits for a round as any head that pins.
    takes_main_in(&repo);
    let again = git_in(&repo, &["rev-parse", "HEAD"]);
    let met = under::crossed(&repo, "main", &again);
    let waits = taken(&repo, (&again, "main", &["pin.nix"]), &unmerged());
    // A round from the lower change's commit, now one of main's, saw
    // no more of the pin than it did before.
    let ranged = taken_past(&repo, &again, &[round(&again, Some(&lower))], &[], false);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        from_lower, "",
        "the head's change shows from the lower one's commit, so the case shows nothing"
    );
    for (taken, how) in [(unread, "no round read it"), (read, "a round read it")] {
        assert!(
            sent_to_take_main_in(&taken, "what it lands pins or judges by \"pin.nix\", "),
            "a head that meets main at two commits and puts back a pin main moved \
             wasn't sent to take main in where {how}: {taken:?}"
        );
    }
    assert_eq!(met, Ok(false), "a head that took main in met it at two");
    assert!(
        ranged
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a head that took main in merged as read by a round from the lower change's \
         commit, which never showed the pin it put back: {ranged:?}"
    );
    assert!(
        waits
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a head that pins went on once it took main in: {waits:?}"
    );
}

// A file that pins or judges by its name alone, whatever lines it
// holds, is found in what a clean merge lands as an added line is.
#[test]
fn a_head_that_meets_main_at_two_commits_and_lands_a_lock_or_a_judge_takes_main_in() {
    let (repo, lower) = stacked("crossed-named");
    fs::create_dir_all(repo.join("deep")).unwrap();
    fs::write(repo.join("deep").join(pins::LOCK), "{}\n").unwrap();
    let locks = committed(&repo, "a lock");
    lands(&repo, &lower);
    let lock = taken(&repo, (&locks, "main", &["notes.txt"]), &unmerged());
    git_in(&repo, &["rm", "-q", "-r", "deep"]);
    let judge = repo.join(THE_GATE[5]);
    fs::create_dir_all(judge.parent().unwrap()).unwrap();
    fs::write(&judge, "// ours\n").unwrap();
    let judges = committed(&repo, "a judge");
    let gated = taken_past(&repo, &judges, &[round(&judges, None)], &[], false);
    // Git that can't say where the two meet is why not.
    let unmet = under::crossed(&repo, "main", "0000000000000000000000000000000000000000");
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        sent_to_take_main_in(
            &lock,
            "what it lands pins or judges by \"deep/flake.lock\", "
        ),
        "a head that meets main at two commits and lands a lock went on: {lock:?}"
    );
    assert!(
        sent_to_take_main_in(
            &gated,
            &format!("what it lands pins or judges by {:?}, ", THE_GATE[5])
        ),
        "a head that meets main at two commits and lands a file that judges this went \
         on, a round having read it: {gated:?}"
    );
    assert!(
        unmet.as_ref().is_err_and(|why| {
            why.starts_with("where 000000000000 meets main couldn't be read (")
                && why.ends_with("ask ready again")
        }),
        "a head git can't say meets main was taken as one that meets it once: {unmet:?}"
    );
}

// The head marks the pin's file to merge by a driver that keeps main's
// side, which this machine's config names, and main has moved another
// line of the file. GitHub merges it plainly, the head's pin with it.
#[test]
fn a_head_that_names_a_merge_driver_for_its_pin_is_judged_by_the_plain_merge() {
    let repo = scratch("crossed-driver");
    let pin = |url: &str, last: &str| {
        format!("{{ url = \"https://{url}\"; }}\n2\n3\n4\n5\n6\n7\n8\n# {last}\n")
    };
    fs::write(repo.join("pin.nix"), pin("old", "a")).unwrap();
    committed(&repo, "base");
    git_in(&repo, &["checkout", "-q", "-b", "pin"]);
    fs::write(repo.join("lower.txt"), "ours\n").unwrap();
    let lower = committed(&repo, "the lower");
    main_moves(&repo, "other.txt", "main's\n");
    takes_main_in(&repo);
    fs::write(repo.join("pin.nix"), pin("mine", "a")).unwrap();
    fs::write(repo.join(".gitattributes"), "pin.nix merge=ours\n").unwrap();
    let head = committed(&repo, "the pin moved");
    lands(&repo, &lower);
    main_moves(&repo, "pin.nix", &pin("old", "b"));
    git_in(&repo, &["config", "merge.ours.driver", "true"]);
    let driven = git_in(&repo, &["merge-tree", "--write-tree", "main", &head]);
    let kept = git_in(&repo, &["show", &format!("{driven}:pin.nix")]);
    let by_name = taken(&repo, (&head, "main", &["pin.nix"]), &unmerged());
    // The same driver as the asker's default for every file.
    fs::remove_file(repo.join(".gitattributes")).unwrap();
    git_in(&repo, &["config", "merge.default", "ours"]);
    let by_default = taken(&repo, (&head, "main", &["pin.nix"]), &unmerged());
    // And by the asker's own list of attributes, kept outside the tree.
    git_in(&repo, &["config", "--unset", "merge.default"]);
    let listed = repo.join(".git").join("listed");
    fs::write(&listed, "pin.nix merge=ours\n").unwrap();
    git_in(
        &repo,
        &["config", "core.attributesFile", listed.to_str().unwrap()],
    );
    let by_list = taken(&repo, (&head, "main", &["pin.nix"]), &unmerged());
    // Council 000071, E (F25): where no plain merge is made here,
    // asking again says the same, so the head is told what to take
    // out and not to ask again. Council 000074, F: and the way that
    // asks for no such merge, which is taking main in.
    git_in(&repo, &["config", "merge.text.name", "x"]);
    let refused = under::crossed(&repo, "main", &head);
    git_in(&repo, &["config", "--unset", "merge.text.name"]);
    // A git that can't make the merge, here for a file of the head's
    // gone from the store, says nothing of what lands.
    let gone = git_in(&repo, &["rev-parse", &format!("{head}:pin.nix")]);
    let (folder, file) = gone.split_at(2);
    fs::remove_file(repo.join(".git/objects").join(folder).join(file)).unwrap();
    let unmade = under::crossed(&repo, "main", &head);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        unmade.as_ref().is_err_and(|why| {
            why.contains("what it lands couldn't be read (git merge-tree failed: ")
                && why.ends_with(
                    "ask ready again, or take origin's main in by a merge, after which no \
                     such merge is asked for",
                )
        }),
        "a head whose merge git couldn't make was taken as one that lands no pin, or \
         as one that clashes: {unmade:?}"
    );
    assert!(
        refused.as_ref().is_err_and(|why| {
            why.contains("since no plain merge is made here")
                && why.contains("names the file to take it out of; taking origin's main in")
                && why.ends_with("after which no such merge is asked for")
                && !why.contains("ask ready again")
        }),
        "a head that crosses main where no plain merge is made was taken as one that \
         lands no pin, was told to ask again what says the same, or wasn't told the \
         way that asks for no such merge: {refused:?}"
    );
    assert!(
        kept.starts_with("{ url = \"https://old\"; }"),
        "the driver doesn't keep main's pin here, so the case shows nothing: {kept}"
    );
    for (taken, how) in [
        (by_name, "the head's attributes"),
        (by_default, "the default"),
        (by_list, "the asker's list"),
    ] {
        assert!(
            sent_to_take_main_in(&taken, "what it lands pins or judges by \"pin.nix\", "),
            "a head whose pin a merge driver named by {how} hides went on: {taken:?}"
        );
    }
}

// A head stacked on a change that pins, which landed after the head
// took main in: the pin is main's by now, and the head lands a note.
#[test]
fn a_head_whose_lower_change_pinned_and_landed_goes_on() {
    let (repo, lower) = pins::tests::pinned_to_b("taken-crossed", Some("module.nix"));
    main_moves(&repo, "other.nix", "# main's\n");
    takes_main_in(&repo);
    fs::write(repo.join("notes.nix"), "# a note\n").unwrap();
    let head = committed(&repo, "a comment");
    lands(&repo, &lower);
    let goes = taken(&repo, (&head, "main", &["notes.nix"]), &unmerged());
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        goes.as_ref().is_ok_and(Option::is_some),
        "a head that lands a note alone, its lower change's pin landed before it, \
         waited: {goes:?}"
    );
}

// The head kept its own lock over main's as it took main in, and main
// kept its own as the lower change landed: merged, the two clash.
#[test]
fn a_head_that_meets_main_at_two_commits_and_clashes_takes_main_in() {
    let (repo, lower) = pins::tests::pinned_to_b("under-crossed", Some("module.nix"));
    fs::write(repo.join(pins::LOCK), "{\"nodes\":{\"ours\":{}}}\n").unwrap();
    let read = committed(&repo, "our lock");
    main_moves(&repo, pins::LOCK, "{\"nodes\":{}}\n");
    git_in(
        &repo,
        &["merge", "-q", "-s", "ours", "-m", "keep our lock", "main"],
    );
    git_in(&repo, &["checkout", "-q", "main"]);
    let ours = ["merge", "-q", "-s", "ours", "--no-ff", "-m", "it lands"];
    git_in(&repo, &[&ours[..], &[&lower]].concat());
    git_in(&repo, &["checkout", "-q", "pin"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    let under = taken_past(&repo, &head, &[round(&read, None)], &[], false);
    // Once it takes main in again it meets main at one commit, but the
    // commit a round read under it still met main at two.
    git_in(
        &repo,
        &["merge", "-q", "-s", "ours", "-m", "keep it again", "main"],
    );
    fs::write(repo.join("notes.nix"), "# a note\n").unwrap();
    let again = committed(&repo, "a comment");
    let met = under::base(&repo, "main", &again);
    let unsure = taken_past(&repo, &again, &[round(&head, None)], &[], false);
    let landed = git_in(&repo, &["rev-parse", "main"]);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(met, Ok(landed), "a head that took main in met it elsewhere");
    assert!(
        unsure
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a round of a commit that meets main at two commits stood in: {unsure:?}"
    );
    assert!(
        sent_to_take_main_in(
            &under,
            "what it lands can't be read (it merges into main with a clash), "
        ),
        "a head that meets main at two commits, its lock kept over main's, wasn't sent \
         to take main in: {under:?}"
    );
}

// A round over a range from a commit of main's was shown what the
// head lands of a file where that commit held the file as main had
// it where the head left it, or as main has it now. From a later
// commit that held the head's own pin, which main has since put back,
// it was shown no change, and merged the pin lands unread.
#[test]
fn a_range_round_from_a_commit_of_mains_counts_where_it_showed_each_pin() {
    let repo = scratch("crossed-later");
    let pin = |url: &str| format!("{{ url = \"https://{url}\"; }}\n");
    fs::write(repo.join("module.nix"), pin("old")).unwrap();
    let earlier = committed(&repo, "base");
    git_in(&repo, &["checkout", "-q", "-b", "pin"]);
    main_moves(&repo, "other.txt", "main's\n");
    git_in(&repo, &["merge", "-q", "--ff-only", "main"]);
    let left = git_in(&repo, &["rev-parse", "main"]);
    fs::write(repo.join("module.nix"), pin("mine")).unwrap();
    // A second pin, in a file main never moves, is shown from anywhere.
    fs::write(repo.join("beside.nix"), pin("beside")).unwrap();
    let head = committed(&repo, "a pin");
    main_moves(&repo, "module.nix", &pin("new"));
    let later = git_in(&repo, &["rev-parse", "main"]);
    let ranged = |at: &str, from: &str| taken_past(&repo, at, &[round(at, Some(from))], &[], false);
    let counted = [&earlier, &left, &later].map(|from| ranged(&head, from));
    let named = ranged(&head, "main");
    // Main takes the head's own pin, and then puts its first back.
    main_moves(&repo, "module.nix", &pin("mine"));
    let same = git_in(&repo, &["rev-parse", "main"]);
    main_moves(&repo, "module.nix", &pin("old"));
    let hidden = ranged(&head, &same);
    // A pin in a file git names in quotes can't be looked for.
    fs::write(repo.join("q\"x.nix"), pin("x")).unwrap();
    let quoted = committed(&repo, "a quoted name");
    let unsure = ranged(&quoted, &earlier);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        counted,
        [Ok(None), Ok(None), Ok(None)],
        "a round from an earlier commit of main's that held the pin's file as main did \
         where the head left it, from where it left it, or from a later one that holds \
         it as main does now, didn't count for a head that pins"
    );
    assert!(
        hidden
            .as_ref()
            .is_err_and(|why| why.contains("from a commit of main's that didn't show each")),
        "a head held for a later commit of main's wasn't told so: {hidden:?}"
    );
    for (taken, from) in [
        (
            named,
            "a name, which says nothing of the commit it read from",
        ),
        (
            hidden,
            "a commit that held the head's own pin, which main has since put back",
        ),
        (
            unsure,
            "an earlier commit, where what the head pins can't be read",
        ),
    ] {
        assert!(
            taken
                .as_ref()
                .is_err_and(|why| why.contains("ask ready again")),
            "a round from {from} counted for a head that pins: {taken:?}"
        );
    }
}

// The head was read while it met main at two commits, and has taken
// main in since, as it was told to. Git names main's own commit as
// where the earlier one met main, from which its change is the pin
// put back, the same patch as the head's now: but the round may have
// read it from the lower change's commit, where that shows nothing.
#[test]
fn a_round_of_a_commit_that_crossed_main_doesnt_stand_in_for_the_head_that_took_main_in() {
    let repo = scratch("crossed-stood-in");
    // Git names the newer of two commits by the time each was made,
    // which only its environment sets: the lower change is the older.
    let made = |when: &str, subject: &str| {
        let mut git = crate::gits::git();
        let git = git.arg("-C").arg(&repo).args(["-c", "user.name=t"]);
        let git = git.args(["-c", "user.email=t@t", "commit", "-qam", subject]);
        let git = git.env("GIT_CONFIG_GLOBAL", "/dev/null");
        let git = git.env("GIT_CONFIG_NOSYSTEM", "1");
        // Kept from any repository a hook names, as `git_in` is.
        let git = git.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE");
        let git = git.env_remove("GIT_INDEX_FILE");
        let ran = git.env("GIT_COMMITTER_DATE", when).output().unwrap();
        assert!(ran.status.success(), "git commit {subject}: {ran:?}");
    };
    fs::write(repo.join("pin.nix"), "{ url = \"https://old\"; }\n").unwrap();
    fs::write(repo.join("tests.rs"), "// none\n").unwrap();
    git_in(&repo, &["add", "."]);
    made("2000-01-01T00:00:00 +0000", "base");
    git_in(&repo, &["checkout", "-q", "-b", "pin"]);
    fs::write(repo.join("tests.rs"), "// a case\n").unwrap();
    made("2000-01-02T00:00:00 +0000", "the lower");
    let lower = git_in(&repo, &["rev-parse", "HEAD"]);
    main_moves(&repo, "pin.nix", "{ url = \"https://new\"; }\n");
    takes_main_in(&repo);
    fs::write(repo.join("pin.nix"), "{ url = \"https://old\"; }\n").unwrap();
    let head = committed(&repo, "the pin put back");
    lands(&repo, &lower);
    let named = git_in(&repo, &["merge-base", "main", &head]);
    takes_main_in(&repo);
    let again = git_in(&repo, &["rev-parse", "HEAD"]);
    let stood = taken_past(&repo, &again, &[round(&head, None)], &[], false);
    let alike = (
        untested_patch_id(&repo, &named, &head),
        untested_patch_id(&repo, "main", &again),
    );
    fs::remove_dir_all(&repo).unwrap();
    assert_ne!(
        named, lower,
        "git names the lower change as where the earlier commit met main, so the case \
         shows nothing"
    );
    assert!(
        alike.0.is_some() && alike.0 == alike.1,
        "the earlier commit's patch from the commit git names isn't the head's, tests \
         aside, so the case shows nothing: {alike:?}"
    );
    assert!(
        stood
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a round of the commit that crossed main stood in for the head that took main \
         in, its pin put back over main's: {stood:?}"
    );
}

/// A file of two parts far enough apart to merge each alone: a pin of
/// `url` and a last line of `tail`.
fn parts(url: &str, tail: &str) -> String {
    let between = "# between\n".repeat(8);
    format!("{{ url = \"https://{url}\"; }}\n{between}# {tail}\n")
}

// Main moved the file's last line where the head left it, and has put
// it back: from before the move, and from after the putting back, the
// round's diff of the file is main's as it is now against the head's.
#[test]
fn a_range_round_counts_from_a_commit_that_held_each_pin_file_as_main_does_now() {
    let repo = scratch("crossed-as-now");
    fs::write(repo.join("module.nix"), parts("old", "a tail")).unwrap();
    fs::write(repo.join("other.txt"), "other\n").unwrap();
    git_in(&repo, &["add", "."]);
    let earlier = committed(&repo, "base");
    git_in(&repo, &["checkout", "-q", "-b", "pin"]);
    main_moves(&repo, "module.nix", &parts("old", "moved"));
    git_in(&repo, &["merge", "-q", "--ff-only", "main"]);
    fs::write(repo.join("module.nix"), parts("mine", "moved")).unwrap();
    let head = committed(&repo, "a pin");
    let ranged = |from: &str| taken_past(&repo, &head, &[round(&head, Some(from))], &[], false);
    let before = ranged(&earlier);
    main_moves(&repo, "module.nix", &parts("old", "a tail"));
    let back = git_in(&repo, &["rev-parse", "main"]);
    let from_earlier = ranged(&earlier);
    main_moves(&repo, "other.txt", "main's\n");
    let from_later = ranged(&back);
    main_moves(&repo, "module.nix", &parts("old", "moved again"));
    let after = [ranged(&earlier), ranged(&back)];
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        [from_earlier, from_later],
        [Ok(None), Ok(None)],
        "a round from a commit of main's that holds the pin's file as main does now, an \
         earlier one or a later one main has moved another file since, didn't count"
    );
    for held in [before].iter().chain(&after) {
        assert!(
            held.as_ref()
                .is_err_and(|why| why.contains("ask ready again")),
            "a round from a commit that held the pin's file as main neither did where the \
             head left it nor does now counted: {held:?}"
        );
    }
}

// Main moved its pin, and the head carries the old one back in under a
// new file name: from a commit before main's move git reads that as a
// rename with no line changed, so the round was shown no pin.
#[test]
fn a_pin_carried_in_under_a_new_name_is_shown_only_where_its_old_file_stood() {
    let repo = scratch("crossed-renamed");
    fs::write(repo.join("module.nix"), parts("old", "a tail")).unwrap();
    fs::write(repo.join("other.txt"), "other\n").unwrap();
    // A second file each head renames, which git names before the pin.
    fs::write(repo.join("first.txt"), "a file that pins nothing\n").unwrap();
    git_in(&repo, &["add", "."]);
    let earlier = committed(&repo, "base");
    git_in(&repo, &["checkout", "-q", "-b", "pin"]);
    main_moves(&repo, "other.txt", "main's\n");
    let unmoved = git_in(&repo, &["rev-parse", "main"]);
    main_moves(&repo, "module.nix", &parts("new", "a tail"));
    git_in(&repo, &["merge", "-q", "--ff-only", "main"]);
    git_in(&repo, &["mv", "module.nix", "moved.nix"]);
    git_in(&repo, &["mv", "first.txt", "again.txt"]);
    fs::write(repo.join("moved.nix"), parts("old", "a tail")).unwrap();
    let head = committed(&repo, "the pin put back under a new name");
    let read_as = git_in(&repo, &["diff", "-M", "--name-status", &earlier, &head]);
    let ranged = |at: &str, from: &str| taken_past(&repo, at, &[round(at, Some(from))], &[], false);
    let mut hidden = vec![ranged(&head, &earlier), ranged(&head, &unmoved)];
    // Main puts its pin back: as main has it now vouches for no rename.
    main_moves(&repo, "module.nix", &parts("old", "a tail"));
    hidden.push(ranged(&head, &earlier));
    // The same rename from where the old file stood as the head left it.
    git_in(&repo, &["checkout", "-q", "-b", "plain", &unmoved]);
    git_in(&repo, &["branch", "-qf", "main", &unmoved]);
    git_in(&repo, &["mv", "module.nix", "moved.nix"]);
    git_in(&repo, &["mv", "first.txt", "again.txt"]);
    fs::write(repo.join("moved.nix"), parts("mine", "a tail")).unwrap();
    let plain = committed(&repo, "a pin under a new name");
    let plain_as = git_in(&repo, &["diff", "-M", "--name-status", &earlier, &plain]);
    let shown = ranged(&plain, &earlier);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        read_as.starts_with("R100\tfirst.txt\tagain.txt\n")
            && read_as.contains("R100\tmodule.nix\tmoved.nix"),
        "git doesn't read the head's file as the old one renamed and unchanged, after \
         another it names first, so the case shows nothing: {read_as}"
    );
    assert!(
        plain_as.lines().any(|line| line.starts_with('R')
            && !line.starts_with("R100")
            && line.ends_with("\tmodule.nix\tmoved.nix")),
        "git doesn't read the plain head's file as the old one renamed with a line \
         changed, so the case shows nothing: {plain_as}"
    );
    for taken in hidden {
        assert!(
            taken
                .as_ref()
                .is_err_and(|why| why.contains("ask ready again")),
            "a round that read a pin as a rename of the file main has since moved \
             counted: {taken:?}"
        );
    }
    assert_eq!(
        shown,
        Ok(None),
        "a round from an earlier commit that held the renamed file as main did where \
         the head left it didn't count"
    );
}

// Main held a file of the pin's new name where the head left it, and
// has renamed it away since: the name is gone from the commit read
// from and from main as it is now, and the round was shown the old
// file renamed and no line of the head's change to the new one.
#[test]
fn a_pin_renamed_over_a_name_main_held_and_has_renamed_away_waits() {
    let repo = scratch("crossed-renamed-over");
    fs::write(repo.join("module.nix"), parts("old", "a tail")).unwrap();
    git_in(&repo, &["add", "."]);
    let earlier = committed(&repo, "base");
    git_in(&repo, &["checkout", "-q", "-b", "pin"]);
    main_moves(&repo, "next.nix", &parts("new", "a tail"));
    git_in(&repo, &["merge", "-q", "--ff-only", "main"]);
    git_in(&repo, &["rm", "-q", "module.nix"]);
    fs::write(repo.join("next.nix"), parts("old", "a tail")).unwrap();
    let head = committed(&repo, "the pin put back in main's new file");
    git_in(&repo, &["checkout", "-q", "main"]);
    git_in(&repo, &["mv", "next.nix", "final.nix"]);
    committed(&repo, "main renames its file");
    git_in(&repo, &["checkout", "-q", "pin"]);
    let read_as = git_in(&repo, &["diff", "-M", "--name-status", &earlier, &head]);
    let taken = taken_past(&repo, &head, &[round(&head, Some(&earlier))], &[], false);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        read_as, "R100\tmodule.nix\tnext.nix",
        "git doesn't read the head's file as the old one renamed and unchanged, so the \
         case shows nothing"
    );
    assert!(
        taken
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a round shown a rename counted for a pin whose own name main held where the \
         head left it: {taken:?}"
    );
}

#[test]
fn renames_git_names_in_another_shape_are_no_answer() {
    let pairs = crate::earlier::under::pairs;
    let two = "R100\0a\0b\0R075\0c d\0e\0";
    assert_eq!(
        pairs(two),
        Ok(vec![
            ("a".to_owned(), "b".to_owned()),
            ("c d".to_owned(), "e".to_owned())
        ]),
        "two renames weren't read each as the name it had and the name it has"
    );
    assert_eq!(
        pairs(""),
        Ok(Vec::new()),
        "no rename read as one, or as none said"
    );
    for odd in [
        "R100\0a\0b",
        "R100\0a\0",
        "R100\0a\0b\0c",
        "M\0a\0b\0",
        "R100\0a\0b\0\0",
    ] {
        let read = pairs(odd);
        assert!(
            read.is_err(),
            "an answer that isn't renames alone, each whole, was gone by: {odd:?} {read:?}"
        );
    }
}
