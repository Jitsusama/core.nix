//! Each checkout's merges, kept between hours, so an hour walks only what
//! its main gained since. The asks' window reaches a week before the
//! oldest landing, which grows every hour: at 06:10 on 29 November the
//! hour walked 29 days of World's first-parent main, mapping 4.23G of its
//! packs and holding cadence-hour at its memory cap for two minutes.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{DAY, misses};
use crate::write_whole;

/// Where the merges walked on each checkout's main are kept, in cadence's
/// folder.
const WALKED: &str = "walked-merges.json";

/// How long before the window opens a kept walk may start before it's
/// walked again whole, so merges the window has left aren't kept forever.
const STALE: i64 = 7 * DAY;

/// One checkout's merges as walked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Walked {
    /// From when its main was first walked.
    from: i64,
    /// When it was last walked.
    at: i64,
    /// The commit its main was at then, from which the next walk reads;
    /// none in a walk kept before it was, so that one is walked whole.
    #[serde(default)]
    tip: Option<String>,
    /// Each change merged there, by its number, at its newest merge.
    merges: BTreeMap<u64, String>,
}

/// The merges on the main of the checkout `name` at `path` since `since`,
/// as `misses::merges_since` reads them, at `now`, with those kept in
/// `folder`: where they were walked from `since` or before, only what the
/// main gained since the commit the last walk read to is read, the newest
/// merge of each change kept; otherwise the whole window is. Read by
/// commit, not date, a merge reaching a lagging checkout days after it's
/// dated is still read (#7546's round, F1). A walk kept from after `since`
/// would leave out what came before it, one from over `STALE` before it
/// keeps what the window has left, and one whose commit the main no longer
/// holds, as after a rewrite, keeps merges it lost (F2), so each is walked
/// again. `None` where git couldn't read the main, keeping what was walked.
pub fn merges(
    path: &Path,
    name: &str,
    since: i64,
    now: i64,
    folder: &Path,
) -> Option<BTreeMap<u64, String>> {
    let at = folder.join(WALKED);
    let was = kept(&at);
    let tip = misses::main_tip(path)?;
    let gained = was
        .get(name)
        .filter(|kept| whole_because(kept, since).is_none())
        .and_then(|kept| {
            Some((
                kept,
                misses::merges_after(path, kept.tip.as_deref()?, &tip)?,
            ))
        });
    let walked = if let Some((kept, mut merges)) = gained {
        for (number, sha) in &kept.merges {
            merges.entry(*number).or_insert_with(|| sha.clone());
        }
        Walked {
            from: kept.from,
            at: now,
            tip: Some(tip),
            merges,
        }
    } else {
        if let Some(kept) = was.get(name) {
            eprintln!(
                "cadence: walking {name}'s main whole, as {}",
                whole_because(kept, since).unwrap_or(
                    "its main no longer holds the kept walk's commit, or git couldn't read \
                     past it"
                )
            );
        }
        Walked {
            from: since,
            at: now,
            merges: misses::merges_since(path, since, &tip)?,
            tip: Some(tip),
        }
    };
    let merges = walked.merges.clone();
    let mut now_kept = was.clone();
    now_kept.insert(name.to_owned(), walked);
    if let Err(error) = serde_json::to_string(&now_kept)
        .map_err(io::Error::from)
        .and_then(|text| write_whole(&at, &text))
    {
        eprintln!(
            "cadence: keeping the merges walked in {}: {error}, so the next hour walks \
             the whole window again",
            at.display()
        );
    }
    Some(merges)
}

/// Why the walk `kept` can't be read on from for a window opening at
/// `since`, so the main is walked whole; none where it can. Each is said
/// when it happens, so a run that walked whole, as a memory sample of the
/// hour reads, says why (#7546's whole round, F99, F103).
fn whole_because(kept: &Walked, since: i64) -> Option<&'static str> {
    if kept.from > since {
        Some("the window opens before the kept walk did")
    } else if since - kept.from > STALE {
        Some("the kept walk began over a week before the window")
    } else if kept.tip.is_none() {
        Some("the kept walk names no commit to read on from")
    } else {
        None
    }
}

/// The walks kept at `at`: none where there's no file yet, and none, said
/// why, where it can't be read, so the next walk reads the whole window.
fn kept(at: &Path) -> BTreeMap<String, Walked> {
    let read = fs::read_to_string(at).map_err(|error| (error.kind(), error.to_string()));
    let parsed = read.and_then(|text| {
        serde_json::from_str(&text).map_err(|error| (io::ErrorKind::InvalidData, error.to_string()))
    });
    parsed.unwrap_or_else(|(kind, why)| {
        if kind != io::ErrorKind::NotFound {
            eprintln!(
                "cadence: the merges walked in {} are unread, {why}, so the whole window is \
                 walked",
                at.display()
            );
        }
        BTreeMap::new()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walk kept from `from`, at the commit `tip` names.
    fn walk(from: i64, tip: Option<&str>) -> Walked {
        Walked {
            from,
            at: from,
            tip: tip.map(ToOwned::to_owned),
            merges: BTreeMap::new(),
        }
    }

    #[test]
    fn a_walk_read_on_from_says_nothing_and_each_whole_walk_says_why() {
        let since = 30 * DAY;
        let tip = Some("abc123");
        for from in [since, since - STALE] {
            assert_eq!(
                whole_because(&walk(from, tip), since),
                None,
                "a walk kept from {from}, within a week before the window, wasn't read on from"
            );
        }
        for (kept, said) in [
            (
                walk(since + 1, tip),
                "the window opens before the kept walk did",
            ),
            (
                walk(since - STALE - 1, tip),
                "the kept walk began over a week before the window",
            ),
            (
                walk(since, None),
                "the kept walk names no commit to read on from",
            ),
        ] {
            assert_eq!(
                whole_because(&kept, since),
                Some(said),
                "a walk that can't be read on from didn't say why, or said another reason"
            );
        }
    }
}
