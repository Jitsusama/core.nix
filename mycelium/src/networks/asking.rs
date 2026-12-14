//! What a session's cell says of what it asks its person: the one line
//! it asks in, and the whole text where its want says more.
//!
//! A want is a stranger's words, so the whole text is cleaned and held
//! to its bound here, where every cell is made.

use serde::Serialize;
use serde_json::Value;

/// The most characters of a cell's `asked`: what the harness sends, and
/// its own mark where it cut besides.
pub const ASKED_MOST: usize = 4096;

/// What a cut [`asked_whole`] makes ends in, so it reads as cut.
const ASKED_CUT: &str = " [...]";

/// What a session's cell says it asks its person. Each is held as a
/// boxed slice, in less than the two strings they were, since ten
/// thousand cells are held at once and few ask.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Asking {
    /// What a session asks its person, in its own words. A cell's
    /// `doing` carries the same words for a session that asks, as the
    /// line a person reads; this is the ask alone, for a reader that
    /// draws it apart, so keep both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asks: Option<Box<str>>,
    /// The whole text a session asks its person in, where its want says
    /// more than `asks`' one line: its paragraphs and lines kept, at most
    /// [`ASKED_MOST`] characters, so a reader can show the question whole.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<Box<str>>,
}

impl Asking {
    /// What `session`'s record says it asks.
    pub(super) fn of(session: &Value) -> Self {
        let wants = &session["wants"];
        Self {
            asks: wants["said"].as_str().map(Box::from),
            asked: (wants["asked"].as_str())
                .and_then(asked_whole)
                .map(String::into_boxed_str),
        }
    }
}

/// A want's whole question as a cell carries it: its lines and
/// paragraphs kept, each line or paragraph separator a line's end, a
/// carriage return gone, every other control character a space and each
/// mark turning text's direction gone, so it draws as lines of its own
/// and steers no terminal. Past [`ASKED_MOST`] characters it is cut,
/// ending in [`ASKED_CUT`]. None where nothing is left to read.
fn asked_whole(asked: &str) -> Option<String> {
    let kept: String = asked
        .chars()
        .filter(|each| *each != '\r' && !crate::forage::turns_direction(*each))
        .map(|each| match each {
            '\n' | '\u{2028}' | '\u{2029}' => '\n',
            each if each.is_control() => ' ',
            each => each,
        })
        .collect();
    let kept = kept.trim();
    if kept.is_empty() {
        return None;
    }
    if kept.chars().count() <= ASKED_MOST {
        return Some(kept.to_owned());
    }
    let fits = ASKED_MOST - ASKED_CUT.chars().count();
    let cut: String = kept.chars().take(fits).collect();
    Some(format!("{}{ASKED_CUT}", cut.trim_end()))
}
