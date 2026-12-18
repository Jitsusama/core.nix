//! What a source held when last read, as the node keeps it between
//! reads, and its records as they are handed to whoever asks.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{Read, done};
use crate::daemon::Record;

#[cfg(test)]
mod tests;

/// What a source held when last read: its records by key, and why any of
/// it couldn't be read.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Kept {
    pub(super) records: BTreeMap<String, Value>,
    pub(super) refused: Option<String>,
    /// Why its source wasn't there as it was read.
    pub(super) absent: Option<String>,
}

impl Kept {
    /// `read` as it is kept after `held`, its source's last read: each
    /// record `held` had that differs from its new read only in `heard`
    /// stays the one held, so a file written whole changes only the
    /// records that changed in it. Each of a file's records is heard
    /// when the file was written, and the harness writes all its
    /// landings in one: one landing sent all 1,598 again, 152 KB, to
    /// every watch, the launcher's shut too.
    pub(super) fn of(held: Option<&Self>, mut read: Read) -> Self {
        for (key, record) in &mut read.records {
            if let Some(kept) = held.and_then(|held| held.records.get(key))
                && alike_but_heard(kept, record)
            {
                record.clone_from(kept);
            }
        }
        Self {
            records: read.records,
            refused: read.refused,
            absent: read.absent,
        }
    }

    /// Its records, each as the bytes it is sent as.
    pub(super) fn handed(&self) -> BTreeMap<String, Record> {
        let handed = |(key, record): (&String, &Value)| (key.clone(), Record::from(record.clone()));
        self.records.iter().map(handed).collect()
    }

    /// The act each record that waits on one waits on ([`done::act`]),
    /// by the record's key.
    pub(super) fn acts(&self) -> BTreeMap<String, Value> {
        let act = |(key, record): (&String, &Value)| Some((key.clone(), done::act(record)?.clone()));
        self.records.iter().filter_map(act).collect()
    }

    /// Its records, where they were read whole: why not, where any of
    /// them was refused or its source wasn't there as they were read,
    /// though it be there since.
    pub(super) fn whole(&self) -> Result<BTreeMap<String, Record>, String> {
        match (&self.refused, &self.absent) {
            (Some(why), _) | (None, Some(why)) => Err(why.clone()),
            (None, None) => Ok(self.handed()),
        }
    }
}

/// Whether two records differ in nothing but when they were heard.
fn alike_but_heard(one: &Value, other: &Value) -> bool {
    match (one.as_object(), other.as_object()) {
        (Some(one), Some(other)) => {
            one.len() == other.len()
                && one
                    .iter()
                    .all(|(field, value)| field == "heard" || other.get(field) == Some(value))
        }
        _ => one == other,
    }
}
