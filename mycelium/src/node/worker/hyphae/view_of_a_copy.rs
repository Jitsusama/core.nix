//! A quest's open view where the machine a node hangs from gives it
//! no answer and no link here says its machine keeps copies of the
//! quests shared with it, kept apart from `../hyphae.rs` for its
//! length: the view is read from a copy, so a session reads what a
//! quest leaves open while that machine sleeps or can't be reached,
//! with no machine laid to keep copies and nothing more asked of
//! the one hung from.
//!
//! The copy is this machine's own where its index holds the quest,
//! or where its node kept the quest's documents as that machine
//! last answered them whole (`kept_read`), either of
//! which costs no ask of any machine; and else that of the first
//! machine beside to answer a view of it, asked as a record is
//! ([`unnamed`]): those this machine's record says were given the
//! quest where it names any a link here reaches, else each a link
//! here proves, as many at once and in all as a record's round
//! asks, and none for a minute after a round that found none to
//! hold it. Either is said as the copy of a machine that keeps them
//! is: whose it is, which machine gave no answer, and as of when.
//! Who works on the quest is then only who the answering machine's
//! node knows of, and this machine's copy is read ahead of a newer
//! one a machine beside may hold.
//!
//! Each view read so is counted by the machine whose copy it was,
//! and each refused for want of one by why, from when the node
//! began, and its list says the counts: what a node did while the
//! machine it hangs from was out of reach is read from it after,
//! with no trial. A view read from the copy of a machine laid to
//! keep them is counted in none.

use std::time::Duration;

use serde_json::Value;

use super::super::super::Shared;
use super::super::super::hyphae::{Holding, NoCopy};
use super::machines::{Unanswered, rounded, unnamed, views};
use super::{beside, kept_read, looked};
use crate::link::starts::QUEST_ANSWERED_WITHIN;
use crate::store::Store;
use crate::wire::{Document, Hypha, OPEN};

/// How long the machine a node hangs from is waited on for a view,
/// asked and silent, before a copy is read: well past the moment a
/// machine awake takes to answer one, and no longer, since every
/// view read while it sleeps with its link not yet dropped waits
/// this out.
pub(super) const COPY_AFTER: Duration = Duration::from_secs(2);

/// What a read of a copy says where the copy's record says no time
/// it last changed.
const AS_OF_UNKNOWN: &str = "unknown";

/// When the newest of a quest's documents changed on the machine
/// whose `record` of it this is, by that record's own word (`heard`,
/// in milliseconds), as a time; or that it is unknown, where it
/// says none or nought. The copy is no older than that, and nothing
/// says how much newer the quest is where it is whole. It is that
/// machine's word, said as a time and never as its text. Of what
/// this node kept, it is when the newest of what it keeps of the
/// quest was kept.
pub(super) fn as_of(record: &Value) -> String {
    let heard = record.get("heard").and_then(Value::as_i64);
    heard
        .filter(|heard| *heard > 0)
        .and_then(|heard| jiff::Timestamp::from_millisecond(heard).ok())
        .map_or_else(|| AS_OF_UNKNOWN.to_owned(), |at| at.to_string())
}

/// What is answered for a quest's open view, named with its asker
/// in `asked` as [`views`]' callers have them, with the machine that
/// answered; or why none did.
///
/// `lender`, the machine this node hangs from, holds the quest
/// whole, so it is asked first and whatever it says stands, a
/// refusal and a word to ask again among them ([`views`]). A copy is
/// read only where `lender` is known to have said nothing (it was
/// asked nothing, its link went under the ask, or its wait ran out)
/// or once it has said nothing for [`COPY_AFTER`]: this machine's
/// own ([`own`]), else what its node kept of the quest
/// ([`kept_read::kept`]), and else that of the first machine beside
/// to answer ([`unnamed`]), `lender`'s word the one taken where it
/// comes before theirs. None is waited on past the one wait a quest's ask
/// has from when this began; and where none answers, the refusal
/// says why `lender` said nothing and how many beside were asked.
pub(super) async fn view_or_a_copy<S: Store>(
    shared: &Shared<S>,
    lender: &str,
    asked: (&str, Option<&str>, &str),
) -> Result<(String, Hypha), String> {
    let (quest, _, by) = asked;
    let began = tokio::time::Instant::now();
    let lender_ask = (shared.asks).hypha_within(lender, asked, QUEST_ANSWERED_WITHIN);
    tokio::pin!(lender_ask);
    // Why the lender said nothing, once it is known that it won't.
    let mut unanswered = tokio::select! {
        biased;
        said = &mut lender_ask => match views(lender, quest, said) {
            Ok(word) => return word,
            Err(why) => Some(why),
        },
        () = tokio::time::sleep(COPY_AFTER) => None,
    };
    if let Some(copy) = own(shared, by, quest).await {
        return Ok(counted(shared, copy).await);
    }
    if let Some(copy) = kept_read::kept(shared, by, quest, Some(OPEN)).await {
        return Ok(counted(shared, copy).await);
    }
    // A record that can't be looked at names none, and nothing then
    // says none was meant; nor is any asked for a quest a round of
    // them found none to hold a while ago.
    let (named, unlooked) = beside(shared, lender, quest, by).await;
    let lately = shared.hyphae.unheld.lately(quest);
    let round = async {
        if unlooked || lately {
            return Err(Unanswered::NONE);
        }
        unnamed(&shared.asks, (Some(lender), &named), asked, began).await
    };
    tokio::pin!(round);
    let none = loop {
        tokio::select! {
            biased;
            said = &mut lender_ask, if unanswered.is_none() => match views(lender, quest, said) {
                Ok(word) => return word,
                Err(why) => unanswered = Some(why),
            },
            read = &mut round => match read {
                Ok(read) => return Ok(counted(shared, read).await),
                Err(none) => break none,
            },
        }
    };
    // No copy was read, so the lender's word is waited on still.
    let why = match unanswered {
        Some(why) => why,
        None => match views(lender, quest, lender_ask.await) {
            Ok(word) => return word,
            Err(why) => why,
        },
    };
    none.told(&shared.hyphae, by);
    let no_copy = match (lately, none.asked, none.again) {
        (true, ..) => NoCopy::AskedLately,
        (false, 0, _) => NoCopy::NoneAsked,
        (false, _, 0) => NoCopy::NoneHeld,
        (false, ..) => NoCopy::AskAgain,
    };
    kept_read::counts(shared).refused(no_copy).await;
    let why = format!("{why}{}", none.said());
    Err(if lately {
        rounded(&shared.hyphae, quest, true, why)
    } else {
        why
    })
}

/// The answer `copy`, counted as a view read from a copy of the
/// machine it names where it is a view: what answers a view's ask
/// with none is refused by its caller, and is no copy read.
async fn counted<S: Store>(shared: &Shared<S>, copy: (String, Hypha)) -> (String, Hypha) {
    if matches!(copy.1.document, Some(Document::Open(_))) {
        kept_read::counts(shared).read(&copy.0).await;
    }
    copy
}

/// This machine's own copy of `quest`'s open view, for the reader
/// `by`, where its index holds the quest and its node answers a
/// view of it, with this machine's name as the one that answered;
/// none where the store can't be looked at, the index holds no such
/// quest or more than one by a tag, or what the node answers is no
/// view, and nothing then says why: the machines beside are asked.
async fn own<S: Store>(shared: &Shared<S>, by: &str, quest: &str) -> Option<(String, Hypha)> {
    looked(&shared.hyphae).await.ok()?;
    let Holding::Held(_) = shared.hyphae.named(quest) else {
        return None;
    };
    let (by, quest) = (by.to_owned(), quest.to_owned());
    let answer = shared.document(by, quest, OPEN.to_owned()).await.ok()?;
    matches!(answer.document, Some(Document::Open(_))).then(|| (shared.machine.clone(), answer))
}
