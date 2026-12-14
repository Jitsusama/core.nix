//! What a row of a cut is a row of, where that's one session, machine or
//! repository, so the launcher can open the thing itself from its row;
//! and how a session and a machine are named in a row.

use super::Cut;
use crate::config::{ELSEWHERE, NO_MACHINE};
use crate::picture::Picture;
use crate::series::Piece;
use serde::Serialize;

/// The one thing a row of a cut stands for, said on the row under its
/// own name: `session`, `machine` or `repository`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowOf {
    /// A pi session, by its whole id.
    Session(String),
    /// A machine, by the name the watch knows it by: this one's own, or
    /// the name another's logs are brought under.
    Machine(String),
    /// A repository, as the watch names one from where a session ran.
    Repository(String),
}

/// What `piece` is a piece of under `cut`: its session under the session
/// cut, its machine under the machine cut and its repository under the
/// repository cut; none under another cut, or for spend no log here
/// knows, another tool's bill, or work in no repository.
pub(super) fn row_of(picture: &Picture, cut: Cut, piece: &Piece) -> Option<RowOf> {
    let logged = !piece.session.is_empty() && piece.session != ELSEWHERE;
    match cut {
        Cut::Session if logged => Some(RowOf::Session(piece.session.to_string())),
        Cut::Machine => machine_of(picture, piece).map(RowOf::Machine),
        Cut::Repo if !piece.repo.is_empty() => Some(RowOf::Repository(piece.repo.to_string())),
        _ => None,
    }
}

/// A session's id as its rows name it: its first eight characters, cut at
/// a whole character since a brought log can set an id of any text.
pub(super) fn short_session(session: &str) -> &str {
    session
        .char_indices()
        .nth(8)
        .map_or(session, |(at, _)| &session[..at])
}

/// The machine a piece's work was done on, where a log says: another
/// machine by its name, and the rest of pi's this machine's.
fn machine_of(picture: &Picture, piece: &Piece) -> Option<String> {
    if !piece.machine.is_empty() {
        Some(piece.machine.to_string())
    } else if piece.session == ELSEWHERE || piece.tool != "pi" {
        None
    } else {
        Some(picture.machine.clone())
    }
}

/// The machine a piece's work was done on: another machine by its name,
/// pi's spend no log here knows as elsewhere, another tool's as no
/// machine, since its bill doesn't say, and the rest this machine's.
pub(super) fn machine_name(picture: &Picture, piece: &Piece) -> String {
    machine_of(picture, piece).unwrap_or_else(|| {
        if piece.session == ELSEWHERE {
            ELSEWHERE.into()
        } else {
            format!("{}{NO_MACHINE}", piece.tool)
        }
    })
}
