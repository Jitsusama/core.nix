//! Which sort a piece of mail is, told from its headers alone: one a
//! writer sent to Joel, one that came by a mailing list, one a program
//! sent, or a meeting's notes sent after it. A cell that works on one
//! sort of mail senses that part of the inbox and is told of no other
//! (sense/mail.rs), so mail a program sent wakes no cell that answers
//! people.
//!
//! It is read off what a sender's mail program says of the piece, never
//! off a word a person wrote: a list's own header names the list, a
//! program says its mail was made by itself or sent in bulk or says
//! how to be sent no more of it, and a sender that takes no reply says
//! so in the name before its `@`. A
//! meeting's notes are told by who sent them, which only a machine
//! knows of its own account, so that sort is given by what senses the
//! mail from the addresses the machine names (sense/mail.rs), not here.

use serde::{Deserialize, Serialize};

/// Which sort a piece of mail is: a meeting's notes before a list's,
/// a list's before a program's, and otherwise one a writer sent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    /// One writer sent it to him.
    #[default]
    Direct,
    /// It came by a mailing list.
    List,
    /// A program sent it.
    Notice,
    /// A meeting's notes, sent after it.
    Summary,
}

/// What a sender that takes no reply says anywhere in its name before
/// its `@`, once the marks between that name's words are taken out,
/// so `comments-noreply` and `do_not_reply` both say it.
const UNANSWERED: &[&str] = &["noreply", "donotreply", "mailerdaemon"];

/// What a program calls itself as one whole word of that name.
const PROGRAMS: &[&str] = &[
    "notification",
    "notifications",
    "postmaster",
    "bounce",
    "bounces",
];

/// The marks between the words of a name before its `@`.
const MARKS: [char; 4] = ['+', '.', '-', '_'];

impl Sort {
    /// Each sort, in the order a unit's part lists them.
    pub const ALL: [Sort; 4] = [Sort::Direct, Sort::List, Sort::Notice, Sort::Summary];

    /// The word a record and a unit say it as.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::List => "list",
            Self::Notice => "notice",
            Self::Summary => "summary",
        }
    }

    /// The sort `word` names, or none where it names none.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sort| sort.word() == word)
    }

    /// The sort of a piece whose header `name` reads as `header(name)`,
    /// empty where it has none: a list's where it names its list, a
    /// program's where it says it was made by one, sent in bulk or
    /// how to be sent no more of it, or its sender takes no reply,
    /// and otherwise a writer's own.
    pub fn of<'a>(header: impl Fn(&str) -> &'a str) -> Self {
        if !header("List-Id").trim().is_empty() {
            return Self::List;
        }
        let made = header("Auto-Submitted").trim().to_ascii_lowercase();
        let rank = header("Precedence").trim().to_ascii_lowercase();
        if (!made.is_empty() && made != "no")
            || matches!(rank.as_str(), "bulk" | "junk" | "list")
            || !header("List-Unsubscribe").trim().is_empty()
            || unanswered(&crate::mail::address(header("From")))
        {
            return Self::Notice;
        }
        Self::Direct
    }
}

/// Whether `address` is one a program sends from and reads nothing at:
/// its name before the `@` says one of [`UNANSWERED`] anywhere, its
/// marks taken out, or holds one of [`PROGRAMS`] as a whole word
/// between them.
fn unanswered(address: &str) -> bool {
    let Some((name, _)) = address.rsplit_once('@') else {
        return false;
    };
    let name = name.to_ascii_lowercase();
    let plain = name.replace(MARKS, "");
    UNANSWERED.iter().any(|word| plain.contains(word))
        || name.split(MARKS).any(|word| PROGRAMS.contains(&word))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sort of a piece holding `headers`, each a name and what it
    /// reads as.
    fn sort(headers: &[(&str, &str)]) -> Sort {
        Sort::of(|name| {
            headers
                .iter()
                .find(|(named, _)| named.eq_ignore_ascii_case(name))
                .map_or("", |(_, value)| value)
        })
    }

    #[test]
    fn mail_a_writer_sent_is_direct() {
        assert_eq!(sort(&[("From", "Ada <ada@example.com>")]), Sort::Direct);
        assert_eq!(sort(&[]), Sort::Direct, "a piece that says nothing");
        assert_eq!(
            sort(&[("From", "ada@example.com"), ("Auto-Submitted", "no")]),
            Sort::Direct,
            "a program that says a person made it"
        );
        assert_eq!(
            sort(&[("From", "Bouncer <bouncer@example.com>")]),
            Sort::Direct,
            "a name that only opens as a program's does"
        );
    }

    #[test]
    fn mail_that_names_its_list_came_by_one() {
        let listed = ("List-Id", "Planted <planted.example.com>");
        assert_eq!(sort(&[listed]), Sort::List);
        assert_eq!(
            sort(&[
                listed,
                ("Precedence", "bulk"),
                ("From", "noreply@x.example")
            ]),
            Sort::List,
            "a list's before a program's"
        );
        assert_eq!(sort(&[("List-Id", "  ")]), Sort::Direct, "an empty name");
    }

    #[test]
    fn mail_a_program_sent_is_a_notice() {
        assert_eq!(sort(&[("Auto-Submitted", "auto-generated")]), Sort::Notice);
        assert_eq!(sort(&[("Precedence", " Bulk ")]), Sort::Notice);
        assert_eq!(sort(&[("Precedence", "list")]), Sort::Notice);
        assert_eq!(
            sort(&[("List-Unsubscribe", "<mailto:off@planted.example>")]),
            Sort::Notice,
            "one that says how to be sent no more"
        );
        for from in [
            "noreply@example.com",
            "Planted <No-Reply@example.com>",
            "notifications+abc@example.com",
            "do-not-reply.planted@example.com",
            "MAILER-DAEMON@example.com",
            "comments-noreply@example.com",
            "planted-notification@example.com",
        ] {
            assert_eq!(sort(&[("From", from)]), Sort::Notice, "{from}");
        }
    }

    #[test]
    fn a_sort_is_said_and_read_back_by_its_word() {
        for each in Sort::ALL {
            assert_eq!(Sort::named(each.word()), Some(each));
            let said = serde_json::to_value(each).expect("a sort is said");
            assert_eq!(said, each.word());
        }
        assert_eq!(Sort::named("planted"), None);
    }
}
