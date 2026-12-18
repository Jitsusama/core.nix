//! What a source held when last read, as the node keeps it between
//! reads: each record as the bytes it is sent as, held once. A record
//! parsed keeps a map for every object in it, five to seven times its
//! bytes, and a kept record is only compared, handed to the node's
//! builds and sent, which its bytes do as well. So the bytes kept here
//! are the very ones every asker and every build of the kind holds,
//! and a record is parsed only where an asker reads its fields.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{Read, done};
use crate::daemon::Record;

#[cfg(test)]
mod tests;

/// What a source held when last read: its records by key, each as its
/// bytes, and why any of it couldn't be read.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Kept {
    pub(super) records: BTreeMap<String, Record>,
    /// The act each record that waits on one waits on ([`done::act`]),
    /// by the record's key, read as the record was, so a kind is shown
    /// with no record of it parsed.
    pub(super) acts: BTreeMap<String, Value>,
    pub(super) refused: Option<String>,
    /// Why its source wasn't there as it was read.
    pub(super) absent: Option<String>,
}

impl Kept {
    /// `read` as it is kept after `held`, its source's last read: each
    /// record `held` had that differs from its new read only in `heard`
    /// stays the very one held, so a file written whole changes only
    /// the records that changed in it. Each of a file's records is heard
    /// when the file was written, and the harness writes all its
    /// landings in one: one landing sent all 1,598 again, 152 KB, to
    /// every watch, the launcher's shut too.
    pub(super) fn of(held: Option<&Self>, read: Read) -> Self {
        let mut acts = BTreeMap::new();
        let kept = |(key, record): (String, Value)| {
            if let Some(act) = done::act(&record) {
                acts.insert(key.clone(), act.clone());
            }
            let record = steady(held.and_then(|held| held.records.get(&key)), record);
            (key, record)
        };
        Self {
            records: read.records.into_iter().map(kept).collect(),
            acts,
            refused: read.refused,
            absent: read.absent,
        }
    }

    /// Its records, where they were read whole: why not, where any of
    /// them was refused or its source wasn't there as they were read,
    /// though it be there since.
    pub(super) fn whole(&self) -> Result<BTreeMap<String, Record>, String> {
        match (&self.refused, &self.absent) {
            (Some(why), _) | (None, Some(why)) => Err(why.clone()),
            (None, None) => Ok(self.records.clone()),
        }
    }
}

/// `record`, as it was read, as it is kept: the very record `kept`
/// where the two differ in nothing but when they were heard, and its
/// own bytes where they differ in more. A served record says when it
/// was heard as the interface does, a whole number under `heard`
/// ([`crate::daemon::record`]), so the two are alike but for it where
/// `record` written out with `kept`'s `heard` is `kept`'s bytes: no
/// kept record is parsed to tell.
fn steady(kept: Option<&Record>, mut record: Value) -> Record {
    let Some(kept) = kept else {
        return Record::from(record);
    };
    let heard = record.get("heard").and_then(Value::as_i64);
    if let (Some(heard), Some(fields)) = (heard, record.as_object_mut())
        && heard != kept.heard()
    {
        fields.insert("heard".to_owned(), kept.heard().into());
        if Record::from(&record) == *kept {
            return kept.clone();
        }
        record["heard"] = heard.into();
    }
    let read = Record::from(record);
    if read == *kept { kept.clone() } else { read }
}
