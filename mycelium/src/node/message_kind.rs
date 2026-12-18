//! The `message` kind's records, made two ways. A `list` or a watch
//! of the kind is built whole, of the latest messages of every
//! group, each record kept once made: one the node holds whole says
//! all of it, and one past those says what the node holds of it,
//! without its words, so no file of the store is read to build the
//! kind. A `get` names the messages it wants, and the one reader
//! that asks the kind asks only so: a session, of the few messages
//! it just read, to learn which its node vouches for. So a `get` is
//! answered of those alone, each whole, and builds and keeps nothing
//! of the kind: built whole for one, the records of a day's messages
//! would stay in the node's memory from a session's first `get` on.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{MESSAGES_EACH, Shared, json_of, message_record, millis_at};
use crate::daemon;
use crate::record::Message;
use crate::state::{Found, Sent, Wordless};
use crate::store::Store;

/// The kind's name.
const KIND: &str = "message";

/// What the kind's whole build is made of for one message: what the
/// node holds of it, and the message whole where it holds it so. A
/// record is kept while both stand, so one made with its words is
/// made again without them once the node holds them no longer.
pub(super) type MadeOf = (Arc<Wordless>, Option<Arc<Message>>);

/// A message the node holds without its words as the daemon
/// interface holds it: what the node holds of it, heard when it was
/// sent, and no `text`.
fn wordless_record(sent: &Wordless) -> (String, serde_json::Value) {
    #[cfg(test)]
    super::MESSAGES_MADE.set(super::MESSAGES_MADE.get() + 1);
    let mut fields = json_of(&sent.unworded());
    if let Some(fields) = fields.as_object_mut() {
        fields.remove("text");
    }
    let record = daemon::record(KIND, &sent.id, millis_at(&sent.at), fields);
    (daemon::key(KIND, &sent.id), record)
}

impl<S: Store> Shared<S> {
    /// Each of the latest messages of every group as a record: the one
    /// first made of it while the node holds that very message the
    /// same way, so one heard is written as JSON once while it is
    /// held whole and once more when its words are let go, however
    /// often the kind is built. What the node holds of each is its
    /// own, shared and not copied, no record is made under its lock,
    /// and no file of the store is read for one.
    pub(super) fn message_records(&self) -> BTreeMap<String, daemon::Record> {
        let latest = self.lock().state.latest_by_group(MESSAGES_EACH);
        let of = |found: Found| (found.sent.id.clone(), (found.sent, found.whole));
        let made = |(sent, whole): &MadeOf| match whole {
            Some(whole) => message_record(whole),
            None => wordless_record(sent),
        };
        self.messages_made.records(latest.into_iter().map(of), made)
    }

    /// The record of each message `keys` name that the node holds, by
    /// its key, whether or not it is among its group's latest: made
    /// of those alone, anew at each ask, and none of them kept. Each
    /// says the message whole: one the node holds without its words
    /// is read of its file in the store, one file a message asked
    /// for, and is no record where the store has let that file go. A
    /// key the node holds no message under is no record. The
    /// messages are found under the node's lock, and each is read
    /// and its record made once it is let go.
    pub(super) fn messages_got(&self, keys: &[&str]) -> BTreeMap<String, daemon::Record> {
        let found: Vec<Found> = {
            let inner = self.lock();
            let named = keys.iter().filter_map(|key| key.split_once(':'));
            named.filter_map(|(_, id)| inner.state.found(id)).collect()
        };
        let whole = self.whole(found).into_iter().map(Arc::new);
        let made = whole.map(|whole| message_record(&whole));
        made.map(|(key, record)| (key, record.into())).collect()
    }
}
