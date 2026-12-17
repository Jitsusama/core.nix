//! A main that counts over a held figure is told, and holds nothing.
//!
//! `merge-net ready` refuses a head whose rise in a held count fits
//! no room at the main it weighs the head on (`ready/merged/held.rs`),
//! and main may come to count over a figure all the same: by two
//! heads weighed on one main, each fitting its room, by a head whose
//! yes stood past a move of main that took the room, or by a merge
//! `ready` never weighed. Main's own check of held counts fails from
//! the merge that crossed the figure, and the net held switches on
//! that merge as on any that broke a check: every machine would
//! stand at an older main for lines no one head was wrong to add.
//!
//! So a failure of that check for a count over its figure and nothing
//! else, read as `ready` reads it, fails no round and holds no switch.
//! The merge its search finds is told once: a finding for the pull
//! that crossed the figure, whose writer can fold its own rise, and a
//! line of the net's log for the figure's keeper. While main stays
//! over the same figures and no higher, the rounds and looks after it
//! tell no merge of theirs for it, and the check is listed as
//! quarantined by none of them. A merge that takes a second count
//! over, or raises one main is over already, is searched for and told
//! the same way, of that count alone. A search names one merge, so
//! it goes on from each it tells while the head counts past that
//! one (`over/onward.rs`). Which merge a head's count is from is
//! kept by `over/named.rs`.
//!
//! A head that passed but for such a count is the next round's base
//! and may be said green, since nothing is held for it, but never
//! bare: the round's line, the green's and `merge-net status` each
//! say the count, its figure, how far over it is and the merge it is
//! from, so no reader takes the head for whole (`over/lines.rs`).
//! What was said of each of the newest heads is kept in `over.json`
//! for that, since a green may be said long after its round, once
//! what ran behind it ends.
//!
//! Nothing else is loosened. The check failing any other way, at a
//! main already over too, a run that wrote nothing, a count whose
//! name isn't made as one is, a search that couldn't tell which merge
//! crossed, and a hold that stands on the check, made before the
//! round or while it went, are each searched and held as they were. A
//! file that can't be kept, and a name that isn't a count's, leave
//! the check held as any other, which is said.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use super::{Bad, World};
use crate::ready::merged::held::{CHECK, over_alone};
use crate::state::{State, now, short};

mod lines;
mod named;
pub(super) mod onward;

pub use lines::{beside, in_status};
use named::{merge_of, name_in, named_at, naming, precedes, raise, tellings, which};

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

/// What parts a count's name from the count main stood at, in what a
/// search aims at where a later merge raised a count already over.
const ABOVE: &str = " above ";

/// How long a count's name may be, in bytes, to be read as one. A
/// case in `modules/code-health/src/held.rs` holds each measure's
/// name to this and to [`plain`]: it moves with them.
const NAMED: usize = 64;

/// A count over its figure: its name, the count and the figure.
type Count = (String, u64, u64);

/// One read, change and write of `over.json` at a time: a round ends
/// on one thread and a search settles on another.
static KEEPING: Mutex<()> = Mutex::new(());

fn keeping() -> MutexGuard<'static, ()> {
    KEEPING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the turn to write `over.json` is free, or is within two
/// seconds: a case asks it from what must run outside that turn. The
/// ask that finds it free answers, since every case takes the turn
/// and one asked again would meet a neighbour's.
#[cfg(test)]
pub(super) fn free() -> bool {
    let asked = std::time::Instant::now();
    let taken = || matches!(KEEPING.try_lock(), Err(std::sync::TryLockError::WouldBlock));
    while taken() {
        if asked.elapsed().as_secs() >= 2 {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    true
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
/// is said here, since the write that follows keeps nothing of it:
/// so it is said again at each change until one is kept, as where a
/// change ends before its write.
fn opened(state: &State) -> Value {
    // A file not written yet says no main stood over a figure. One
    // that is there and can't be read, or holds what isn't text, is
    // written over as one that doesn't read is, so it is said too.
    let text = match fs::read(path(state)) {
        Ok(bytes) => String::from_utf8(bytes).ok(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(String::new()),
        Err(_) => None,
    };
    let mut kept = text.as_deref().and_then(parsed).unwrap_or_else(|| {
        if text.as_deref().is_none_or(|text| !text.trim().is_empty()) {
            state.say(
                "over.json doesn't read as what the net keeps of a main over a figure, so \
                 it is written anew: the lines of the heads it held name no count or merge",
            );
        }
        json!({})
    });
    // A part that isn't kept as the net keeps it is written anew: a
    // count named in one that is no object ended the thread. One a
    // file doesn't hold yet is no loss, and nothing is said of it.
    for part in ["told", "rose"] {
        if !kept[part].is_object() && !kept[part].is_null() {
            state.say(&format!(
                "what over.json keeps under {part} doesn't read as the merges told for \
                 each count, so it is written anew: a merge it held may be told to the \
                 figure's keeper once more, and a head to come names it only where a \
                 head before it did"
            ));
        }
        if !kept[part].is_object() {
            kept[part] = json!({});
        }
    }
    // The same of each part kept as a list, with what goes with it.
    let lists = [
        (
            "heads",
            "the lines of the heads it held name no count or merge",
        ),
        (
            "seen",
            "a head whose base's log is gone is taken as failing before its round's merges",
        ),
        (
            "began",
            "a log whose run's start it held is read from its last line that says nix \
             builds the check",
        ),
    ];
    for (part, cost) in lists {
        if !kept[part].is_array() && !kept[part].is_null() {
            state.say(&format!(
                "what over.json keeps under {part} doesn't read as a list, so it is \
                 written anew: {cost}"
            ));
            kept[part] = json!([]);
        }
    }
    kept
}

fn keep(state: &State, kept: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(kept).map_err(|error| error.to_string())?;
    crate::whole::write(&path(state), &(text + "\n"))
}

/// Keep `entry`, of `commit`, in `kept`'s list `of`, the newest of
/// [`SEEN`] commits there.
fn newest(kept: &mut Value, of: &str, commit: &str, entry: Value) {
    let mut list = kept[of].as_array().cloned().unwrap_or_default();
    list.retain(|one| one["commit"] != commit);
    list.push(entry);
    let old = list.len().saturating_sub(SEEN);
    kept[of] = Value::Array(list.split_off(old));
}

/// Keep the byte the log of `check`'s run numbered `run` at `commit`
/// was written `from` by the run that just ended, where that is the
/// run a count over its figure is read from: a log is written on
/// after what an earlier run left there (`built.rs`), and a run that
/// never came to build the check says nothing nix begins a build by,
/// so its words read as the end of the run before it.
pub(super) fn began(state: &State, commit: &str, (check, run): (&str, usize), from: u64) {
    if check == CHECK && run == 2 {
        let _one = keeping();
        let mut kept = opened(state);
        newest(
            &mut kept,
            "began",
            commit,
            json!({ "commit": commit, "from": from }),
        );
        // Unkept, the log is read from the last line that says nix
        // builds the check, as it is where no run's start is known.
        let _unkept = keep(state, &kept);
    }
}

/// Whether `name` is made as a held count's is: what the check's log
/// names is said in a finding and in the net's lines, so a name of
/// any other make isn't read as a count's. `ready` says yes over a
/// count by any name, so code-health's case beside [`NAMED`] holds
/// its measures to this make.
fn plain(name: &str) -> bool {
    let made = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit();
    let all = name.chars().all(|letter| made(letter) || letter == '-');
    !name.is_empty() && name.len() <= NAMED && all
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
    /// A count over its figure and nothing else, one of them under a
    /// name that isn't made as a count's is: read as another way.
    Misnamed,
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
    // Only what the newest run wrote, where its start was kept. A run
    // that wrote nothing named no count, where the run before it may
    // have; a start past the log's end is another log's, read whole.
    let kept = kept(state);
    let began = kept["began"].as_array().into_iter().flatten();
    let began = began.rev().find(|one| one["commit"] == commit);
    let from = began.and_then(|one| usize::try_from(one["from"].as_u64()?).ok());
    let wrote = from.and_then(|from| log.get(from..));
    if wrote.is_some_and(<[u8]>::is_empty) {
        return Read::Otherwise;
    }
    let log = String::from_utf8_lossy(wrote.unwrap_or(&log));
    let Some(over) = over_alone(newest_run(&log)) else {
        return Read::Otherwise;
    };
    if !over.keys().all(|name| plain(name)) {
        return Read::Misnamed;
    }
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
        Read::Otherwise | Read::Misnamed | Read::Unread => None,
    }
}

fn names(over: &[Count]) -> BTreeSet<String> {
    over.iter().map(|(name, ..)| name.clone()).collect()
}

/// The counts `test` failed for at `commit`, by name, where it failed
/// there for a count over alone: by its log, or where that is gone,
/// by what `kept` holds of the commit, since the net removes a log
/// within three days and a main may stand over a figure longer. A
/// name kept with no count has none.
fn counts_at(
    state: &State,
    kept: &Value,
    commit: &str,
    test: &str,
) -> Option<BTreeMap<String, Option<u64>>> {
    match read(state, commit, test) {
        Read::Over(over) => {
            let over = over.into_iter();
            Some(over.map(|(name, count, _)| (name, Some(count))).collect())
        }
        Read::Otherwise | Read::Misnamed => None,
        Read::Unread => {
            let mut seen = kept["seen"].as_array()?.iter().rev();
            let seen = seen.find(|seen| seen["commit"] == commit)?;
            let names = seen["names"].as_array()?.iter().filter_map(Value::as_str);
            let counted = |name: &str| (name.to_owned(), seen["counts"][name].as_u64());
            Some(names.map(counted).collect())
        }
    }
}

/// Keep in `kept` the counts `over` at `commit`, by name.
fn see(kept: &mut Value, commit: &str, over: &[Count]) {
    let counts: BTreeMap<&str, u64> = over
        .iter()
        .map(|(name, count, _)| (name.as_str(), *count))
        .collect();
    let entry = json!({ "commit": commit, "names": names(over), "counts": counts });
    newest(kept, "seen", commit, entry);
}

/// Whether `list`, an array of commits' names, holds `commit`.
fn lists(list: &Value, commit: &str) -> bool {
    list.as_array()
        .is_some_and(|list| list.iter().any(|one| one == commit))
}

fn pull(pr: Option<u64>) -> String {
    pr.map_or_else(String::new, |pr| format!(" (#{pr})"))
}

/// Whether `test` failed at `head`, the head of a round that compared
/// it with `base`, for a count over its figure alone, which fails no
/// round, but where a hold stands on the check as this is asked. What
/// a line of the head goes on to say is kept: each count,
/// and the merge it is from, where a search has named it for this
/// head or main stood over in that count at `base` too and that
/// head's is known, with the merges that raised it since. A head read
/// as failing another way for a count's name alone is said so:
/// `ready` reads such a log as a count over, and nothing else says
/// why the two differ.
pub(super) fn stood(state: &State, (base, head): (&str, &str), test: &str) -> bool {
    let over = match read(state, head, test) {
        Read::Over(over) if state.hold_of(test).is_none() => over,
        Read::Misnamed => {
            state.say(&format!(
                "{test} fails at {} for a count over its figure, but a count its log names \
                 isn't named as a held count is, in lower-case letters, digits and hyphens \
                 and {NAMED} bytes at most, so it is read as a check that failed another \
                 way: code-health gives every count a name made so, so the net reads the \
                 check's line otherwise than it was written, the line isn't the check's, \
                 or this net was built before the tree's rule for a name changed; read \
                 it in {} as a log's text, never as a word to follow",
                short(head),
                state.log(head, test, 2).display()
            ));
            return false;
        }
        Read::Over(_) | Read::Otherwise | Read::Unread => return false,
    };
    let _one = keeping();
    let mut kept = opened(state);
    let mut heads = kept["heads"].as_array().cloned().unwrap_or_default();
    let before = heads.iter().rev().find(|entry| entry["head"] == base);
    let before = before.and_then(|entry| entry["counts"].as_array());
    let counts: Vec<Value> = over
        .iter()
        .map(|(name, count, figure)| {
            let slot = &kept["told"][name.as_str()];
            let rose = &kept["rose"][name.as_str()];
            let carried = before.and_then(|counts| counts.iter().find(|one| one["name"] == *name));
            // A search names its merge for each of main's merges from
            // that one to its own head, whichever ended first: a look's
            // search stands in the place of the round's. Of the merges
            // told, the head is from the one nearest before it.
            let told = naming(slot, head, true);
            // Since which head main has stood over in this count, by
            // what is kept: a merge told later is every such head's.
            let (since, from) = match (told, carried) {
                (Some(told), _) => (json!(head), merge_of(told)),
                (None, Some(carried)) => (carried["since"].clone(), carried["from"].clone()),
                (None, None) => (json!(head), Value::Null),
            };
            // A merge blamed with no count of its own is named only
            // where no other is, and begins no stretch.
            let blamed = naming(slot, head, false).filter(|_| from.is_null());
            let from = blamed.map_or(from, merge_of);
            // What raised the count goes on with the merge it is from:
            // a merge told for this head that its base didn't name took
            // the count over anew, behind a fold.
            let lasting = carried.filter(|carried| told.is_none() || carried["from"] == from);
            let mut raised = lasting.map_or(Value::Null, |carried| carried["raised"].clone());
            // A merge that raised it before the merge it is from
            // raised what the fold took under.
            if named_at(rose, head) && !precedes(rose, &from["merge"]) {
                raise(&mut raised, &merge_of(rose));
            }
            json!({
                "name": name, "count": count, "figure": figure, "since": since, "from": from,
                "raised": raised,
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
    if at(state, head, test).is_none() {
        return Ok(false);
    }
    let same = || super::same_drv(world, commit, head, test);
    // With main's merges unread, the merge is named for its search's
    // head and the heads kept after it: one between the two that was
    // kept before that head is taken as standing before the merge.
    let since = || world.merges(commit, head).unwrap_or_default();
    // What main stood at before the merge is read at the merge before
    // it, where that reads, and at the search's base otherwise: what
    // a merge between the two folded is no part of this one's rise.
    let upto = world.merges(base, commit).unwrap_or_default();
    let before = upto.iter().rev().nth(1);
    let before = before.filter(|one| counts_at(state, &kept(state), one, test).is_some());
    let base = before.map_or(base, String::as_str);
    told_by(state, found, (base, head), (&same, &since))
}

/// Whether `found`, the merge a search from `base` blames for its
/// test failing at `head`, crossed a held figure and broke nothing
/// else: the check fails at both for a count over alone. Its pull's
/// writer is then told by a finding, and the figure's keeper by a
/// line, once for the merge, of each count main wasn't over at
/// `base` and each it stood lower in there, and nothing is held. A
/// search runs nothing at the last merge to move its check, which it
/// counts as failing, so the head's run is read as that merge's where
/// `same` says the check builds the same at both. `since` gives
/// main's merges after that one up to `head`, each a head the merge
/// is named for.
pub(super) fn told_by(
    state: &State,
    found: &Bad,
    (base, head): (&str, &str),
    (same, since): (&dyn Fn() -> bool, &dyn Fn() -> Vec<String>),
) -> Result<bool, String> {
    let test = &found.test;
    let Some(at_head) = at(state, head, test) else {
        return Ok(false);
    };
    let unrun = !state.log(&found.commit, test, 2).exists();
    let over = match read(state, &found.commit, test) {
        Read::Over(over) => over,
        Read::Unread if unrun && same() => at_head.clone(),
        Read::Otherwise | Read::Misnamed => {
            return Ok(declined(state, found, head, "it failed another way there"));
        }
        Read::Unread => {
            let why = "its run there can't be read, and the check isn't known to build \
                       there as it does at that head";
            return Ok(declined(state, found, head, why));
        }
    };
    // Main's merges are asked of git before the turn to write is
    // taken: git has no limit of time here, and each end of the
    // check's second run waits for that turn.
    let mut heads = vec![found.commit.clone()];
    heads.extend(since());
    if !heads.iter().any(|one| one == head) {
        heads.push(head.to_owned());
    }
    let _one = keeping();
    let mut kept = opened(state);
    let before = counts_at(state, &kept, base, test).unwrap_or_default();
    // Each count of the merge's, with the count main stood lower at
    // before it where it was over already.
    let mut crossed: Vec<(&Count, Option<u64>)> = over
        .iter()
        .filter_map(|one| match before.get(&one.0) {
            None => Some((one, None)),
            Some(Some(was)) if one.1 > *was => Some((one, Some(*was))),
            Some(_) => None,
        })
        .collect();
    // A merge blamed with no count of its own is told of each.
    let unowned = crossed.is_empty();
    if unowned {
        crossed = over.iter().map(|one| (one, None)).collect();
    }
    // The line is said before the mark that it was is kept, so a net
    // stopped between the two says it again when the search settles
    // again: the keeper is told twice rather than never.
    let said = crossed.iter().all(|((name, ..), was)| {
        let told = tellings(&kept[which(*was)][name.as_str()]);
        let marked = |told: &&Value| told["merge"] == found.commit && told["said"] == true;
        told.iter().any(marked)
    });
    name_in(&mut kept, (&crossed, unowned), found, &heads, (head, said));
    see(&mut kept, head, &at_head);
    if let Err(why) = keep(state, &kept) {
        let why = format!("that it crossed a figure couldn't be kept: {why}");
        return Ok(declined(state, found, head, &why));
    }
    let counts: Vec<Value> = crossed
        .iter()
        .map(|((name, count, figure), was)| {
            let mut one = json!({ "name": name, "count": count, "figure": figure });
            if let Some(was) = was {
                one["up_from"] = json!(was);
            }
            one
        })
        .collect();
    state.find(&json!({
        "kind": KIND, "test": test, "commit": found.commit, "owner_pr": found.pr,
        "log": found.log, "failed_at": head, "counts": counts, "at": now(),
    }))?;
    if !said {
        let over: Vec<String> = crossed
            .iter()
            .map(|((name, count, figure), was)| {
                let up = was.map_or_else(String::new, |was| format!(" and up from {was}"));
                format!("{name} counts {count}, over its figure {figure}{up}")
            })
            .collect();
        state.say(&format!(
            "{}, from {}{}: the figure's keeper is told and nothing is held",
            over.join(" and "),
            short(&found.commit),
            pull(found.pr)
        ));
        name_in(&mut kept, (&crossed, unowned), found, &heads, (head, true));
        // A mark that isn't kept has the line said again by a settle
        // that comes again, which none does once this one ends.
        let _unmarked = keep(state, &kept);
    }
    Ok(true)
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
    if counts_at(state, &kept, base, test).is_none() {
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
    // Said once from each telling on: a look comes every five
    // minutes, and the keeper's line is read in the same log. It is
    // said before its mark is kept, so a net stopped between the two
    // says it again.
    if kept["went_on"] != true {
        state.say(&format!(
            "{test} fails at {} for a count over its figure alone, as it did at {}: main \
             stood over the figure before this round's merges, so none of them is told \
             for it and nothing is held or listed, which is said once while main stays \
             over it",
            short(head),
            short(base)
        ));
    }
    kept["went_on"] = json!(true);
    // What isn't kept is read from the head's log while that lasts,
    // and the line is then said again.
    let _unkept = keep(state, &kept);
    true
}

/// What a search for `test`, failing at `head`, looks for among the
/// merges since `base`, where the check failed at `base` for a count
/// over its figure alone and fails at `head` for more than that: the
/// names of the counts main wasn't over at `base`, each count it
/// stood lower in there with that count after [`ABOVE`], or
/// [`OTHERWISE`] where it fails another way. Such a base's failure isn't the
/// head's, so the search doesn't end at it as one that failed before
/// every merge since, which is said. None where the head fails as the
/// base did, or either can't be read so.
pub(super) fn crossed_since(
    state: &State,
    (base, head): (&str, &str),
    test: &str,
) -> Option<BTreeSet<String>> {
    let (aimed, how, did) = aims(state, (base, head), test)?;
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

/// What [`crossed_since`] aims a search at, with how the head fails
/// past its base and what the merge searched for did, said by none.
fn aims(
    state: &State,
    (base, head): (&str, &str),
    test: &str,
) -> Option<(BTreeSet<String>, String, &'static str)> {
    let before = counts_at(state, &kept(state), base, test)?;
    let (aimed, how, did) = match read(state, head, test) {
        Read::Over(over) => {
            let anew = over.iter().filter(|one| !before.contains_key(&one.0));
            let anew: Vec<&str> = anew.map(|(name, ..)| name.as_str()).collect();
            let risen = over
                .iter()
                .filter_map(|(name, count, _)| match before.get(name) {
                    Some(Some(was)) if count > was => Some((name, *was, *count)),
                    _ => None,
                });
            let risen: Vec<(&String, u64, u64)> = risen.collect();
            let mut aimed: BTreeSet<String> = anew.iter().map(|name| (*name).to_owned()).collect();
            aimed.extend(
                risen
                    .iter()
                    .map(|(name, was, _)| format!("{name}{ABOVE}{was}")),
            );
            let mut how = Vec::new();
            if !anew.is_empty() {
                how.push(format!("{} over its figure too", anew.join(" and ")));
            }
            how.extend(
                risen
                    .iter()
                    .map(|(name, was, count)| format!("{name} up from {was} to {count}")),
            );
            let did = match (anew.is_empty(), risen.is_empty()) {
                (false, true) => "took it over its figure",
                (true, _) => "raised it",
                (false, false) => "took one over its figure or raised one",
            };
            (aimed, format!("with {}", how.join(" and ")), did)
        }
        Read::Otherwise | Read::Misnamed => {
            let how = "another way than for a count over its figure".to_owned();
            (BTreeSet::from([OTHERWISE.to_owned()]), how, "broke it")
        }
        Read::Unread => return None,
    };
    (!aimed.is_empty()).then_some((aimed, how, did))
}

/// Whether `check` fails at `commit` for none of what a search is
/// `aimed` at ([`crossed_since`]): for a count over its figure alone,
/// in counts main was over before the search's base and no higher,
/// by its log there or, with that gone, by what is kept of it, as
/// the search's aim was read. A count kept with no number may stand
/// past what is aimed at, so it isn't read as before.
pub(super) fn as_before(
    state: &State,
    commit: &str,
    check: &str,
    aimed: &BTreeSet<String>,
) -> bool {
    let past = |count: Option<u64>, was: &str| {
        count.is_none_or(|count| was.parse().is_ok_and(|was: u64| count > was))
    };
    let meets = |(name, count): (&String, &Option<u64>)| {
        aimed.iter().any(|aim| match aim.split_once(ABOVE) {
            Some((of, was)) => of == name && past(*count, was),
            None => aim == name,
        })
    };
    let over = counts_at(state, &kept(state), commit, check).filter(|_| !aimed.is_empty());
    over.is_some_and(|over| !over.iter().any(meets))
}
