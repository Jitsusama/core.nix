//! A quest read of what this node kept of it, where the machine
//! the node hangs from gives no answer: kept apart from
//! `../hyphae.rs` for its length. A worker's node keeps each
//! document that machine answered it whole
//! ([`Keep`]), so a session reads a quest its machine was never
//! given while that machine sleeps or can't be reached, with no
//! machine laid to keep copies and nothing more asked of the one
//! hung from: a quest ended long since, which no machine beside
//! holds, among them.
//!
//! Only that machine's answer is kept, never a machine beside's,
//! whose copy says nothing of how it stands to the whole; and only
//! by a node that hangs from a machine and has a folder of its own
//! to keep it in. What is read of it is said as any copy is: this
//! machine as the one that answered, the machine that gave no
//! answer, and as of when. It is read ahead of any machine beside,
//! which may hold a newer copy, and nothing says how much newer the
//! quest is where it is whole.
//!
//! A session on a machine beside reads what this node kept too,
//! through the end of a link, which is answered a quest this node's
//! index holds none of from it ([`for_a_link`]) and a recall of it
//! among the node's own records ([`sensed`]). The record so
//! answered says the machine it was kept of ([`KEPT_OF`]), and the
//! node whose session asked says such an answer as that machine's
//! copy, counts it and keeps none of it ([`of_a_copy`]).

use std::future::Future;
use std::sync::Arc;

use super::super::super::Shared;
use super::super::super::hyphae::NoCopy;
use super::super::super::hyphae::counted::Counted;
use super::super::super::hyphae::kept::Keep;
use super::view_of_a_copy::COPY_AFTER;
use crate::link::starts::chemosense::Sought;
use crate::store::Store;
use crate::wire::{Chemosense, Document, Hypha, Kept, OneSaid};

/// The key a quest's record is known by, less its id.
const KEYED: &str = "hypha:";

/// The word of a quest's record that names the machine the node
/// that answered it kept it of: said by a node answering the end
/// of a link of what it kept, and by no machine of a quest it
/// holds.
const KEPT_OF: &str = "keptOf";

/// The file under the node's own folder that keeps its count of
/// the reads it answered from a copy and refused for want of one.
const COUNTED: &str = "copies-read.json";

/// How many reads this node answered from a copy and refused for
/// want of one, kept under its own folder where it has one, so the
/// count outlasts the node, and in memory where it has none.
pub(super) fn counts<S: Store>(shared: &Shared<S>) -> &Counted {
    let file = || Some(shared.shares.as_ref()?.state.join(COUNTED));
    shared.hyphae.copies.counted(file)
}

/// The answer `copy`, read of what this node kept, counted as a
/// read answered from this machine's copy.
async fn counted<S: Store>(shared: &Shared<S>, copy: (String, Hypha)) -> (String, Hypha) {
    counts(shared).read(&copy.0).await;
    copy
}

/// What came of asking, `said`, where this node kept nothing of
/// what was asked for: counted as refused for want of a copy where
/// it is a refusal and no link reaches `lender`.
async fn uncopied<S: Store>(
    shared: &Shared<S>,
    lender: &str,
    said: Result<(String, Hypha), String>,
) -> Result<(String, Hypha), String> {
    if said.is_err() && !reached(shared, lender) {
        counts(shared).refused(NoCopy::NoneKept).await;
    }
    said
}

/// What this node keeps of the quests it read from the machine it
/// hangs from; none where it hangs from none or has no folder of
/// its own.
fn store<S: Store>(shared: &Shared<S>) -> Option<Arc<Keep>> {
    shared.hyphae.copies.keep(|| {
        let (places, lender) = (shared.shares.as_ref()?, shared.lends_from.as_ref()?);
        Keep::of(&places.state, (&shared.machine, lender), &shared.realm)
    })
}

/// Whether a link here reaches `lender` now.
fn reached<S: Store>(shared: &Shared<S>, lender: &str) -> bool {
    let reached = shared.asks.reached();
    reached.iter().any(|machine| machine == lender)
}

/// Keeps what the machine this node hangs from answered for the
/// `document` asked of it, for the reader `by`: a document it said
/// whole, under the id its record is keyed by. Where it says the
/// quest keeps its documents home, what was kept of the quest is
/// let go. The file is laid before the reader is answered, off the
/// node's thread; one that isn't kept is said on the node's log
/// with why, and the reader is answered all the same.
pub(super) async fn keep<S: Store>(
    shared: &Shared<S>,
    by: &str,
    document: Option<&str>,
    answer: &Hypha,
) {
    let key = answer.record.get("key").and_then(|key| key.as_str());
    let (Some(kept), Some(id)) = (store(shared), key.and_then(|key| key.strip_prefix(KEYED)))
    else {
        return;
    };
    // What that machine itself kept of another is no word of its
    // own to keep a copy of.
    if answer.record.get(KEPT_OF).is_some() {
        return;
    }
    let id = id.to_owned();
    let laid = match (&answer.document, document) {
        (Some(Document::Said(text)), Some(name)) => {
            let (name, text) = (name.to_owned(), text.clone());
            tokio::task::spawn_blocking(move || kept.keep(&id, &name, &text))
        }
        (Some(Document::Kept(Kept::Home)), _) => tokio::task::spawn_blocking(move || {
            kept.let_go(&id);
            Ok(())
        }),
        (Some(Document::Open(view)), _) if view.home => tokio::task::spawn_blocking(move || {
            kept.let_go(&id);
            Ok(())
        }),
        _ => return,
    };
    // A keep that stopped kept nothing, and says nothing more.
    if let Ok(Err(why)) = laid.await {
        let unkept = format!("read a document this node kept no copy of: {why}");
        shared.hyphae.told_of(by, &unkept);
    }
}

/// What this node kept of the quest `quest` names, for the reader
/// `by`: its record, and the `document` asked for where one is, a
/// view's word among them; with this machine's name as the one that
/// answered. None where it keeps none, or what it kept can't be
/// said whole ([`Keep::read`]).
pub(super) async fn kept<S: Store>(
    shared: &Shared<S>,
    by: &str,
    quest: &str,
    document: Option<&str>,
) -> Option<(String, Hypha)> {
    let answer = store(shared)?.read(by, quest, document).await?;
    Some((shared.machine.clone(), answer))
}

/// What this node kept of the quest `quest` names, for `by`, the
/// end of a link asking for a session on its machine: as [`kept`]
/// reads it, its record saying the machine it was kept of
/// ([`KEPT_OF`]), so the node that asked says it as a copy. The
/// link judged who reads it before it asked, by the README kept.
pub(super) async fn for_a_link<S: Store>(
    shared: &Shared<S>,
    by: &str,
    quest: &str,
    document: Option<&str>,
) -> Option<Hypha> {
    let lender = shared.lends_from.as_ref()?;
    let mut answer = store(shared)?.read(by, quest, document).await?;
    let record = answer.record.as_object_mut()?;
    record.insert(KEPT_OF.to_owned(), lender.to_string().into());
    Some(answer)
}

/// Whether `read`, a quest as the machine it names answered it, is
/// read of a copy: this machine answered of what it kept, or a
/// machine beside says it kept the record of another ([`KEPT_OF`]),
/// which is counted as a read answered from that machine's copy.
/// What the machine this node hangs from answered is its own word,
/// whatever its record says.
pub(super) async fn of_a_copy<S: Store>(shared: &Shared<S>, read: &(String, Hypha)) -> bool {
    let (from, answer) = read;
    if *from == shared.machine {
        return true;
    }
    let said = answer.record.get(KEPT_OF);
    let kept = said.is_some_and(serde_json::Value::is_string)
        && shared.lends_from.as_deref() != Some(from.as_str());
    if kept {
        counts(shared).read(from).await;
    }
    kept
}

/// Which of the quests this node kept say the words `sought` names,
/// for its asker, as the node says it of its own records: asked
/// where the machine it hangs from said nothing to the same words.
/// None where it keeps none, or what it kept can't be read now.
pub(super) async fn chemosensed<S: Store>(shared: &Shared<S>, sought: &Sought) -> Option<OneSaid> {
    sensed(shared, sought.by.clone(), sought.asked.clone()).await
}

/// Which of the quests this node kept say the words `asked` names,
/// for the asker `by` ([`chemosensed`]).
pub(super) async fn sensed<S: Store>(
    shared: &Shared<S>,
    by: String,
    asked: Chemosense,
) -> Option<OneSaid> {
    store(shared)?.chemosensed(by, asked).await
}

/// What `asking` comes to, the ask of `lender`, the machine this
/// node hangs from, and after it of the machines beside, for the
/// quest, the document and the reader `asked` names in that order;
/// or what this node kept of the quest ([`kept`]), read where
/// `lender` gives no answer: at once where no link reaches it as
/// the ask is taken, once it has been asked and nothing has come of
/// `asking` for [`COPY_AFTER`], and where `asking` fails with no
/// link reaching it any more. Whatever comes of `asking` inside
/// that wait while a link reaches `lender` stands, a refusal among
/// it; and where nothing is kept, `asking` is waited on to its end
/// as it always was. A read of what was kept is counted, and so is
/// one refused with nothing kept and no link reaching `lender`
/// ([`counts`]).
pub(super) async fn ahead<S: Store>(
    shared: &Shared<S>,
    lender: &str,
    (quest, document, by): (&str, Option<&str>, &str),
    asking: impl Future<Output = Result<(String, Hypha), String>>,
) -> Result<(String, Hypha), String> {
    if store(shared).is_none() {
        return asking.await;
    }
    if !reached(shared, lender) {
        return match kept(shared, by, quest, document).await {
            Some(copy) => Ok(counted(shared, copy).await),
            None => uncopied(shared, lender, asking.await).await,
        };
    }
    tokio::pin!(asking);
    let said = tokio::select! {
        biased;
        said = &mut asking => said,
        () = tokio::time::sleep(COPY_AFTER) => {
            return match kept(shared, by, quest, document).await {
                Some(copy) => Ok(counted(shared, copy).await),
                None => uncopied(shared, lender, asking.await).await,
            };
        }
    };
    if said.is_ok() || reached(shared, lender) {
        return said;
    }
    match kept(shared, by, quest, document).await {
        Some(copy) => Ok(counted(shared, copy).await),
        None => uncopied(shared, lender, said).await,
    }
}
