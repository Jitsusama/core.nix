//! A main that counts over a held figure is told, and holds nothing.
//!
//! `merge-net ready` merges a head whose own rise in a held count
//! fitted the room at the main its gate was joined on
//! (`ready/merged/held/fits.rs`), so main may come to count over a
//! figure by the rises of heads that each fitted. Main's own check of
//! held counts fails from the merge that crossed the figure, and the
//! net held switches on that merge as on any that broke a check: every
//! machine would stand at an older main for lines no one head was
//! wrong to add.
//!
//! So a failure of that check for a count over its figure and nothing
//! else, read as `ready` reads it, fails no round and holds no switch.
//! The merge its search finds is told once: a finding for the pull
//! that crossed the figure, whose writer can fold its own rise, and a
//! line of the net's log for the figure's keeper. While main stays
//! over, the rounds and looks after it tell no merge of theirs for
//! it, and the check is listed as quarantined by none of them.
//!
//! A head that passed but for such a count is the next round's base
//! and may be said green, since nothing is held for it, but never
//! bare: the round's line and the green's each end with the count,
//! its figure, how far over it is and the merge it is from, so no
//! reader takes the head for whole. What was said of each of the
//! newest heads is kept in `over.json` for that, since a green may be
//! said long after its round, once what ran behind it ends.
//!
//! Nothing else is loosened. The check failing any other way, a
//! search that couldn't tell which merge crossed, and a hold that
//! already stands on the check, as one an older build made, are each
//! as they were. A file that can't be kept leaves the check held as
//! any other, which is said.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use super::Bad;
use crate::ready::merged::held::{CHECK, over_alone};
use crate::state::{State, now, short};

/// The kind of the finding that tells of a merge that crossed a figure.
const KIND: &str = "held-count-over";

/// How many heads are kept with what was said of them: as many as are
/// waited on to be said green (`green.rs`).
const KEPT: usize = 8;

/// How nix's line begins that says it builds a derivation.
const BUILDING: &str = "building '/nix/store/";

/// One read, change and write of `over.json` at a time: a round ends
/// on one thread and a search settles on another.
static KEEPING: Mutex<()> = Mutex::new(());

fn keeping() -> MutexGuard<'static, ()> {
    KEEPING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn path(state: &State) -> PathBuf {
    state.root.join("over.json")
}

/// What `over.json` holds, or nothing where it holds none.
fn kept(state: &State) -> Value {
    // A file not written yet says no main stood over a figure, and one
    // that doesn't read says no more: a head's line then names no merge.
    let text = fs::read_to_string(path(state)).unwrap_or_default();
    let kept = serde_json::from_str(&text).ok().filter(Value::is_object);
    kept.unwrap_or_else(|| json!({}))
}

fn keep(state: &State, kept: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(kept).map_err(|error| error.to_string())?;
    crate::whole::write(&path(state), &(text + "\n"))
}

/// What the check's newest run wrote of `log`, which each run of one
/// number at a commit writes on after the last (`built.rs`): from the
/// last line that says nix builds the check, or all of it with none.
fn newest_run(log: &str) -> &str {
    let built = format!("-{CHECK}.drv'");
    let begins = |at: usize| {
        let line = log[at..].lines().next().unwrap_or_default();
        (at == 0 || log[..at].ends_with('\n')) && line.contains(&built)
    };
    let mut runs = log.rmatch_indices(BUILDING).map(|(at, _)| at);
    runs.find(|at| begins(*at)).map_or(log, |at| &log[at..])
}

/// Each count over its figure at `commit`, where `test` is the check
/// of held counts and its second run there, the one that made its
/// failure real, failed for a count over and nothing else: the name,
/// the count and the figure.
fn at(state: &State, commit: &str, test: &str) -> Option<Vec<(String, u64, u64)>> {
    if test != CHECK {
        return None;
    }
    // A log that can't be read says nothing of a count, so its check
    // is held as any other that failed.
    let log = fs::read(state.log(commit, test, 2)).ok()?;
    let log = String::from_utf8_lossy(&log);
    let over = over_alone(newest_run(&log))?.into_iter();
    let over = over.map(|(name, (count, figure))| (name.to_owned(), count, figure));
    Some(over.collect())
}

fn pull(pr: Option<u64>) -> String {
    pr.map_or_else(String::new, |pr| format!(" (#{pr})"))
}

/// Whether `test` failed at `head`, the head of a round that compared
/// it with `base`, for a count over its figure alone, which fails no
/// round. What a line of the head goes on to say is kept: each count
/// and how far over it is, and the merge it is from, where the search
/// for this head has named it or main stood over at `base` too and
/// that head's is known.
pub(super) fn stood(state: &State, (base, head): (&str, &str), test: &str) -> bool {
    let Some(over) = at(state, head, test) else {
        return false;
    };
    let _one = keeping();
    let mut kept = kept(state);
    let mut heads = kept["heads"].as_array().cloned().unwrap_or_default();
    let of = |head: &str| heads.iter().rev().find(|entry| entry["head"] == head);
    let from = if kept["told"]["at"] == head {
        kept["told"].clone()
    } else {
        of(base).map_or(Value::Null, |base| base["from"].clone())
    };
    let over: Vec<String> = over
        .iter()
        .map(|(name, count, figure)| {
            let by = count.saturating_sub(*figure);
            format!("{name} is over its figure {figure} by {by}")
        })
        .collect();
    heads.retain(|entry| entry["head"] != head);
    heads.push(json!({ "head": head, "over": over, "from": from }));
    let old = heads.len().saturating_sub(KEPT);
    kept["heads"] = Value::Array(heads.split_off(old));
    match keep(state, &kept) {
        Ok(()) => true,
        Err(why) => {
            state.say(&format!(
                "{test} fails at {} for a count over its figure alone, but that couldn't be \
                 kept for the head's lines, so it is held as any check that failed: {why}",
                short(head)
            ));
            false
        }
    }
}

/// Whether `found`, the merge a search blames for its test failing at
/// `head`, crossed a held figure and broke nothing else: the check
/// fails at both for a count over alone. Its pull's writer is then
/// told by a finding, and the figure's keeper by a line, once for the
/// merge, and nothing is held. A search runs nothing at the last
/// merge to move its check, which it counts as failing, so the head's
/// run is read as that merge's where `same` says the check builds the
/// same at both.
pub(super) fn told(
    state: &State,
    found: &Bad,
    (_, head): (&str, &str),
    same: &dyn Fn() -> bool,
) -> Result<bool, String> {
    let test = &found.test;
    let Some(at_head) = at(state, head, test) else {
        return Ok(false);
    };
    let unrun = !state.log(&found.commit, test, 2).exists();
    let over = match at(state, &found.commit, test) {
        Some(over) => over,
        None if unrun && same() => at_head,
        None => return Ok(false),
    };
    let anew = !state.found(KIND, test, &found.commit);
    let counts: Vec<Value> = over
        .iter()
        .map(|(name, count, figure)| json!({ "name": name, "count": count, "figure": figure }))
        .collect();
    // The finding is written first, as a break's is: a net stopped
    // after it settles the search again and says the line then.
    state.find(&json!({
        "kind": KIND, "test": test, "commit": found.commit, "owner_pr": found.pr,
        "log": found.log, "failed_at": head, "counts": counts, "at": now(),
    }))?;
    let from = json!({ "merge": found.commit, "pr": found.pr, "at": head });
    let one = keeping();
    let mut kept = kept(state);
    // A round that ended before its search did kept the head with no
    // merge, and its green may still be to say.
    for entry in kept["heads"].as_array_mut().into_iter().flatten() {
        if entry["head"] == head && entry["from"].is_null() {
            entry["from"] = from.clone();
        }
    }
    kept["told"] = from;
    keep(state, &kept)?;
    drop(one);
    if anew {
        let over: Vec<String> = over
            .iter()
            .map(|(name, count, figure)| format!("{name} counts {count}, over its figure {figure}"))
            .collect();
        state.say(&format!(
            "{}, from {}{}: the figure's keeper is told and nothing is held",
            over.join(" and "),
            short(&found.commit),
            pull(found.pr)
        ));
    }
    Ok(true)
}

/// Whether `test`, failing at `head` and at the `base` it was compared
/// with, fails at both for a count over its figure alone: main stood
/// over before the round's merges, so none of them is told for it and
/// nothing is held or listed, which is said. The merge that crossed
/// was told by the search that found it.
pub(super) fn goes_on(state: &State, (base, head): (&str, &str), test: &str) -> bool {
    let goes_on = at(state, base, test).is_some() && at(state, head, test).is_some();
    if goes_on {
        state.say(&format!(
            "{test} fails at {} for a count over its figure alone, as it did at {}: main \
             stood over the figure before this round's merges, so none of them is told \
             for it and nothing is held or listed",
            short(head),
            short(base)
        ));
    }
    goes_on
}

/// What a line that says `head` passed or is green goes on to say,
/// where its round passed but for a count over its figure: the count
/// in the words its merge was told in, so one thing has one form.
fn over_at(state: &State, head: &str) -> Option<String> {
    let kept = kept(state);
    let heads = kept["heads"].as_array()?;
    let said = heads.iter().rev().find(|entry| entry["head"] == head)?;
    let over = said["over"].as_array()?.iter().filter_map(Value::as_str);
    let over: Vec<&str> = over.collect();
    let from = match said["from"]["merge"].as_str() {
        Some(merge) => format!(
            "from {}{}: the figure's keeper is told and nothing is held",
            short(merge),
            pull(said["from"]["pr"].as_u64())
        ),
        None => "from a merge its search hasn't named yet: the figure's keeper is told once \
                 it has, and nothing is held"
            .to_owned(),
    };
    Some(format!("{}, {from}", over.join(" and ")))
}

/// `line`, which says `head` passed its round or is green, ending
/// with what it passed but for, where that is a count over its figure.
pub fn beside(state: &State, head: &str, line: String) -> String {
    match over_at(state, head) {
        Some(over) => format!("{line}; {over}"),
        None => line,
    }
}

/// What a search for a test failing at a head looks for among the
/// merges since its base, where the check failed at the base for a
/// count over its figure alone: nothing, as it is searched today, a
/// stand-in for what tells a second figure's merge.
pub(super) fn crossed_since(
    _state: &State,
    (_, _): (&str, &str),
    _test: &str,
) -> Option<BTreeSet<String>> {
    None
}

/// Whether a check fails at a commit for none of what a search is
/// aimed at: never, as it is searched today, a stand-in.
pub(super) fn as_before(_: &State, _: &str, _: &str, _: &BTreeSet<String>) -> bool {
    false
}

/// `head` as `merge-net status` names it: short and bare, as it is
/// today, a stand-in for what says the count it passed but for.
pub fn in_status(_state: &State, head: &str) -> String {
    short(head).to_owned()
}
