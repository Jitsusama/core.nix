//! What a session writes now, before its log holds it.
//!
//! A session's log gains what its model wrote only once the whole
//! message is written, so a record that follows the log stood
//! still through a long reply and then gained all of it at once.
//! The reader that follows a log for a node (the harness's
//! `scripts/pi-record.ts`) says the message so far beside the
//! entries, as a line of its own type, whole each time:
//!
//! ```json
//! {"type":"writing","at":"2026-12-18T19:02:37Z","text":"So far"}
//! {"type":"writing","at":"2026-12-18T19:02:41Z","gone":true}
//! ```
//!
//! The first is the message as far as it is written, and takes the
//! place of what was said before it. The second says it is written
//! no more: its entry is in the log, its run ended or what held it
//! went stale. A reader from before the word says neither, and the
//! record is then as it was, whole messages as the log gains them.
//! A line of another shape is none of these, and is passed over as
//! any line that is no entry is.

use serde_json::Value;

/// The type the reader gives the line that says it.
const TYPE: &str = "writing";

/// What a reader says of the message its session writes now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Writing {
    /// The model's words so far, as its entry will hold them.
    SoFar(String),
    /// It is written no more.
    Gone,
}

impl Writing {
    /// What `said`, a line of the reader's, says its session
    /// writes: none for a line that says neither the message so
    /// far nor that it is gone.
    pub(in crate::record) fn said(said: &Value) -> Option<Self> {
        if said["type"] != TYPE {
            return None;
        }
        if said["gone"] == true {
            return Some(Self::Gone);
        }
        let text = said["text"].as_str()?.to_owned();
        Some(Self::SoFar(text))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_line_of_the_reader_s_says_the_message_so_far_or_that_it_is_gone() {
        let said = |line: Value| Writing::said(&line);
        let so_far = json!({"type": "writing", "at": "2026-12-18T19:02:37Z", "text": "So far"});
        let text = "So far".to_owned();
        assert_eq!(said(so_far), Some(Writing::SoFar(text)), "so far");
        let gone = json!({"type": "writing", "at": "2026-12-18T19:02:41Z", "gone": true});
        assert_eq!(said(gone), Some(Writing::Gone), "gone");
        let both = json!({"type": "writing", "text": "So far", "gone": true});
        assert_eq!(
            said(both),
            Some(Writing::Gone),
            "gone, whatever else it says"
        );
    }

    #[test]
    fn a_line_that_is_an_entry_or_says_no_text_is_none_of_what_is_written() {
        let said = |line: Value| Writing::said(&line);
        let entry = json!({"type": "entry", "entry": {"id": "e1", "text": "So far"}});
        assert_eq!(said(entry), None, "an entry");
        assert_eq!(said(json!({"type": "caught-up"})), None, "caught up");
        assert_eq!(said(json!({"type": "writing"})), None, "no text");
        let number = json!({"type": "writing", "text": 4});
        assert_eq!(said(number), None, "a text that is none");
        let kept = json!({"type": "writing", "gone": false, "text": "On"});
        let text = "On".to_owned();
        assert_eq!(said(kept), Some(Writing::SoFar(text)), "not gone");
    }
}
