//! What crosses a link of its node's answer to a quest's ask: only a
//! view for a view's word, and that whole, nothing of a kind this
//! build doesn't know, and no line longer than a link writes.

use super::{MOST_WRITTEN, Went};
use crate::wire::{Document, Kept, Response};

/// The node's `response` to a quest's ask as `here`'s link writes it
/// to the other end, or why it doesn't cross and how the log says it
/// went. `viewed` is whether a view's word was asked.
pub(super) fn crossing(
    here: &str,
    response: Response,
    viewed: bool,
) -> Result<Response, (String, Went)> {
    let document = match &response {
        Response::Hypha(hypha) => hypha.document.as_ref(),
        _ => None,
    };
    // A kind from a later build is read as none this one knows, and
    // written on as that it would end the link of an end from before
    // that reading: it crosses under no name.
    if matches!(document, Some(Document::Otherwise)) {
        return Err((
            format!("{here}'s node answered what {here}'s link is too old to read"),
            Went::Gone("what it said is of a kind this link doesn't read".to_owned()),
        ));
    }
    // No mark was asked whether the end reaches the quest a view is
    // asked of, so only a view crosses for one: never a document's
    // words, nor a record alone or beside why a document is kept,
    // which is how a node from before the view answers its word of a
    // quest kept home, naming its documents. No second ask mends a
    // node's build, so none is asked for.
    if viewed && !matches!(document, Some(Document::Open(_))) {
        return Err((
            format!(
                "{here}'s node gave no view of the quest, as one of a build from before the \
                 view gives none"
            ),
            Went::Gone("what it said is no view of a quest".to_owned()),
        ));
    }
    match written(response) {
        // A view too long to write is kept as a document is, which
        // is no view: it crosses as no record beside that.
        Ok(Response::Hypha(hypha))
            if viewed && !matches!(hypha.document, Some(Document::Open(_))) =>
        {
            Err((LONG_VIEW.to_owned(), Went::Long))
        }
        Ok(response) => Ok(response),
        Err(why) => Err((why, Went::Long)),
    }
}

/// The node's `response` as a link writes it: one written past
/// [`MOST_WRITTEN`] keeps its document, as one too long, and one past
/// it still is refused.
fn written(response: Response) -> Result<Response, String> {
    let fits = |response: &Response| {
        serde_json::to_vec(response).is_ok_and(|line| line.len() <= MOST_WRITTEN)
    };
    match response {
        response if fits(&response) => Ok(response),
        Response::Hypha(mut hypha) if hypha.document.is_some() => {
            hypha.document = Some(Document::Kept(Kept::Long));
            Some(Response::Hypha(hypha))
                .filter(fits)
                .ok_or_else(|| LONG.to_owned())
        }
        _ => Err(LONG.to_owned()),
    }
}

/// What an answer too long to cross, even with its document kept, is
/// refused with.
const LONG: &str = "the quest's record is past what a link answers in one line";

/// What a view too long to cross is refused with.
const LONG_VIEW: &str = "the quest's view is past what a link answers in one line";
