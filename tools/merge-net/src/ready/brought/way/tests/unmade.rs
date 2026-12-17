//! The cases of a tree whose merge is weighed by no one, since no
//! plain merge is made in it, and of one whose own way of merging
//! can't be read, each left to its writer.

use super::*;

/// What a tree whose head meets main at more than one commit is
/// left for.
const CROSSED: &str = "the head and origin's main meet at more than one commit, where this \
                       tree may mark a file neither is seen to move from one of them";

/// A git that says each setting is as the plain merge has it, the
/// commits a head and main meet at as `bases`, what each side moved
/// as `moved`, and the mark of no file.
fn git_saying(
    bases: &'static str,
    moved: &'static str,
) -> impl Fn(&[&str]) -> Result<String, String> {
    move |arguments: &[&str]| {
        Ok(match arguments[0] {
            "config" => arguments[3],
            "merge-base" => bases,
            "diff" => moved,
            _ => "f\0merge\0",
        }
        .to_owned())
    }
}

// Councils 000066, B (F6, F13, F20, F23) and D (F3, F12), and 000069,
// B (F5, F15, F19): the plain merge starts a program the tree's
// config names to merge text by, and one a mark in the repository's
// own list names, so no plain merge is made in such a tree
// (`earlier/unpinned.rs`) and none is weighed, whether or not the
// tree is `ready`'s to move; what a merge by hand would write over
// then goes unread, which is said either way. A driver nothing can
// start leaves no tree.
#[test]
fn a_tree_no_plain_merge_is_made_in_has_no_merge_weighed_and_is_told_its_way_went_unread() {
    let unknown = "so whether a merge by hand writes over a file here isn't known";
    for (name, key, marks) in [
        ("brought-driven", "merge.text.driver", ""),
        ("brought-listed", "merge.probe.driver", "f merge=probe\n"),
    ] {
        let names = if marks.is_empty() {
            key
        } else {
            "info/attributes"
        };
        let (repo, head, main) = rewritten(name, "", APART);
        let trace = repo.with_extension("ran");
        let program = format!("touch '{}'; exit 1", trace.display());
        git_in(&repo, &["config", key, &program]);
        write(&repo, ".git/info/attributes", marks);
        // With a run going the tree isn't `ready`'s to move, and what
        // stands in a merge's way there is weighed by no merge either.
        let going = brought(&repo, &head, &main, [true, false]).0;
        let (did, after) = tried(&repo, &head, &main, "f");
        let as_it_was = [head, "false".to_owned(), APART[1].to_owned()];
        let started = trace.exists();
        let _ = fs::remove_file(&trace);
        let Brought::Left(Some(said)) = did else {
            panic!("{name}: a tree no plain merge is made in wasn't left: {did:?}");
        };
        let ending = format!("; {unknown}");
        let unweighed = said.strip_suffix(&ending).unwrap_or("unsaid");
        let begins = "merge-net couldn't weigh the merge of origin's main here, so it takes \
                      main in for no one here: this tree's";
        // The tree is named there from its top, which may be spelt another way.
        let too = |left: &str| {
            let unmade = left.contains("; merge-net couldn't weigh the merge of origin's main");
            unmade && left.contains(names) && left.ends_with(&format!(", {unknown}"))
        };
        assert_eq!(
            (
                unweighed.starts_with(begins) && unweighed.contains(names),
                matches!(&going, Brought::Left(Some(left)) if too(left)),
                started,
                after,
            ),
            (true, true, false, as_it_was),
            "{name}: a tree whose git names a program the plain merge would start, or \
             marks files in its own list, had a merge weighed, or its writer wasn't \
             told what names it and that the merge's way went unread: {said} {going:?}"
        );
    }
    let unreached = set_as("brought-unreached", &[["merge.ours.driver", "true"]]);
    assert!(
        taken(&unreached),
        "a tree whose git names a merge driver no file is marked for wasn't moved"
    );
}

// Councils 000066, F (F21, F26), and 000069, C (F7, F22) and D (F3,
// F11): what git can't say of how the tree merges leaves the tree.
// So does a mark said for fewer files than were asked of, a file
// named with no word for how it moved or by a name that isn't text,
// whose mark would be asked of another file. A head that meets main
// at more than one commit leaves it too, said as a tree whose marks
// the merge made here wouldn't heed and not as one git couldn't read
// (council 000071, F27): the line that sends such a head to take
// main in was answered by what read as a failure.
#[test]
fn a_tree_whose_own_way_of_merging_cant_be_read_is_left_and_told_why() {
    let gone = |_: &[&str]| -> Result<String, String> { Err("git is\ngone".to_owned()) };
    // Git that says each setting is as the plain merge has it, and
    // then gives no merge base.
    let baseless = |arguments: &[&str]| -> Result<String, String> {
        if arguments[0] == "config" {
            Ok(arguments[3].to_owned())
        } else {
            Err("no base".to_owned())
        }
    };
    let short = git_saying("b", "M\0f\0");
    let odd = git_saying("b", "M\0");
    let unworded = git_saying("b", "M\0caf\u{fffd}\0");
    let crossed = git_saying("b\nc", "M\0f\0");
    let gits = [&gone as &Git, &baseless, &short, &odd, &unworded, &crossed];
    let said = gits.map(|git| unheeded(git, "h", "m"));
    let unread = "merge-net couldn't read how this tree's own git merges, so it takes \
                  origin's main in for no one here: ";
    let whys = [
        "git is gone",
        "no base",
        "git said the mark of fewer files than it was asked of",
        "git named a file with no word for how it moved",
        "a file the merge may make of both has a name that isn't text",
    ];
    let mut told = whys.map(|why| format!("{unread}{why}")).to_vec();
    told.push(format!(
        "merge-net takes origin's main in itself only by the plain merge the host makes, \
         and {CROSSED}, which the merge made here wouldn't heed"
    ));
    assert_eq!(
        said.to_vec(),
        told.into_iter().map(Some).collect::<Vec<_>>(),
        "a tree whose settings, merge base, moves or marks git couldn't say, or whose \
         head crosses main, had main taken in, or one whose head crosses main was told \
         git couldn't be read"
    );
    let unnamed = crate::gits::git()
        .get_envs()
        .any(|(name, value)| name == "GIT_CONFIG" && value.is_none());
    assert!(
        unnamed,
        "git is started with whatever GIT_CONFIG its asker has, under which `git config` \
         reads that file for the tree's settings and the merge reads the tree's"
    );
}

// Council 000071, F (F10): marks are asked two hundred files at a
// time, so one on a file past the two hundredth is found by the ask
// after the first. And a file both sides took away is one no merge
// writes: its mark is asked of by nothing, which a git that answers
// short for any file shows.
#[test]
fn a_mark_is_asked_of_every_file_both_moved_and_kept_however_many_there_are() {
    let files: Vec<String> = (0..201).map(|at| format!("f{at:03}")).collect();
    let moved = files
        .iter()
        .fold(String::new(), |moved, file| moved + "M\0" + file + "\0");
    let marks = |asked: &[&str]| -> String {
        asked.iter().fold(String::new(), |marks, file| {
            let set = if *file == "f200" {
                "unset"
            } else {
                "unspecified"
            };
            marks + file + "\0merge\0" + set + "\0"
        })
    };
    let many = |arguments: &[&str]| -> Result<String, String> {
        Ok(match arguments[0] {
            "config" => arguments[3].to_owned(),
            "merge-base" => "b".to_owned(),
            "diff" => moved.clone(),
            _ => marks(&arguments[4..]),
        })
    };
    let gone = git_saying("b", "D\0f\0");
    assert_eq!(
        [unheeded(&many, "h", "m"), unheeded(&gone, "h", "m")],
        [
            Some(
                "merge-net takes origin's main in itself only by the plain merge the host \
                 makes, and this tree marks f200, which both moved, to merge another way \
                 (merge: unset), which the merge made here wouldn't heed"
                    .to_owned()
            ),
            None
        ],
        "a mark on the last of two hundred and one files both moved went unasked, or \
         the mark of a file both took away was asked of"
    );
}

// Council 000069, C (F7, F22): where the head took an earlier main in
// and main took an earlier head in, the two meet at two commits and
// git makes their merge from a base of its own making. A file the
// head put back as it was at one of them is one both wrote in that
// merge, and from that commit the head never moved it: so its mark
// would go unasked, and such a tree is left.
#[test]
fn a_tree_whose_head_and_main_meet_at_two_commits_is_left_to_its_writer() {
    let old = "v0\nb\nc\nd\ne\n";
    let (repo, ..) = tree("brought-crossed", "ours", "theirs");
    let base = main_gains(&repo, &[], &[("f", old)]);
    git_in(&repo, &["checkout", "-q", "-B", "topic", &base]);
    let first = main_gains(&repo, &[], &[("f", "v1\nb\nc\nd\ne\n")]);
    write(&repo, "x", "x\n");
    git_in(&repo, &["add", "x"]);
    git_in(&repo, &["commit", "-qm", "the head adds x"]);
    let earlier = git_in(&repo, &["rev-parse", "HEAD"]);
    git_in(&repo, &["merge", "-q", "--no-edit", &first]);
    write(&repo, "f", old);
    write(&repo, ".gitattributes", "f -merge\n");
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-qm", "the head puts f back"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    git_in(&repo, &["checkout", "-q", "main"]);
    git_in(&repo, &["merge", "-q", "--no-edit", &earlier]);
    let main = main_gains(&repo, &[], &[("f", "v1\nb\nc\nd\nv2\n")]);
    let refused = own_merge(&repo, &head, &main) == Some(1);
    let clean = weighed(&repo, &head, &main).is_ok_and(|merge| merge.clash.is_none());
    assert_eq!(
        ([refused, clean], tried(&repo, &head, &main, "f")),
        (
            [true, true],
            (
                unheeded_as(CROSSED),
                [head, "false".to_owned(), old.to_owned()]
            )
        ),
        "the tree's own git or the plain merge made another thing of a head and a main \
         that cross than the case is laid for, or such a tree had main taken in"
    );
}

// Council 000074, E: a head that meets main at more than one commit
// and clashes is told the clash alone. No mark was read there, and a
// guess at one says nothing of the files its writer has to mend.
#[test]
fn a_clash_of_a_head_that_meets_main_at_more_than_one_commit_is_told_alone() {
    let crossed = git_saying("b\nc", "M\0f\0");
    let unsaid = git_saying("b", "M\0f\0");
    let clash = "merge-net takes origin's main in itself only where git merges it with no \
                 clash, and merging it here clashes in f";
    assert_eq!(
        [&crossed as &Git, &unsaid].map(|git| clashing(" in f", git, "h", "m")),
        [clash.to_owned(), clash.to_owned()],
        "a head that meets main at more than one commit and clashes was told its own \
         git may merge the two otherwise, which nothing read; or one whose marks git \
         didn't say whole was told more than the clash"
    );
}
