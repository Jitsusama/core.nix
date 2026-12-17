//! What moved of a record of what was held back since it was last
//! written whole.
//!
//! A keep moves little of a record: on one laptop's node the
//! busiest machine's named 1,091 ids in 40 KB, and the minute
//! between two keeps moved 79 of them. A store
//! that writes what moved in its claims together
//! ([`crate::store::folders`]) says of each record only that: when
//! the hour was listed, where that moved, and each id that came to
//! be named among those not held or among those held, `true`, or to
//! be named there no more, `false` ([`Moved`]); and of what is older
//! than the hour, each id that came or went the same way ([`Ids`]).
//! Laid over the whole it follows, either makes the record a keep
//! would have written whole.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use super::{Hour, Record};

/// The ids that moved among those a record names one way: each that
/// came to be named, `true`, and each named no more, `false`.
pub(in crate::store) type Ids = BTreeMap<String, bool>;

/// What moved in the hour's record since it was written whole.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::store) struct Moved {
    /// When the hour was listed, where that moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<i64>,
    /// What moved among the messages named as not held back.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    but: Ids,
    /// What moved among the messages named as held back.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    and: Ids,
}

/// What moved from the ids `was` to the ids `is`.
pub(in crate::store) fn moved(was: &[String], is: &[String]) -> Ids {
    let (before, now): (HashSet<&String>, HashSet<&String>) =
        (was.iter().collect(), is.iter().collect());
    let came = is.iter().filter(|id| !before.contains(id));
    let went = was.iter().filter(|id| !now.contains(id));
    let came = came.map(|id| (id.clone(), true));
    came.chain(went.map(|id| (id.clone(), false))).collect()
}

/// Makes in `named` what `moved` says moved among them, in the
/// order of their ids, as a keep writes them.
fn lay(named: &mut Vec<String>, moved: Ids) {
    let mut ids: BTreeSet<String> = std::mem::take(named).into_iter().collect();
    for (id, stands) in moved {
        if stands {
            ids.insert(id);
        } else {
            ids.remove(&id);
        }
    }
    *named = ids.into_iter().collect();
}

impl Hour {
    /// What moved from this record to `is`, or nothing where that
    /// can't be said so: one of the two is kept by what isn't held
    /// back and the other by what is.
    pub(in crate::store) fn moved_to(&self, is: &Self) -> Option<Moved> {
        let but = match (&self.but, &is.but) {
            (Some(was), Some(is)) => moved(was, is),
            (None, None) => Ids::new(),
            _ => return None,
        };
        Some(Moved {
            at: (self.at != is.at).then_some(is.at),
            but,
            and: moved(&self.and, &is.and),
        })
    }
}

impl Moved {
    /// Whether nothing moved.
    pub(in crate::store) fn is_nothing(&self) -> bool {
        *self == Self::default()
    }

    /// Makes in `hour` what this says moved, and answers whether it
    /// could: not where it names a message as not held back in a
    /// record kept by what is, which no keep writes.
    fn laid_on(self, hour: &mut Hour) -> bool {
        match &mut hour.but {
            Some(but) => lay(but, self.but),
            None if self.but.is_empty() => {}
            None => return false,
        }
        lay(&mut hour.and, self.and);
        hour.at = self.at.unwrap_or(hour.at);
        true
    }
}

/// The bytes a keep writes of `record` whole: its keys in their
/// order, as every whole of the claims folder is written.
pub(in crate::store) fn written<T: Serialize>(record: &T) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&serde_json::to_value(record)?)
}

/// The hour's record `whole` holds with what `moved` says moved in
/// it since, as a keep would write it whole: none where `whole` is
/// no hour's record, `moved` doesn't read, or it can't be laid on
/// that record.
pub(in crate::store) fn hour_over(whole: &[u8], moved: &str) -> Option<Vec<u8>> {
    let Ok(Record::Hour(mut hour)) = Record::read(whole) else {
        return None;
    };
    let moved: Moved = serde_json::from_str(moved).ok()?;
    moved.laid_on(&mut hour).then(|| written(&hour).ok())?
}

/// What is older than the hour as `whole` holds it with what `moved`
/// says came and went since, as a keep would write it whole: none
/// where either doesn't read.
pub(in crate::store) fn older_over(whole: &[u8], moved: &str) -> Option<Vec<u8>> {
    let mut older: Vec<String> = serde_json::from_slice(whole).ok()?;
    lay(&mut older, serde_json::from_str(moved).ok()?);
    written(&older).ok()
}
