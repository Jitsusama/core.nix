//! A hypha asked for by its tag: the six letters or digits its id
//! ends in, which is all a session may know of a hypha another
//! machine keeps. A tag doesn't say the day its hypha began, so only
//! a machine whose index holds the hypha can say which id it is.
//!
//! Here are what a tag is and which id one names, for every reader
//! of a hypha's ask, and what this end does with one before it
//! judges who reaches the hypha ([`read`]). Each mark this machine
//! judges a reach by is kept under a hypha's whole id, so the end
//! first asks its node for the record the tag names, a record alone
//! and of the node's own index, and judges by the id that record
//! says. Nothing of that record crosses: the end is answered what it
//! would be had it asked by the id.
//!
//! A tag this machine's index holds no hypha for is judged as an id
//! held nowhere here is: a session this machine's book reads as one
//! here is told this machine has none of it to give, in the words
//! its node asks the machines beside it by, and any other end what
//! it is told of a hypha it doesn't reach. Where the node says more
//! than one hypha's id ends in the tag, or to ask again, a session
//! read as here is told that in the node's words, and any other end
//! as before. A view's word is answered unjudged, as it is for an
//! id, so the node finds its hypha by the tag itself.
//!
//! The id a hypha had before it was renamed names it still. Where
//! this machine's mark says the hypha was renamed here, the reach is
//! judged, and the node asked, by the id it was given
//! ([`Places::goes_by`]); the answer's record says that id, which is
//! the hypha asked for ([`names`]).
//!
//! An end from before this refuses a tag as an id shaped as none's,
//! which it is to that end, and its node holds no hypha by one: so a
//! tag is refused there and never answered with another hypha.
//!
//! The id of a document is a word of the same kind ([`is_document`]):
//! it is all a session handed a plan may know, and it says neither
//! the plan's hypha nor that hypha's day. It names the hypha whose
//! record names a document by it, so it is judged, asked and
//! refused as a tag is, by the id that record says, and an end or a
//! node from before it refuses it as an id shaped as none's.

use std::io;
use std::path::Path;

use super::{Between, NODE_WITHIN, Reach, Unreached};
use crate::client::Client;
use crate::share::exchange::Places;
use crate::share::ledger::is_quest;
use crate::share::renamed::twin;
use crate::wire::{AskedBy, Reply, Request, Response};

/// How many letters or digits a hypha's tag is.
const LETTERS: usize = 6;

/// What a node's refusal of a tag says where more than one hypha it
/// holds ends in it, ahead of their ids: the words an end knows that
/// refusal by.
pub const SAME_TAG: &str = "hyphae whose ids end in";

/// Whether `word` is shaped as a hypha's tag: six letters or digits,
/// the letters capitals, as a hypha's id ends.
#[must_use]
pub fn is_tag(word: &str) -> bool {
    word.len() == LETTERS
        && (word.bytes()).all(|byte| byte.is_ascii_digit() || byte.is_ascii_uppercase())
}

/// Whether `word` is shaped as the id of a hypha's document: a
/// kind, a date and six letters or digits, as a plan's is.
#[must_use]
pub fn is_document(word: &str) -> bool {
    crate::share::tree::is_document(&format!("{word}.md"))
}

/// Whether `word` is one a hypha is asked for by short of its whole
/// id: its tag, or the id of a document its record names.
#[must_use]
pub fn is_tag_or_document(word: &str) -> bool {
    is_tag(word) || is_document(word)
}

/// Whether `record`, a hypha's record, names a document whose id is
/// `document`: a file so named, in whichever folder its kind keeps.
fn lists(record: &serde_json::Value, document: &str) -> bool {
    let named = |listed: &serde_json::Value| {
        let name = listed.get("name").and_then(|name| name.as_str());
        name.and_then(|name| name.rsplit_once('/'))
            .is_some_and(|(_, file)| file.strip_suffix(".md") == Some(document))
    };
    (record
        .get("documents")
        .and_then(|documents| documents.as_array()))
    .is_some_and(|documents| documents.iter().any(named))
}

/// The tag `id` ends in, where it is a hypha's whole id.
#[must_use]
pub fn tag_in(id: &str) -> Option<&str> {
    let (_, tag) = id.rsplit_once('-')?;
    is_quest(id).then_some(tag)
}

/// Whether `asked`, the word a hypha is asked for by, names the
/// hypha whose id is `id`: it is that id, the id that hypha had
/// before it was renamed, or the tag that id ends in.
#[must_use]
pub fn names(asked: &str, id: &str) -> bool {
    asked == id
        || twin(asked).as_deref() == Some(id)
        || (is_tag(asked) && tag_in(id) == Some(asked))
}

/// The id `record`, a hypha's record as a machine answered it, says
/// is its own, where that is the hypha `asked` names ([`names`]):
/// the whole id of a hypha asked for by its tag, or by the id of a
/// document the record names. None where the record is another
/// hypha's, or says no id.
#[must_use]
pub fn id_answered<'record>(
    asked: &str,
    record: &'record serde_json::Value,
) -> Option<&'record str> {
    let id = record.get("id").and_then(|id| id.as_str());
    id.filter(|id| names(asked, id) || (is_document(asked) && lists(record, asked)))
}

/// The tag `asked` names a hypha by: the one a whole id ends in, and
/// else the word itself. A tag and each id that ends in it come to
/// one word, so what is remembered of a hypha by it is remembered
/// once whichever it was asked by.
#[must_use]
pub fn tag_of(asked: &str) -> &str {
    tag_in(asked).unwrap_or(asked)
}

/// What the node at `node` answers the other end of `between` for
/// the hypha `quest` names and its `document`, asked for `asked_by`,
/// where that end reaches the hypha by `reach`; or why it reaches
/// none. A hypha named by its tag, or by a document's id, is judged
/// by the id the node's index holds it under ([`id_of`]), and one
/// named by the id it had before it was renamed here by the id it
/// was given; the node is asked by that id. A view's word is
/// `viewed`, and goes to the node unjudged under the word it was
/// asked by.
///
/// # Errors
///
/// When the node gave no answer.
pub(super) fn read(
    reach: &Reach,
    (node, places, between): (&Path, &Places, &Between),
    (quest, document, asked_by): (String, Option<String>, Option<AskedBy>),
    viewed: bool,
) -> io::Result<Result<Reply, Unreached>> {
    let (quest, kept) = if viewed {
        (quest, None)
    } else if is_tag_or_document(&quest) {
        id_of(node, quest, asked_by.clone())?
    } else {
        (places.goes_by(quest), None)
    };
    if !viewed && let Err(unreached) = reach.judge(node, places, between, &quest)? {
        // A tag left a tag is judged as a hypha held nowhere here,
        // and is said so only to a session read as here: that one
        // is told what the node said of the tag, where it said more.
        return Ok(match (unreached, kept) {
            (Unreached::KeptHome, Some(why)) => Ok(Err(why)),
            (unreached, _) => Err(unreached),
        });
    }
    let ask = Request::Hypha(crate::wire::HyphaAsked {
        quest,
        document,
        asked_by,
    });
    Client::connect_within(node, NODE_WITHIN)?.ask(&ask).map(Ok)
}

/// The whole id of the hypha `tag`, a tag or a document's id, names
/// in the index of the node at `node`, asked as a record alone for
/// `asked_by`; or `tag` as it was, where the node answers no one
/// hypha whose id ends in it or whose record names it,
/// with the node's refusal where that says more than one does
/// ([`SAME_TAG`]) or says to ask again. A node from before a tag
/// holds none by one and refuses it.
fn id_of(
    node: &Path,
    tag: String,
    asked_by: Option<AskedBy>,
) -> io::Result<(String, Option<String>)> {
    let ask = Request::Hypha(crate::wire::HyphaAsked {
        quest: tag.clone(),
        document: None,
        asked_by,
    });
    let said = Client::connect_within(node, NODE_WITHIN)?.ask(&ask)?;
    Ok(match said {
        // Only a whole id is judged by: a folder named as a tag is
        // shaped is no hypha a mark here is kept of.
        Ok(Response::Hypha(held)) => match id_answered(&tag, &held.record) {
            Some(id) if is_quest(id) => (id.to_owned(), None),
            _ => (tag, None),
        },
        Err(why) if why.contains(SAME_TAG) || why.ends_with("ask again") => (tag, Some(why)),
        _ => (tag, None),
    })
}
