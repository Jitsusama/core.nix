use super::*;
use crate::scratch::Scratch;

use Touched::{Added, Changed, Input, Removed};

/// Runs git in `repo` with no user's or system's config, so a case reads
/// the same wherever it runs, and gives what it printed.
fn git_in(repo: &Path, arguments: &[&str]) -> String {
    let ran = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(arguments)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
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

    assert!(
        came_or_went(root, &first, Some(&second), ":held"),
        "a folder named :held that came with the change read as having stayed"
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
    assert!(
        !came_or_went(root, &first, Some(&second), "held")
            && came_or_went(root, &first, Some(&second), "came")
            && came_or_went(root, &first, None, "came")
            && !came_or_went(root, &second, None, "came"),
        "a folder on both sides came or went, or one on one side didn't"
    );
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    assert!(
        holds(unknown, "held").is_err_and(|why| why.contains("ls-tree"))
            && came_or_went(root, unknown, None, "held")
            && came_or_went(root, &first, Some(unknown), "held"),
        "a commit git doesn't have read as holding or lacking a folder"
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
fn only_what_git_diff_says_of_a_file_is_read_as_its_change() {
    assert_eq!(
        touched("A\tnew.nix\nM\tsome/old.nix\nD\tgone.nix\nT\tlink\n"),
        Some(vec![
            ("new.nix".to_owned(), Added),
            ("some/old.nix".to_owned(), Changed),
            ("gone.nix".to_owned(), Removed),
            ("link".to_owned(), Removed),
        ]),
        "a change of kind takes away the entry a listing gave"
    );
    assert_eq!(touched(""), Some(Vec::new()), "no change touches nothing");
    assert_eq!(touched("R100\ta\tb\n"), None, "a rename went unsaid");
    assert_eq!(
        touched("U\tboth.nix\n"),
        None,
        "an unmerged file went unsaid"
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
