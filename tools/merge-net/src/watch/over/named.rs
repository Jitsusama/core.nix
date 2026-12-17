//! Which merge a head's count is from, and which merges raised it.
//!
//! A search tells one merge, for a count it took over its figure or
//! raised while main stood over it. What is kept of each head names
//! that merge for the count: at the heads the search ran over, and at
//! those whose rounds ended after them while main stayed over, so a
//! head's line names its merge whichever of its round and the search
//! ended first.
//!
//! A count may fall under its figure and be taken over again while
//! another count keeps the check failing, so a round carries it
//! across the fold. The merge that took it over again begins the
//! count anew: a head before that merge keeps what it named, and a
//! head from it on names it, with none of the merges that raised the
//! count before it.
//!
//! So more than one merge told for a count is kept, and a head whose
//! round ends after the searches names the one nearest before it: a
//! merge told later for an earlier head takes no head from it.

use serde_json::{Value, json};

use super::{Count, lists};
use crate::watch::Bad;

/// How many merges that raised a count a head's line names: the newest.
const RAISERS: usize = 3;

/// How many merges told for a count are kept beside the newest told.
const BEFORE: usize = 3;

/// The merges told that `slot` keeps for a count, the newest told
/// first: a file of an older make keeps the one.
pub(super) fn tellings(slot: &Value) -> Vec<&Value> {
    let before = slot["before"].as_array().into_iter().flatten().rev();
    let newest = slot["merge"].is_string().then_some(slot);
    newest.into_iter().chain(before).collect()
}

/// Whether the merge `told` is named for `head`: a search names its
/// merge for each of main's merges from that one to its own head,
/// whichever ended first.
pub(super) fn named_at(told: &Value, head: &str) -> bool {
    told["at"] == head || lists(&told["heads"], head)
}

/// Whether the merge `told` came before `merge` on main, by the
/// merges its search ran over: with those unread it isn't known to.
pub(super) fn precedes(told: &Value, merge: &Value) -> bool {
    let after = |later: &str| told["merge"] != later && lists(&told["heads"], later);
    merge.as_str().is_some_and(after)
}

/// The merge told in `slot` that a count is from at `head`: one
/// named for it, and of two the later on main, or the newest told
/// where neither is known to be. One told for a count of its own
/// with `owned`, and else one blamed with no count of its own.
pub(super) fn naming<'a>(slot: &'a Value, head: &str, owned: bool) -> Option<&'a Value> {
    let told = tellings(slot).into_iter();
    let told: Vec<&Value> = told
        .filter(|one| named_at(one, head) && (one["unowned"] == true) != owned)
        .collect();
    let last = |one: &&&Value| !told.iter().any(|other| precedes(one, &other["merge"]));
    told.iter().find(last).or(told.first()).copied()
}

/// The merge `told` names, as a head's count keeps it.
pub(super) fn merge_of(told: &Value) -> Value {
    json!({ "merge": told["merge"], "pr": told["pr"] })
}

/// Add `merge` to `raised`, the merges a head's count keeps as having
/// raised it since it crossed its figure: the newest [`RAISERS`].
pub(super) fn raise(raised: &mut Value, merge: &Value) {
    let mut merges = raised.as_array().cloned().unwrap_or_default();
    merges.retain(|one| one != merge);
    merges.push(merge.clone());
    let old = merges.len().saturating_sub(RAISERS);
    *raised = Value::Array(merges.split_off(old));
}

/// Where `over.json` keeps the merges told for a count: those that
/// crossed its figure, or those that raised it from where main `was`
/// over it already.
pub(super) fn which(was: Option<u64>) -> &'static str {
    if was.is_some() { "rose" } else { "told" }
}

/// Name `found` in `kept` as the merge each of `crossed` is from, or
/// was raised by where main stood over in it before: for the lines of
/// each of `heads`, main's merges from that one to the head its
/// search ran for, and of each head kept from the first of them on
/// that carried the count from one of them, with no merge named or
/// kept after them, whose rounds ended before the search did; and
/// for the heads to come, with whether the keeper's line was `said`.
/// A count the merge took over its figure again, behind a fold, is
/// from this merge at its heads and those kept after them, whichever
/// merge they carried, and those heads begin a stretch of their own:
/// but not where they are `unowned`, the merge blamed with no count
/// its own, which is named only where no merge is and changes
/// nothing else a head keeps. A telling begins a stretch, whose line
/// that main stood over before a round's merges is then said once
/// more.
pub(super) fn name_in(
    kept: &mut Value,
    (crossed, unowned): (&[(&Count, Option<u64>)], bool),
    found: &Bad,
    heads: &[String],
    (head, said): (&str, bool),
) {
    let from = json!({ "merge": found.commit, "pr": found.pr });
    let among = |entry: &Value| heads.iter().any(|one| entry["head"] == *one);
    let mut entries = kept["heads"].as_array().cloned().unwrap_or_default();
    // The search's heads that are kept stand from `first` up to
    // `after`, in the order their rounds ended.
    let first = entries.iter().position(among).unwrap_or(usize::MAX);
    let after = entries
        .iter()
        .rposition(among)
        .map_or(usize::MAX, |last| last + 1);
    let ours = |merge: &Value| heads.iter().any(|one| merge["merge"] == *one);
    // A count from a merge among the search's own, after this one,
    // crossed anew since this merge raised it.
    let anew = |from: &Value| from["merge"] != found.commit && ours(from);
    for ((name, ..), was) in crossed {
        let of = |entry: &Value| {
            let counts = entry["counts"].as_array()?;
            counts.iter().position(|one| one["name"] == *name)
        };
        // The stretches the merge's heads stand in, by what is kept.
        let named = entries.iter().filter(|entry| among(entry));
        let named: Vec<&Value> = named
            .filter_map(|entry| Some(&entry["counts"][of(entry)?]))
            .collect();
        let sinces: Vec<Value> = named.iter().map(|one| one["since"].clone()).collect();
        // The merges those heads keep as raising the count that are
        // none of the search's own: they raised it before this merge.
        let theirs = named.iter().filter_map(|one| one["raised"].as_array());
        let stale: Vec<Value> = theirs
            .flatten()
            .filter(|merge| !ours(merge))
            .cloned()
            .collect();
        for (place, entry) in entries.iter_mut().enumerate() {
            let Some(at) = of(entry) else { continue };
            let listed = among(entry);
            let one = &mut entry["counts"][at];
            // A head kept before the search's stands before the merge.
            let within = place >= first && sinces.contains(&one["since"]);
            let later = listed || (place >= after && within);
            if was.is_some() {
                if later && !anew(&one["from"]) {
                    let mut raised = one["raised"].take();
                    raise(&mut raised, &from);
                    one["raised"] = raised;
                }
            } else if unowned {
                // The merge that crossed, told later, still finds
                // these heads in the stretch they stood in.
                if within && one["from"].is_null() {
                    one["from"] = from.clone();
                }
            } else if within && (one["from"].is_null() || later) {
                // What raised the count before this merge isn't its
                // crossing's; what a settle that comes again finds
                // raised since is.
                if one["from"] != from {
                    let mut raised = one["raised"].as_array().cloned().unwrap_or_default();
                    raised.retain(|merge| !stale.contains(merge));
                    one["raised"] = if raised.is_empty() {
                        Value::Null
                    } else {
                        Value::Array(raised)
                    };
                }
                one["from"] = from.clone();
                // The stretch is this merge's: a merge told later for
                // the heads before it reaches none of these.
                one["since"] = json!(found.commit);
            }
        }
        // The merges told before stay, the oldest going first: a
        // head among theirs whose round ends later still names its own.
        let slot = &mut kept[which(*was)][name.as_str()];
        let before = tellings(slot).into_iter().rev();
        let before = before.filter(|one| one["merge"] != found.commit);
        let mut before: Vec<Value> = before.cloned().collect();
        for one in before.iter_mut().filter_map(Value::as_object_mut) {
            one.remove("before");
        }
        let old = before.len().saturating_sub(BEFORE);
        let mut told = json!({
            "merge": found.commit, "pr": found.pr, "at": head, "said": said, "heads": heads,
        });
        if unowned {
            told["unowned"] = json!(true);
        }
        if !before.is_empty() {
            told["before"] = Value::Array(before.split_off(old));
        }
        *slot = told;
    }
    kept["heads"] = Value::Array(entries);
    kept["went_on"] = json!(false);
}
