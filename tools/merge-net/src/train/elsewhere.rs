//! A run of the train, said on the remote for every other checkout.
//!
//! The train's run and its right of way are marks in one state
//! folder (`right_of_way`), so they hold only a change asked of that
//! folder's merge-net. A `ready` asked in another room reads another
//! folder: it finds no train, merges its change alone, and moves
//! main beside a run it never heard of, which costs that run a cut
//! again or the whole run.
//!
//! So a train says that it runs where every room can read it: a ref
//! on the remote, `refs/merge-net/runs/<when>-<eight hex digits>`,
//! put up before its candidate is cut and pointing at the main it is
//! cut from. The name says when, tells two trains apart, and names
//! no machine. The push sends no object, as the remote holds main
//! already, and is never forced. A train that can't put its ref up
//! cuts nothing and tries again at its pace: a run nobody elsewhere
//! can hear of is the run this was written against.
//!
//! The ref follows the right of way out of a run. Where changes
//! merge alone again it is taken back. After a miss, and while
//! riders that boarded are still aboard, it stays up until the next
//! run's ref replaces it in one push, the new name and the old one's
//! removal together, so no gap opens between two runs. A ref no run
//! follows, as where the cut merged no rider or no builder took the
//! candidate, is taken back unless the train holds the right of way.
//!
//! Each name is kept in `runs-up` in the train's folder before it is
//! pushed. A train that was killed leaves its ref up, and the next
//! ride there takes back every name kept. Reading the refs, and
//! holding one to its age by its name, is `ready`'s, in a change of
//! its own: until then a ref holds nothing.

use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::BuildHasher;
use std::path::{Path, PathBuf};

use super::right_of_way::{self, Ended, Way};

/// Git in the train's checkout: what it says, or why it failed.
type Git<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

/// Where on the remote a train's run is said, a ref each.
pub(super) const RUNS: &str = "refs/merge-net/runs/";

/// The names this room's train put up and hasn't taken back, a line
/// each.
fn kept_file(root: &Path) -> PathBuf {
    super::folder(root).join("runs-up")
}

/// When the run began that the ref `name` says, where it is a name a
/// train gives: any other is no run's. A name is read from a file
/// and from the remote's listing, and is given to git as a ref to
/// take away.
pub(super) fn began(name: &str) -> Option<u64> {
    let (began, salt) = name.strip_prefix(RUNS)?.split_once('-')?;
    let hex = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    let named = began.bytes().all(|byte| byte.is_ascii_digit()) && salt.len() == 8;
    (named && salt.bytes().all(hex))
        .then(|| began.parse().ok())
        .flatten()
}

/// The names kept for the train under `root`.
fn kept(root: &Path) -> Vec<String> {
    // No file is a room whose train put no ref up, and one that
    // can't be read names none to take back: a ref left so is
    // another reader's to hold to its age.
    let said = fs::read_to_string(kept_file(root)).unwrap_or_default();
    let names = said.lines().filter(|name| began(name).is_some());
    names.map(str::to_owned).collect()
}

/// Keep `names` as those the train under `root` has up.
fn keep(root: &Path, names: &[String]) -> Result<(), String> {
    let lines: String = names.iter().flat_map(|name| [name, "\n"]).collect();
    crate::whole::write(&kept_file(root), &lines)
}

/// The runs' refs up on the remote, as `git` lists them.
fn up(git: Git) -> Result<Vec<String>, String> {
    let said = git(&["ls-remote", "origin", &format!("{RUNS}*")])?;
    let names = said.lines().filter_map(|line| line.split_once('\t'));
    Ok(names.map(|(_, name)| name.to_owned()).collect())
}

/// Push through `git`, in one push the remote takes whole or not at
/// all, the ref `puts` says and the removal of each of `takes`. With
/// neither git isn't asked: a push that names no ref pushes the
/// branch checked out.
fn push(git: Git, puts: Option<&str>, takes: &[String]) -> Result<(), String> {
    let takes = takes.iter().map(|name| format!(":{name}"));
    let refs: Vec<String> = puts.map(str::to_owned).into_iter().chain(takes).collect();
    if refs.is_empty() {
        return Ok(());
    }
    let words = ["push", "--quiet", "--atomic", "origin"];
    let words = words.into_iter().chain(refs.iter().map(String::as_str));
    git(&words.collect::<Vec<_>>()).map(drop)
}

/// Say on the remote, through `git`, that the train under `root`
/// runs from `now` on the main at `base`: the name of the ref it put
/// up, every name kept from before taken away in the same push.
///
/// # Errors
///
/// When the ref isn't up, said for the train's log.
pub(super) fn put_up(root: &Path, git: Git, base: &str, now: u64) -> Result<String, String> {
    let salt = RandomState::new().hash_one(now) & 0xffff_ffff;
    let name = format!("{RUNS}{now}-{salt:08x}");
    let before = kept(root);
    let with = |names: &[String]| -> Vec<String> { names.iter().chain([&name]).cloned().collect() };
    // Kept before it is pushed, so a train killed between the two
    // leaves a name the next ride here takes back.
    keep(root, &with(&before)).map_err(|why| format!("{name} couldn't be kept: {why}"))?;
    let puts = format!("{base}:{name}");
    let Err(why) = push(git, Some(&puts), &before) else {
        // A name that stays kept where this write fails is taken
        // away by the next push, which reads what is up once that
        // is refused.
        let _ = keep(root, &with(&[]));
        return Ok(name);
    };
    // A name already gone refuses the whole push, and a push stopped
    // at its bound may have been taken. So what is up is read: a ref
    // of this run's there is up, the names before it still there are
    // taken away with one more push, and those gone are forgotten.
    let up = up(git).map_err(|unread| format!("{why}; nor could what is up be read: {unread}"))?;
    let still: Vec<String> = before
        .iter()
        .filter(|old| up.contains(old))
        .cloned()
        .collect();
    let (pushed, held) = if up.contains(&name) {
        (Ok(()), with(&still))
    } else if still.len() == before.len() {
        (Err(why), still)
    } else {
        match push(git, Some(&puts), &still) {
            Ok(()) => (Ok(()), with(&[])),
            Err(again) => (Err(again), with(&still)),
        }
    };
    let _ = keep(root, &held);
    pushed.map(|()| name)
}

/// Do to the ref of the train under `root`, through `git`, what a run
/// that `ended` so does to the right of way: taken back where changes
/// merge alone again, and left up for the next run's to replace
/// where the train holds it. What is said, for the train's log, of a
/// ref that couldn't be taken back.
pub(super) fn follow(root: &Path, ended: &Ended, git: Git) -> Option<String> {
    match right_of_way::after(ended) {
        Way::TakeBack => take_back(root, git),
        Way::Give | Way::Keep => None,
    }
}

/// Take back, through `git`, every ref the train under `root` has
/// up: what is said of one that couldn't be, which stays kept for
/// the next ride there.
pub(super) fn take_back(root: &Path, git: Git) -> Option<String> {
    let names = kept(root);
    if names.is_empty() {
        return None;
    }
    let Err(why) = push(git, None, &names) else {
        let _ = keep(root, &[]);
        return None;
    };
    // One already gone refuses the whole push: those still up are
    // taken away with one more, and where what is up can't be read
    // every name stays kept.
    let still: Vec<String> = match up(git) {
        Ok(up) => names
            .iter()
            .filter(|name| up.contains(name))
            .cloned()
            .collect(),
        Err(_) => names.clone(),
    };
    let left = if still.len() < names.len() && push(git, None, &still).is_ok() {
        Vec::new()
    } else {
        still
    };
    let _ = keep(root, &left);
    let first = left.first()?;
    let more = match left.len() - 1 {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    Some(format!(
        "the train couldn't take {first}{more} back from the remote ({why}), so it stands \
         there until the next ride here takes it back: `git push origin :{first}` takes it \
         away"
    ))
}

#[cfg(test)]
mod tests;
