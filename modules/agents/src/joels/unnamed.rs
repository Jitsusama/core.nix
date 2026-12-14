//! The journal's lines for a to-do a session on another machine says now
//! whose `of`, who says it, can't be read as a session: an address of an
//! address's shape, a slash and pi's id (`sayer_id`). The to-do daemon
//! writes an id it finds odd as none and an address out of the shape as
//! empty, so such a to-do counts for other sessions than the one that
//! said it, or for none, and nothing anywhere said so (a council,
//! 2026-12-14). Each line says which half went unread and what the to-do
//! counts for as it stands, since the first such line said "no session
//! reads as waiting" also where its sayer's quest still counted every
//! session with it loaded (a later council, that day).

use std::collections::HashSet;

use serde_json::Value;

use super::quest_of;
use crate::address::{shaped, spelt_to};

/// The most sayers nobody could name that are said, so records
/// rewritten over and over can't fill the journal.
pub(super) const UNNAMED_MOST: usize = 16;

/// The most of a record's `of`, or of the quest it names, a line shows:
/// an address, a slash and pi's id for a session, a UUID's 36
/// characters.
const OF_MOST: usize = 52;

/// The most of a record's key a line shows.
const KEY_MOST: usize = 64;

/// What of a record's `of` went unread, as a line says it: none that is
/// text, an address before the slash out of an address's shape, or no
/// session after one in it.
fn unread(of: Option<&str>) -> String {
    let Some(of) = of else {
        return "gives no sayer that is text".to_owned();
    };
    let sayer = spelt_to(of, OF_MOST);
    if shaped(of.split('/').next().unwrap_or_default()) {
        format!("gives its sayer as {sayer}, which has no session after its address")
    } else {
        format!("gives its sayer as {sayer}, whose address has no address's shape")
    }
}

/// What a record whose sayer names no session counts for, as a line
/// says it: each session with its quest loaded where its sayer keeps
/// that quest (`quest_of`), and otherwise none.
fn counts(record: &Value) -> String {
    quest_of(record).map_or_else(
        || {
            "so it counts for no session, as what was read of its sayer keeps no quest it names"
                .to_owned()
        },
        |quest| {
            let quest = spelt_to(quest, OF_MOST);
            format!("so it counts for each session with {quest} loaded and not for its sayer alone")
        },
    )
}

/// The lines the journal is given for a to-do said elsewhere now whose
/// `of` names no session, given those `said` before: one, once for each
/// such `of` whole, the first `UNNAMED_MOST` of them, with the record's
/// key where it bears one, so the to-do can be found; and after the
/// last that will be said, a line saying so, since a journal gone quiet
/// read the same as nothing being wrong. The `of`, the quest and the key
/// are spelt as address.rs spells a session's own word (`spelt_to`).
pub(super) fn unnamed_lines(said: &mut HashSet<String>, record: &Value) -> Vec<String> {
    let of = record.get("of").and_then(Value::as_str);
    let whose = of.map_or_else(|| "no text".to_owned(), |of| format!("of {of}"));
    if said.len() >= UNNAMED_MOST || !said.insert(whose) {
        return Vec::new();
    }
    let key = record
        .get("key")
        .and_then(Value::as_str)
        .map_or_else(String::new, |key| {
            format!(" (key {})", spelt_to(key, KEY_MOST))
        });
    let line = format!(
        "agents: a to-do said on another machine{key} {}, {}",
        unread(of),
        counts(record)
    );
    let ends = format!(
        "agents: that's the last such sayer said: {UNNAMED_MOST} are, and any more go unsaid \
         until this daemon starts again"
    );
    if said.len() == UNNAMED_MOST {
        vec![line, ends]
    } else {
        vec![line]
    }
}

#[cfg(test)]
mod tests;
