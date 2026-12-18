//! The cases of the address a head's commits bear: how main's own is
//! told, which heads may merge, and what one refused is told.

use super::*;

/// A head and the main it is asked against, by their whole names.
const HEADS: (&str, &str) = (
    "19d3faf735635eaed94dbe97c44b0450d4a92668",
    "30bc626d138622facf83821cd2ba07a4812acad9",
);

/// Main's own address in these cases, and another.
const OWN: &str = "own@home.example";
const OTHER: &str = "other@work.example";

/// The fields of commits that bear `own` in `owns` of them and
/// `other` in `others`, a line each.
fn fields(owns: usize, others: usize) -> String {
    let mut lines = vec![OWN; owns];
    lines.extend(vec![OTHER; others]);
    lines.join("\n")
}

/// The fields of 200 of main's commits, each bearing its own address
/// as author and committer.
fn mains() -> String {
    fields(400, 0)
}

#[test]
fn mains_own_address_is_the_one_in_most_of_its_fields() {
    let most = fields(21, 19);
    assert_eq!(
        mains_own(&most.lines().collect::<Vec<_>>()),
        Ok(OWN),
        "the address in 21 of 40 fields wasn't told as main's own"
    );
}

#[test]
fn mains_own_address_is_untold_of_few_commits_or_of_no_majority() {
    let few = fields(38, 0);
    assert_eq!(
        mains_own(&few.lines().collect::<Vec<_>>()),
        Err(Untold::Few(19)),
        "19 commits told which address main bears"
    );
    let split = fields(20, 20);
    assert_eq!(
        mains_own(&split.lines().collect::<Vec<_>>()),
        Err(Untold::Split(20)),
        "an address in exactly half of main's fields was told as its own"
    );
    let none = [""; 40];
    assert_eq!(
        mains_own(&none),
        Err(Untold::Split(20)),
        "no address, in most of main's fields, was told as main's own"
    );
}

#[test]
fn a_field_of_another_address_or_of_none_or_missing_is_counted() {
    assert_eq!(
        (
            others(2, &[OWN, OWN, OWN, OWN], OWN),
            others(2, &[OWN, OTHER, OWN, OWN], OWN),
            others(2, &[OWN, "", OWN, OWN], OWN),
            others(2, &[OWN, OWN, OWN], OWN),
        ),
        (0, 1, 1, 1),
        "a head's fields weren't counted as none wrong, one of another address, one \
         empty and one missing"
    );
}

#[test]
fn a_head_that_brings_no_commit_is_told_by_its_count_and_reads_no_address() {
    assert_eq!(
        judged(HEADS, 0, ("", ""), ""),
        Ok("19d3faf73563 brings no commit past main, so it bears no address to judge".to_owned()),
        "a head that brings no commit was judged by main's addresses, which weren't read"
    );
    assert!(
        judged(HEADS, 1, ("", ""), &mains()).is_err(),
        "a head whose one commit git said no address for was told to bring no commit"
    );
}

#[test]
fn a_head_whose_commits_bear_mains_own_address_may_merge_and_is_told_so() {
    assert_eq!(
        judged(HEADS, 1, (&fields(2, 0), ""), &mains()),
        Ok("the one commit 19d3faf73563 brings bears the address main does".to_owned()),
        "a head whose one commit bears main's address was refused, or told otherwise"
    );
    assert_eq!(
        judged(HEADS, 3, (&fields(6, 0), ""), &mains()),
        Ok("the 3 commits 19d3faf73563 brings bear the one address main does".to_owned()),
        "a head whose three commits bear main's address was refused, or told otherwise"
    );
}

#[test]
fn a_head_with_a_commit_under_another_address_is_refused_and_no_address_is_said() {
    let said = judged(HEADS, 3, (&fields(5, 1), ""), &mains())
        .expect_err("a head with a committer's field under another address may merge");
    assert_eq!(
        said,
        "the commits 19d3faf73563 brings past main, 3 of them, bear in 1 of their \
         author's and committer's fields another address than main's own, or none: \
         main's own is the one most of the last 200 commits under origin's main that \
         are not merges bear; `git log --format='%h %ae %ce' 30bc626d1386..19d3faf73563` \
         names each commit's, and `git log --no-merges -200 --format='%ae%n%ce' \
         origin/main | sort | uniq -c | sort -rn` counts main's, its first line the \
         one main bears; write the head's commits again under that one: in one shell \
         export GIT_AUTHOR_NAME, GIT_AUTHOR_EMAIL, GIT_COMMITTER_NAME and \
         GIT_COMMITTER_EMAIL as main's commits have them, and there `git rebase --exec \
         'git commit --amend --no-edit --reset-author' \"$(git merge-base origin/main \
         HEAD)\"` writes each again with its tree as it was, where a rebase or an amend \
         alone keeps the author's; push, and ask again: the pass changed-checks gave is \
         carried to a head whose tree is as it was, and the VM tests and the writers' \
         gate it owes, each held to a commit's own name, are owed again at the new one",
        "a head under another address wasn't refused in these words"
    );
    assert!(
        !said.contains('@'),
        "the refusal says an address, which a public log then holds: {said}"
    );
}

#[test]
fn a_head_whose_merges_alone_bear_another_address_is_told_to_write_it_with_no_such_merge() {
    let said = judged(HEADS, 3, (&fields(5, 1), &fields(1, 1)), &mains())
        .expect_err("a head with a merge under another committer's address may merge");
    assert_eq!(
        said,
        "the commits 19d3faf73563 brings past main, 3 of them, bear in 1 of their \
         author's and committer's fields another address than main's own, or none, each \
         in a merge among them, 1 of them: a merge bears the address of whoever made it, \
         and one a host makes when asked to bring a branch up from its base bears the \
         host's; main's own is the one most of the last 200 commits under origin's main \
         that are not merges bear, and `git log --format='%h %ae %ce' \
         30bc626d1386..19d3faf73563` names each commit's; write the head with no such \
         merge, in its own checkout: `git rebase origin/main` writes its other commits \
         again onto origin's main and leaves each merge out, or, where the merge is its \
         last commit, `git reset --hard HEAD^` and then `git merge origin/main` make that \
         merge again under the address the checkout's own commits bear; push, and ask \
         again: the pass changed-checks gave is carried to a head whose tree is as it \
         was, and the VM tests and the writers' gate it owes, each held to a commit's \
         own name, are owed again at the new one",
        "a head whose merge alone bears another address wasn't told to write it with no \
         such merge, or was told to export names its own commits bear already"
    );
    assert!(
        !said.contains('@'),
        "the refusal says an address, which a public log then holds: {said}"
    );
    let two = judged(HEADS, 5, (&fields(7, 3), &fields(1, 3)), &mains())
        .expect_err("a head with two merges under another address may merge");
    assert!(
        two.contains("5 of them, bear in 3 of their")
            && two.contains("each in a merge among them, 2 of them:"),
        "two merges that bear another address in three fields weren't counted so: {two}"
    );
}

#[test]
fn a_head_whose_own_commit_bears_another_address_too_is_told_to_write_each_again() {
    let said = judged(HEADS, 3, (&fields(3, 3), &fields(0, 2)), &mains())
        .expect_err("a head with a commit and a merge under another address may merge");
    assert!(
        said.contains("bear in 3 of their author's and committer's fields another address")
            && said.contains("--reset-author")
            && !said.contains("each in a merge among them"),
        "a head whose own commit bears another address beside its merge wasn't told to \
         write each commit again, which leaves the merge out as well: {said}"
    );
}

#[test]
fn a_merge_made_under_mains_own_address_is_a_commit_like_any_other() {
    assert_eq!(
        judged(HEADS, 3, (&fields(6, 0), &fields(2, 0)), &mains()),
        Ok("the 3 commits 19d3faf73563 brings bear the one address main does".to_owned()),
        "a head that took main in by a merge under main's own address was refused, or \
         told otherwise"
    );
}

#[test]
fn mains_own_address_is_told_where_its_fields_come_mixed_as_git_lists_them() {
    let mixed: Vec<&str> = (0..40)
        .map(|at| if at % 2 == 0 || at > 37 { OWN } else { OTHER })
        .collect();
    assert_eq!(
        mains_own(&mixed),
        Ok(OWN),
        "21 of 40 fields bore main's address, each beside another's, and it wasn't \
         told as main's own"
    );
}

#[test]
fn a_head_is_refused_on_no_guess_where_mains_address_cant_be_told() {
    assert_eq!(
        judged(HEADS, 1, (&fields(2, 0), ""), &fields(38, 0)),
        Err(
            "ready can't tell which address main bears: 19 commits that are not merges \
             stand under origin's main, and it takes 20 to tell; nothing is passed on a \
             guess: `git log --no-merges -200 --format='%ae%n%ce' origin/main | sort | \
             uniq -c | sort -rn` counts what stands, and whoever keeps main's merge \
             rules says which address a head is written under"
                .to_owned()
        ),
        "a head was passed, or refused in other words, where main held too few commits"
    );
    let said = judged(HEADS, 1, (&fields(2, 0), ""), &fields(200, 200))
        .expect_err("a head was passed where main's fields are split in half");
    assert!(
        said.contains(
            "of the last 200 commits under origin's main that are not merges, no one \
             address stands in more than half of the author's and committer's fields"
        ),
        "a main whose fields are split wasn't said so: {said}"
    );
}
