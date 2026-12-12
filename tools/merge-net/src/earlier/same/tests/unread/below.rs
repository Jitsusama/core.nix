//! The tests of what a head of ours that merges on its gate unread is
//! told of a round under it: the newest of its own commits a round read
//! in full is named, so the line says what no round read rather than
//! that none read its change.

use std::fs;

use super::super::super::*;
use super::super::{mirror, round, unmerged};
use super::{committed, pinned_then_put_back};

/// How ready takes `head` in `repo`, a head of ours moving module.nix
/// and words.txt from main, by the `rounds` this machine holds.
fn taken_by(repo: &Path, head: &str, rounds: &[seen::Read]) -> Result<Option<String>, String> {
    let files = ["module.nix".to_owned(), "words.txt".to_owned()];
    let rounds: HashSet<seen::Read> = rounds.iter().cloned().collect();
    beside(judged_in_repo(
        repo,
        (head, "main", &files),
        || Ok(rounds),
        || mirror(&[], &[], &[]),
        &unmerged(),
    ))
}

/// What a head is told of the round that read `read`, under it.
fn told_below(read: &str, head: &str) -> String {
    format!(
        "{}; a round did read {}, a commit under it, in full, so what no round read is \
         what {} adds over that; it merges on its green gate all the same, and a council \
         (review_ask) at this head runs beside it, its findings the next change",
        seen::unread(short(head)),
        short(read),
        short(head)
    )
}

// 12 December: six writers each said in a landing that the line «no
// review round of ours read HEAD, nor an earlier commit of the same
// change» read wrong, a round of theirs having read a commit under the
// head, to which the head added a mend or tests and docs.
#[test]
fn an_unread_head_of_ours_is_told_the_newest_commit_under_it_a_round_read() {
    let repo = pinned_then_put_back("taken-below");
    fs::write(repo.join("words.txt"), "one\n").unwrap();
    let first = committed(&repo, "one");
    fs::write(repo.join("words.txt"), "one\ntwo\n").unwrap();
    let second = committed(&repo, "two");
    fs::write(repo.join("words.txt"), "one\ntwo\nthree\n").unwrap();
    let head = committed(&repo, "three");
    let oldest = taken_by(&repo, &head, &[round(&first, None)]);
    let newest = taken_by(&repo, &head, &[round(&first, None), round(&second, None)]);
    // A round that read the second commit from the first read less
    // than the change under the head, and one of a commit the head
    // doesn't hold read nothing of it.
    let partway = taken_by(&repo, &head, &[round(&second, Some(&first))]);
    let aside = taken_by(&repo, &head, &[round(&"0".repeat(40), None)]);
    let none = taken_by(&repo, &head, &[]);
    // One that read the head itself from the second commit read what
    // the head adds over the first, so that isn't said to be unread.
    let both = taken_by(
        &repo,
        &head,
        &[round(&first, None), round(&head, Some(&second))],
    );
    fs::remove_dir_all(&repo).unwrap();
    let both = both.map(Option::unwrap_or_default);
    assert!(
        both.as_ref().is_ok_and(|said| said.contains(&format!(
            "(read from: {}), so it doesn't stand for the commits under it; a round did \
             read {}, a commit under it, in full; it merges on its green gate",
            short(&second),
            short(&first)
        ))),
        "a head a round read from partway up, over a commit read in full, wasn't told both, \
         or was told that what it adds over the one read in full is what no round read: \
         {both:?}"
    );
    assert_eq!(
        oldest,
        Ok(Some(told_below(&first, &head))),
        "a head two commits past the one a round read in full wasn't told that round"
    );
    assert_eq!(
        newest,
        Ok(Some(told_below(&second, &head))),
        "of two commits under the head that rounds read in full, the older was named"
    );
    for (told, how) in [
        (
            partway,
            "read a commit under it only from partway up the branch",
        ),
        (aside, "read a commit the head doesn't hold"),
        (none, "read nothing"),
    ] {
        assert!(
            told.as_ref().is_ok_and(|said| said
                .as_ref()
                .is_some_and(|said| said.contains("merges on its green gate")
                    && !said.contains("a round did read"))),
            "a head whose rounds {how} was told a round read a commit under it, or held: \
             {told:?}"
        );
    }
}
