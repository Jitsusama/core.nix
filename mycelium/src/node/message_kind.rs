//! The `message` kind's records, made two ways. A `list` or a watch
//! of the kind is built whole, of the latest messages of every
//! group, each record kept once made. A `get` names the messages it
//! wants, and the one reader that asks the kind asks only so: a
//! session, of the few messages it just read, to learn which its
//! node vouches for. So a `get` is answered of those alone, as the
//! node holds each, and builds and keeps nothing of the kind: built
//! whole for one, the records of a day's messages would stay in the
//! node's memory from a session's first `get` on.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{MESSAGES_EACH, Shared, message_record};
use crate::daemon;
use crate::record::Message;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Each of the latest messages of every group as a record: the one
    /// first made of it while the node holds that very message, which
    /// never changes, so one heard is written as JSON once however
    /// often the kind is built. The messages are the node's own,
    /// shared and not copied, and no record is made under its lock.
    pub(super) fn message_records(&self) -> BTreeMap<String, daemon::Record> {
        let latest = self.lock().state.latest_by_group(MESSAGES_EACH);
        let latest = latest
            .into_iter()
            .map(|message| (message.id.clone(), message));
        self.messages_made.records(latest, message_record)
    }

    /// The record of each message `keys` name that the node holds, by
    /// its key, whether or not it is among its group's latest: made
    /// of those alone, anew at each ask, and none of them kept. A key
    /// the node holds no message under is no record. The messages
    /// are found under the node's lock and each record is made once
    /// it is let go.
    pub(super) fn messages_got(&self, keys: &[&str]) -> BTreeMap<String, daemon::Record> {
        let held: Vec<Arc<Message>> = {
            let inner = self.lock();
            let named = keys.iter().filter_map(|key| key.split_once(':'));
            named
                .filter_map(|(_, id)| inner.state.message(id))
                .collect()
        };
        let made = held.iter().map(message_record);
        made.map(|(key, record)| (key, record.into())).collect()
    }
}
