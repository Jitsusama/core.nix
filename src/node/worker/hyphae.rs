//! The quests its node's store holds, as a room's session reads them
//! where it can't open the node's own socket: a page of the index, one
//! quest's record, or one document of one quest, each the first and
//! only ask of a connection of its own. It is the node's own answer
//! ([`super::super::hyphae`], [`super::super::document`]), so every
//! term a document is sent on holds here unchanged, and it starts,
//! ends and steers nothing: what a session reads tells it something
//! and lets it do nothing.
//!
//! Long because every way a quest is read is held here: this node's
//! own index, the machine it hangs from, and the machines beside it
//! that a record names or a link proves.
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
//! a hold behind. A room that hangs from a machine asks that machine
//! for a view even of a quest its own index holds: that machine holds
//! the quest whole and knows who works on it, where a room's copy may
//! be old and its node knows only its own sessions. What it answers
//! isn't remembered as a quest read elsewhere ([`read_from`]): a
//! reader that walks every quest's view would turn out what the
//! room's sessions read by name.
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
//! no such quest, unless it is a room that a link reaches, as below.
//! Only an id shaped as a quest's, and a document named
//! as an index could list one, is asked of it, and the log names a
//! quest only once that machine has answered for it.
//!
//! Where that machine can't be asked or can't answer now, or says
//! nothing for a while, the machines beside this one are asked too
//! ([`far`]): only those a
//! link here reaches that this machine's own record, the word of the
//! machine that made it, says were given the quest ([`beside`]). Any
//! machine a room links could answer a record for a quest it was
//! never given, so while the maker's word can be had none is asked
//! on its own, and a record that can't be looked at names none. What
//! one of them answers is its own
//! copy of the quest, as that room holds it. A room is told who else
//! was given the quests it is served itself and, of those it reaches
//! and isn't served, the first 256 by id, so this reads a quest the
//! room was given whose files haven't come or can't be read, and a
//! quest under one it was given from the room that holds it.
//!
//! A room whose record names no machine for a quest, and that can't
//! ask the machine it hangs from at all, asks the machines beside it
//! that a link here reaches ([`unnamed`]): a room that never heard
//! the machine that made it keeps no record, and one whose maker
//! sleeps keeps none of a quest given since. That machine can't be
//! asked where no link reaches it, where the link's own end asked it
//! nothing ([`asked_nothing`]), or where the node hangs from none.
//! Each machine asked answers by its own record of what the maker
//! said this room was given or reaches, as it answers any room
//! beside it; so what is read then rests on that machine's word and
//! no longer on the maker's. This machine's end of a link asks a
//! quest only over a link a key or a line of its SSH file proves, so
//! an answer comes under the name that key or line holds its link
//! to. Only a machine that declares itself a worker asks so, and
//! none where its record can't be looked at.
//!
//! A quest another machine answered is said with that machine, by
//! the name the link that answered knows it by, so a reader knows
//! whose copy it has; and the index's first page lists the last such
//! quests read with the machine each was read from, until the index
//! itself holds them ([`Hyphae::elsewhere`]).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::net::unix::OwnedWriteHalf;

use super::super::hyphae::{Holding, Hyphae, KIND, Reading};
use super::super::{Shared, document, write};
use super::reads::{self, Asker};
use super::{Reply, Said};
use crate::forage;
use crate::link::NO_QUEST_ASKED;
use crate::link::starts::{Asks, QUEST_ANSWERED_WITHIN, Unsent};
use crate::share::ledger;
use crate::store::Store;
use crate::wire::{Document, Hypha, OPEN, Response, View};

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
/// left out where there is none.
#[derive(Debug, Serialize)]
pub(super) struct Page {
    records: Vec<crate::daemon::Record>,
    more: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    elsewhere: Vec<Value>,
}

/// One quest's record, as the worker socket says it, and the
/// document asked for of it, if one was: sent whole, or kept and
/// why. Where another machine answered it, `from` is that machine,
/// by the name the link that answered knows it by. Where that is a
/// view read of a machine's copy ([`view_or_copy`]), `asked` is the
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
/// machine beside this one is asked too ([`far`]): long past a
/// moment's answer, and short of what a session would wait out
/// twice while that machine sleeps with its link not yet dropped.
const BESIDE_AFTER: Duration = Duration::from_secs(10);

/// The most machines beside this one asked for one quest, the first
/// by name: each is one line over a link that stands, and a quest is
/// named as given to no more than thirty-two.
const MOST_BESIDE: usize = 8;

/// What a refusal says after why the machine a node hangs from said
/// nothing of a quest, ahead of each machine beside that was asked
/// and why it answered nothing.
const NOR_BESIDE: &str = "; and none of the machines beside it that its record says were given \
                          the quest too answered for it: ";

/// The most letters of why a machine beside answered nothing that a
/// refusal says, since that machine wrote them.
const WHY_SAID: usize = 200;

/// What a refusal ends with where a machine it names said to ask
/// again: the words an asker knows such a refusal by.
const AGAIN: &str = "; ask again";

/// What stands for the letters cut from a why that said to ask
/// again, and keeps its word.
const CUT_AGAIN: &str = "...; ask again";

/// Whether `why`, a machine's refusal or this node's words for a
/// machine that said nothing, says to ask again: by its last words
/// alone, whatever stands before them, as each refusal that says so
/// ends.
fn says_again(why: &str) -> bool {
    why.ends_with("ask again")
}

/// What a view's refusal says after why the machine a node hangs
/// from said nothing, ahead of the one machine a line here says
/// keeps copies of the quests shared with it and why it answered no
/// view ([`view_or_copy`]).
const NOR_COPY: &str = "; nor did the machine a line here says keeps copies of the quests \
                        shared with it answer one: ";

/// What a view's refusal ends with where more than one machine a
/// link here reaches is said to keep copies: nothing says which
/// was meant, so none was asked.
const COPIES_OF_MANY: &str = "; and more than one machine a link here reaches is said to keep \
                              copies of the quests shared with it, so none of them was asked";

/// The most machines beside this one asked for a quest no record
/// names a machine for ([`unnamed`]), the first by name,
/// [`MOST_BESIDE`] at once: as many as a quest is named as given to.
/// A machine asked nothing ([`asked_nothing`]) is none of them.
const MOST_UNNAMED: usize = 32;

/// What a refusal says after why the machine a node hangs from
/// couldn't be asked, ahead of how many machines beside were asked
/// with no record naming them: a count and no names, since none of
/// them is one the maker said was given the quest.
const NOR_PROVEN: &str = "; nor did any machine beside it that a link here proves answer for it: ";

/// How a link here too old to be asked for a quest is refused
/// ([`crate::link::carried`]), which says nothing of the quest.
const TOO_OLD: &str = "is too old to carry a quest's ask";

/// How a link refuses a quest's ask for a machine whose own mycelium
/// is older than that ask, and how that machine's end refuses one
/// where it holds no node's socket or no shares to answer by
/// ([`crate::link`], whose tests hold both): neither says anything
/// of the quest, since that machine answers none at all.
const ANSWERS_NONE: [&str; 2] = [
    "is too old to answer a quest asked of it",
    "answers no quest over this link",
];

/// Who the node's log says read, of a session in the hold `held`.
fn session_in(held: &str) -> String {
    format!("the worker's session in {held}")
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
                let by = session_in(&held);
                return elsewhere(shared, (&lender, &by), quest, document).await;
            }
            Some(Hung::FromNone) => {
                // Where none of them was asked, this node answers as
                // it always did.
                if let Some(reply) = beside_alone(shared, &held, quest, document).await {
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
            if matches!(shared.hyphae.holding(&quest), Holding::LeftOut) {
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
        (None, Some(_), _) => Err("a document is asked for by its quest and its name".to_owned()),
        (Some(_), _, Some(_)) => {
            Err("the index is listed from after an id, and of no one quest".to_owned())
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
        .filter(|_| ledger::is_quest(quest))
    {
        return elsewhere(shared, (&lender, by), quest, Some(OPEN)).await;
    }
    looked(&shared.hyphae).await?;
    if matches!(shared.hyphae.holding(quest), Holding::LeftOut) {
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
    /// Of the machines beside it alone: it is a room that hangs from
    /// no machine, and a link here reaches some.
    FromNone,
}

/// Whether this machine declares itself a worker, as a room does. One
/// that declares nothing, or whose declaration can't be read, is
/// none: only a room asks the machines beside it with no record
/// naming them ([`unnamed`]). Its file is read off the node's thread,
/// for each ask that comes to that and no other.
async fn is_a_room<S: Store>(shared: &Shared<S>) -> bool {
    let file = shared.declared.clone();
    let read = tokio::task::spawn_blocking(move || crate::declared::read(&file));
    (read.await.ok().flatten()).is_some_and(|declared| declared.is_worker())
}

/// Where `quest` is asked for in this node's place: of the machine it
/// hangs from, or, for a room that hangs from none and that a link
/// reaches, of the machines beside it alone; where its own index,
/// looked at for this reader, holds no such quest. None where the
/// quest is this node's to answer or to refuse.
///
/// # Errors
///
/// When the last look couldn't read the store, or left the quest's
/// folder out for a fault of the disk under it: nothing then says
/// whether this node holds the quest, so no machine is asked for it.
async fn hung_for<S: Store>(shared: &Shared<S>, quest: &str) -> Result<Option<Hung>, String> {
    // A word shaped as no quest's id is one no machine reaches
    // anything by, so none hears it: this node refuses it as it
    // always did.
    if !ledger::is_quest(quest) {
        return Ok(None);
    }
    let hung = match shared.lends_from.clone() {
        Some(lender) => Hung::From(lender),
        // A node no link reaches has none to ask, whatever it is.
        None if shared.asks.reached().is_empty() => return Ok(None),
        None => Hung::FromNone,
    };
    looked(&shared.hyphae).await?;
    match shared.hyphae.holding(quest) {
        Holding::Held(_) => Ok(None),
        Holding::Unheld if matches!(hung, Hung::FromNone) && !is_a_room(shared).await => Ok(None),
        Holding::Unheld => Ok(Some(hung)),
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
/// ([`asked_nothing`]), a room asks the machines beside it that a
/// link here reaches, within the one wait that began as `lender`
/// was asked ([`hung_then_beside`]); unless its record couldn't be
/// looked at: that names none, and nothing then says none was meant.
async fn elsewhere<S: Store>(
    shared: &Shared<S>,
    (lender, by): (&str, &str),
    quest: &str,
    document: Option<&str>,
) -> Reply {
    let viewed = document.and_then(View::named) == Some(View::Open);
    if document.is_some_and(|name| !viewed && !names_a_document(name)) {
        return Err("no quest's hypha names a document so".to_owned());
    }
    let Some(_turn) = shared.hyphae.asking().await else {
        return Err(format!(
            "this node is asking {lender} for as many quests as it asks at once; ask again"
        ));
    };
    let by = by.to_owned();
    let unheld = |why: &str| {
        // Whether any machine beside was asked too, by what [`far`]
        // and [`unnamed`]'s count say only then.
        let beside = [NOR_BESIDE, NOR_PROVEN, NOR_COPY];
        let refused = if beside.iter().any(|nor| why.contains(nor)) {
            format!("asked {lender} and the machines beside it for a quest and none answered it")
        } else {
            format!("asked {lender} for a quest and was refused")
        };
        shared.hyphae.told_of(&by, &refused);
        if viewed {
            return format!(
                "a quest's open view is asked of {lender}, the machine this node hangs from, \
                 which holds the quest whole and knows who works on it: {why}"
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
    // A view is asked of the lender, and of no machine beside it but
    // the one a line here says keeps copies of the quests shared
    // with it, where the lender is asked nothing or says nothing:
    // any other holds a copy nothing says is kept, and each knows
    // only its own sessions.
    let keepers = if viewed {
        shared.asks.keepers(lender)
    } else {
        Vec::new()
    };
    let (beside, unlooked) = if viewed {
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
    } else if beside.is_empty() {
        // A record that can't be looked at names none, and nothing
        // then says none was meant.
        let room = async { !unlooked && is_a_room(shared).await };
        hung_then_beside(&shared.asks, lender, asked, room)
            .await
            .map_err(|(why, none)| {
                none.told(&shared.hyphae, &by);
                format!("{why}{}", none.said())
            })
    } else {
        far(&shared.asks, (lender, &beside), asked, BESIDE_AFTER).await
    };
    let read = read.map_err(|why| unheld(&why))?;
    // Nothing else answered for a view's word is one: no view comes to
    // more than a link writes, so none is said too long to.
    if viewed && !matches!(read.1.document, Some(Document::Open(_))) {
        return Err(unheld(&format!("{} answered no view of the quest", read.0)));
    }
    // Read of a copy where any machine but the lender answered a view.
    let copied = Some(lender).filter(|lender| viewed && read.0 != *lender);
    Ok(read_from(shared, &by, (quest, document, copied), read))
}

/// What the machines beside this one answer for the quest `quest`,
/// and its `document` where one is named, for the session in the
/// hold `held` on a room that hangs from no machine ([`unnamed`]):
/// those its record names for the quest and no other, where it
/// names any a link here reaches, as the maker's word bounds what
/// any room asks.
/// None where no machine was asked, since no link here is proven,
/// no record could name the document, or this machine's record
/// can't be looked at: the node then answers as it always did.
async fn beside_alone<S: Store>(
    shared: &Shared<S>,
    held: &str,
    quest: &str,
    document: Option<&str>,
) -> Option<Reply> {
    if document.is_some_and(|name| !names_a_document(name)) {
        return None;
    }
    let by = session_in(held);
    // A record that can't be looked at names none, and nothing then
    // says none was meant. It hangs from none, so none is left out.
    let (named, unlooked) = beside(shared, "", quest, &by).await;
    if unlooked {
        return None;
    }
    let Some(_turn) = shared.hyphae.asking().await else {
        let wait = "this node is asking the machines beside it for as many quests as it asks at \
                    once; ask again";
        return Some(Err(wait.to_owned()));
    };
    let began = tokio::time::Instant::now();
    let asked = (quest, document, by.as_str());
    match unnamed(&shared.asks, (None, &named), asked, began).await {
        Ok(read) => Some(Ok(read_from(shared, &by, (quest, document, None), read))),
        Err(none) => {
            none.told(&shared.hyphae, &by);
            if none.asked == 0 {
                return None;
            }
            let refused = "asked the machines beside it for a quest and none answered it";
            shared.hyphae.told_of(&by, refused);
            Some(Err(format!(
                "this node's index holds no {quest}, and it hangs from no machine{}",
                none.said()
            )))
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
/// nothing and the view is of `from`'s copy, which the answer and
/// the log then say.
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
        (Some(_), _) if viewed => format!("read {quest}'s open view from {from}"),
        (Some(_), _) => format!("read a document of {quest} from {from}"),
        (None, _) => format!("read {from}'s record of {quest}"),
    };
    shared.hyphae.told_of(by, &read);
    if !viewed {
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

/// What a view read of a copy says where the copy's record says no
/// time it last changed.
const AS_OF_UNKNOWN: &str = "unknown";

/// When the newest of a quest's documents changed on the machine
/// whose `record` of it this is, by that record's own word (`heard`,
/// in milliseconds), as a time; or that it is unknown, where it
/// says none or nought. The copy is no older than that, and nothing
/// says how much newer the quest is where it is whole. It is that
/// machine's word, said as a time and never as its text.
fn as_of(record: &Value) -> String {
    let heard = record.get("heard").and_then(Value::as_i64);
    heard
        .filter(|heard| *heard > 0)
        .and_then(|heard| jiff::Timestamp::from_millisecond(heard).ok())
        .map_or_else(|| AS_OF_UNKNOWN.to_owned(), |at| at.to_string())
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

/// What is answered through `asks` for the quest, the document and
/// the asker `asked` names in that order, with the machine that
/// answered; or why none did.
///
/// `lender`, the machine a node hangs from, is asked first, and alone
/// where no machine is `beside`. Where some are, they are asked too,
/// all at once, as soon as `lender` is known to say nothing of the
/// quest ([`lenders`]: no link reaches it, its link dropped, it
/// can't answer now, or it answers no quest at all) or once it has
/// said nothing for `after`. What
/// `lender` answers or refuses of the quest is taken where it comes
/// before theirs or by when theirs is looked at, since it answers for
/// more than they can. Once they are asked, the first of them to
/// answer the quest's own record is taken, though `lender` might yet
/// have said otherwise: a machine that says nothing for `after` is
/// waited on no longer than a machine beside takes to answer. One
/// that refuses or answers another quest ends nothing. None is waited
/// on past the one wait a quest's ask has from when this began, so
/// whoever reads through the node waits no longer for more machines
/// asked; and where none answers, the refusal says why `lender`
/// didn't and why each of them didn't ([`cut`]), and ends
/// `; ask again` where `lender` or any of them said to, since each
/// of their words lies inside the refusal and a reader knows one
/// to ask again by its last words.
pub(super) async fn far(
    asks: &Asks,
    (lender, beside): (&str, &[String]),
    asked: (&str, Option<&str>, &str),
    after: Duration,
) -> Result<(String, Hypha), String> {
    let (quest, document, by) = asked;
    let began = tokio::time::Instant::now();
    let lender_ask = asks.hypha_within(lender, asked, QUEST_ANSWERED_WITHIN);
    tokio::pin!(lender_ask);
    if beside.is_empty() {
        let said = lender_ask.await.map_err(String::from)?;
        return answered(lender, quest, said);
    }
    // Why the lender answered nothing, once it is known that it won't.
    let mut unanswered = tokio::select! {
        biased;
        said = &mut lender_ask => match lenders(lender, quest, said) {
            Ok(word) => return word,
            Err(why) => Some(why),
        },
        () = tokio::time::sleep(after) => None,
    };
    let left = QUEST_ANSWERED_WITHIN.saturating_sub(began.elapsed());
    let mut asking = tokio::task::JoinSet::new();
    for machine in beside {
        let (asks, machine) = (asks.clone(), machine.clone());
        let named = (quest.to_owned(), document.map(str::to_owned), by.to_owned());
        asking.spawn(async move {
            let asked = (named.0.as_str(), named.1.as_deref(), named.2.as_str());
            let said = asks.hypha_within(&machine, asked, left).await;
            (machine, said)
        });
    }
    // Why each machine beside answered nothing.
    let mut refused = BTreeMap::new();
    loop {
        tokio::select! {
            biased;
            said = &mut lender_ask, if unanswered.is_none() => match lenders(lender, quest, said) {
                Ok(word) => return word,
                Err(why) => unanswered = Some(why),
            },
            Some(joined) = asking.join_next() => {
                // An ask that stopped names its machine with no why.
                let Ok((machine, said)) = joined else { continue };
                let said = said.map_err(|unsent| unsent.why);
                match said.and_then(|said| answered(&machine, quest, said)) {
                    Ok(read) => return Ok(read),
                    Err(why) => {
                        refused.insert(machine, why);
                    }
                }
            }
            else => break,
        }
    }
    let beside: Vec<String> = beside
        .iter()
        .map(|machine| match refused.get(machine) {
            Some(why) => format!("{machine} ({})", cut(why)),
            None => machine.clone(),
        })
        .collect();
    let again = (unanswered.iter().chain(refused.values())).any(|why| says_again(why));
    Err(format!(
        "{}{NOR_BESIDE}{}{}",
        unanswered.unwrap_or_default(),
        beside.join(", "),
        if again { AGAIN } else { "" }
    ))
}

/// Why a machine beside answered nothing, as a refusal says it:
/// whole where it has no more than [`WHY_SAID`] letters. Of a
/// longer one, its first [`WHY_SAID`] letters; or, where it says
/// to ask again, as many of its first letters as leave room for
/// three dots and that word within [`WHY_SAID`], so the word is
/// kept and no why is said in more.
fn cut(why: &str) -> String {
    let first = |letters: usize| why.chars().take(letters).collect::<String>();
    let said = first(WHY_SAID);
    if said.len() == why.len() || !says_again(why) {
        return said;
    }
    format!("{}{CUT_AGAIN}", first(WHY_SAID - CUT_AGAIN.len()))
}

/// What is answered through `asks` for a quest's open view, named
/// with its asker in `asked` as [`far`] has them, with the machine
/// that answered; or why none did.
///
/// `lender`, the machine a node hangs from, holds the quest whole,
/// so it is asked first and whatever it says stands, a refusal and
/// a word to ask again among them ([`views`]). `keeper`, the one
/// machine a line here says keeps copies of the quests shared with
/// it, is asked only where `lender` is known to have said nothing
/// (it was asked nothing, its link went under the ask, or its wait
/// ran out) or once it has said nothing for `after`; from then the
/// first of the two to answer is taken, `lender` first where both
/// have. `keeper` is asked through the link that says the word as
/// the ask is put and no other ([`Asks::hypha_of_copy`]), and its
/// answer is taken only where it is a view beside the quest's own
/// record that says more than that the quest is kept home
/// ([`copy_of`]); anything else it says ends nothing, and `lender`
/// is waited on still. Neither is waited on past the one
/// wait a quest's ask has from when this began; and where neither
/// answers, the refusal says why `lender` said nothing and why
/// `keeper` answered none.
async fn view_or_copy(
    asks: &Asks,
    (lender, keeper): (&str, &str),
    asked: (&str, Option<&str>, &str),
    after: Duration,
) -> Result<(String, Hypha), String> {
    let quest = asked.0;
    let began = tokio::time::Instant::now();
    let lender_ask = asks.hypha_within(lender, asked, QUEST_ANSWERED_WITHIN);
    tokio::pin!(lender_ask);
    // Why the lender said nothing, once it is known that it won't.
    let mut unanswered = tokio::select! {
        biased;
        said = &mut lender_ask => match views(lender, quest, said) {
            Ok(word) => return word,
            Err(why) => Some(why),
        },
        () = tokio::time::sleep(after) => None,
    };
    let left = QUEST_ANSWERED_WITHIN.saturating_sub(began.elapsed());
    // Of the link that says the word as this is put, and of no link
    // that took the keeper's name since it was chosen.
    let keeper_ask = asks.hypha_of_copy((keeper, lender), asked, left);
    tokio::pin!(keeper_ask);
    // Why the keeper answered no view, once it has said so.
    let mut uncopied = None;
    while unanswered.is_none() || uncopied.is_none() {
        tokio::select! {
            biased;
            said = &mut lender_ask, if unanswered.is_none() => match views(lender, quest, said) {
                Ok(word) => return word,
                Err(why) => unanswered = Some(why),
            },
            said = &mut keeper_ask, if uncopied.is_none() => {
                let said = said.map_err(|unsent| unsent.why);
                let read = said.and_then(|said| answered(keeper, quest, said));
                match read.map(|read| (copy_of(&read.1), read)) {
                    Ok((Some(true), read)) => return Ok(read),
                    // It says only that the quest is kept home, as
                    // any end not given it is told: no copy of it.
                    Ok((Some(false), _)) => {
                        uncopied = Some(format!(
                            "{keeper} says only that the quest keeps its documents home"
                        ));
                    }
                    Ok((None, _)) => {
                        uncopied = Some(format!("{keeper} answered no view of the quest"));
                    }
                    Err(why) => uncopied = Some(why),
                }
            }
        }
    }
    let why: String = (uncopied.unwrap_or_default().chars())
        .take(WHY_SAID)
        .collect();
    Err(format!(
        "{}{NOR_COPY}{keeper} ({why})",
        unanswered.unwrap_or_default()
    ))
}

/// Whether `answer` is a view of a quest's copy: none where it is
/// no open view, and no copy where the view says only that the
/// quest keeps its documents home, which is what an end that was
/// not given the quest is answered and says nothing of it.
fn copy_of(answer: &Hypha) -> Option<bool> {
    match &answer.document {
        Some(Document::Open(open)) => Some(!open.home),
        _ => None,
    }
}

/// What came of asking `lender`, the machine a node hangs from, for
/// a quest's open view: its word, an answer or a refusal, which
/// stands whatever it is; or why it said nothing: its ask wasn't
/// answered (no link reaches it, its link went, the wait ran out),
/// or this machine's own link refused for it with that machine
/// asked nothing ([`asked_nothing`]). Narrower than [`lenders`]: a
/// word to ask again, and a machine that answers no quest, are that
/// machine's own words of a quest it holds whole, and no copy is
/// read over them.
fn views(
    lender: &str,
    quest: &str,
    said: Result<crate::wire::Reply, Unsent>,
) -> Result<Result<(String, Hypha), String>, String> {
    match said {
        Err(unsent) => Err(unsent.why),
        Ok(Err(why)) if asked_nothing(&why) => Err(why),
        Ok(said) => Ok(answered(lender, quest, said)),
    }
}

/// How the machines beside this one answered a quest none of them
/// gave a record of ([`unnamed`]).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Unanswered {
    /// How many were asked.
    pub(super) asked: usize,
    /// How many of those said they can't answer now, in a refusal
    /// that ends `ask again`.
    pub(super) again: usize,
    /// How many this machine's own links asked nothing
    /// ([`asked_nothing`]), or dropped before they took the ask.
    pub(super) unasked: usize,
}

impl Unanswered {
    /// No machine beside asked, nor passed over.
    const NONE: Self = Self {
        asked: 0,
        again: 0,
        unasked: 0,
    };

    /// What a refusal says after why the machine a node hangs from
    /// was asked nothing: how many were asked, no machine named, and
    /// to ask again where any of them said so; nothing where none
    /// was asked.
    fn said(&self) -> String {
        match (self.asked, self.again) {
            (0, _) => String::new(),
            (asked, 0) => format!("{NOR_PROVEN}{asked} asked"),
            (asked, again) => {
                format!("{NOR_PROVEN}{asked} asked, {again} of which said to ask again; ask again")
            }
        }
    }

    /// Says on the node's log, for the reader `by`, how many
    /// machines its own links asked nothing, where any: the reader
    /// is told of none of them.
    fn told(&self, hyphae: &Hyphae, by: &str) {
        if self.unasked > 0 {
            let found = format!(
                "found this machine's own links asked {} of the machines beside it nothing",
                self.unasked
            );
            hyphae.told_of(by, &found);
        }
    }
}

/// What the machine `lender`, which this node hangs from, answers
/// for the quest, the document and the asker `asked` names in that
/// order; and where it was asked nothing ([`heard`]) and this node
/// is a `room` that may ask them, what the machines beside it answer
/// ([`unnamed`]), all within the one wait a quest's ask has, which
/// begins here as `lender` is asked. `room` is found only where
/// `lender` was asked nothing.
///
/// # Errors
///
/// Why `lender` answered nothing, and how the machines beside
/// answered where they were asked.
pub(super) async fn hung_then_beside(
    asks: &Asks,
    lender: &str,
    asked: (&str, Option<&str>, &str),
    room: impl Future<Output = bool>,
) -> Result<(String, Hypha), (String, Unanswered)> {
    let began = tokio::time::Instant::now();
    let said = asks.hypha_within(lender, asked, QUEST_ANSWERED_WITHIN);
    match heard(said.await) {
        Ok(said) => answered(lender, asked.0, said).map_err(|why| (why, Unanswered::NONE)),
        Err(why) if !room.await => Err((why, Unanswered::NONE)),
        // That machine was asked nothing, and no record names
        // another a link here reaches.
        Err(why) => unnamed(asks, (Some(lender), &[]), asked, began)
            .await
            .map_err(|none| (why, none)),
    }
}

/// What the machines beside this one answer for the quest, the
/// document and the asker `asked` names in that order, where no
/// record names any of them for it or this node hangs from none:
/// the first to answer the quest's own record, with its name; or
/// how the rest answered.
///
/// Each machine a link here reaches but `lender`, the machine this
/// node hangs from where it hangs from one, and only those of
/// `named` where this machine's record names any for the quest, is
/// tried in the order of their names: [`MOST_BESIDE`] are out at
/// once, the next asked as
/// one of those answers or refuses, so a machine that says nothing
/// holds one of the eight and not the rest; and no more than
/// [`MOST_UNNAMED`] are asked, all inside the one wait a quest's
/// ask has from `began`, when its asking began. Each answers by its
/// own record of what the maker said this machine was given or
/// reaches, so one that holds the quest for another refuses it
/// here. A machine asked nothing ([`asked_nothing`]) isn't counted
/// as asked: this machine's own link refused for it, since nothing
/// proves its far end or the link is too old, or dropped before it
/// took the ask. That is read from the last words of a refusal,
/// which a machine that was asked could write too.
pub(super) async fn unnamed(
    asks: &Asks,
    (lender, named): (Option<&str>, &[String]),
    asked: (&str, Option<&str>, &str),
    began: tokio::time::Instant,
) -> Result<(String, Hypha), Unanswered> {
    let (quest, document, by) = asked;
    let reached = asks.reached();
    let mut reached = reached.iter().filter(|machine| {
        Some(machine.as_str()) != lender && (named.is_empty() || named.contains(machine))
    });
    let mut asking = tokio::task::JoinSet::new();
    let mut none = Unanswered::NONE;
    // How many are out, asked and yet to answer.
    let mut out = 0_usize;
    loop {
        while out < MOST_BESIDE && none.asked + out < MOST_UNNAMED {
            // The one wait is spent: no more is asked than was.
            let left = QUEST_ANSWERED_WITHIN.saturating_sub(began.elapsed());
            let Some(machine) = reached.next().filter(|_| !left.is_zero()) else {
                break;
            };
            let (asks, machine) = (asks.clone(), machine.clone());
            let named = (quest.to_owned(), document.map(str::to_owned), by.to_owned());
            asking.spawn(async move {
                let asked = (named.0.as_str(), named.1.as_deref(), named.2.as_str());
                let said = asks.hypha_within(&machine, asked, left).await;
                (machine, said)
            });
            out += 1;
        }
        let Some(joined) = asking.join_next().await else {
            return Err(none);
        };
        out -= 1;
        // An ask that stopped asked nothing that is known.
        let Ok((machine, said)) = joined else {
            continue;
        };
        let Ok(said) = heard(said) else {
            none.unasked += 1;
            continue;
        };
        none.asked += 1;
        if matches!(&said, Err(why) if says_again(why)) {
            none.again += 1;
        }
        if let Ok(read) = answered(&machine, quest, said) {
            return Ok(read);
        }
    }
}

/// Whether `refusal` is one this machine wrote for a link of its own
/// with the other machine asked nothing: its end asks no quest over
/// a link nothing proves ([`NO_QUEST_ASKED`]), the link is too old to
/// carry the ask ([`TOO_OLD`]), or the other machine's mycelium is
/// too old to answer one (the first of [`ANSWERS_NONE`]).
fn asked_nothing(refusal: &str) -> bool {
    let unsent = [
        NO_QUEST_ASKED[0],
        NO_QUEST_ASKED[1],
        TOO_OLD,
        ANSWERS_NONE[0],
    ];
    unsent.iter().any(|tail| refusal.ends_with(tail))
}

/// What a machine said to a quest's ask, `said` being what came of
/// it: its answer or its refusal, a wait that ran out or a link that
/// dropped under the ask read as a refusal too, since it may have
/// heard the quest.
///
/// # Errors
///
/// With why, when the machine was asked nothing: no link took the
/// ask, or this machine's own link refused for it
/// ([`asked_nothing`]).
fn heard(said: Result<crate::wire::Reply, Unsent>) -> Result<crate::wire::Reply, String> {
    match said {
        Err(Unsent { why, sent: false }) => Err(why),
        Ok(Err(why)) if asked_nothing(&why) => Err(why),
        Err(unsent) => Ok(Err(unsent.why)),
        Ok(said) => Ok(said),
    }
}

/// What came of asking `lender`, the machine a node hangs from, for
/// `quest`: its word on the quest, an answer or a refusal, which
/// stands; or why it said nothing of it. That is where its ask
/// wasn't answered (no link reaches it, its link dropped, the wait
/// ran out), where it or its link says it can't answer now and to
/// `ask again`, where its link here is too old to carry a quest's
/// ask, where its link's own end asks it no quest ([`NO_QUEST_ASKED`]),
/// and where it answers no quest at all ([`ANSWERS_NONE`]).
/// Then the quest is as unanswered as with that machine asleep, so
/// the machines beside are asked.
fn lenders(
    lender: &str,
    quest: &str,
    said: Result<crate::wire::Reply, Unsent>,
) -> Result<Result<(String, Hypha), String>, String> {
    match said {
        Err(unsent) => Err(unsent.why),
        Ok(Err(why)) if says_again(&why) || asked_nothing(&why) => Err(why),
        Ok(Err(why)) if ANSWERS_NONE.iter().any(|none| why.ends_with(none)) => Err(why),
        Ok(said) => Ok(answered(lender, quest, said)),
    }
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
    // What this node read of other machines' quests, on the first
    // page alone: few and short ([`Hyphae::elsewhere`]), and none
    // the index has come to hold since.
    let elsewhere = if after.is_some() {
        Vec::new()
    } else {
        let held = |quest: &str| matches!(shared.hyphae.holding(quest), Holding::Held(_));
        shared.hyphae.elsewhere.listed(held)
    };
    Ok(Said::Hyphae(Page {
        records,
        more,
        elsewhere,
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
    let record = match shared.hyphae.holding(quest) {
        Holding::Held(record) => record.value(),
        Holding::Unheld => return Err(NO_QUEST.to_owned()),
        Holding::LeftOut => return Err(CANT_READ.to_owned()),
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
