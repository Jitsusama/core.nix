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

use super::patch::added_pins;
use super::same::{THE_GATE, Unread, in_full, pins_by_name, read_patch_id, whole_at};
use super::seen;
use crate::gits::names;
use crate::{git_at, short};

/// The commits `commit` brings that `main` lacks, in the repo at
/// `repo`, a child before each of its parents, whatever their dates
/// say; none where git can't list them.
fn own(repo: &Path, commit: &str, main: &str) -> Option<String> {
    git_at(
        repo,
        &[
            "rev-list",
            "--topo-order",
            "--end-of-options",
            &format!("{main}..{commit}"),
        ],
    )
    .ok()
}

/// Whether one of `rounds` read the commit `under` in full, as `whole`
/// says of a range's.
fn read_whole(
    rounds: &HashSet<seen::Read>,
    under: &str,
    whole: &mut impl FnMut(&str, &str) -> bool,
) -> bool {
    let reads = rounds.iter().filter(|read| read.commit == under);
    !in_full(reads, whole).is_empty()
}

/// The newest commit under `commit`, off `main`, in the repo at `repo`,
/// that one of `rounds` read in full, whatever the head pins: what a
/// head that merges on its gate unread is told, so that its writer
/// isn't told no round read its change where one read all but its last
/// commits. On 12 December six writers each said that line read wrong
/// in a landing, a round having read a commit under the head.
fn read_below(
    repo: &Path,
    commit: &str,
    main: &str,
    rounds: &HashSet<seen::Read>,
) -> Option<String> {
    let own = own(repo, commit, main)?;
    let mut whole = whole_at(repo, main, read_patch_id);
    // The head itself is among them, and no round read it in full, or
    // it wouldn't be asked after here.
    own.lines()
        .find(|under| read_whole(rounds, under, &mut whole))
        .map(str::to_owned)
}

/// What a head that merges on its gate unread is told of the round
/// [`read_below`] finds under it; nothing where there is none. It names
/// the commit and concludes nothing from it. Its first wording went on
/// to say that what no round read is what the head adds over that
/// commit, which a round that read the head, or a commit between the
/// two, from partway up its branch made false, as did one only a
/// mirror holds: which commits stay unread is the writer's to see.
pub(super) fn told_below(
    repo: &Path,
    commit: &str,
    main: &str,
    rounds: &HashSet<seen::Read>,
) -> Option<String> {
    let read = read_below(repo, commit, main, rounds)?;
    Some(format!(
        "a round did read {}, a commit under it, in full",
        short(&read)
    ))
}

/// The newest commit under `commit`, off `main`, in the repo at `repo`,
/// that one of `rounds` read in full and whose reading stands for what
/// the head pins ([`merges_as_read`]). Only the head's own commits are
/// asked after, by one git, and only the rounds of those, so the
/// rounds' other bases cost nothing; what the head pins by is read
/// once, and each of its commits a round read in full costs three gits
/// more, where a branch holds few. One read that doesn't stand in is
/// said, since the head then waits with a round under it.
pub(super) fn read_under(
    repo: &Path,
    commit: &str,
    main: &str,
    rounds: &HashSet<seen::Read>,
) -> Option<String> {
    let own = own(repo, commit, main)?;
    let mut whole = whole_at(repo, main, read_patch_id);
    // The head itself is among them, and no round read it in full, or
    // it wouldn't be asked after here.
    let mut read = own
        .lines()
        .filter(|under| read_whole(rounds, under, &mut whole))
        .peekable();
    read.peek()?;
    let unsaid = |under: &str, why: &str| {
        eprintln!(
            "merge-net: a round read {}, under {}, but {why}, so that round doesn't stand in",
            short(under),
            short(commit)
        );
    };
    let pinned = base(repo, main, commit).and_then(|from| {
        let pins = pinning(repo, &from, commit)?;
        // No head held for its pins, so there is nothing a round
        // under it could have read in its place.
        if pins.is_empty() {
            return Err("its change names no file it pins or judges by".to_owned());
        }
        Ok((from, pins))
    });
    let (from, pins) = match pinned {
        Ok(pinned) => pinned,
        Err(why) => {
            let under = read.next()?;
            unsaid(under, &format!("what the head pins can't be read ({why})"));
            return None;
        }
    };
    read.find(|under| {
        let stands = merges_as_read(repo, (under, commit), (main, &from), &pins);
        match &stands {
            Ok(true) => {}
            Ok(false) => unsaid(
                under,
                "what the head pins or judges by doesn't merge as that round read it",
            ),
            Err(why) => unsaid(
                under,
                &format!("whether what the head pins merges as it read it can't be read ({why})"),
            ),
        }
        stands == Ok(true)
    })
    .map(str::to_owned)
}

/// The one commit at which `at` meets `main`, in the repo at `repo`.
/// A head that crosses main meets it at several, as one stacked on a
/// change that has since merged and that took main in before it did:
/// git then names whichever it likes as the base, and by the lower
/// change's own commit a lock the head kept over main's reads as one
/// main never moved. So more than one vouches for nothing.
pub(super) fn base(repo: &Path, main: &str, at: &str) -> Result<String, String> {
    let bases = git_at(repo, &["merge-base", "--all", main, at])?;
    let mut bases = bases.lines();
    match (bases.next(), bases.next()) {
        (Some(base), None) => Ok(base.to_owned()),
        _ => Err(format!(
            "{} doesn't meet {} at one commit alone",
            short(at),
            short(main)
        )),
    }
}

/// Whether `commit` meets `main` at more than one commit, in the repo
/// at `repo`, and may go on all the same: why it waits, with the way
/// out, where what it lands pins outside code or changes a file that
/// judges this, or can't be read. Git reads a change from whichever
/// of those commits it likes, and a round reads it from one as well:
/// on 8 December a council found that from the lower change's own
/// commit a lock the head kept over main's showed as no change, so a
/// lock-only pin was vouched for, and a round's patch matched, by a
/// change that isn't what lands. So such a head is judged by what it
/// lands, main against the merge, which is plain from any of them;
/// and one that lands a pin takes main in, which leaves it meeting
/// main at that commit alone, where a round reads what git does. A
/// git that can't say where they meet is why not, and is asked again:
/// taken as a head that meets main once, one a round read would pass
/// with its pin.
pub(super) fn crossed(repo: &Path, main: &str, commit: &str) -> Result<bool, String> {
    let at = short(commit);
    let met = git_at(repo, &["merge-base", "--all", main, commit]).map_err(|why| {
        format!(
            "where {at} meets main couldn't be read ({why}), so whether a round read what \
             it lands can't be told: ask ready again"
        )
    })?;
    let met = met.lines().count();
    if met < 2 {
        return Ok(false);
    }
    let lands = match lands(repo, main, commit) {
        Ok(tree) => match pinning(repo, main, &tree) {
            Ok(pins) => match pins.first() {
                Some(pin) => format!("what it lands pins or judges by {pin:?}"),
                None => return Ok(true),
            },
            Err(why) => format!("what it lands can't be read ({why})"),
        },
        Err(Unlanded::Clash) => {
            "what it lands can't be read (it merges into main with a clash)".to_owned()
        }
        Err(Unlanded::Unsaid(why)) => {
            return Err(format!(
                "{at} meets main at {met} commits, and what it lands couldn't be read \
                 ({why}), so whether a round read it can't be told: ask ready again, or \
                 take origin's main in by a merge, after which no such merge is asked for"
            ));
        }
        Err(Unlanded::Unmade(why)) => {
            return Err(format!(
                "{at} meets main at {met} commits, and what it lands isn't read, since no \
                 plain merge is made here, so whether a round read it can't be told: {why}; \
                 taking origin's main in by a merge is the other way, after which no such \
                 merge is asked for"
            ));
        }
    };
    Err(format!(
        "{at} meets main at {met} commits, and {lands}, which a round reads from one of them \
         and git from whichever it likes: take origin's main in by a merge, which leaves \
         it meeting main at one commit, push, and ask merge-net ready of that head, which \
         then waits for a round where it pins, as any head does"
    ))
}

/// What a head that meets main at more than one commit and lands
/// nothing that pins or judges is told, after `unread`, why no round
/// counts for it: that it goes on, and, aside, that GitHub may not
/// merge it. Git here merges such a head with no conflict by weighing
/// every commit the two meet at. GitHub has refused one as a conflict
/// all the same, after ready's yes, and its writer took main in and
/// gated the head again with nothing having said it might. The
/// caution stands in brackets, since what the caller says next is
/// said of this head and not of the one that takes main in.
pub(super) fn told_crossed(unread: &str, commit: &str) -> String {
    format!(
        "{unread}; {} meets main at more than one commit and lands nothing that pins or \
         judges (GitHub has refused such a head as a conflict where git merges it with \
         none: if it refuses this one, take origin's main in by a merge, push, and ask \
         ready of that head)",
        short(commit)
    )
}

/// Why merging a head into main made no tree to read.
enum Unlanded {
    /// The two clash: git writes a tree with its marks in, which no
    /// file would land as.
    Clash,
    /// Git didn't say, and why: nothing of the head, so it is asked
    /// again.
    Unsaid(String),
    /// No plain merge is made in the repository, and why
    /// (`unpinned.rs`): asked again it is the same, until what the
    /// reason names is taken out, so no asking again is told. The
    /// way that needs no such merge is told, since it works whatever
    /// the reason is (council 000074, F).
    Unmade(String),
}

/// The tree merging `commit` into `main` makes, in the repo at `repo`,
/// or why there is none. Asked here and not of the merge the rest of
/// `ready` weighs by, so what judges a pin stays in the files a head
/// can't change unread.
///
/// The merge is the plain one GitHub makes, whatever the tree or its
/// asker says of how a file merges (`gits::plain`). A lock's file
/// marked to keep "ours" by the head's own `.gitattributes`, on a
/// machine whose config names such a driver, merged here as main's,
/// and the pin the head lands read as none.
fn lands(repo: &Path, main: &str, commit: &str) -> Result<String, Unlanded> {
    let unsaid = |why: String| Unlanded::Unsaid(why);
    let merged = crate::gits::plain(repo)
        .map_err(Unlanded::Unmade)?
        .args(["merge-tree", "--write-tree", main, commit])
        .output()
        .map_err(|error| unsaid(format!("git didn't run: {error}")))?;
    let said = String::from_utf8_lossy(&merged.stdout);
    match (merged.status.code(), said.lines().next()) {
        (Some(0), Some(tree)) if !tree.is_empty() => Ok(tree.to_owned()),
        (Some(1), _) => Err(Unlanded::Clash),
        _ => {
            let why = String::from_utf8_lossy(&merged.stderr);
            Err(unsaid(match why.trim() {
                "" => format!("git merge-tree ended as {} and said nothing", merged.status),
                why => format!("git merge-tree failed: {why}"),
            }))
        }
    }
}

/// Whether a round of `commit` that read it from `read_from`, a commit
/// of `main`'s, in the repo at `repo`, was shown what the head pins.
/// Each file its change pins or judges by, from the one commit it
/// meets main at, must be at the commit read from as main had it
/// there, where the round's diff of the file is the head's change to
/// it, or as main has it now, where that diff holds each line the
/// merge lands. From a commit that held the file otherwise than both,
/// what lands can read as no change: from an earlier one, a pin main
/// has since moved and the head put back; from a later one, a pin
/// main took as the head has it and has since put back. Merged, either
/// moves main's pin unread, so such a round doesn't count as one that
/// read the whole change, and the head is taken as any no round read.
/// What this gives its writer: a pin the head lands over main's can't
/// merge as read by a round that never saw it.
///
/// A file the head pins that git reads as another's, renamed, was
/// shown as that other's with the lines that differ, so the other must
/// be at the commit read from as main had it where the head left it:
/// a pin main has moved, carried back in under a new name, reads from
/// an earlier commit as a rename and no line. The file's own name must
/// be as main had it there too, which is held by neither: where main
/// held a file of that name the head changed it, and the round was
/// shown the other's lines for it. Main as it is now vouches for
/// neither. Git is asked as it shows a diff when nothing sets it
/// otherwise, which pairs no copies.
///
/// "As main has it now" is main as this ask read it. A round that
/// counts by that alone stops counting when main moves the file again,
/// and counts for the moment between a yes and its merge.
///
/// A head that pins nothing has nothing to hide, from any commit. A
/// name that is no commit's id says what it points at now and not what
/// the round read from, so for a head that pins it shows nothing.
pub(super) fn shown_from(repo: &Path, main: &str, commit: &str, read_from: &str) -> bool {
    let Ok(from) = base(repo, main, commit) else {
        return false;
    };
    if from == read_from {
        return true;
    }
    let Ok(pins) = pinning(repo, &from, commit) else {
        return false;
    };
    if pins.is_empty() {
        return true;
    }
    if !super::seen::is_commit_id(read_from) {
        return false;
    }
    let moved = |to: &str| {
        let between = ["diff", "--no-renames", "--name-only", "-z", read_from, to];
        names(repo, &between)
    };
    let (Ok(since_left), Ok(by_now)) = (moved(&from), moved(main)) else {
        return false;
    };
    let Ok(renamed) = renamed(repo, read_from, commit) else {
        return false;
    };
    let as_another = |pin: &String| renamed.iter().find(|(_, to)| to == pin);
    pins.iter().all(|pin| match as_another(pin) {
        None => !since_left.contains(pin) || !by_now.contains(pin),
        Some((other, _)) => !since_left.contains(pin) && !since_left.contains(other),
    })
}

/// Each file git reads as renamed between `from` and `to` in the repo
/// at `repo`, as the name it had and the name it has. A git that fails,
/// or names a file in bytes that are no text, is why not.
fn renamed(repo: &Path, from: &str, to: &str) -> Result<Vec<(String, String)>, String> {
    let asked = ["diff", "-M", "--diff-filter=R", "--name-status", "-z"];
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(asked)
        .args([from, to])
        .output()
        .map_err(|error| format!("git diff -M didn't run: {error}"))?;
    if !ran.status.success() {
        let why = String::from_utf8_lossy(&ran.stderr);
        return Err(format!("git diff -M failed: {}", why.trim()));
    }
    let said = String::from_utf8(ran.stdout)
        .map_err(|_| "git diff -M named a file in bytes that are no text".to_owned())?;
    pairs(&said)
}

/// The renames `said` names, as git says them with `--name-status -z`:
/// how alike, the name a file had and the name it has, each ended by a
/// NUL. Anything else is no answer to go by, and is why not.
pub(super) fn pairs(said: &str) -> Result<Vec<(String, String)>, String> {
    let mut said: Vec<&str> = said.split('\0').collect();
    let ended = said.pop() == Some("");
    let (each, rest) = said.as_chunks::<3>();
    if !ended || !rest.is_empty() || each.iter().any(|[how, _, _]| !how.starts_with('R')) {
        return Err("git diff -M named its renames in a shape that can't be read".to_owned());
    }
    Ok(each
        .iter()
        .map(|[_, was, is]| ((*was).to_owned(), (*is).to_owned()))
        .collect())
}

/// Whether every file `head`'s change pins or judges by, `pins`, as
/// [`pinning`] names them from where the head meets `main`, `from`,
/// merges as the round of `under` read it: the file is at `head` as it
/// is at `under`, and was on `main` under the head as it was under
/// that commit, so the change to it that merges is the one read. The
/// second half is what a compare of the two commits alone lacks: a
/// head that took main in and put a lock, or a file that judges this,
/// back as the commit read had it holds that file as the round saw it,
/// and merging it undoes main's move unread. Git is asked for every
/// file that differs and the pins are looked for among them here: a
/// file git is asked after by name is read from the folder asked in,
/// so below the repository's top it named none and each pin read as
/// unmoved. A git that fails vouches for nothing, and is why.
fn merges_as_read(
    repo: &Path,
    (under, head): (&str, &str),
    (main, from): (&str, &str),
    pins: &[String],
) -> Result<bool, String> {
    let read_from = base(repo, main, under)?;
    let same = |one: &str, other: &str| -> Result<bool, String> {
        let moved = names(
            repo,
            &["diff", "--no-renames", "--name-only", "-z", one, other],
        )?;
        Ok(!pins.iter().any(|pin| moved.contains(pin)))
    };
    Ok(same(under, head)? && same(&read_from, from)?)
}

/// The files by which the change from `from` to `head`, in the repo at
/// `repo`, pins or judges: each it moves that pins by its name or
/// judges whether a head needs a round, and each it adds a line to
/// that sets a pin. A file is named as the tree has it, so it can be
/// found among those git says differ: a patch names a file with a tab
/// after it where the name holds a space, and quotes one git would
/// quote. A quoted name can't be looked for, and is why not: a file
/// can be named as another's quoted name reads, and looked for as
/// that it took the pin of the file that holds it. A change that
/// pins by no file names none.
fn pinning(repo: &Path, from: &str, head: &str) -> Result<Vec<String>, String> {
    let moved = names(
        repo,
        &["diff", "--no-renames", "--name-only", "-z", from, head],
    )?;
    let mut pins: HashSet<String> = moved
        .iter()
        .filter(|file| THE_GATE.contains(&file.as_str()) || pins_by_name(file))
        .cloned()
        .collect();
    for (file, _) in added_pins(repo, from, head)? {
        let file = file.strip_suffix('\t').unwrap_or(&file);
        if file.starts_with('"') || !moved.contains(file) {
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
