//! The quests its node's store holds, as a worker's session reads them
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
//! One ask names no document: a quest's open view ([`View`]), asked
//! by its word where a document's name would stand ([`viewed`]). It
//! is the node's own bounded words of a quest, said to any cell of the
//! realm, and it is asked by a session in a hold that reads the realm,
//! as every read here is: a strict hold is refused it, and so is a
//! process in no hold, which nothing here yet tells from one that left
//! a hold behind. A worker that hangs from a machine asks that machine for
//! a view even of a quest its own index holds: that machine holds the quest
//! whole and knows who works on it, where a worker's copy may be old and
//! its node knows only its own sessions. Where that machine gives no
//! answer the view is read from a copy, and says so (`view_of_a_copy`).
//! So is a record or a document, of what this node kept of the quest
//! when that machine last answered it whole (`kept_read`).
//! What is answered isn't remembered
//! as a quest read elsewhere ([`read_from`]): a reader that walks every
//! quest's view would turn out what the machine's sessions read by name.
//!
//! An answer is capped: a page holds at most [`MOST_LISTED`] records
//! and [`LISTED_BYTES`] of them, whole records only, and says how many
//! more follow, which are asked for from after the last it held. So is
//! what an asker costs the node: the store is looked at off the node's
//! thread, by as many looks at once as the index gives turns for
//! ([`Hyphae::turn`]), and the log is told of each reader no more
//! than the index says of one in a minute ([`Hyphae::told_of`]).
//!
//! A worker's node holds the quests its machine was given and no others.
//! One its index doesn't hold is asked of the machine the node hangs from
//! (`--lends-from`), over the link that machine dialled, and answered as
//! that machine answers it ([`elsewhere`]): which quests it answers this
//! machine for is that machine's to say, by its own record of what it gave
//! the machine, and never this node's. A node that hangs from no machine
//! answers as before, that its index holds no such quest, unless a link
//! reaches it, as below. Only an id shaped as a quest's or the tag one ends
//! in, and a document named as an index could list one, is asked of it, and
//! the log names a quest only once that machine has answered for it.
//! A tag is answered by the index of the machine that holds its
//! quest, and the record read says the whole id ([`tagged`]).
//!
//! Where that machine can't be asked or can't answer now, says it
//! has no document of the quest to give, or says nothing for a
//! while, the machines beside this one are asked too
//! ([`far`]): only those a
//! link here reaches that this machine's own record, the word of the
//! machine that made it, says were given the quest ([`beside`]). Any
//! machine a worker links could answer a record for a quest it was never
//! given, so while the maker's word can be had none is asked on its own,
//! and a record that can't be looked at names none. What one of them
//! answers is its own copy of the quest, as that machine holds it. A worker
//! is told who else was given the quests it is served itself and, of those
//! it reaches and isn't served, the first 256 by id, so this reads a quest
//! the machine was given whose files haven't come or can't be read, and a
//! quest under one it was given from the machine that holds it.
//!
//! A machine whose record names no machine for a quest, and that
//! can't ask the machine it hangs from at all or is told by it that
//! it has no document of the quest to give, asks the machines that
//! a link here reaches ([`unnamed`]), and none of them again for a
//! minute where they held none ([`rounded`]): a worker that never
//! heard the machine that made it keeps no record, one whose maker
//! sleeps keeps none of a quest given since, and a lasting machine
//! keeps none at all. The realm bounds a read, and only machines of
//! one realm link, so a lasting machine asks as a worker does. The
//! machine a node hangs from can't be asked where no link reaches
//! it, where the link's own end asked it nothing
//! ([`machines::asked_nothing`]), or where the node hangs from none.
//! Each machine asked is told where the asker runs, and answers as
//! it would the same session there, by its own book of starts, any
//! quest its node holds that doesn't keep its documents home; so
//! what is read then rests on that machine's word and no longer on
//! the maker's. This machine's end of a link asks a
//! quest only over a link a key or a line of its SSH file proves, so
//! an answer comes under the name that key or line holds its link
//! to. None asks so where its record can't be looked at, and none
//! but for a session that asked for the quest.
//!
//! A quest another machine answered is said with that machine, by
//! the name the link that answered knows it by, so a reader knows
//! whose copy it has; and the index's first page lists the last such
//! quests read with the machine each was read from, until the index
//! itself holds them ([`Hyphae::elsewhere`]).

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::net::unix::OwnedWriteHalf;

use super::super::hyphae::{Holding, Hyphae, Reading};
use super::super::{Shared, document, write};
use super::reads::{self, Asker};
use super::{Reply, Said};
use crate::forage;
use crate::link::hyphae::tagged;
use crate::link::starts::{AskedFor, QUEST_ANSWERED_WITHIN, Reader};
use crate::share::ledger;
use crate::store::Store;
use crate::wire::{Document, Hypha, OPEN, View};

pub(super) mod chemosense;
mod kept_read;
pub(super) mod machines;
pub(super) mod own_socket;
mod view_of_a_copy;

use machines::{
    NOR_BESIDE, NOR_COPY, NOR_PROVEN, far, hung_then_beside, rounded, unnamed, view_or_copy, views,
};
use view_of_a_copy::as_of;

/// The most records one page lists, the first by id.
pub(super) const MOST_LISTED: usize = 1024;

/// The most bytes of records one page lists, so a page is a line a
/// client reads whole whatever the store names. A record past it would
/// still be listed, alone; none is, while a record names at most 128
/// documents by 64 letters each. The first page lists beside them
/// the quests read from another machine ([`Page::elsewhere`]), at
/// most 64 of 16 KiB each, so it is at most about twice this.
pub(super) const LISTED_BYTES: usize = 1024 * 1024;

/// A page of the index of quests, as the worker socket says one:
/// each record as the daemon interface lists it, the first by id,
/// how many `more` follow the last of them, and on the first page
/// each quest this node read `elsewhere`, as `{"from", "record"}`,
/// and the views it read from `copies` and refused for want of one,
/// each left out where there is none.
#[derive(Debug, Serialize)]
pub(super) struct Page {
    records: Vec<crate::daemon::Record>,
    more: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    elsewhere: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    copies: Option<Value>,
}

/// One quest's record, as the worker socket says it, and the
/// document asked for of it, if one was: sent whole, or kept and
/// why. Where another machine answered it, `from` is that machine,
/// by the name the link that answered knows it by. Where that is a
/// view read from a copy ([`view_or_copy`], `view_of_a_copy`), or anything
/// read of what this node kept (`kept_read`), `asked` is the
/// machine this node hangs from, which gave no answer, and `asOf`
/// when the copy's record says the newest of its documents changed
/// there ([`as_of`]); neither is said of anything else.
#[derive(Debug, Serialize)]
pub(super) struct One {
    record: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    document: Option<Document>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    asked: Option<String>,
    #[serde(rename = "asOf", skip_serializing_if = "Option::is_none")]
    as_of: Option<String>,
}

impl One {
    /// A view that is of no quest, so beside no record: `document` as
    /// `from` answered it, or as this node did where that is none.
    const fn viewed(document: Option<Document>, from: Option<String>) -> Self {
        Self {
            record: Value::Null,
            document,
            from,
            asked: None,
            as_of: None,
        }
    }
}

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
const UNREAD: &str = "this node hasn't read its store of hyphae yet; ask again";

/// What a reader is told where the last look couldn't read the store,
/// since what is held then is what an earlier look found, or nothing.
/// Why goes to the node's log alone.
const CANT_READ: &str = "this node can't read its store of hyphae now; ask again";

/// What a reader is told of a quest this node's index doesn't hold:
/// the index's word and not the store's, which may hold one made since
/// the last look, or one past what a look indexes.
const NO_QUEST: &str = "this node's index holds no such hypha";

/// How long the machine a node hangs from is waited on before any
/// machine beside this one is asked too ([`far`]): long past a
/// moment's answer, and short of what a session would wait out
/// twice while that machine sleeps with its link not yet dropped.
const BESIDE_AFTER: Duration = Duration::from_secs(10);

/// The most machines beside this one asked for one quest, the first
/// by name: each is one line over a link that stands, and a quest is
/// named as given to no more than thirty-two.
const MOST_BESIDE: usize = 8;

/// What a view's refusal ends with where more than one machine a
/// link here reaches is said to keep copies: nothing says which
/// was meant, so none was asked.
const COPIES_OF_MANY: &str = "; and more than one machine a link here reaches is said to keep \
                              copies of the hyphae shared with it, so none of them was asked";

/// Who the node's log says read, of a session in the hold `held`.
fn session_in(held: &str) -> String {
    format!("the worker's session in {held}")
}

/// Where the session in the hold `held` runs, as this node says it to
/// the machine it hangs from with a quest's ask: the hold, and the
/// one session this node lists there, where it lists one and no more.
/// The hold is this node's own reading, and no word the session
/// says; the id is the listed session's own word, in a hold this
/// node proved.
fn reader_in<S: Store>(shared: &Shared<S>, held: &str) -> Reader {
    let listed = super::sprout::listed_in(shared, held);
    Reader {
        held: Some(held.to_owned()),
        below: None,
        session: listed.ok().map(|listed| listed.id),
    }
}

impl Asking {
    /// The view asked for and what it is asked of, where one is: a
    /// quest, a cell or a machine named with a view's word whole
    /// where a document's name would stand, and nothing else.
    fn viewed(&self) -> Option<(View, &str)> {
        let view = self.document.as_deref().and_then(View::named)?;
        let of = self.quest.as_deref().filter(|_| self.after.is_none())?;
        Some((view, of))
    }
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
    if let Some((view, of)) = asking.viewed() {
        return match view {
            View::Open => viewed(shared, &session_in(&held), of).await,
            View::Cell | View::Cells => {
                let read = shared.cells_read(&session_in(&held), view, of).await;
                read.map(|(document, from)| Said::Hypha(One::viewed(document, from)))
            }
        };
    }
    let Asking {
        quest,
        document,
        after,
    } = asking;
    if let (Some(quest), None) = (&quest, &after) {
        let document = document.as_deref();
        match hung_for(shared, quest).await? {
            Some(Hung::From(lender)) => {
                let (by, reader) = (session_in(&held), reader_in(shared, &held));
                let by = AskedFor {
                    by: &by,
                    reader: Some(&reader),
                };
                return elsewhere(shared, (&lender, by), quest, document).await;
            }
            Some(Hung::FromNone) => {
                // Where none of them was asked, this node answers as
                // it always did.
                let (by, reader) = (session_in(&held), reader_in(shared, &held));
                if let Some(reply) = beside_alone(shared, (&reader, &by), quest, document).await {
                    return reply;
                }
            }
            None => {}
        }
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
            if matches!(shared.hyphae.named(&quest), Holding::LeftOut) {
                return Err(CANT_READ.to_owned());
            }
            let got = shared.document(session_in(&held), quest, name).await?;
            Ok(Said::Hypha(One {
                record: got.record,
                document: got.document,
                from: None,
                asked: None,
                as_of: None,
            }))
        }
        (None, Some(_), _) => Err("a document is asked for by its hypha and its name".to_owned()),
        (Some(_), _, Some(_)) => {
            Err("the index is listed from after an id, and of no one hypha".to_owned())
        }
    }
}

/// The open view of the quest `quest`, for `by`: asked of the machine
/// this node hangs from where it hangs from one, whether or not its
/// own index holds the quest, since that machine holds the quest whole
/// and knows who works on it ([`elsewhere`]); and else this node's own
/// answer, as a document's is.
async fn viewed<S: Store>(shared: &Shared<S>, by: &str, quest: &str) -> Reply {
    if let Some(lender) = shared
        .lends_from
        .clone()
        .filter(|_| ledger::is_quest(quest) || tagged::is_tag_or_document(quest))
    {
        return elsewhere(shared, (&lender, by.into()), quest, Some(OPEN)).await;
    }
    looked(&shared.hyphae).await?;
    if matches!(shared.hyphae.named(quest), Holding::LeftOut) {
        return Err(CANT_READ.to_owned());
    }
    let got = shared
        .document(by.to_owned(), quest.to_owned(), OPEN.to_owned())
        .await?;
    Ok(Said::Hypha(One {
        record: got.record,
        document: got.document,
        from: None,
        asked: None,
        as_of: None,
    }))
}

/// Where a quest this node's index doesn't hold is asked for.
enum Hung {
    /// Of the machine this node hangs from, first.
    From(Arc<str>),
    /// Of the machines a link here reaches alone: it hangs from no
    /// machine, a worker or not.
    FromNone,
}

/// Where `quest` is asked for in this node's place: of the machine it
/// hangs from, or, for one that hangs from none and that a link
/// reaches, of the machines it links alone; where its own index,
/// looked at for this reader, holds no such quest. None where the
/// quest is this node's to answer or to refuse.
///
/// # Errors
///
/// When the last look couldn't read the store, or left the quest's
/// folder out for a fault of the disk under it: nothing then says
/// whether this node holds the quest, so no machine is asked for it.
async fn hung_for<S: Store>(shared: &Shared<S>, quest: &str) -> Result<Option<Hung>, String> {
    // A word shaped as no quest's id, as no tag one ends in and
    // as no document's id, is one no machine reaches anything by,
    // so none hears it: this node refuses it as it always did.
    if !ledger::is_quest(quest) && !tagged::is_tag_or_document(quest) {
        return Ok(None);
    }
    let hung = match shared.lends_from.clone() {
        Some(lender) => Hung::From(lender),
        // A node no link reaches has none to ask, whatever it is.
        None if shared.asks.reached().is_empty() => return Ok(None),
        None => Hung::FromNone,
    };
    looked(&shared.hyphae).await?;
    match shared.hyphae.named(quest) {
        Holding::Held(_) => Ok(None),
        Holding::Unheld => Ok(Some(hung)),
        Holding::LeftOut => Err(CANT_READ.to_owned()),
        Holding::Many(_, named) => Err(named),
    }
}

/// Whether `name` is a plain one shaped like no token, as an index
/// names a quest's folder and a document's file.
fn names(name: &str) -> bool {
    forage::is_quest_id(name) && document::shape_of(name).is_none()
}

/// Whether `name` is one an index could list a document under: a
/// quest's README or journey, or a plainly named `.md` file in one of
/// its folders of documents; or one a quest's attachments are asked
/// by, their list or a file of it ([`document::names_attached`]).
/// Anything else no node answers for, so no machine is asked for it.
fn names_a_document(name: &str) -> bool {
    let plain = |file: &str| file.strip_suffix(".md").is_some_and(names);
    matches!(name, "README.md" | "JOURNEY.md")
        || name
            .split_once('/')
            .is_some_and(|(kind, file)| forage::DOCUMENTS.contains(&kind) && plain(file))
        || document::names_attached(name)
}

/// What `lender`, the machine this node hangs from, answers for the
/// quest `quest`, and its `document` where one is named, asked for
/// the reader `by` over the link that machine dialled.
/// Its answer is taken only as the quest's own, by its record's key;
/// what it refuses, and what this node or its link refuses for it, is
/// said as what came of asking it. As many are asked at once as the
/// index gives turns for ([`Hyphae::asking`]); one past them waits
/// its turn, and is told to ask again where none comes. The log says
/// which hold read which quest of that machine once it has answered,
/// and of one it refused only that one was, since its asker made the
/// name.
///
/// Where this machine's record names no machine beside for the quest
/// that a link here reaches, and `lender` was asked nothing
/// ([`machines::asked_nothing`]), it asks the machines beside it that a
/// link here reaches, within the one wait that began as `lender`
/// was asked ([`hung_then_beside`]); unless its record couldn't be
/// looked at: that names none, and nothing then says none was meant.
async fn elsewhere<S: Store>(
    shared: &Shared<S>,
    (lender, by): (&str, AskedFor<'_>),
    quest: &str,
    document: Option<&str>,
) -> Reply {
    let viewed = document.and_then(View::named) == Some(View::Open);
    if document.is_some_and(|name| !viewed && !names_a_document(name)) {
        return Err("no hypha's record names a document so".to_owned());
    }
    let Some(_turn) = shared.hyphae.asking().await else {
        return Err(format!(
            "this node is asking {lender} for as many hyphae as it asks at once; ask again"
        ));
    };
    let (by, reader) = (by.by.to_owned(), by.reader);
    let unheld = |why: &str| {
        // Whether any machine beside was asked too, by what [`far`]
        // and [`unnamed`]'s count say only then.
        let beside = [NOR_BESIDE, NOR_PROVEN, NOR_COPY];
        let refused = if beside.iter().any(|nor| why.contains(nor)) {
            format!("asked {lender} and the machines beside it for a hypha and none answered it")
        } else {
            format!("asked {lender} for a hypha and was refused")
        };
        shared.hyphae.told_of(&by, &refused);
        if viewed {
            return format!(
                "a hypha's open view is asked of {lender}, the machine this node hangs from, \
                 which holds the hypha whole and knows who works on it: {why}"
            );
        }
        // The index's word and not the store's, which may hold a quest
        // the index doesn't.
        format!(
            "this node's index holds no {quest}, so it asked {lender}, the machine it hangs \
             from: {why}"
        )
    };
    let asked = (quest, document, by.as_str());
    // Where the session runs is said to each machine asked for a
    // document or a record, which judges it by its own book of
    // starts; a machine that keeps copies is asked a view alone.
    let held = AskedFor { by: &by, reader };
    let whole = (quest, document, held);
    // A view is asked of the lender, which holds the quest whole.
    // Where it is asked nothing or says nothing, the one machine a
    // line here says keeps copies of the quests shared with it is
    // asked, and no other; where no line says so of any, a copy is
    // read as `view_of_a_copy` says.
    let keepers = if viewed {
        shared.asks.keepers(lender)
    } else {
        Vec::new()
    };
    // No machine beside is asked for a quest a round of them found
    // none to hold a while ago: the lender alone, as for a view.
    let lately = !viewed && shared.hyphae.unheld.lately(quest);
    let (beside, unlooked) = if viewed || lately {
        (Vec::new(), true)
    } else {
        beside(shared, lender, quest, &by).await
    };
    let read = if let [keeper] = keepers.as_slice() {
        view_or_copy(&shared.asks, (lender, keeper), asked, BESIDE_AFTER).await
    } else if !keepers.is_empty() {
        // Nothing says which of them was meant, so none is asked;
        // and the refusal says so only where the lender gave no
        // answer, which is where one of them would have been asked.
        let said = shared
            .asks
            .hypha_within(lender, asked, QUEST_ANSWERED_WITHIN);
        match views(lender, quest, said.await) {
            Ok(word) => word,
            Err(why) => Err(format!("{why}{COPIES_OF_MANY}")),
        }
    } else if viewed {
        view_of_a_copy::view_or_a_copy(shared, lender, asked).await
    } else {
        let asking = async {
            if !beside.is_empty() {
                return far(&shared.asks, (lender, &beside), whole, BESIDE_AFTER).await;
            }
            // A record that can't be looked at names none, and
            // nothing then says none was meant.
            let hung = hung_then_beside(&shared.asks, lender, whole, async { !unlooked });
            hung.await.map_err(|(why, none)| {
                none.told(&shared.hyphae, &by);
                format!("{why}{}", none.said())
            })
        };
        // What this node kept is read where the lender says nothing.
        kept_read::ahead(shared, lender, asked, asking).await
    };
    let read = read.map_err(|why| unheld(&rounded(&shared.hyphae, quest, lately, why)))?;
    // Nothing else answered for a view's word is one: no view comes to
    // more than a link writes, so none is said too long to.
    if viewed && !matches!(read.1.document, Some(Document::Open(_))) {
        return Err(unheld(&format!("{} answered no view of the hypha", read.0)));
    }
    // Read of a copy where any machine but the lender answered a
    // view, or this machine or one beside answered of what it
    // kept; and what the lender answered whole is kept.
    let copy = viewed || kept_read::of_a_copy(shared, &read).await;
    let copied = Some(lender).filter(|lender| copy && read.0 != *lender);
    if read.0 == lender {
        kept_read::keep(shared, &by, document, &read.1).await;
    }
    Ok(read_from(shared, &by, (quest, document, copied), read))
}

/// What the machines beside this one answer for the quest `quest`,
/// and its `document` where one is named, for the session that
/// runs where `reader` says, which the log names `by`, on a
/// machine that hangs from none, a worker or a lasting one
/// ([`unnamed`]): those its record names for the quest
/// and no other, where it names any a link here reaches, as the
/// maker's word bounds what any machine asks. A round that found
/// none to hold the quest is remembered a while, and none of them
/// is asked for it again until then ([`rounded`]).
/// None where no machine was asked, since no link here is proven,
/// no record could name the document, or this machine's record
/// can't be looked at: the node then answers as it always did.
async fn beside_alone<S: Store>(
    shared: &Shared<S>,
    (reader, by): (&Reader, &str),
    quest: &str,
    document: Option<&str>,
) -> Option<Reply> {
    if document.is_some_and(|name| !names_a_document(name)) {
        return None;
    }
    // A record that can't be looked at names none, and nothing then
    // says none was meant. It hangs from none, so none is left out.
    let (named, unlooked) = beside(shared, "", quest, by).await;
    if unlooked {
        return None;
    }
    let alone = format!("this node's index holds no {quest}, and it hangs from no machine");
    // None of them is asked for a quest a round of them found none
    // to hold a while ago.
    if shared.hyphae.unheld.lately(quest) {
        return Some(Err(rounded(&shared.hyphae, quest, true, alone)));
    }
    let Some(_turn) = shared.hyphae.asking().await else {
        let wait = "this node is asking the machines beside it for as many hyphae as it asks at \
                    once; ask again";
        return Some(Err(wait.to_owned()));
    };
    let began = tokio::time::Instant::now();
    let asked_for = AskedFor {
        by,
        reader: Some(reader),
    };
    let asked = (quest, document, asked_for);
    match unnamed(&shared.asks, (None, &named), asked, began).await {
        Ok(read) => Some(Ok(read_from(shared, by, (quest, document, None), read))),
        Err(none) => {
            none.told(&shared.hyphae, by);
            if none.asked == 0 {
                return None;
            }
            let refused = "asked the machines beside it for a hypha and none answered it";
            shared.hyphae.told_of(by, refused);
            let why = format!("{alone}{}", none.said());
            Some(Err(rounded(&shared.hyphae, quest, false, why)))
        }
    }
}

/// What the reader `by` is said of the quest and the document
/// `asked` names, as the machine `from` answered it: the log says
/// which machine's copy was read, and the node remembers it as read
/// elsewhere, but where a view was asked for: a view is asked of
/// every quest in turn by a reader that lists what stands open, and
/// remembered, each would turn out a quest a session read by name.
/// `asked` is the machine this node hangs from where that said
/// nothing and what is read is `from`'s copy, which the answer and
/// the log then say; and a copy is remembered as read elsewhere no
/// more than a view is.
fn read_from<S: Store>(
    shared: &Shared<S>,
    by: &str,
    (quest, document, asked): (&str, Option<&str>, Option<&str>),
    (from, answer): (String, Hypha),
) -> Said {
    let viewed = document.and_then(View::named) == Some(View::Open);
    let read = match (document, asked) {
        (Some(_), Some(asked)) if viewed => {
            format!(
                "read {quest}'s open view from {from}'s copy of it, {asked} having given no answer"
            )
        }
        (Some(_), Some(asked)) => {
            format!("read a document of {quest} from {from}'s copy, {asked} having given no answer")
        }
        (None, Some(asked)) => {
            format!("read {from}'s copy of {quest}'s record, {asked} having given no answer")
        }
        (Some(_), None) if viewed => format!("read {quest}'s open view from {from}"),
        (Some(_), None) => format!("read a document of {quest} from {from}"),
        (None, None) => format!("read {from}'s record of {quest}"),
    };
    shared.hyphae.told_of(by, &read);
    if !viewed && asked.is_none() {
        // The machine as the link that answered names it, whatever the
        // record says of itself.
        shared.hyphae.elsewhere.read(quest, &from, &answer.record);
    }
    Said::Hypha(One {
        from: Some(from),
        as_of: asked.map(|_| as_of(&answer.record)),
        asked: asked.map(str::to_owned),
        record: answer.record,
        document: answer.document,
    })
}

/// The machines beside this one that are asked for `quest` too:
/// those a link here reaches, other than `lender`, that this
/// machine's own record says were given it
/// ([`crate::share::exchange::Places::sibling_given`]), the first
/// [`MOST_BESIDE`] by name; and whether any machine's record
/// couldn't be looked at. Such a machine is none of them, and the
/// log says so, naming no quest, for the reader `by`.
async fn beside<S: Store>(
    shared: &Shared<S>,
    lender: &str,
    quest: &str,
    by: &str,
) -> (Vec<String>, bool) {
    let Some(places) = shared.shares.clone() else {
        return (Vec::new(), false);
    };
    let mut reached = shared.asks.reached();
    reached.retain(|machine| machine != lender);
    if reached.is_empty() {
        return (Vec::new(), false);
    }
    let quest = quest.to_owned();
    // The record is on this machine's disk, read off the node's thread.
    let looked = tokio::task::spawn_blocking(move || {
        let (mut given, mut unlooked) = (Vec::new(), Vec::new());
        for machine in reached {
            match places.sibling_given(&machine, &quest) {
                Ok(true) => given.push(machine),
                Ok(false) => {}
                Err(_) => unlooked.push(machine),
            }
        }
        (given, unlooked)
    });
    let Ok((mut given, unlooked)) = looked.await else {
        return (Vec::new(), true);
    };
    for machine in &unlooked {
        let found = format!("found the record of what {machine} was given can't be looked at");
        shared.hyphae.told_of(by, &found);
    }
    given.truncate(MOST_BESIDE);
    (given, !unlooked.is_empty())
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
        .map_err(|error| format!("the look at the store of hyphae stopped: {error}"))?;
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
        return Err("the index is listed from after a hypha's id".to_owned());
    }
    looked(&shared.hyphae).await?;
    let (records, more) = shared.hyphae.after(after, (MOST_LISTED, LISTED_BYTES));
    let read = format!("read the index of hyphae: {} records", records.len());
    shared.hyphae.told_of(&session_in(held), &read);
    // What this node read of other machines' quests, on the first
    // page alone: few and short ([`Hyphae::elsewhere`]), and none
    // the index has come to hold since. Its counts of copies too.
    let (elsewhere, copies) = if after.is_some() {
        (Vec::new(), None)
    } else {
        let held = |quest: &str| matches!(shared.hyphae.holding(quest), Holding::Held(_));
        let elsewhere = shared.hyphae.elsewhere.listed(held);
        (elsewhere, kept_read::counts(shared).said())
    };
    Ok(Said::Hyphae(Page {
        records,
        more,
        elsewhere,
        copies,
    }))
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
    let record = match shared.hyphae.named(quest) {
        Holding::Held(record) => record.value(),
        Holding::Unheld => return Err(NO_QUEST.to_owned()),
        Holding::LeftOut => return Err(CANT_READ.to_owned()),
        Holding::Many(_, named) => return Err(named),
    };
    let read = format!("read the record of {quest}");
    shared.hyphae.told_of(&session_in(held), &read);
    Ok(Said::Hypha(One {
        record,
        document: None,
        from: None,
        asked: None,
        as_of: None,
    }))
}
