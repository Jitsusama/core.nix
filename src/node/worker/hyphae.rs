//! The quests its node's store holds, as a room's session reads them
//! where it can't open the node's own socket: a page of the index, one
//! quest's record, or one document of one quest, each the first and
//! only ask of a connection of its own. It is the node's own answer
//! ([`super::super::hyphae`], [`super::super::document`]), so every
//! term a document is sent on holds here unchanged, and it starts,
//! ends and steers nothing: what a session reads tells it something
//! and lets it do nothing.
//!
//! Who reads is judged as a read of the realm is ([`reads::reader`]),
//! by the hold the kernel's word names and the fence the node said it
//! started that hold in, never by anything the ask says, and before
//! the store is looked at or the ask's shape is read. A hold in the
//! strict fence reads no quest: it reads strangers' text, and what a
//! strict session reads a stranger may be told (WCJQSG f0b41a8a). A
//! hold is judged as the ask is taken and not again before its answer,
//! since what it is answered then it could have asked a moment sooner.
//!
//! An answer is capped: a page holds at most [`MOST_LISTED`] records
//! and [`LISTED_BYTES`] of them, whole records only, and says how many
//! more follow, which are asked for from after the last it held. So is
//! what an asker costs the node: the store is looked at off the node's
//! thread, by as many looks at once as the index gives turns for
//! ([`Hyphae::turn`]), and the log is told of each reader no more
//! than the index says of one in a minute ([`Hyphae::told_of`]).
//!
//! A room's node holds the quests its room was given and no others.
//! One its index doesn't hold is asked of the machine the node hangs
//! from (`--lends-from`), over the link that machine dialled, and
//! answered as that machine answers it ([`elsewhere`]): which quests
//! it answers this room for is that machine's to say, by its own
//! record of what it gave the room, and never this node's. A node
//! that hangs from no machine answers as before, that its index holds
//! no such quest. Only an id shaped as a quest's, and a document named
//! as an index could list one, is asked of it, and the log names a
//! quest only once that machine has answered for it.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Deserialize;
use tokio::net::unix::OwnedWriteHalf;

use super::super::hyphae::{Holding, Hyphae, KIND, Reading};
use super::super::{Shared, document, write};
use super::reads::{self, Asker};
use super::{Reply, Said};
use crate::forage;
use crate::link::starts::{Asks, QUEST_ANSWERED_WITHIN};
use crate::share::ledger;
use crate::store::Store;
use crate::wire::{Hypha, Response};

/// The most records one page lists, the first by id.
pub(super) const MOST_LISTED: usize = 1024;

/// The most bytes of records one page lists, so a page is a line a
/// client reads whole whatever the store names. A record past it would
/// still be listed, alone; none is, while a record names at most 128
/// documents by 64 letters each.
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

/// What a reader is told while no look at the store has ended, since
/// an empty index then says nothing of what the store holds.
const UNREAD: &str = "this node hasn't read its quest store yet; ask again";

/// What a reader is told where the last look couldn't read the store,
/// since what is held then is what an earlier look found, or nothing.
/// Why goes to the node's log alone.
const CANT_READ: &str = "this node can't read its quest store now; ask again";

/// What a reader is told of a quest this node's index doesn't hold:
/// the index's word and not the store's, which may hold one made since
/// the last look, or one past what a look indexes.
const NO_QUEST: &str = "this node's index holds no such quest";

/// How long the machine a node hangs from is waited on before any
/// machine beside this one is asked too ([`far`]).
const BESIDE_AFTER: Duration = Duration::from_secs(10);

/// Who the node's log says read, of a session in the hold `held`.
fn session_in(held: &str) -> String {
    format!("the worker's session in {held}")
}

/// Answers a connection whose first ask is `asking` on `writing`, and
/// ends it ([`asked`]). A reader that hung up already hears nothing
/// either way.
pub(super) async fn answer<S: Store>(
    shared: &Shared<S>,
    asker: Asker,
    asking: Asking,
    mut writing: OwnedWriteHalf,
) {
    let _ = write(&mut writing, &asked(shared, asker, asking).await).await;
}

/// The answer to `asking`, for the process `asker` names, where the
/// hold it runs in reads the realm; else why it doesn't. The log says
/// which hold read what, never what any of it held.
async fn asked<S: Store>(shared: &Shared<S>, asker: Asker, asking: Asking) -> Reply {
    let (held, _) = reads::reader(shared, asker)?;
    let Asking {
        quest,
        document,
        after,
    } = asking;
    if let (Some(quest), None) = (&quest, &after)
        && let Some(lender) = lender_of(shared, quest).await?
    {
        return elsewhere(shared, (&lender, &held), quest, document.as_deref()).await;
    }
    match (quest, document, after) {
        (None, None, after) => listed(shared, &held, after.as_deref()).await,
        (Some(quest), None, None) => one(shared, &held, &quest).await,
        (Some(quest), Some(name), None) => {
            // A document is refused as its quest's record is where
            // the index can't say the quest: while the store is
            // unread or can't be read, whatever an earlier look
            // held, and for a quest the last look left out. The
            // store's own words for it would say the store holds
            // the quest, or doesn't, or send it by an old record.
            looked(&shared.hyphae).await?;
            if matches!(shared.hyphae.holding(&quest), Holding::LeftOut) {
                return Err(CANT_READ.to_owned());
            }
            let got = shared.document(session_in(&held), quest, name).await?;
            Ok(Said::Hypha {
                record: got.record,
                document: got.document,
            })
        }
        (None, Some(_), _) => Err("a document is asked for by its quest and its name".to_owned()),
        (Some(_), _, Some(_)) => {
            Err("the index is listed from after an id, and of no one quest".to_owned())
        }
    }
}

/// The machine `quest` is asked of in this node's place: the one it
/// hangs from, where it hangs from one and its own index, looked at
/// for this reader, holds no such quest. None where the quest is this
/// node's to answer or to refuse.
///
/// # Errors
///
/// When the last look couldn't read the store, or left the quest's
/// folder out for a fault of the disk under it: nothing then says
/// whether this node holds the quest, so no machine is asked for it.
async fn lender_of<S: Store>(shared: &Shared<S>, quest: &str) -> Result<Option<Arc<str>>, String> {
    let Some(lender) = shared.lends_from.clone() else {
        return Ok(None);
    };
    // A word shaped as no quest's id is one that machine reaches
    // nothing by, so it never hears it: this node refuses it as it
    // always did.
    if !ledger::is_quest(quest) {
        return Ok(None);
    }
    looked(&shared.hyphae).await?;
    match shared.hyphae.holding(quest) {
        Holding::Held(_) => Ok(None),
        Holding::Unheld => Ok(Some(lender)),
        Holding::LeftOut => Err(CANT_READ.to_owned()),
    }
}

/// Whether `name` is a plain one shaped like no token, as an index
/// names a quest's folder and a document's file.
fn names(name: &str) -> bool {
    forage::is_quest_id(name) && document::shape_of(name).is_none()
}

/// Whether `name` is one an index could list a document under: a
/// quest's README or journey, or a plainly named `.md` file in one of
/// its folders of documents. Anything else no record names, so no
/// machine is asked for it.
fn names_a_document(name: &str) -> bool {
    let plain = |file: &str| file.strip_suffix(".md").is_some_and(names);
    matches!(name, "README.md" | "JOURNEY.md")
        || name
            .split_once('/')
            .is_some_and(|(kind, file)| forage::DOCUMENTS.contains(&kind) && plain(file))
}

/// What `lender`, the machine this node hangs from, answers for the
/// quest `quest`, and its `document` where one is named, asked for
/// the session in the hold `held` over the link that machine dialled.
/// Its answer is taken only as the quest's own, by its record's key;
/// what it refuses, and what this node or its link refuses for it, is
/// said as what came of asking it. As many are asked at once as the
/// index gives turns for ([`Hyphae::asking`]); one past them waits
/// its turn, and is told to ask again where none comes. The log says
/// which hold read which quest of that machine once it has answered,
/// and of one it refused only that one was, since its asker made the
/// name.
async fn elsewhere<S: Store>(
    shared: &Shared<S>,
    (lender, held): (&str, &str),
    quest: &str,
    document: Option<&str>,
) -> Reply {
    if document.is_some_and(|name| !names_a_document(name)) {
        return Err("no quest's hypha names a document so".to_owned());
    }
    let Some(_turn) = shared.hyphae.asking().await else {
        return Err(format!(
            "this node is asking {lender} for as many quests as it asks at once; ask again"
        ));
    };
    let by = session_in(held);
    let unheld = |why: &str| {
        let refused = format!("asked {lender} for a quest and was refused");
        shared.hyphae.told_of(&by, &refused);
        // The index's word and not the store's, which may hold a quest
        // the index doesn't.
        format!(
            "this node's index holds no {quest}, so it asked {lender}, the machine it hangs \
             from: {why}"
        )
    };
    let asked = (quest, document, by.as_str());
    let (from, answer) = far(&shared.asks, (lender, &[]), asked, BESIDE_AFTER)
        .await
        .map_err(|why| unheld(&why))?;
    let read = match document {
        Some(_) => format!("read a document of {quest} from {from}"),
        None => format!("read {from}'s record of {quest}"),
    };
    shared.hyphae.told_of(&by, &read);
    Ok(Said::Hypha {
        record: answer.record,
        document: answer.document,
    })
}

/// What `lender`, the machine a node hangs from, answers through
/// `asks` for the quest, the document and the asker `asked` names in
/// that order, with the machine that answered; or why none did.
/// Asked of `lender` alone: no machine `beside` is asked yet, however
/// long `after` is.
pub(super) async fn far(
    asks: &Asks,
    (lender, beside): (&str, &[String]),
    asked: (&str, Option<&str>, &str),
    after: Duration,
) -> Result<(String, Hypha), String> {
    // Kept for the machines beside, which nothing asks yet.
    let _ = (beside, after);
    let said = asks
        .hypha_within(lender, asked, QUEST_ANSWERED_WITHIN)
        .await
        .map_err(String::from)?;
    answered(lender, asked.0, said)
}

/// The answer `machine` gave for `quest` in `said`, taken only as
/// that quest's own; else why it is none.
fn answered(
    machine: &str,
    quest: &str,
    said: crate::wire::Reply,
) -> Result<(String, Hypha), String> {
    let answer = match said? {
        Response::Hypha(answer) => *answer,
        // No other answer is taken for a quest's ask, and why is said.
        _ => return Err(format!("{machine} answered no quest")),
    };
    // The link holds an answer to the id asked; the key is what a
    // reader of the kind knows the record by.
    if answer.record.get("key").and_then(|key| key.as_str()) != Some(&format!("{KIND}:{quest}")) {
        return Err(format!("{machine} answered another quest than was asked"));
    }
    Ok((machine.to_owned(), answer))
}

/// Looks at the store for a reader, off the node's thread and in its
/// turn, as a get of the kind does; a reader that finds no turn is
/// answered with what the look before it found. Refused unless the
/// last look read the store.
async fn looked(hyphae: &Arc<Hyphae>) -> Result<(), String> {
    if let Some(turn) = hyphae.turn() {
        let looking = Arc::clone(hyphae);
        tokio::task::spawn_blocking(move || {
            looking.ready(Instant::now());
            drop(turn);
        })
        .await
        .map_err(|error| format!("the look at the quest store stopped: {error}"))?;
    }
    match hyphae.reading() {
        Reading::Read => Ok(()),
        Reading::NotYet => Err(UNREAD.to_owned()),
        Reading::Cant => Err(CANT_READ.to_owned()),
    }
}

/// A page of the index from after the id `after`, or from its first.
async fn listed<S: Store>(shared: &Shared<S>, held: &str, after: Option<&str>) -> Reply {
    if after.is_some_and(|after| !forage::is_quest_id(after)) {
        return Err("the index is listed from after a quest's id".to_owned());
    }
    looked(&shared.hyphae).await?;
    let (records, more) = shared.hyphae.after(after, (MOST_LISTED, LISTED_BYTES));
    let read = format!("read the index of quests: {} records", records.len());
    shared.hyphae.told_of(&session_in(held), &read);
    Ok(Said::Hyphae { records, more })
}

/// The record of the quest `quest`, where this node's index holds it.
/// One a look left out for a fault of the disk under it is refused
/// as a store that can't be read is, never as a quest there is none
/// of.
async fn one<S: Store>(shared: &Shared<S>, held: &str, quest: &str) -> Reply {
    if !forage::is_quest_id(quest) {
        return Err(NO_QUEST.to_owned());
    }
    looked(&shared.hyphae).await?;
    let record = match shared.hyphae.holding(quest) {
        Holding::Held(record) => record.value(),
        Holding::Unheld => return Err(NO_QUEST.to_owned()),
        Holding::LeftOut => return Err(CANT_READ.to_owned()),
    };
    let read = format!("read the record of {quest}");
    shared.hyphae.told_of(&session_in(held), &read);
    Ok(Said::Hypha {
        record,
        document: None,
    })
}
