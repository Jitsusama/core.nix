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
//! over the same figures, the rounds and looks after it tell no merge
//! of theirs for it, and the check is listed as quarantined by none
//! of them.
//!
//! A head that passed but for such a count is the next round's base
//! and may be said green, since nothing is held for it, but never
//! bare: the round's line, the green's and `merge-net status` each
//! say the count, its figure, how far over it is and the merge it is
//! from, so no reader takes the head for whole. What was said of each
//! of the newest heads is kept in `over.json` for that, since a green
//! may be said long after its round, once what ran behind it ends.
//!
//! Nothing else is loosened. The check failing any other way, at a
//! main already over too, a second figure crossed while the first
//! stays over, a search that couldn't tell which merge crossed, and a
//! hold that stands on the check, made before the round or while it
//! went, are each searched and held as they were. A file that can't
//! be kept leaves the check held as any other, which is said.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use super::{Bad, World};
use crate::ready::merged::held::{CHECK, over_alone};
use crate::state::{State, now, short};

/// The kind of the finding that tells of a merge that crossed a figure.
const KIND: &str = "held-count-over";

/// How many heads are kept with what was said of them: as many as are
/// waited on to be said green (`green.rs`).
const KEPT: usize = 8;

/// How many commits are kept with the names of the counts over at
/// each: a look comes every five minutes, and the log these are read
/// from otherwise is aged out within a day at the soonest.
const SEEN: usize = 32;

/// How nix's line begins that says it builds a derivation.
const BUILDING: &str = "building '/nix/store/";

/// What a search aims at where its head fails the check another way
/// than its base did, which no count is named.
const OTHERWISE: &str = "a failure other than a count over its figure";

/// What a head's line says of a count whose merge isn't known there.
const UNNAMED: &str = "from a merge no search has named at this head";

/// A count over its figure: its name, the count and the figure.
type Count = (String, u64, u64);

/// One read, change and write of `over.json` at a time: a round ends
/// on one thread and a search settles on another.
static KEEPING: Mutex<()> = Mutex::new(());

fn keeping() -> MutexGuard<'static, ()> {
    KEEPING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn path(state: &State) -> PathBuf {
    state.root.join("over.json")
}

/// What `text`, read from `over.json`, holds, where it reads as what
/// is kept there.
fn parsed(text: &str) -> Option<Value> {
    serde_json::from_str(text).ok().filter(Value::is_object)
}

/// What `over.json` holds, for a line to read, or nothing where it
/// holds none.
fn kept(state: &State) -> Value {
    // A file not written yet says no main stood over a figure, and one
    // that doesn't read says no more: a head's line then names no merge.
    let text = fs::read_to_string(path(state)).unwrap_or_default();
    parsed(&text).unwrap_or_else(|| json!({}))
}

/// What `over.json` holds, for a change of it. One that doesn't read
/// is said here, since the write that follows keeps nothing of it.
fn opened(state: &State) -> Value {
    // A file not written yet says no main stood over a figure.
    let text = fs::read_to_string(path(state)).unwrap_or_default();
    let mut kept = parsed(&text).unwrap_or_else(|| {
        if !text.trim().is_empty() {
            state.say(
                "over.json doesn't read as what the net keeps of a main over a figure, so \
                 it is written anew: the lines of the heads it held name no count or merge",
            );
        }
        json!({})
    });
    if !kept["told"].is_object() {
        kept["told"] = json!({});
    }
    kept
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

/// What the second run of the check of held counts at a commit, the
/// one that made its failure real, says it failed for.
enum Read {
    /// A count over its figure and nothing else: each one.
    Over(Vec<Count>),
    /// Another way, or the test isn't that check.
    Otherwise,
    /// Nothing: its log isn't there, or can't be read.
    Unread,
}

fn read(state: &State, commit: &str, test: &str) -> Read {
    if test != CHECK {
        return Read::Otherwise;
    }
    // A log that can't be read says nothing of a count: what the net
    // does then is each caller's to say.
    let Ok(log) = fs::read(state.log(commit, test, 2)) else {
        return Read::Unread;
    };
    let log = String::from_utf8_lossy(&log);
    let Some(over) = over_alone(newest_run(&log)) else {
        return Read::Otherwise;
    };
    let over = over.into_iter();
    Read::Over(
        over.map(|(name, (count, figure))| (name.to_owned(), count, figure))
            .collect(),
    )
}

/// Each count over its figure at `commit`, where `test` is the check
/// of held counts and failed there for a count over and nothing else.
fn at(state: &State, commit: &str, test: &str) -> Option<Vec<Count>> {
    match read(state, commit, test) {
        Read::Over(over) => Some(over),
        Read::Otherwise | Read::Unread => None,
    }
}

fn names(over: &[Count]) -> BTreeSet<String> {
    over.iter().map(|(name, ..)| name.clone()).collect()
}

/// The names of the counts `test` failed for at `commit`, where it
/// failed there for a count over alone: by its log, or where that is
/// gone, by what `kept` holds of the commit, since the net removes a
/// log within three days and a main may stand over a figure longer.
fn names_at(state: &State, kept: &Value, commit: &str, test: &str) -> Option<BTreeSet<String>> {
    match read(state, commit, test) {
        Read::Over(over) => Some(names(&over)),
        Read::Otherwise => None,
        Read::Unread => {
            let mut seen = kept["seen"].as_array()?.iter().rev();
            let seen = seen.find(|seen| seen["commit"] == commit)?;
            let names = seen["names"].as_array()?.iter().filter_map(Value::as_str);
            Some(names.map(str::to_owned).collect())
        }
    }
}

/// Keep in `kept` the names of the counts `over` at `commit`.
fn see(kept: &mut Value, commit: &str, over: &[Count]) {
    let mut seen = kept["seen"].as_array().cloned().unwrap_or_default();
    seen.retain(|seen| seen["commit"] != commit);
    seen.push(json!({ "commit": commit, "names": names(over) }));
    let old = seen.len().saturating_sub(SEEN);
    kept["seen"] = Value::Array(seen.split_off(old));
}

fn pull(pr: Option<u64>) -> String {
    pr.map_or_else(String::new, |pr| format!(" (#{pr})"))
}

/// Whether `test` failed at `head`, the head of a round that compared
/// it with `base`, for a count over its figure alone, which fails no
/// round, but where a hold stands on the check as this is asked. What
/// a line of the head goes on to say is kept: each count,
/// and the merge it is from, where the search for this head has named
/// it or main stood over in that count at `base` too and that head's
/// is known.
pub(super) fn stood(state: &State, (base, head): (&str, &str), test: &str) -> bool {
    let Some(over) = at(state, head, test).filter(|_| state.hold_of(test).is_none()) else {
        return false;
    };
    let _one = keeping();
    let mut kept = opened(state);
    let mut heads = kept["heads"].as_array().cloned().unwrap_or_default();
    let before = heads.iter().rev().find(|entry| entry["head"] == base);
    let before = before.and_then(|entry| entry["counts"].as_array());
    let counts: Vec<Value> = over
        .iter()
        .map(|(name, count, figure)| {
            let told = &kept["told"][name.as_str()];
            let carried = before.and_then(|counts| counts.iter().find(|one| one["name"] == *name));
            // Since which head main has stood over in this count, by
            // what is kept: a merge told later is every such head's.
            let (since, from) = match carried {
                _ if told["at"] == head => (json!(head), from(told)),
                Some(carried) => (carried["since"].clone(), carried["from"].clone()),
                None => (json!(head), Value::Null),
            };
            json!({
                "name": name, "count": count, "figure": figure, "since": since, "from": from,
            })
        })
        .collect();
    heads.retain(|entry| entry["head"] != head);
    heads.push(json!({ "head": head, "counts": counts }));
    let old = heads.len().saturating_sub(KEPT);
    kept["heads"] = Value::Array(heads.split_off(old));
    see(&mut kept, head, &over);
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

/// The merge `told` names, as a head's count keeps it.
fn from(told: &Value) -> Value {
    json!({ "merge": told["merge"], "pr": told["pr"] })
}

/// Say that `found`, blamed for its test failing at `head` for a
/// count over its figure alone, isn't told as a merge that crossed a
/// figure, and `why`: it is held as one that broke the check, and a
/// hold with no word of this read as a break of the check itself.
fn declined(state: &State, found: &Bad, head: &str, why: &str) -> bool {
    state.say(&format!(
        "{} fails at {} for a count over its figure alone, but {}{}, the merge its search \
         blames, isn't told as one that crossed a figure, since {why}: it is held as a \
         merge that broke the check",
        found.test,
        short(head),
        short(&found.commit),
        pull(found.pr)
    ));
    false
}

/// Whether `found`, the merge a search from `base` blames for its
/// test failing at `head`, crossed a held figure and broke nothing
/// else, as [`told_by`] reads it in `world`.
pub(super) fn told(
    world: &dyn World,
    state: &State,
    found: &Bad,
    (base, head): (&str, &str),
) -> Result<bool, String> {
    let (commit, test) = (&found.commit, &found.test);
    let same = || super::same_drv(world, commit, head, test);
    let since = || world.merges(commit, head).unwrap_or_default();
    told_by(state, found, (base, head), (&same, &since))
}

/// Keep the byte the log of a check's run at a commit was written
/// from: nothing, as a log is read today, a stand-in for what reads
/// the newest run from where it began.
pub(super) fn began(_state: &State, _commit: &str, _run: (&str, usize), _from: u64) {}

/// Whether `found`, the merge a search from `base` blames for its
/// test failing at `head`, crossed a held figure and broke nothing
/// else: the check fails at both for a count over alone. Its pull's
/// writer is then told by a finding, and the figure's keeper by a
/// line, once for the merge, of each count main wasn't over at
/// `base`, and nothing is held. A search runs nothing at the last
/// merge to move its check, which it counts as failing, so the head's
/// run is read as that merge's where `same` says the check builds the
/// same at both. Main's merges since that one are read for nothing,
/// a stand-in for what names the merge for each of them.
pub(super) fn told_by(
    state: &State,
    found: &Bad,
    (base, head): (&str, &str),
    (same, _): (&dyn Fn() -> bool, &dyn Fn() -> Vec<String>),
) -> Result<bool, String> {
    let test = &found.test;
    let Some(at_head) = at(state, head, test) else {
        return Ok(false);
    };
    let unrun = !state.log(&found.commit, test, 2).exists();
    let over = match read(state, &found.commit, test) {
        Read::Over(over) => over,
        Read::Unread if unrun && same() => at_head.clone(),
        Read::Otherwise => {
            return Ok(declined(state, found, head, "it failed another way there"));
        }
        Read::Unread => {
            let why = "its run there can't be read, and the check isn't known to build \
                       there as it does at that head";
            return Ok(declined(state, found, head, why));
        }
    };
    let _one = keeping();
    let mut kept = opened(state);
    let before = names_at(state, &kept, base, test).unwrap_or_default();
    let crossed: Vec<&Count> = over.iter().filter(|one| !before.contains(&one.0)).collect();
    // A merge blamed with no count of its own is told of each.
    let crossed: Vec<&Count> = if crossed.is_empty() {
        over.iter().collect()
    } else {
        crossed
    };
    // The line is said before the mark that it was is kept, so a net
    // stopped between the two says it again when the search settles
    // again: the keeper is told twice rather than never.
    let said = crossed.iter().all(|(name, ..)| {
        let told = &kept["told"][name.as_str()];
        told["merge"] == found.commit && told["said"] == true
    });
    name_in(&mut kept, &crossed, found, head, said);
    see(&mut kept, head, &at_head);
    if let Err(why) = keep(state, &kept) {
        let why = format!("that it crossed a figure couldn't be kept: {why}");
        return Ok(declined(state, found, head, &why));
    }
    let counts: Vec<Value> = crossed
        .iter()
        .map(|(name, count, figure)| json!({ "name": name, "count": count, "figure": figure }))
        .collect();
    state.find(&json!({
        "kind": KIND, "test": test, "commit": found.commit, "owner_pr": found.pr,
        "log": found.log, "failed_at": head, "counts": counts, "at": now(),
    }))?;
    if !said {
        let over: Vec<String> = crossed
            .iter()
            .map(|(name, count, figure)| format!("{name} counts {count}, over its figure {figure}"))
            .collect();
        state.say(&format!(
            "{}, from {}{}: the figure's keeper is told and nothing is held",
            over.join(" and "),
            short(&found.commit),
            pull(found.pr)
        ));
        name_in(&mut kept, &crossed, found, head, true);
        // A mark that isn't kept has the line said again by a settle
        // that comes again, which none does once this one ends.
        let _unmarked = keep(state, &kept);
    }
    Ok(true)
}

/// Name `found` in `kept` as the merge each of `crossed` is from: for
/// the lines of the head its search ran for, and of each head kept
/// since that carried the count from it with no merge named, whose
/// rounds ended before the search did; and for the heads to come,
/// with whether the keeper's line was `said`.
fn name_in(kept: &mut Value, crossed: &[&Count], found: &Bad, head: &str, said: bool) {
    let from = json!({ "merge": found.commit, "pr": found.pr });
    let mut heads = kept["heads"].as_array().cloned().unwrap_or_default();
    for (name, ..) in crossed {
        let own = heads.iter().rev().find(|entry| entry["head"] == head);
        let own = own.and_then(|entry| entry["counts"].as_array());
        let own = own.and_then(|counts| counts.iter().find(|one| one["name"] == *name));
        let since = own.map_or(Value::Null, |one| one["since"].clone());
        let counts = heads
            .iter_mut()
            .filter_map(|entry| entry["counts"].as_array_mut());
        for one in counts.flatten() {
            let carried = !since.is_null() && one["since"] == since;
            if one["name"] == *name && carried && one["from"].is_null() {
                one["from"] = from.clone();
            }
        }
        kept["told"][name.as_str()] = json!({
            "merge": found.commit, "pr": found.pr, "at": head, "said": said,
        });
    }
    kept["heads"] = Value::Array(heads);
}

/// Whether `test`, failing at `head` and at the `base` it was compared
/// with, fails at both for a count over its figure alone: main stood
/// over before the round's merges, so none of them is told for it and
/// nothing is held or listed, which is said. The merge that crossed
/// was told by the search that found it. A search that meets a count
/// main wasn't over at `base` never comes here ([`crossed_since`]).
pub(super) fn goes_on(state: &State, (base, head): (&str, &str), test: &str) -> bool {
    let Some(over) = at(state, head, test) else {
        return false;
    };
    let _one = keeping();
    let mut kept = opened(state);
    if names_at(state, &kept, base, test).is_none() {
        if matches!(read(state, base, test), Read::Unread) {
            state.say(&format!(
                "{test} fails at {} for a count over its figure alone, and failed at {} \
                 before it, but what it failed for there can't be read, its log being gone \
                 and nothing kept of it: so it is taken as a check that failed before the \
                 round's merges, as any other is",
                short(head),
                short(base)
            ));
        }
        return false;
    }
    see(&mut kept, head, &over);
    // What isn't kept is read from the head's log while that lasts.
    let _unkept = keep(state, &kept);
    state.say(&format!(
        "{test} fails at {} for a count over its figure alone, as it did at {}: main \
         stood over the figure before this round's merges, so none of them is told \
         for it and nothing is held or listed",
        short(head),
        short(base)
    ));
    true
}

/// What a search for `test`, failing at `head`, looks for among the
/// merges since `base`, where the check failed at `base` for a count
/// over its figure alone and fails at `head` for more than that: the
/// names of the counts main wasn't over at `base`, or [`OTHERWISE`]
/// where it fails another way. Such a base's failure isn't the
/// head's, so the search doesn't end at it as one that failed before
/// every merge since, which is said. None where the head fails as the
/// base did, or either can't be read so.
pub(super) fn crossed_since(
    state: &State,
    (base, head): (&str, &str),
    test: &str,
) -> Option<BTreeSet<String>> {
    let before = names_at(state, &kept(state), base, test)?;
    let (aimed, how, did) = match read(state, head, test) {
        Read::Over(over) => {
            let anew: BTreeSet<String> = names(&over).difference(&before).cloned().collect();
            let named: Vec<&str> = anew.iter().map(String::as_str).collect();
            let how = format!("with {} over its figure too", named.join(" and "));
            (anew, how, "took it over its figure")
        }
        Read::Otherwise => {
            let how = "another way than for a count over its figure".to_owned();
            (BTreeSet::from([OTHERWISE.to_owned()]), how, "broke it")
        }
        Read::Unread => return None,
    };
    if aimed.is_empty() {
        return None;
    }
    state.say(&format!(
        "{test} fails at {} {how}, which it didn't at {}, where it failed for a count over \
         its figure alone: the merges since are searched for the one that {did}, and a \
         merge where the check fails only as it did at {} counts as passing it",
        short(head),
        short(base),
        short(base)
    ));
    Some(aimed)
}

/// Whether `check` fails at `commit` for none of what a search is
/// `aimed` at ([`crossed_since`]): for a count over its figure alone,
/// in counts main was over before the search's base.
pub(super) fn as_before(
    state: &State,
    commit: &str,
    check: &str,
    aimed: &BTreeSet<String>,
) -> bool {
    let over = at(state, commit, check).filter(|_| !aimed.is_empty());
    over.is_some_and(|over| names(&over).is_disjoint(aimed))
}

/// What a line that says `head` passed or is green goes on to say,
/// where its round passed but for a count over its figure: each count
/// in the words its merge was told in, so one thing has one form, and
/// whether anything is held for it as the line is said.
fn over_at(state: &State, head: &str) -> Option<String> {
    let kept = kept(state);
    let heads = kept["heads"].as_array()?;
    let said = heads.iter().rev().find(|entry| entry["head"] == head)?;
    // The counts in turn, those from one merge together.
    let mut merges: Vec<(&Value, Vec<String>)> = Vec::new();
    let counts = said["counts"].as_array()?;
    for one in counts {
        let (name, figure) = (one["name"].as_str()?, one["figure"].as_u64()?);
        let by = one["count"].as_u64()?.saturating_sub(figure);
        let over = format!("{name} is over its figure {figure} by {by}");
        match merges.iter_mut().find(|(from, _)| *from == &one["from"]) {
            Some((_, counts)) => counts.push(over),
            None => merges.push((&one["from"], vec![over])),
        }
    }
    let named = merges.iter().all(|(from, _)| from["merge"].is_string());
    let merges: Vec<String> = merges
        .iter()
        .map(|(from, counts)| {
            let from = from["merge"].as_str().map_or_else(
                || UNNAMED.to_owned(),
                |merge| format!("from {}{}", short(merge), pull(from["pr"].as_u64())),
            );
            format!("{}, {from}", counts.join(" and "))
        })
        .collect();
    if merges.is_empty() {
        return None;
    }
    // Two figures may have two keepers.
    let told = match (named, counts.len()) {
        (false, _) => "",
        (true, 1) => "the figure's keeper is told and ",
        (true, _) => "each figure's keeper is told and ",
    };
    // A hold a search made on the check after the head's round ended
    // stands as the line is said, so it is read now.
    let end = match state.hold_of(CHECK) {
        Some(_) => "a hold stands on the check",
        None => "nothing is held",
    };
    Some(format!("{}: {told}{end}", merges.join(", and ")))
}

/// `line`, which says `head` passed its round or is green, ending
/// with what it passed but for, where that is a count over its figure.
pub fn beside(state: &State, head: &str, line: String) -> String {
    match over_at(state, head) {
        Some(over) => format!("{line}; {over}"),
        None => line,
    }
}

/// `head` as `merge-net status` names it on its line of the head
/// that passed and of the green one: short, and with what it passed
/// but for after a space, so what reads the line's second word
/// still reads the head.
pub fn in_status(state: &State, head: &str) -> String {
    match over_at(state, head) {
        Some(over) => format!("{} but {over}", short(head)),
        None => short(head).to_owned(),
    }
}
