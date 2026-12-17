//! The cases of a replay's merge made apart from the tree's own
//! repository (`archived/apart.rs`): what the tree's config and attributes
//! name starts nothing, and what the merge then says and refuses.

use super::*;

impl Tree {
    /// `commit` again with a signature in its header, as a forge signs
    /// main's merges, and as a session can write one: its id.
    fn signed(&self, commit: &str) -> String {
        let whole = self.said(&["cat-file", "commit", commit]);
        let (header, message) = whole.split_once("\n\n").expect("a commit with no message");
        let file = self.top().join(".git/signed");
        fs::write(
            &file,
            format!(
                "{header}\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n iQEzBAABCAAdFiEE\n \
                 -----END PGP SIGNATURE-----\n\n{message}\n"
            ),
        )
        .expect("the signed commit wasn't written");
        self.said(&["hash-object", "-t", "commit", "-w", ".git/signed"])
    }

    /// Have the tree's config and attributes, which a fenced session can
    /// write, name a program of its own in `folder` for each thing git
    /// starts of a merge or of a commit it reads or makes, so what ran
    /// says which (`testing::planted`): a merge driver for every file, by
    /// its git folder's attributes; a filter for every file, by its
    /// files' own; and the program that checks a signature, or makes one
    /// for each commit.
    fn plants(&self, folder: &Path) {
        let planted = |role: &str| crate::testing::planted(folder, role);
        for (key, value) in [
            ("merge.planted.driver", planted("driver")),
            ("merge.renormalize", "true".to_owned()),
            ("filter.planted.clean", format!("{}; cat", planted("clean"))),
            (
                "filter.planted.smudge",
                format!("{}; cat", planted("smudge")),
            ),
            ("log.showSignature", "true".to_owned()),
            ("commit.gpgSign", "true".to_owned()),
            ("gpg.program", planted("gpg")),
        ] {
            self.said(&["config", key, &value]);
        }
        for (attributes, asks) in [
            (".git/info/attributes", "* merge=planted\n"),
            (".gitattributes", "* filter=planted\n"),
        ] {
            fs::write(self.top().join(attributes), asks).expect("the attributes weren't written");
        }
    }
}

/// Fail unless git, asked `each` in `tree`'s own repository, runs every
/// one of `roles` planted in `folder`: a plant that never fires would
/// pass each case that says nothing ran.
fn fires_in_its_own(tree: &Tree, folder: &Path, each: &[&[&str]], roles: &[&str]) {
    for arguments in each {
        tree.said(arguments);
    }
    let own = crate::testing::ran(folder);
    for role in roles {
        assert!(
            own.iter().any(|one| one.as_str() == *role),
            "git in the tree's own repository never ran the {role} planted, only {own:?}"
        );
    }
}

/// The lines of the file main and a change both move in [`both_moved`].
const LINES: &str = "1\n2\n3\n4\n5\n6\n7\n8\n";

/// main and a change that each moved one end of `modules/one/a`, so a
/// replay merges the file's two sides: the base, the change's head and
/// main's.
fn both_moved(tree: &Tree) -> (String, String, String) {
    let base = tree.wrote("modules/one/a", LINES, "start");
    tree.said(&["checkout", "-q", "-b", "change"]);
    let head = tree.wrote("modules/one/a", &LINES.replace('1', "one"), "change one");
    tree.said(&["checkout", "-q", "main"]);
    let kept_head = tree.wrote("modules/one/a", &LINES.replace('8', "eight"), "main moves");
    (base, head, kept_head)
}

/// Fail unless `modules/one/a` at `commit` holds what main and the
/// change of [`both_moved`] each moved.
fn holds_both_moves(tree: &Tree, commit: &str) {
    assert_eq!(
        tree.said(&["cat-file", "-p", &format!("{commit}:modules/one/a")]),
        LINES.replace('1', "one").replace('8', "eight").trim(),
        "the file both moved isn't git's own merge of the two"
    );
}

/// `head`'s change from `base` replayed in `scratch` onto `onto`, the
/// one head of main's that's kept.
fn onto_kept(
    tree: &Tree,
    base: &str,
    head: &str,
    onto: &str,
    scratch: &Path,
) -> Result<Option<Replayed>, String> {
    replayed(tree.top(), base, head, "main", &kept(&[onto]), scratch)
}

// Every failure of the merge was said as a change that doesn't apply, so
// git failing apart from the tree read as a run of conflicts, and the run
// went on quietly without its replay.
#[test]
fn a_merge_git_cant_make_isnt_said_as_a_conflict() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    let start = tree.wrote("modules/one/a", "one\n", "start");
    let apart = Apart::new(tree.top(), scratch.path()).expect("no repository apart");
    let why = applied(&apart, &start, &"0".repeat(40)).expect_err("merged onto no commit");
    assert!(
        why.contains("git couldn't merge") && !why.contains("doesn't apply"),
        "git's own failure was said as a conflict: {why}"
    );
}

// The tree's attributes, in its files and in its git folder, ask git to
// merge a file both sides moved by keeping both sides' lines, which the
// tree's own repository does; apart, none is read, and the two sides of
// one line conflict as text does.
#[test]
fn a_replay_merges_as_text_whatever_the_trees_attributes_ask() {
    let tree = Tree::new();
    let scratch = tempfile::tempdir().expect("no scratch");
    tree.wrote(".gitattributes", "* merge=union\n", "attributes");
    fs::write(tree.top().join(".git/info/attributes"), "* merge=union\n")
        .expect("the attributes weren't written");
    let start = tree.wrote("modules/one/a", "one\n", "start");
    let theirs = tree.wrote("modules/one/a", "theirs\n", "theirs");
    tree.said(&["checkout", "-q", "-b", "change", &start]);
    let ours = tree.wrote("modules/one/a", "ours\n", "ours");
    let why = onto_kept(&tree, &start, &ours, &theirs, scratch.path());
    assert!(
        why.as_ref()
            .is_err_and(|why| why.contains("doesn't apply cleanly")),
        "the two sides of one line were merged as the tree's attributes ask: {why:?}"
    );
    // In the tree's own repository the same merge keeps both, so the
    // attributes are ones git reads.
    tree.said(&[
        "merge-tree",
        "--write-tree",
        "--merge-base",
        &start,
        &theirs,
        &ours,
    ]);
}

// The empty tree the merge is told to read attributes from is named as
// the tree names its objects: named by SHA-1 in a tree of SHA-256, git
// refused each merge of a file both sides moved, the first that asks a
// file's attributes, and the change read as one that doesn't apply.
#[test]
fn a_change_is_replayed_in_a_tree_whose_objects_are_named_by_sha256() {
    let tree = Tree::of("sha256");
    let scratch = tempfile::tempdir().expect("no scratch");
    let (base, head, kept_head) = both_moved(&tree);
    let replay = onto_kept(&tree, &base, &head, &kept_head, scratch.path())
        .expect("the replay of a SHA-256 tree's change was refused")
        .expect("nothing of a SHA-256 tree's change was replayed");
    holds_both_moves(&tree, &replay.commit);
}

// The repository a replay merges in is made only in a scratch that's the
// person's alone, since git reads that repository's config: a scratch
// another could have made first, as a link stands for, is refused, and
// nothing is written through it.
#[test]
fn a_replay_is_refused_where_the_scratch_isnt_the_persons_alone() {
    let tree = Tree::new();
    let folder = tempfile::tempdir().expect("no folder");
    let (kept_head, base, head) = moved_since_kept(&tree, "modules/two/b");
    let elsewhere = folder.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("no folder for the link");
    let scratch = folder.path().join("scratch");
    std::os::unix::fs::symlink(&elsewhere, &scratch).expect("no link");
    let why = onto_kept(&tree, &base, &head, &kept_head, &scratch);
    assert!(
        why.as_ref()
            .is_err_and(|why| why.contains("no scratch of its own")),
        "a replay went on in a scratch that's a link: {why:?}"
    );
    let written = fs::read_dir(&elsewhere).expect("no folder").count();
    assert_eq!(written, 0, "the replay wrote through the link");
}

// A fenced session can write its tree's config and attributes, and a gate
// kept to the lent builders still replays its change. The merge git made
// in the tree's own repository ran the merge driver they named for a file
// both main and the change moved, and with `merge.renormalize` their
// filters, as the person, outside the fence of the session that wrote
// them.
#[test]
fn a_replay_runs_nothing_the_repository_says_of_a_merge() {
    let tree = Tree::new();
    let folder = tempfile::tempdir().expect("no folder");
    let (base, head, kept_head) = both_moved(&tree);
    let head = tree.signed(&head);
    tree.plants(folder.path());
    let scratch = folder.path().join("scratch");
    let replay = onto_kept(&tree, &base, &head, &kept_head, &scratch)
        .expect("the replay was refused")
        .expect("nothing was replayed");
    let ran = crate::testing::ran(folder.path());
    assert!(ran.is_empty(), "the repository's {ran:?} ran");
    holds_both_moves(&tree, &replay.commit);
    // git makes a commit by `commit-tree` with no program, whatever the
    // config asks, so nothing planted is shown to fire for that one.
    fires_in_its_own(
        &tree,
        folder.path(),
        &[
            &[
                "merge-tree",
                "--write-tree",
                "--merge-base",
                &base,
                &kept_head,
                &head,
            ],
            &["show", "-s", "--format=%an", &head],
        ],
        &["driver", "clean", "smudge", "gpg"],
    );
}

// git checks a commit's signature, as it shows or lists one, with the
// program its config names, where that config asks every signature shown;
// a forge signs main's merges, and a session can write a signed commit.
#[test]
fn reading_mains_commits_runs_nothing_the_repository_says() {
    let tree = Tree::new();
    let folder = tempfile::tempdir().expect("no folder");
    tree.wrote("modules/one/a", "one\n", "start");
    let landed = tree.wrote("modules/two/b", "two\n", "landed");
    let landed = tree.signed(&landed);
    tree.said(&["update-ref", "refs/heads/main", &landed]);
    let evaluated = tree.said(&["rev-parse", "HEAD^{tree}"]);
    tree.plants(folder.path());
    assert_eq!(
        kept_by_tree(tree.top(), &landed, "main", &kept(&[&evaluated])),
        kept(&[&landed]),
        "a signed commit of main's holding the kept tree wasn't found"
    );
    let ran = crate::testing::ran(folder.path());
    assert!(ran.is_empty(), "the repository's {ran:?} ran");
    fires_in_its_own(
        &tree,
        folder.path(),
        &[&["log", "-1", "--format=%H", &landed]],
        &["gpg"],
    );
}
