//! What of its kind a watch is sent, cut as a list cuts it: at most so
//! many records, the first in the order its kind is listed, and only
//! some fields of each.
//!
//! A watch of a limit holds what a list of that limit would answer
//! now: at each build the first so many records are found again, a
//! record come among them is sent whole, one pushed out is said gone,
//! and a change to one outside them, which the watch never sent or no
//! longer holds, is not sent. A watch of some fields is cut at sending
//! alone: what it keeps as sent, what `when` holds back and what `deep`
//! says are of the records whole, and each change is said again from
//! the record as it was last sent and as it is, each cut to the
//! fields, so a reader holding the fields alone hears each of them
//! move, one gone as null, and hears nothing where none of them moved.

use std::collections::BTreeSet;
use std::sync::Arc;

use serde_json::Value;

use super::records::{Change, Record, Shared, changes};
use super::{Holds, fields, first_listed};

/// How a watch is cut: at most `limit` records, and only their
/// `fields`, as a list reads both.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cut {
    /// At most how many records, or all.
    pub limit: Option<usize>,
    /// Only these fields of each, as `fields` reads them, or all.
    pub fields: Option<Vec<String>>,
}

impl Cut {
    /// The keys a watch of this limit holds of `records`, those of
    /// `keys` or all: the first `limit` in the order `kind` is listed.
    /// None where it asks no limit, and holds every one.
    pub(super) fn held(
        &self,
        holds: &impl Holds,
        kind: &str,
        records: &Shared,
        keys: Option<&[String]>,
    ) -> Option<BTreeSet<String>> {
        let limit = self.limit?;
        let asked = records
            .iter()
            .filter(|(key, _)| keys.is_none_or(|keys| keys.contains(*key)));
        let first = first_listed(holds, kind, asked, |(_, record)| record, limit);
        Some(first.into_iter().map(|(key, _)| key.clone()).collect())
    }

    /// `records` as a watch's first answer sends them, cut to the
    /// fields; none where it asks no fields, and sends them as they are.
    pub(super) fn wholes(&self, records: &[&Record]) -> Option<Vec<Record>> {
        let paths = self.fields.as_ref()?;
        Some(records.iter().map(|record| cut(record, paths)).collect())
    }

    /// What a watch of some fields sends of `changed`, the changes of
    /// records whole, each beside the record as it was last sent in
    /// `was`, and `now`'s record of its key: what moved of the fields
    /// between the two, cut, asked `deep`, and nothing where none of
    /// them moved. A watch of no fields sends `changed` as it is.
    pub(super) fn said(
        &self,
        changed: Vec<Arc<Change>>,
        was: Vec<Option<Arc<Record>>>,
        now: &Shared,
        deep: &[String],
    ) -> Vec<Arc<Change>> {
        let Some(paths) = &self.fields else {
            return changed;
        };
        let mut said = Vec::new();
        for (change, was) in changed.iter().zip(was) {
            let Some((key, record)) = now.get_key_value(change.key()) else {
                continue;
            };
            let one = |record: &Record| Shared::from([(key.clone(), Arc::new(cut(record, paths)))]);
            // A record new to the watch is sent whole, as it was cut.
            let before = was.map_or_else(Shared::new, |was| one(&was));
            said.extend(changes(&before, &one(record), deep).0);
        }
        said
    }
}

/// `record` cut to the fields of `paths`, and its key and kind.
fn cut(record: &Record, paths: &[String]) -> Record {
    let cut = fields::projected(record.as_str(), paths);
    // What is cut is JSON, written from the record's own bytes.
    Record::from(serde_json::from_str::<Value>(cut.get()).unwrap_or(Value::Null))
}
