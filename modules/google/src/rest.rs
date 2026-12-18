//! The rest of the unread inbox: the mail Gmail didn't mark important,
//! which the launcher never lists and a cell sensing one sort of the
//! mail still wants. A meeting's notes, a list's mail and a program's
//! are seldom marked important, so a part of the inbox read only from
//! what wants Joel (mail.rs) would be near empty for the very sorts a
//! cell asks a part for.
//!
//! It is held only while it is wanted. What senses the mail says so
//! each round a cell wants a part (`{"rest": {}}`, ask.rs), the watch
//! then asks Gmail for it with each look (watch/rest.rs), and once
//! nothing has said so for [`LASTS`] it is let go and Gmail asked for
//! it no more: the reach grows to what a cell needs and shrinks when
//! none does.
//!
//! Of each piece only what tells its sort and its conversation is
//! served ([`told`]): nothing a person wrote.

use serde_json::{Map, Value};

use crate::mail::Mail;

/// Gmail's search for it: unread, in the inbox and not marked
/// important, so no piece is both this and mail that wants Joel.
pub const WANTS: &str = "in:inbox is:unread -is:important";

/// The most held, the newest: each is asked for whole once, and an
/// inbox left unread for years would else be asked for whole too.
pub const MOST: usize = 50;

/// How long it stays wanted after it was last said to be, in
/// milliseconds: three of the rounds its reader says it in, so one
/// round late or lost lets nothing go.
pub const LASTS: i64 = 3 * 60 * 1000;

/// Whether what was last said wanted at `asked` still is at `now`,
/// both in milliseconds.
#[must_use]
pub fn wanted(asked: i64, now: i64) -> bool {
    now - asked <= LASTS
}

/// The fields of a piece its record serves, each as the mail's own
/// record names it.
const TELLS: [&str; 5] = ["id", "page", "at", "address", "sort"];

/// What a record says of `mail`, one of the rest: its id, its
/// conversation's page, when it came, the address it came from, which
/// a machine may name as sending a meeting's notes, and its sort.
#[must_use]
pub fn told(mail: &Mail) -> Value {
    let whole = serde_json::to_value(mail).unwrap_or(Value::Null);
    let told: Map<String, Value> = TELLS
        .iter()
        .filter_map(|field| Some(((*field).to_owned(), whole.get(field)?.clone())))
        .collect();
    Value::Object(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_wanted_three_rounds_and_no_longer() {
        assert!(wanted(1_000, 1_000), "as it is said");
        assert!(wanted(1_000, 1_000 + LASTS), "three rounds on");
        assert!(!wanted(1_000, 1_001 + LASTS), "a moment past them");
    }

    #[test]
    fn a_record_tells_a_piece_s_sort_and_conversation_and_no_word_of_it() {
        let mail = Mail {
            id: "m1".into(),
            from: "planted sender".into(),
            address: "notes@planted.example".into(),
            to: "planted reader".into(),
            cc: String::new(),
            others: vec!["other@planted.example".into()],
            subject: "planted subject".into(),
            sort: crate::sorted::Sort::Direct,
            invitation: None,
            sent: false,
            went: Vec::new(),
            at: 7,
            page: "https://mail.google.com/mail/u/0/#inbox/t1".into(),
            body: "planted words".into(),
            attachments: Vec::new(),
            done: None,
        };
        let told = told(&mail);
        assert_eq!(
            told,
            serde_json::json!({
                "id": "m1", "page": "https://mail.google.com/mail/u/0/#inbox/t1", "at": 7,
                "address": "notes@planted.example", "sort": "direct",
            })
        );
    }
}
