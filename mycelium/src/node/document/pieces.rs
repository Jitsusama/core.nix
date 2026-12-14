//! A document too long for one answer, sent a piece an ask. The node
//! keeps nothing between asks: each ask reads the document whole and
//! judges it whole on the terms every document is sent on, and the
//! piece asked for is cut out of what was judged, so no piece is of a
//! text that would not be sent whole. A piece past the first is asked
//! with the hash the first gave, and a text that hashes otherwise by
//! then is sent no piece of: half of one text and half of another
//! read as a whole one.

use std::path::Path;

use serde_json::Value;

use super::{MOST_SENT, Missing, Sent, Text, marked_home, named_in, opened, text_within};
use crate::wire::Piece;

/// The most bytes of a document that is sent in pieces: 4 MiB, some
/// four times the longest plan and the longest attachment that is text
/// in the stores measured, and little enough that the pieces of one
/// read cost the node seventeen reads of it at the most.
pub(super) const MOST_WHOLE: u64 = 4 * 1024 * 1024;

/// Where a piece is asked to begin, in bytes into the text, and the
/// hash its asker says the whole text had when its first piece came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct At {
    /// How many bytes into the text the piece begins.
    pub(super) begins: u64,
    /// The hash the first piece gave; none where this asks the first.
    pub(super) hash: Option<String>,
}

/// Why no piece of a text is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Unsent {
    /// The text hashes otherwise than its asker says its first piece
    /// did, or is short enough by now to be sent whole.
    Written,
    /// A piece past the first is asked with no hash.
    Unhashed,
    /// The piece is asked to begin past the text's end, or inside a
    /// letter: at this many bytes in.
    Nowhere(u64),
}

impl Unsent {
    /// Why, as the asker is told it of the document `name` of the quest
    /// `quest`, both of which this node holds; the ask that begins the
    /// read again is said after it.
    pub(super) fn of(self, quest: &str, name: &str) -> String {
        match self {
            Self::Written => format!(
                "{name} of {quest} was written since its first piece was read, so no piece of \
                 the older text is sent"
            ),
            Self::Unhashed => format!(
                "a piece of {name} of {quest} past its first is asked with the `hash` its first \
                 piece gave, and this ask says none, so no piece is sent"
            ),
            Self::Nowhere(begins) => {
                format!("no piece of {name} of {quest} begins at byte {begins}, so none is sent")
            }
        }
    }

    /// Why, in the log's words, which name nothing.
    pub(super) fn logged(self) -> String {
        match self {
            Self::Written => "it was written since its first piece was read".to_owned(),
            Self::Unhashed => "the ask, past its first piece, said no hash".to_owned(),
            Self::Nowhere(begins) => format!("no piece of it begins at byte {begins}"),
        }
    }
}

impl At {
    /// Whether this asks the first piece as a read's first ask does:
    /// from the text's start, with no hash to hold it to.
    fn is_first(&self) -> bool {
        self.begins == 0 && self.hash.is_none()
    }
}

/// The piece at `at` of the document `name` of the quest `quest` in
/// `store`, whose hypha the index held as `record`: found, opened and
/// judged as a document asked for whole is ([`super::sent`]), read to
/// [`MOST_WHOLE`] at the most, and then the piece of it, beside the
/// record where it is the first. A document short enough for one
/// answer is sent whole where its first piece is asked, and no piece
/// of it otherwise, since its reader holds pieces of a longer text.
pub(super) fn sent(
    store: &Path,
    record: Option<Value>,
    quest: &str,
    name: &str,
    at: &At,
) -> Result<Sent, Missing> {
    let (folder, readme) = opened(store, quest)?;
    let record = record.ok_or(Missing::Index)?;
    if marked_home(readme)? {
        return Ok(Sent::Home(record));
    }
    named_in(&record, name)?;
    let text = match text_within(&folder, name, MOST_WHOLE)? {
        Text::Said(text) => text,
        Text::Long => return Ok(Sent::Long(record)),
        Text::Token(shape) => return Ok(Sent::Token(record, shape)),
    };
    if u64::try_from(text.len()).is_ok_and(|long| long <= MOST_SENT) {
        return if at.is_first() {
            Ok(Sent::Whole(record, text))
        } else {
            Err(Missing::Piece(Unsent::Written))
        };
    }
    let piece = piece(&text, at).map_err(Missing::Piece)?;
    let beside = if at.begins == 0 { record } else { Value::Null };
    Ok(Sent::Piece(beside, piece))
}

/// The hash of `text` whole, as a piece says it and its asker says it
/// back: no time, and nothing that says which of two texts is newer.
pub(super) fn hash_of(text: &str) -> String {
    blake3::hash(text.as_bytes()).to_hex().to_string()
}

/// The piece of `text` asked for at `at`: the text from where it
/// begins, as much as writes in [`MOST_SENT`] bytes ([`fits`]), with
/// how long the text is whole and its hash.
pub(super) fn piece(text: &str, at: &At) -> Result<Piece, Unsent> {
    let hash = hash_of(text);
    if at.hash.as_deref().is_some_and(|said| said != hash) {
        return Err(Unsent::Written);
    }
    if at.begins > 0 && at.hash.is_none() {
        return Err(Unsent::Unhashed);
    }
    let begins = usize::try_from(at.begins)
        .ok()
        .filter(|begins| *begins < text.len() && text.is_char_boundary(*begins))
        .ok_or(Unsent::Nowhere(at.begins))?;
    let rest = &text[begins..];
    let most = usize::try_from(MOST_SENT).unwrap_or(usize::MAX);
    Ok(Piece {
        text: rest[..fits(rest, most)].to_owned(),
        begins: at.begins,
        of: u64::try_from(text.len()).unwrap_or(u64::MAX),
        hash,
    })
}

/// How many bytes of `rest`, from its start, a piece takes: all of it
/// where it writes as JSON in `most` bytes, and else as many letters
/// as do, ended after the last line's end among them where there is
/// one, so a reader of pieces as they come sees whole lines. A line
/// longer than a piece is cut between two letters.
fn fits(rest: &str, most: usize) -> usize {
    let (mut written, mut line) = (0_usize, None);
    for (at, letter) in rest.char_indices() {
        written += written_as(letter);
        if written > most {
            return line.unwrap_or(at);
        }
        if letter == '\n' {
            line = Some(at + 1);
        }
    }
    rest.len()
}

/// How many bytes `letter` is written as in a string of JSON, as this
/// crate writes one: a quote, a backslash and the controls with a
/// short escape as two, any other control as six, and every other
/// letter as itself.
const fn written_as(letter: char) -> usize {
    match letter {
        '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
        '\0'..='\u{1f}' => 6,
        _ => letter.len_utf8(),
    }
}
