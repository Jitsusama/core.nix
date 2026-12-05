//! The quests its node's store holds, as a room's session reads them
//! where it can't open the node's own socket: a page of the index, one
//! quest's record, or one document of one quest, each the first and
//! only ask of a connection of its own.

use serde::Deserialize;

use super::super::Shared;
use super::Reply;
use super::reads::Asker;
use crate::store::Store;

/// The most records one page lists, the first by id.
pub(super) const MOST_LISTED: usize = 1024;

/// The most bytes of records one page lists, whole records only.
pub(super) const LISTED_BYTES: usize = 1024 * 1024;

/// What a read of the quests names: nothing, for the index from its
/// first; `after`, for the index from after that id; `quest`, for that
/// quest's record; `quest` and `document`, for that document of it.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Asking {
    /// The quest whose record or document is asked for, by its id.
    #[serde(default)]
    quest: Option<String>,
    /// The document asked for, by the name the quest's hypha lists.
    #[serde(default)]
    document: Option<String>,
    /// The id the index is listed from after.
    #[serde(default)]
    after: Option<String>,
}

/// The answer to `asking`, for the process `asker` names: none yet.
pub(super) async fn asked<S: Store>(_shared: &Shared<S>, _asker: Asker, asking: Asking) -> Reply {
    let Asking {
        quest,
        document,
        after,
    } = asking;
    Err(format!(
        "this node answers no ask of its quests yet: {quest:?}, {document:?}, {after:?}"
    ))
}
