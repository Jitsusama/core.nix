use super::*;
use crate::scratch::Scratch;

use Touched::{Added, Changed, Input, Removed};

/// What a case's git is run with: no user's or system's config, and a
/// name to commit by.
const ALONE: [(&str, &str); 6] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_AUTHOR_NAME", "t"),
    ("GIT_AUTHOR_EMAIL", "t@t"),
    ("GIT_COMMITTER_NAME", "t"),
    ("GIT_COMMITTER_EMAIL", "t@t"),
];

/// Runs git in `repo` with no user's or system's config, so a case reads
/// the same wherever it runs, and gives what it printed.
fn git_in(repo: &Path, arguments: &[&str]) -> String {
    let ran = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(arguments)
        .envs(ALONE)
        // Run under a hook, git names its own repository in these, and
        // the cases would make their commits there.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .expect("git ran");
    assert!(ran.status.success(), "git {arguments:?}: {ran:?}");
    String::from_utf8_lossy(&ran.stdout).trim().to_owned()
}

/// A repo of two commits, and each: the first holds `held/in/file` and
/// the file `plain`, and the second adds `:held/file` and `came/file`.
fn repo(test: &str) -> (Scratch, String, String) {
    let repo = Scratch::new(test);
    let commit = |files: &[&str]| {
        for file in files {
            let file = repo.join(file);
            fs::create_dir_all(file.parent().expect("under the repo")).expect("made");
            fs::write(file, "").expect("written");
        }
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "files"]);
        git_in(&repo, &["rev-parse", "HEAD"])
    };
    fs::create_dir_all(&repo).expect("made");
    git_in(&repo, &["init", "-q", "-b", "main"]);
    let first = commit(&["held/in/file", "plain"]);
    let second = commit(&[":held/file", "came/file"]);
    (repo, first, second)
}

#[test]
fn a_folder_whose_name_opens_with_a_colon_is_asked_of_by_that_name() {
    // Git reads a path opening with a colon as more than a name: `:held`
    // was asked of as `held`, which both commits hold, so a folder that
    // came read as having stayed, and a check that looked it up kept its
    // base's result.
    let (repo, first, second) = repo("probe-colon");
    let root = repo.to_str().expect("text");

    assert_eq!(
        (held(root, &first, ":held"), held(root, &second, ":held")),
        (Ok(false), Ok(true)),
        "a folder named :held wasn't asked of by that name"
    );
    assert!(
        came_or_went(root, &first, Some(&second), ":held"),
        "a folder named :held that came with the change read as having stayed"
    );
}

#[test]
fn the_trees_side_is_what_git_tracks_and_the_disk_still_has() {
    let (repo, _, second) = repo("probe-tree");
    let root = repo.to_str().expect("text");
    // A folder whose files the disk lost, their going not staged, and
    // one whose only file is staged and no commit's yet.
    fs::remove_dir_all(repo.join("came")).expect("removed");
    fs::create_dir_all(repo.join("staged")).expect("made");
    fs::write(repo.join("staged/file"), "").expect("written");
    git_in(&repo, &["add", "staged/file"]);

    assert_eq!(
        (
            tracked(root, "came"),
            tracked(root, "staged"),
            tracked(root, "held"),
            tracked(root, "held/in"),
            tracked(root, "plain"),
            tracked(root, ":held"),
            tracked(root, "hel"),
        ),
        (
            Ok(false),
            Ok(true),
            Ok(true),
            Ok(true),
            Ok(false),
            Ok(true),
            Ok(false)
        ),
        "a folder the disk lost, one staged, two kept, a file, one named oddly, half a name"
    );
    assert_eq!(
        (
            came_or_went(root, &second, None, "came"),
            came_or_went(root, &second, None, "staged"),
        ),
        (true, true),
        "a folder the disk lost went, and one staged came"
    );
}

#[test]
fn a_git_that_fails_with_no_word_is_said_to_have_said_nothing() {
    let (repo, first, second) = repo("probe-silent");
    let root = repo.to_str().expect("text");

    assert_eq!(
        git(&["-C", root, "diff", "--quiet", &first, &second]),
        Err("git ended with exit status: 1, saying nothing".to_owned()),
        "a git that failed and left no line"
    );
}

#[test]
fn a_tree_git_cant_be_asked_of_says_how_git_ended_and_what_it_said() {
    let nowhere = Scratch::new("probe-no-repo");
    fs::create_dir_all(&nowhere).expect("made");
    let root = nowhere.to_str().expect("text");

    let said = tracked(root, "held").expect_err("no repository answered");

    assert!(
        said.starts_with("git ended with exit status: 128, saying: fatal: not a git repo"),
        "how git ended, or its reason, is no part of why it couldn't say: {said}"
    );
}

#[test]
fn git_is_asked_whether_a_commit_holds_a_folder_and_only_a_folder() {
    // The stand-in git of the run cases answers as its writer believed
    // git does, so they held the code to that belief alone.
    let (repo, first, second) = repo("probe-git");
    let root = repo.to_str().expect("text");
    let holds = |commit: &str, folder: &str| held(root, commit, folder);

    assert_eq!(
        (
            holds(&first, "held"),
            holds(&first, "held/in"),
            holds(&first, "came"),
            holds(&second, "came"),
            holds(&first, "plain"),
            holds(&first, "held/in/file"),
        ),
        (
            Ok(true),
            Ok(true),
            Ok(false),
            Ok(true),
            Ok(false),
            Ok(false)
        ),
        "a folder, one under it, one that came later, and files of those names"
    );
    assert_eq!(
        (
            came_or_went(root, &first, Some(&second), "held"),
            came_or_went(root, &first, Some(&second), "came"),
            came_or_went(root, &first, None, "came"),
            came_or_went(root, &second, None, "came"),
        ),
        (false, true, true, false),
        "a folder on both sides, one that came by a commit, by the tree, and one the tree kept"
    );
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(
        (
            holds(unknown, "held").map_err(|why| why.contains("saying: fatal: ")),
            came_or_went(root, unknown, None, "held"),
            came_or_went(root, &first, Some(unknown), "held"),
        ),
        (Err(true), true, true),
        "a commit git doesn't have read as holding or lacking a folder, or lost git's reason"
    );
}

#[test]
fn a_path_git_would_quote_is_read_as_it_is_named() {
    // Git quotes a path with a character outside ASCII in its list of
    // changed files, by default, and one with a tab or a quote always.
    // Read quoted, the file and each folder above it were asked of by
    // names no commit holds: nothing came or went, and a check that
    // read them kept its base's result.
    let (repo, _, second) = repo("probe-quoted");
    let root = repo.to_str().expect("text");
    let named = "caf\u{e9}/a\tb";
    fs::create_dir_all(repo.join("caf\u{e9}")).expect("made");
    fs::write(repo.join(named), "").expect("written");
    git_in(&repo, &["add", "."]);
    git_in(&repo, &["commit", "-qm", "named oddly"]);
    let third = git_in(&repo, &["rev-parse", "HEAD"]);

    assert_eq!(
        touched_since(root, &second, Some(&third)),
        Some(vec![(named.to_owned(), Added)]),
        "a path git quotes wasn't read as it is named"
    );
}

#[test]
fn a_tree_with_changes_holds_a_folder_by_the_files_git_tracks_there() {
    // Nix reads a tree with changes in it by the files git tracks. The
    // disk was asked instead, where a folder only untracked or ignored
    // files keep is still a folder: one whose tracked files all went
    // read as having stayed, and its check kept its base's result.
    let (repo, _, second) = repo("probe-tracked");
    let root = repo.to_str().expect("text");
    git_in(&repo, &["rm", "-r", "-q", "held"]);
    for untracked in ["held/left", "new/left"] {
        let file = repo.join(untracked);
        fs::create_dir_all(file.parent().expect("under the repo")).expect("made");
        fs::write(file, "").expect("written");
    }

    assert_eq!(
        (
            came_or_went(root, &second, None, "held"),
            came_or_went(root, &second, None, "new"),
            came_or_went(root, &second, None, "came"),
        ),
        (true, false, false),
        "a folder whose tracked files went, one only untracked files make, and one kept"
    );
}

#[test]
fn a_folder_is_asked_of_from_the_commits_root_wherever_git_is_run() {
    // `ls-tree` lists from the folder git is run in, and of a folder
    // not under it says nothing, ending 0, which reads as the commit
    // lacking it on both sides: nothing came or went, and nothing says so.
    let (repo, first, _) = repo("probe-root");
    let under = repo.join("held");

    assert_eq!(
        held(under.to_str().expect("text"), &first, "held/in"),
        Ok(true),
        "asked from a folder under the root, the commit read as lacking a folder it holds"
    );
}

#[test]
fn a_folder_is_still_there_by_a_tracked_file_the_disk_has_and_a_failed_ask_is_kept() {
    let files = |named: &[&str]| named.iter().map(|file| (*file).to_owned()).collect();
    let asked = std::cell::RefCell::new(Vec::new());
    let by = |kept: &[&str], gone: Result<&[&str], &str>| {
        still_there(&|which| {
            asked.borrow_mut().push(which.join(" "));
            if which.is_empty() {
                Ok(files(kept))
            } else {
                gone.map(files).map_err(str::to_owned)
            }
        })
    };
    assert_eq!(
        (
            by(&["f/a", "f/b"], Ok(&["f/a"])),
            by(&["f/a", "f/b"], Ok(&["f/a", "f/b"])),
            by(&["f/a"], Ok(&[])),
            by(&["f/a"], Err("git ended with a signal")),
        ),
        (
            Ok(true),
            Ok(false),
            Ok(true),
            Err("git ended with a signal".to_owned())
        ),
        "a folder that lost some of its files, all of them, none, and one git couldn't \
         say what it lost of"
    );
    asked.borrow_mut().clear();
    assert_eq!(
        by(&[], Err("unasked")),
        Ok(false),
        "a folder git tracks nothing in"
    );
    assert_eq!(
        *asked.borrow(),
        [""],
        "what the disk lost was asked of a folder git tracks nothing in"
    );
}

#[test]
fn a_folder_whose_name_holds_a_newline_is_said_on_the_one_line() {
    let said = unasked("the working tree", "a\nchanged-checks: forged", "why");
    assert!(
        said.contains(" holds a\\nchanged-checks: forged, so it is taken as")
            && !said.contains('\n'),
        "a folder's name began a line of its own: {said}"
    );
}

#[test]
fn a_word_of_gits_that_doesnt_read_is_said_short_and_on_one_line() {
    assert_eq!(
        touched("a\nline of its own\0x\0"),
        Err("a\\nline of its own is no change it was asked for".to_owned()),
        "a status with a newline in it wasn't kept to the line"
    );
    assert_eq!(
        touched(&format!("{}\0x\0", "R".repeat(40))),
        Err(format!("{} is no change it was asked for", "R".repeat(20))),
        "a long word that is no status was said whole"
    );
}

/// What `touched` reads of what git `said`, where it reads.
fn read(said: &str) -> Option<Files> {
    touched(said).ok()
}

#[test]
fn only_what_git_diff_says_of_a_file_is_read_as_its_change() {
    assert_eq!(
        read("A\0new.nix\0M\0some/old.nix\0D\0gone.nix\0T\0link\0"),
        Some(vec![
            ("new.nix".to_owned(), Added),
            ("some/old.nix".to_owned(), Changed),
            ("gone.nix".to_owned(), Removed),
            ("link".to_owned(), Removed),
        ]),
        "a change of kind takes away the entry a listing gave"
    );
    assert_eq!(read(""), Some(Vec::new()), "no change touches nothing");
    assert_eq!(read("R100\0a\0b\0"), None, "a rename went unsaid");
    assert_eq!(read("U\0both.nix\0"), None, "an unmerged file went unsaid");
    assert_eq!(read("M\0a\0A\0"), None, "a status with no name went unsaid");
    assert_eq!(
        read("A\tnew.nix\n"),
        None,
        "a list whose names end with no NUL, which git may have quoted, was read"
    );
    assert_eq!(
        (read("M\0a"), read("M\0a\0A\0b")),
        (None, None),
        "a last name no NUL ends, as a list cut short leaves one, was read as a file"
    );
    assert_eq!(read("M\0\0"), None, "a name of nothing was read as a file");
    assert_eq!(
        (
            touched("M\0a").err().as_deref(),
            touched("M\0a\0A\0").err().as_deref(),
            touched("M\0\0").err().as_deref(),
            touched("R100\0a\0b\0").err().as_deref(),
        ),
        (
            Some("its last name is ended by no NUL"),
            Some("A has no name after it"),
            Some("M is followed by a name of nothing"),
            Some("R100 is no change it was asked for"),
        ),
        "a list that doesn't read doesn't say what of it didn't"
    );
}

#[test]
fn a_lock_that_moved_inputs_is_touched_as_them_and_one_that_cant_say_whole() {
    let input = format!("/nix/store/{}-source", "a".repeat(32));
    let lock = || (LOCK.to_owned(), Changed);
    let other = ("a.nix".to_owned(), Changed);
    assert_eq!(
        inputs_apart(vec![other.clone(), lock()], || {
            Ok(BTreeSet::from([input.clone()]))
        }),
        Ok(vec![other.clone(), (input, Input)]),
        "the lock wasn't given as the input it moved"
    );
    assert_eq!(
        inputs_apart(vec![lock()], || Err("why".to_owned())),
        Err((vec![lock()], "why".to_owned())),
        "a lock change that reaches every check was dropped, or its cause"
    );
    assert_eq!(
        inputs_apart(vec![other.clone()], || panic!("the lock was read")),
        Ok(vec![other]),
        "an untouched lock was read"
    );
}
