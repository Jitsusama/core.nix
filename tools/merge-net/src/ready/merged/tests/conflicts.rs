//! How a merge that conflicts names its files, case by case: how many
//! are named, from where each is named and what is never read as one.
//! A file of its own, so the cases beside it stay short of a long file.

use super::*;

#[test]
fn a_conflict_in_many_files_names_the_first_few_and_counts_the_rest() {
    // The refusal is one line, which five paths would bury.
    let (repo, _) = repo("conflicts-many");
    let files = ["a", "b", "c", "d", "e"];
    let mut main = String::new();
    for file in files {
        main = add(&repo, file, "main's\n");
    }
    git_in(&repo, &["checkout", "-q", "topic"]);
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
    git_in(&repo, &["branch", "-f", "topic"]);
    let mut main = String::new();
    for file in ["folder/inner", "gone", odd] {
        main = add(&repo, file, "main's\n");
    }
    git_in(&repo, &["checkout", "-q", "topic"]);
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
