//! Cases for a reader's yes carried to a head made again.

use super::super::carry::{id_within, said, weighed};
use super::super::{LIST, READER};
use super::{HEAD, LINES, cut, holding, kept, sided};
use crate::state::short;

/// What a carry came to, in words: the files a yes was carried for,
/// or why none was, as its refusal says it before what to do.
fn came(carried: Result<Vec<String>, String>) -> String {
    match carried {
        Ok(files) => format!("carried for {}", files.join(" ")),
        Err(refused) => {
            let halves = refused.split_once(": ");
            let why = halves.map_or(refused.as_str(), |(_, why)| why);
            why.split("; ").next().unwrap_or(why).to_owned()
        }
    }
}

// A head made again on a newer main, or squashed, is a new commit
// with none of its own under it, so `ready` finds its reader's yes
// nowhere and eleven such heads stood unread with no byte of a
// listed file moved. Where the listed files the new head moves are
// those that were read, each the same, and main moved none of them
// since, the yes is carried: here from a head of two commits to one
// made again as a single commit on a main that moved another file.
#[test]
fn a_yes_is_carried_to_a_head_made_again_whose_listed_files_are_as_read() {
    let (repo, main) = sided("his-side-carried");
    cut(&repo, ("old", &main), &["side/whole.rs"], LINES[1]);
    let old = kept(&repo, &["mine.rs"], LINES[1]);
    let moved = cut(&repo, ("trunk", &main), &["other.rs"], LINES[1]);
    let both = ["side/whole.rs", "mine.rs"];
    let new = cut(&repo, ("new", &moved), &both, LINES[1]);
    let held = [(old.as_str(), "success")];
    assert_eq!(
        weighed(&repo, (&old, &new), &moved, &holding(&held)),
        Ok(vec!["side/whole.rs".to_owned()]),
        "a yes wasn't carried to a head made again on a newer main as one commit, though \
         the listed file it moves is as it was read and main moved none of its listed files"
    );
    let longest = said(&"i".repeat(id_within()), &old);
    assert_eq!(
        (said("2f95756a", &old), longest.chars().count()),
        (format!("2f95756a, carried from {old}"), 140),
        "a carried yes doesn't say its id and the commit it came from, or the longest id a \
         carry takes doesn't fill what GitHub keeps of a status"
    );
}

// A reader's no is taken back by a reader's own yes and by nothing
// else. A carry to a head that bears one, or that has one on a
// commit under it whose listed files are as the head's, would write
// a newer yes over it, by a command the refusal itself names, with
// no one having read the head again.
#[test]
fn a_yes_is_carried_over_no_readers_no_on_the_new_head_or_under_it() {
    let (repo, main) = sided("his-side-denied");
    let old = cut(&repo, ("old", &main), &["side/whole.rs"], LINES[1]);
    let moved = cut(&repo, ("trunk", &main), &["other.rs"], LINES[1]);
    let under = cut(&repo, ("new", &moved), &["side/whole.rs"], LINES[1]);
    let new = kept(&repo, &["mine.rs"], LINES[1]);
    let yes = (old.as_str(), "success");
    let ask = |new: &str, held: &[(&str, &str)]| {
        came(weighed(&repo, (&old, new), &moved, &holding(held)))
    };
    let denied = |new: &str, at: &str| {
        format!(
            "the newest status named his-side/read that GitHub holds for {}, on {}, says \
             failure, a reader's no, which no carry takes back",
            short(new),
            short(at)
        )
    };
    assert_eq!(
        [
            ask(&new, &[yes, (new.as_str(), "failure")]),
            ask(&new, &[yes, (under.as_str(), "failure")]),
            ask(&under, &[yes, (under.as_str(), "failure")]),
            ask(&new, &[yes]),
        ],
        [
            denied(&new, &new),
            denied(&new, &under),
            denied(&under, &under),
            "carried for side/whole.rs".to_owned(),
        ],
        "a yes was carried to a head that bears a reader's no, or that has one on a commit \
         under it whose listed files are as its own, so the carry took the no back; or \
         none was carried to the same head with no such no"
    );
}

// The tool holds a carry, whoever runs it. A yes is carried from the
// commit that bears it and no other, so one under the old head, or
// a no, carries nothing; nor is one carried to a head whose listed
// files differ from those read, by a byte or by a file, nor past a
// main that moved one of them, which the new head kept its own side
// of: there nobody has read what the two make together.
#[test]
fn a_yes_is_carried_from_no_commit_whose_read_doesnt_cover_the_new_head() {
    let (repo, main) = sided("his-side-uncarried");
    let under = cut(&repo, ("old", &main), &["side/whole.rs"], LINES[1]);
    let old = kept(&repo, &["mine.rs"], LINES[1]);
    let moved = cut(&repo, ("trunk", &main), &["other.rs"], LINES[1]);
    let again = |branch: &str, files: &[&str], words: &str| {
        cut(&repo, (branch, moved.as_str()), files, words)
    };
    let same = again("same", &["side/whole.rs"], LINES[1]);
    let other = again("other", &["side/whole.rs"], LINES[2]);
    let more = again("more", &["side/whole.rs", "side/folder/in.rs"], LINES[1]);
    let none = again("none", &["mine.rs"], LINES[1]);
    let outran = cut(&repo, ("outran", &main), &["side/whole.rs"], LINES[2]);
    let own = cut(&repo, ("own", &outran), &["side/whole.rs"], LINES[1]);
    let ask = |old: &str, new: &str, main: &str, held: &[(&str, &str)]| {
        came(weighed(&repo, (old, new), main, &holding(held)))
    };
    let yes = [(old.as_str(), "success")];
    let unsaid = |_: &str| Err("gh api: no answer within 20 seconds".to_owned());
    let at = short(&old);
    let unborne = format!(
        "{old} bears no status named his-side/read at GitHub, and a yes is carried only from \
         the commit it was written on"
    );
    assert_eq!(
        [
            ask(&old, &same, &moved, &[]),
            ask(&old, &same, &moved, &[(under.as_str(), "success")]),
            ask(&old, &same, &moved, &[(old.as_str(), "failure")]),
            ask(&old, &other, &moved, &yes),
            ask(&old, &more, &moved, &yes),
            ask(&old, &none, &moved, &yes),
            ask(&old, &own, &outran, &yes),
            ask(HEAD, &same, &moved, &yes),
            came(weighed(&repo, (&old, &same), &moved, &unsaid)),
        ],
        [
            unborne.clone(),
            unborne,
            format!("the newest status named his-side/read on {at} says failure, which is no yes"),
            format!(
                "what the head moves of {LIST} isn't as it was read on {at}: the two differ in \
                 side/whole.rs"
            ),
            format!(
                "the two don't move the same files of {LIST}, where a change can reach the \
                 person: {} moves side/folder/in.rs, side/whole.rs, and the yes was written of \
                 side/whole.rs",
                short(&more)
            ),
            format!("{} moves no file of {LIST}", short(&none)),
            format!(
                "origin's main moved side/whole.rs since {at} left it, which the head moves \
                 too, so the read covers nothing of what the two make together"
            ),
            format!("git here holds no commit {HEAD}"),
            format!(
                "GitHub didn't say whether a yes stands on {at}: gh api: no answer within 20 \
                 seconds"
            ),
        ],
        "a yes was carried from a commit that bears none, from one under the old head or \
         from a no; to a head whose listed file differs, that moves another listed file or \
         none, or that kept its own side of a file main moved; from a commit git doesn't \
         hold; or where GitHub didn't answer; or its refusal says another cause"
    );
    assert_eq!(
        weighed(&repo, (&old, &other), &moved, &holding(&yes)),
        Err(format!(
            "merge-net carries no yes from {at} to {}: what the head moves of {LIST} isn't as \
             it was read on {at}: the two differ in side/whole.rs; ask a his-side reader to \
             read {other}, who writes the yes with merge-net his-side-read {other} ID, ID \
             being the id of the message that says so; {READER}",
            short(&other)
        )),
        "a head whose yes isn't carried isn't told what merge-net did, why, and how its \
         read is asked"
    );
}
