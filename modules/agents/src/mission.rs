//! What a session is for, as its record says it: its mission's purpose,
//! the one line its cell or its starter wrote of why it exists.
//!
//! A row noted what its session works on, which is its quest's summary,
//! the same words on every session of the quest, written when the quest
//! began. Since 12 December 2026 a session may say a mission, and the
//! node judges it and lists it on the session's record (mycelium's
//! protocol, The Socket): one line of 240 bytes at most with nothing in
//! it that hides or turns a line. So a row and a drawer say that line
//! where there is one, as the portal's preview does on its row named
//! `for`, and what the quest is about where there is none.
//!
//! Only the record's own `mission` is read, never its presence's, which
//! is the session's writing before the node judged it and may hold
//! anything.

use crate::session::Session;

/// The purpose of `session`'s mission on one line, or "" where its
/// record says no mission. The node has judged the line already; it is
/// spaced again here as the kit holds any words from outside to one
/// line, so a break or a mark that hides or turns a line never bends a
/// row, whatever node listed it. Its length is the node's alone to
/// hold, as what a quest is about has none here either.
pub fn purpose(session: Session) -> String {
    let said = session
        .0
        .pointer("/mission/purpose")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    terminal_kit::layout::spaced(said)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_records_mission_says_what_its_session_is_for() {
        let record = json!({"mission": {"purpose": "Keep the \u{202e}reef  whole,\nreach by reach",
            "end": {"standing": "keeper"}, "by": "cell",
            "at": "2026-12-12T15:56:00.000Z", "changes": 0}});
        assert_eq!(
            purpose(Session(&record)),
            "Keep the reef whole, reach by reach"
        );
    }

    /// A presence's own `mission` is the unjudged word, so it is never
    /// read; nor is a record's mission that is no object with a line.
    #[test]
    fn nothing_but_the_records_own_line_is_a_purpose() {
        for record in [
            json!({}),
            json!({"mission": null}),
            json!({"mission": "Keep the reef"}),
            json!({"mission": {"purpose": 7}}),
            json!({"mission": {"purpose": " \n \u{200b} "}}),
            json!({"presence": {"mission": {"purpose": "Keep the reef"}}}),
        ] {
            assert_eq!(purpose(Session(&record)), "", "{record}");
        }
    }
}
