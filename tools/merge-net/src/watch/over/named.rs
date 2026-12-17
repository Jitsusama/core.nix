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

use serde_json::{Value, json};

use super::Count;
use crate::watch::Bad;

/// How many merges that raised a count a head's line names: the newest.
const RAISERS: usize = 3;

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

/// Where `over.json` keeps the newest merge told for a count: one
/// that crossed its figure, or one that raised it from where main
/// `was` over it already.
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
/// its own. A telling begins a stretch, whose line that main stood
/// over before a round's merges is then said once more.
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
            if was.is_some() && later {
                let mut raised = one["raised"].take();
                raise(&mut raised, &from);
                one["raised"] = raised;
            } else if was.is_none() && within && (one["from"].is_null() || (later && !unowned)) {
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
        kept[which(*was)][name.as_str()] = json!({
            "merge": found.commit, "pr": found.pr, "at": head, "said": said, "heads": heads,
        });
    }
    kept["heads"] = Value::Array(entries);
    kept["went_on"] = json!(false);
}
