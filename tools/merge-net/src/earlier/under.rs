//! Whether a round that read a commit under a head stands in for a round
//! at the head. A head that pins code from elsewhere, or changes what
//! judges this, waits for a round so that what it pins and judges by
//! is read. Where a round read an earlier commit of the head's own in
//! full, and every file the head's change pins or judges by merges as
//! that round read it, it was: what else the head adds is a change of
//! ours as any other, which merges on its green gate with its round
//! beside it. On 8 December a head that added comment lines to one .nix
//! file, past the commit of a lock cut its council had read, waited for
//! a second council of four that read no pin the first hadn't.

use std::collections::HashSet;
use std::path::Path;

use super::same::{THE_GATE, Unread, added_pins, in_full, pins_by_name, read_patch_id, whole_at};
use super::seen;
use crate::{git_at, short};

/// The newest commit under `commit`, off `main`, in the repo at `repo`,
/// that one of `rounds` read in full and whose reading stands for what
/// the head pins ([`merges_as_read`]). Only the head's own commits are
/// asked after, by one git, and only the rounds of those, so the
/// rounds' other bases cost nothing; each of the head's commits a
/// round read in full costs a few gits more, and a branch holds few.
/// One read that doesn't stand in is said, since the head then waits
/// with a round under it.
pub(super) fn read_under(
    repo: &Path,
    commit: &str,
    main: &str,
    rounds: &HashSet<seen::Read>,
) -> Option<String> {
    let own = git_at(
        repo,
        &["rev-list", "--end-of-options", &format!("{main}..{commit}")],
    )
    .ok()?;
    let mut whole = whole_at(repo, main, read_patch_id);
    // The head itself is among them, and no round read it in full, or
    // it wouldn't be asked after here.
    own.lines()
        .find(|under| {
            let reads = rounds.iter().filter(|read| read.commit == *under);
            if in_full(reads, &mut whole).is_empty() {
                return false;
            }
            let stands = merges_as_read(repo, under, commit, main);
            if !stands {
                eprintln!(
                    "merge-net: a round read {}, under {}, but what the head pins or judges \
                     by doesn't merge as that round read it, so that round doesn't stand in",
                    short(under),
                    short(commit)
                );
            }
            stands
        })
        .map(str::to_owned)
}

/// Whether every file `head`'s change pins or judges by ([`pinning`])
/// merges as the round of `under` read it: the file is at `head` as it
/// is at `under`, and was on `main` under the head as it was under
/// that commit, so the change to it that merges is the one read. The
/// second half is what a compare of the two commits alone lacks: a
/// head that took main in and put a lock, or a file that judges this,
/// back as the commit read had it holds that file as the round saw it,
/// and merging it undoes main's move unread. A head whose change pins
/// by no file isn't asked after here, and would be compared whole; a
/// git that fails vouches for nothing.
fn merges_as_read(repo: &Path, under: &str, head: &str, main: &str) -> bool {
    let base = |at: &str| git_at(repo, &["merge-base", main, at]);
    let (Ok(from), Ok(read_from)) = (base(head), base(under)) else {
        return false;
    };
    let Ok(pins) = pinning(repo, &from, head) else {
        return false;
    };
    let same = |one: &str, other: &str| {
        let mut asked = vec![
            "--literal-pathspecs",
            "diff",
            "--no-renames",
            "--name-only",
            "-z",
            one,
            other,
            "--",
        ];
        asked.extend(pins.iter().map(String::as_str));
        git_at(repo, &asked).is_ok_and(|moved| moved.is_empty())
    };
    same(under, head) && same(&read_from, &from)
}

/// The files by which the change from `from` to `head`, in the repo at
/// `repo`, pins or judges: each it moves that pins by its name or
/// judges whether a head needs a round, and each it adds a line to
/// that sets a pin. A file is named as the tree has it, so git can be
/// asked after it again: a patch names a file with a tab after it
/// where the name holds a space, and quotes one git would quote, so a
/// name the patch gives that isn't among those the change moves is
/// one that can't be asked after, and is why not.
fn pinning(repo: &Path, from: &str, head: &str) -> Result<Vec<String>, String> {
    let moved = git_at(
        repo,
        &[
            "diff",
            "--no-renames",
            "--name-only",
            "-z",
            from,
            head,
            "--",
        ],
    )?;
    let moved: HashSet<&str> = moved.split('\0').filter(|file| !file.is_empty()).collect();
    let mut pins: HashSet<String> = moved
        .iter()
        .filter(|file| THE_GATE.contains(file) || pins_by_name(file))
        .map(|file| (*file).to_owned())
        .collect();
    for (file, _) in added_pins(repo, from, head)? {
        let file = file.strip_suffix('\t').unwrap_or(&file);
        if !moved.contains(file) {
            return Err(format!("git names {file} in a way it can't be asked after"));
        }
        pins.insert(file.to_owned());
    }
    let mut pins: Vec<String> = pins.into_iter().collect();
    pins.sort();
    Ok(pins)
}

/// How a head is taken that a round under it stands in for
/// ([`Unread::Under`]), once `critical` has said whether that round
/// left a critical finding at the commit it read that nobody decided,
/// or one that can't be read: told where it left none, and held as it
/// would have been where it did, saying so. A round that objected to
/// the pin is no reading to merge it by, and the head's own findings
/// are asked after by its pull request and its own commit, which a
/// round asked of a commit under it alone is neither. Any other head
/// is taken as it was.
pub(super) fn stood(unread: Unread, critical: impl FnOnce(&str) -> bool) -> Unread {
    match unread {
        Unread::Under { read, told, held } => {
            if critical(&read) {
                Unread::Held(format!(
                    "{held}; a round did read {}, a commit under it, but left a critical \
                     finding there that nobody decided, or one that can't be read, so it \
                     doesn't stand in for the round at this head",
                    short(&read)
                ))
            } else {
                Unread::Told(told)
            }
        }
        other => other,
    }
}
