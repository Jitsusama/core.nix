//! What a node is asked for of a far record, read from its newest.
//! A log runs to tens of megabytes, nearly all of it what a tool
//! printed and the model thought, which a page of the record
//! never showed, and it was said from its first entry: he waited on
//! all of that before he read where the session is (Joel, 2026-12-11:
//! "more recent first is what I would want, and I would want to be
//! able to engage with it right away").
//!
//! So the record is asked for lean, each entry without what a page
//! never showed, and from its end: the last few hundred entries
//! first, then all the log holds before them in one ask, once whoever
//! shows the talk asks for it (`whole`). A session's own buffer draws what
//! the model thought and where a picture stood, and a lean entry
//! keeps both since the harness of 2026-12-14: a thought's words
//! alone, and of a picture its kind, never its bytes. A machine
//! whose harness is from before that says neither, and nothing in
//! its answer tells that from a turn that held none.
//!
//! The reader's answer says where what it said begins (`first`)
//! and whether the log holds any entry before that (`earlier`). A
//! node from before those words drops them from the ask and says
//! the whole log, which is told by an answer that names no `first`.

use serde_json::{Value, json};

use super::wire::Wire;

/// How many of a record's newest entries are asked for first: a few
/// screens of the talk's end, which a node says in one piece.
pub(super) const NEWEST: usize = 300;

/// What an ask is for.
pub(super) enum Wants {
    /// The record's newest entries, asked for before all else.
    Newest,
    /// What the record gained after the last entry read: all of it,
    /// where none was.
    Gained,
    /// The log from its first entry, for the talk before the
    /// newest read: on after this entry, where an answer was cut.
    Rest(Option<String>),
    /// One entry, whole: the one written before this entry, or
    /// the record's newest where none is named (`one`).
    One(Option<String>),
}

impl Wants {
    /// Whether what is asked for carries the record on, so the
    /// next ask is for what it gained after that. Its newest and
    /// what it gains do; the talk before, and one entry said
    /// again, are older than the newest read.
    pub(super) fn carries(&self) -> bool {
        matches!(self, Self::Newest | Self::Gained)
    }
}

impl Wire {
    /// What the node is asked for `wants`. Lean entries are asked
    /// for of a reader not yet asked, and of one that has answered
    /// such an ask.
    pub(super) fn ask(&self, wants: &Wants) -> Value {
        let mut ask = json!({"session": self.session});
        match wants {
            Wants::Newest => {
                ask["lean"] = json!(true);
                ask["last"] = json!(NEWEST);
            }
            Wants::Rest(after) => {
                ask["lean"] = json!(true);
                if let Some(after) = after {
                    ask["after"] = json!(after);
                }
            }
            Wants::One(before) => {
                ask["last"] = json!(1);
                if let Some(before) = before {
                    ask["before"] = json!(before);
                }
            }
            Wants::Gained => {
                if self.lean {
                    ask["lean"] = json!(true);
                }
                if let Some(after) = &self.last {
                    ask["after"] = json!(after);
                }
            }
        }
        json!({ "Entries": ask })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use serde_json::json;

    use super::*;
    use crate::record::far::tests::{ENDED, Node, entering, entry, out, read};
    use crate::record::talk::Before;
    use crate::wrote::typed;

    /// Where a reader that knows the words is caught up to: the
    /// entry what it said begins at, and whether any is before it.
    pub(in crate::record::far) fn caught(first: &str, earlier: bool) -> String {
        let caught = json!({"type": "caught-up", "first": first, "earlier": earlier});
        format!("{caught}\n")
    }

    /// An answer that says `lines` and ends.
    pub(in crate::record::far) fn answer(lines: &[String]) -> Vec<String> {
        vec![entering(), out(&lines.concat()), ENDED.to_owned()]
    }

    #[test]
    fn a_newest_stretch_is_told_from_a_whole_log_where_the_answer_ends_and_by_no_first_line() {
        let line = |said: Value| format!("{said}\n");
        let header = line(json!({"type": "header", "header": {"type": "session"}}));
        let paged = line(json!({"type": "page", "last": NEWEST, "lean": true}));
        let ended = line(json!({"type": "caught-up", "last": "e2"}));
        let two = entry(&typed("e2", "Two"));
        // A reader says its log's header first whether it gives its
        // newest or the whole log, and only a later one says before
        // it that its newest follow: where it is caught up to says
        // which it gave, at every reader's age.
        let answers = [
            (vec![header.clone(), two.clone(), caught("e2", true)], true),
            (
                vec![paged, header.clone(), two.clone(), caught("e2", true)],
                true,
            ),
            (vec![header, two, ended], false),
        ];
        for (at, (lines, owed)) in answers.into_iter().enumerate() {
            let node = Node::of(&format!("talk-afar-told-{at}"), vec![answer(&lines)]);
            let (_, newest) = read(&node).expect("the node says the talk");
            let before = if owed { Before::More } else { Before::Nothing };
            assert_eq!(newest.before, before, "answer {at}: what is before it");
            assert_eq!(newest.entries.len(), 1, "answer {at}: its one entry");
        }
    }
}
