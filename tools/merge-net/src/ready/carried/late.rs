//! Which of the VM tests main's moves reach a revert comes too late
//! for, so that its pass at a head behind main doesn't stand.
//!
//! `tools/merge-net/must-run.txt` names the areas a revert comes too
//! late for and the tests each runs first. A head whose own change
//! touches one has those tests named whole, and each holds the head
//! to main. A test named by its subtests is named for a file it owns
//! that is no such area, or by an area the list marks `subtests`,
//! which names what a revert mends. Its pass stands (`carried.rs`),
//! but not where it is a test of an area not so marked that main
//! itself moved since the head parted from it. The change that moved
//! the area ran the test without this head's change, and this head ran it without main's,
//! so nothing has run the two together, where a machine that can't
//! boot or unlock is the cost.
//!
//! What this refusal gives: a head that changes what the lock's test
//! runs over, landing on a main that moved the lock's own files,
//! isn't merged on a pass made without them. A move of main's to any
//! other file, the shell's pages among them, holds no head by it.
//!
//! Main's moves touch the areas as a head's own do for `needs`. A
//! lock main moved by inputs `lock-after.txt` lets through stands as
//! those inputs and not as the lock, whose area names every test:
//! such a bump merged with its VM tests left for the net, so it holds
//! only the tests its input's area runs first. And an area sent
//! through one test end to end names every test for what runs them,
//! not for what they guard, so it holds none. Nor does an area whose
//! tests are owed by subtests, a module's source: a revert mends what
//! its tests find, and the agents daemon's moved in 36 of a day's
//! merges, each of which would send every head that names its tests
//! back to main.
//!
//! Nor does mycelium's own area, which runs one test whole: of a
//! session that keeps its window as it moves. The list says a revert
//! mends what that test finds and that it guards no boot, unlock or
//! sign-in. A head of mycelium's names it whole and is held to main
//! by that. Another head names it by its subtests, for a file the
//! test owns, and was held as well: on 18 December #14822 waited
//! three hours so, main having moved that folder in 55 merges since
//! the head parted, 320 of the day's 1095, while the test runs
//! longer than main stands still. So main's move of that area holds
//! no head, and a move there that breaks a window's keeping under
//! such a head is met by the net after the merge. An area that names
//! every test, the lock moved whole among them, holds it as before.
//!
//! The head is told the first of main's files in the area and how
//! many more main moved there: #14822 was told of a guide page, the
//! first of 397 by its letters, which read as the cause.

use std::path::Path;

use super::{Cause, Uncarried};
use crate::gated::Named;
use crate::ready::plainly;
use crate::rules::{self, Area, lock};

/// The VM tests whose pass at a head stands whatever names them or
/// moved: those `tools/merge-net/must-run.txt` runs before a merge
/// though a revert mends what they find.
const A_REVERT_MENDS: [&str; 2] = ["vm-desktop-keeps-pace", "vm-desktop-keeps-pace-in-places"];

/// The VM tests an area runs whole before a merge of its own files
/// though a revert mends what they find and they guard no boot,
/// unlock or sign-in, as `tools/merge-net/must-run.txt` says of
/// each: an area that runs none but these holds no head by main's
/// move of it. A head of that area names them whole, and is held to
/// main by that.
const MENDED_PAST_MAINS_MOVE: [&str; 1] = ["vm-desktop-moves-keep-their-window"];

/// Holds the head `of.0` to main, `of.1`, where a revert comes too
/// late for one of `reached.0`, the tests main's moves reach, of
/// those `named` for it, in the repo at `repo`; `of.2` is the commit
/// the head lands as and `reached.1` what is said of those tests. A
/// git that doesn't name what main moved says nothing of them, so
/// the ask is made again.
pub(super) fn held(
    repo: &Path,
    of: (&str, &str, &str),
    named: &Named,
    reached: (&[&str], &str),
) -> Result<(), Uncarried> {
    let (moved, said) = reached;
    let mains = mains_moves(repo, of).map_err(|why| Uncarried {
        why: format!(
            "{said}; which files main moved couldn't be read ({}), which says nothing \
             of them: ask merge-net ready again",
            plainly(&why)
        ),
        again: true,
        cause: Cause::Unsaid,
    })?;
    match late(&rules::areas(), named, moved, &mains) {
        Some(early) => Err(Uncarried::owed(format!(
            "{said}; {early}, so each passes only at a head that holds main"
        ))),
        None => Ok(()),
    }
}

/// What merging main into the head `of.0` moves of it, as it touches
/// the areas, in the repo at `repo`, `of.2` being the commit that
/// merge makes: each file main moved since the head parted from it,
/// by whatever name it had. A lock moved only by inputs the list at
/// main, `of.1`, lets through stands as those inputs, as
/// `rules::lock_of` names them; the list is main's own, so a head
/// can't widen what it is judged by. A lock that doesn't read, at
/// either end, stays the lock.
pub(super) fn mains_moves(repo: &Path, of: (&str, &str, &str)) -> Result<Vec<String>, String> {
    let (commit, main, lands) = of;
    let asked = ["diff", "--name-only", "-z", "--no-renames", commit, lands];
    let moved = crate::git_at(repo, &asked)?;
    let files = moved.split('\0').filter(|file| !file.is_empty());
    let mut files: Vec<String> = files.map(str::to_owned).collect();
    if !files.iter().any(|file| file == lock::LOCK) {
        return Ok(files);
    }
    let held = |rev: &str, file: &str| crate::git_at(repo, &["show", &format!("{rev}:{file}")]);
    let texts = (
        held(main, lock::LOCK_AFTER),
        held(commit, lock::LOCK),
        held(lands, lock::LOCK),
    );
    if let (Ok(after), Ok(before), Ok(now)) = texts
        && let Ok(inputs) = lock::lock_judged(&before, &now, &lock::lock_after(&after))
    {
        files.retain(|file| file != lock::LOCK);
        files.extend(inputs.iter().map(|input| rules::lock_of(input)));
    }
    Ok(files)
}

/// Why a revert comes too late for one of `moved`, the tests main's
/// moves reach, of those `named` for a head, where main moved the
/// files `mains` and the list holds `areas`: none where each one's
/// pass may stand. A test named whole is one, and so is a test of an
/// area main moved, but for an area marked `subtests` and one that
/// runs only tests of [`MENDED_PAST_MAINS_MOVE`]: main's move of
/// either is mended by a revert, and holds no head.
pub(super) fn late(
    areas: &[Area],
    named: &Named,
    moved: &[&str],
    mains: &[String],
) -> Option<String> {
    let mended = |test: &&str| !A_REVERT_MENDS.contains(test);
    let moved: Vec<&str> = moved.iter().copied().filter(mended).collect();
    let whole = |test: &&&str| named.whole.iter().any(|whole| whole == **test);
    if let Some(test) = moved.iter().find(whole) {
        return Some(format!("a revert comes too late for {test}"));
    }
    let aside = |area: &Area| {
        let stands = |test: &String| MENDED_PAST_MAINS_MOVE.contains(&test.as_str());
        area.there || area.subtests || area.tests.iter().all(stands)
    };
    let mut guards = areas.iter().filter(|&area| !aside(area));
    guards.find_map(|area| {
        let runs = |test: &&&str| area.tests.iter().any(|named| rules::matches(named, test));
        let test = moved.iter().find(runs)?;
        let by = touched(area, mains)?;
        Some(format!(
            "a revert comes too late for {test}, a test of the area {:?}, {by}",
            area.name
        ))
    })
}

/// How main's moves, the files `mains`, touch `area`, if they do, by
/// the first of its paths they touch: the first of main's files
/// under that path, and how many more of the area's main moved, so
/// the one named isn't read as the cause among hundreds. A check an
/// area names may have moved with any file, and which did isn't read
/// here, so it counts as moved. An input's lock is among them as the
/// area names it, where main moved it alone.
fn touched(area: &Area, mains: &[String]) -> Option<String> {
    let of_area = |file: &&String| area.paths.iter().any(|path| rules::matches(path, file));
    area.paths.iter().find_map(|path| {
        if path.starts_with(rules::CHECK) {
            return Some(format!(
                "which main may have moved, as whether {path} moved isn't read here"
            ));
        }
        let file = mains.iter().find(|file| rules::matches(path, file))?;
        let more = mains.iter().filter(of_area).count() - 1;
        Some(if more == 0 {
            format!("which main moved ({})", plainly(file))
        } else {
            format!(
                "which main moved ({} and {more} more of its files)",
                plainly(file)
            )
        })
    })
}
