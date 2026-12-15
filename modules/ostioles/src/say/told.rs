//! What the journal is told of a line to say: who asked it, by the
//! kernel's word, of which window, and how it was answered, for
//! whoever reads back how a row came to say what it did.
//!
//! Never the words. They are their asker's to choose, a refused
//! session's among them, and a window's own journal keeps them out the
//! same way (../../portal/src/served/say.rs): what he reads of a line
//! is on the row and in `:messages`, and the journal says only that
//! one was asked. The window named is said only where it reads as a
//! window's key, the kind and a process's number: anything else
//! there is its asker's words as much as the line's are, and is said
//! to be no key and no more.
//!
//! A line that was said is a line of the journal each time, and so is
//! one whose window may yet say it. Refusals are paced by their code,
//! as a show's are, and an asker that couldn't be read apart from
//! those. Each ends on how long the daemon held its ask, as a show's
//! does (../told.rs).

use std::time::Duration;

use serde_json::Value;

use crate::caller::{Asker, NOT_THE_PERSONS, Refused};
use crate::folder;
use crate::interface::WINDOW;
use crate::journal::Journal;
use crate::told::{asked_by, held_for, word};

/// The journal's priority for what went as it should, as syslog
/// numbers it.
const INFO: u8 = 6;

/// Tells `journal` of one line `asked` by `by`, answered as `said` by
/// the window of the process `of`, where one was asked, once the
/// daemon had `held` it so long.
pub fn tell(
    journal: &Journal,
    by: &Asker,
    asked: &Value,
    (said, of): (&Value, Option<u32>),
    held: Duration,
) {
    let line = journalled(by, asked, said, of) + &held_for(held);
    match paced_as(said, by.refused.as_ref(), of) {
        Some(kind) => journal.say(INFO, kind, line),
        None => journal.tell(INFO, &line),
    }
}

/// The kind of line the journal is told of a line to say answered as
/// `said`, which it is paced by, or none where each is said; `why` is
/// why it was refused for who asked, where it was, and `of` the
/// process of the window it was asked of, where one was.
#[must_use]
pub fn paced_as(said: &Value, why: Option<&Refused>, of: Option<u32>) -> Option<&'static str> {
    // A window that was asked and didn't answer, in time or at all,
    // may yet say the line, so its line is said as one that did.
    let may_yet_say = of.is_some() && said["error"]["code"] == "too-slow";
    if said.get("said").is_some() || may_yet_say {
        return None;
    }
    if let Some(Refused::Unread(_) | Refused::Unnamed) = why {
        return Some("a line refused of an asker unread");
    }
    // A window refuses in a code of its own, which is any words it
    // likes: the codes the page names are each a kind, and all others
    // are one.
    Some(match said["error"]["code"].as_str() {
        Some(NOT_THE_PERSONS) => "a line refused as not-the-persons",
        Some("no-window") => "a line refused as no-window",
        Some("bad-words") => "a line refused as bad-words",
        Some("busy") => "a line refused as busy",
        Some("no-answer") => "a line refused as no-answer",
        Some("too-slow") => "a line refused as too-slow",
        Some("unknown-ask") => "a line refused as unknown-ask",
        _ => "a line refused otherwise",
    })
}

/// Whether `named` reads as a window's key, which is its kind and the
/// number of its process.
fn keyed(named: &Value) -> bool {
    let process = |named: &str| {
        let number = named.strip_prefix(WINDOW)?.strip_prefix(':')?;
        folder::process_of(number)
    };
    named.as_str().and_then(process).is_some()
}

/// What the journal is told of one line to say: the window `asked`
/// names, who asked it, as `by` reads, and why it was refused for who
/// asked, where it was, how it was answered, as `said` says, and the
/// process of the window it was asked `of`, where one was. Nothing of
/// the line's words.
#[must_use]
pub fn journalled(by: &Asker, asked: &Value, said: &Value, of: Option<u32>) -> String {
    let named = match &asked["window"] {
        Value::Null => "no window".to_owned(),
        named if keyed(named) => word(named),
        _ => "what is no window's key".to_owned(),
    };
    let who = asked_by(by.caller.as_ref());
    let how = if let Some(said) = said.get("said") {
        format!("said in {}", word(&said["window"]))
    } else if let Some(error) = said.get("error") {
        format!("refused as {}", word(&error["code"]))
    } else {
        "answered neither said nor refused".to_owned()
    };
    // Who asked is said already where the kernel named nobody.
    let since = match &by.refused {
        None | Some(Refused::Unnamed) => String::new(),
        Some(why) => format!(": {}", why.journalled()),
    };
    let of = of.map_or_else(String::new, |of| format!(", asked of process {of}"));
    format!("a line for {named} asked by {who} was {how}{of}{since}")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::caller::Caller;

    /// A line as a launcher asks one, of the window of process 4242.
    fn asked() -> Value {
        json!({"ask": "say", "window": "window:4242", "words": "Reopen brought no cell"})
    }

    /// His launcher, as the kernel names it, refused for `why` where
    /// it is.
    fn launcher(why: Option<Refused>) -> Asker {
        Asker {
            caller: Some(Caller {
                process: 77,
                program: Some("/bin/launcher".to_owned()),
            }),
            refused: why,
        }
    }

    /// An asker the kernel named no process for.
    fn nobody() -> Asker {
        Asker {
            caller: None,
            refused: None,
        }
    }

    /// Why a session's command is refused.
    fn a_session_s() -> Refused {
        Refused::ASessionS {
            asked: 77,
            mark: "PI_BASH_CALL",
            carrier: 77,
        }
    }

    #[test]
    fn a_line_said_names_who_asked_its_window_and_the_process_asked() {
        let said = json!({"said": {"window": "window:4242"}});

        let line = journalled(&launcher(None), &asked(), &said, Some(4242));

        assert_eq!(
            line,
            "a line for \"window:4242\" asked by process 77, \"/bin/launcher\", was said in \
             \"window:4242\", asked of process 4242",
            "what the journal is told of a line that was said"
        );
    }

    #[test]
    fn no_line_of_the_journal_holds_a_line_s_words() {
        let answers = [
            json!({"said": {"window": "window:4242"}}),
            json!({"error": {"code": "bad-words", "message": "say takes one line"}}),
            json!({"error": {"code": "too-slow", "message": "it said nothing"}}),
            json!({"neither": true}),
        ];
        // Its words where a window is named are its asker's as much.
        let in_its_window = json!({"ask": "say", "window": "Reopen brought no cell"});
        for said in &answers {
            for by in [launcher(None), launcher(Some(a_session_s()))] {
                for asked in [&asked(), &in_its_window] {
                    let line = journalled(&by, asked, said, Some(4242));

                    assert!(
                        !line.contains("Reopen") && !line.contains("brought"),
                        "the journal is told words of {asked}, its asker's to choose: {line}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_line_refused_says_its_code_and_why_its_asker_was_refused() {
        let refused = json!({"error": {"code": NOT_THE_PERSONS, "message": "a line is his"}});
        let session = launcher(Some(a_session_s()));

        let line = journalled(&session, &asked(), &refused, None);

        assert!(
            line.starts_with(
                "a line for \"window:4242\" asked by process 77, \"/bin/launcher\", was \
                 refused as \"not-the-persons\": "
            ),
            "who asked, of which window and how it was refused: {line}"
        );
        assert!(
            line.contains("PI_BASH_CALL"),
            "what its asker carries: {line}"
        );
    }

    #[test]
    fn a_line_that_names_no_window_or_what_is_no_key_is_said_so() {
        let refused = json!({"error": {"code": "no-window", "message": "it named none"}});
        let unnamed = json!({"ask": "say", "words": "Reopen brought no cell"});
        let no_keys = [
            json!(4242),
            json!("window:"),
            json!("window:4242 "),
            json!("window:four"),
            json!("session:4242"),
            json!(["window:4242"]),
        ];

        let none = journalled(&nobody(), &unnamed, &refused, None);

        assert_eq!(
            none,
            "a line for no window asked by no process the kernel names was refused as \
             \"no-window\"",
            "a line that named no window"
        );
        for named in no_keys {
            let asked = json!({"ask": "say", "window": named});

            let line = journalled(&nobody(), &asked, &refused, None);

            assert_eq!(
                line,
                "a line for what is no window's key asked by no process the kernel names was \
                 refused as \"no-window\"",
                "a window named as {named}"
            );
        }
    }

    #[test]
    fn every_kind_a_show_and_a_line_are_refused_as_is_paced_apart_at_once() {
        use std::time::Instant;

        use crate::journal::Pace;
        use crate::told::paced_as as a_show_s;

        let coded = |code: &str| json!({"error": {"code": code, "message": "refused"}});
        let unread = Refused::Unread(77);
        let of_a_show = [
            NOT_THE_PERSONS,
            "no-window",
            "bad-address",
            "no-cell",
            "node-silent",
            "too-slow",
            "no-answer",
            "busy",
            "a code of the window's own",
        ];
        let of_a_line = [
            NOT_THE_PERSONS,
            "no-window",
            "bad-words",
            "busy",
            "no-answer",
            "too-slow",
            "unknown-ask",
            "a code of the window's own",
        ];
        let shows = of_a_show
            .iter()
            .map(|code| a_show_s(&coded(code), None, None));
        let lines = of_a_line
            .iter()
            .map(|code| paced_as(&coded(code), None, None));
        let kinds: Vec<&str> = shows
            .chain([a_show_s(&coded(NOT_THE_PERSONS), Some(&unread), None)])
            .chain(lines)
            .chain([paced_as(&coded(NOT_THE_PERSONS), Some(&unread), None)])
            .flatten()
            .collect();
        let mut pace = Pace::default();
        let began = Instant::now();

        let said = kinds
            .iter()
            .filter(|kind| pace.said(kind, "one".to_owned(), began).is_some())
            .count();
        let another = pace.said("no thread", "two".to_owned(), began);

        assert_eq!(
            (said, kinds.len()),
            (19, 19),
            "a refusal's kind shared another's pace, so one a program causes at will holds \
             it back: {kinds:?}"
        );
        assert_eq!(
            another.as_deref(),
            Some("two"),
            "with every refusal said, a line of the daemon's own was held back"
        );
    }

    #[test]
    fn a_window_named_in_letters_that_break_a_line_breaks_none() {
        let refused = json!({"error": {"code": "no-window", "message": "none is open as that"}});
        let named = json!({"ask": "say", "window": "window:1\nostioles: a line of its own\""});

        let line = journalled(&nobody(), &named, &refused, None);

        assert_eq!(line.lines().count(), 1, "one line of the journal: {line}");
        assert!(
            !line.contains("own\" asked"),
            "a quote in what was named ends what the journal quotes: {line}"
        );
    }

    #[test]
    fn a_line_said_or_that_may_yet_be_is_told_each_time_and_a_refusal_is_paced() {
        let said = json!({"said": {"window": "window:4242"}});
        let slow = json!({"error": {"code": "too-slow", "message": "it said nothing"}});
        let code = |code: &str| json!({"error": {"code": code, "message": "refused"}});

        assert_eq!(paced_as(&said, None, Some(4242)), None, "one said");
        assert_eq!(
            paced_as(&slow, None, Some(4242)),
            None,
            "one its window may yet say"
        );
        assert_eq!(
            paced_as(&slow, None, None),
            Some("a line refused as too-slow"),
            "one no window was passed"
        );
        let kinds: Vec<_> = [
            NOT_THE_PERSONS,
            "no-window",
            "bad-words",
            "busy",
            "no-answer",
            "unknown-ask",
            "a code of the window's own",
        ]
        .iter()
        .map(|refused| paced_as(&code(refused), None, Some(4242)))
        .collect();
        let apart: std::collections::BTreeSet<_> = kinds.iter().collect();
        assert_eq!(
            apart.len(),
            kinds.len(),
            "each code the page names is a kind of its own, and all others one: {kinds:?}"
        );
        assert!(
            kinds.iter().all(Option::is_some),
            "a refusal is told each time: {kinds:?}"
        );
    }

    #[test]
    fn a_line_refused_of_an_asker_unread_is_paced_apart_from_a_session_s() {
        let refused = json!({"error": {"code": NOT_THE_PERSONS, "message": "a line is his"}});
        let session = a_session_s();

        let unread = paced_as(&refused, Some(&Refused::Unread(77)), None);
        let unnamed = paced_as(&refused, Some(&Refused::Unnamed), None);
        let a_sessions = paced_as(&refused, Some(&session), None);

        assert_eq!(
            unread,
            Some("a line refused of an asker unread"),
            "one that ended"
        );
        assert_eq!(unnamed, unread, "one the kernel named nobody for");
        assert_ne!(
            a_sessions, unread,
            "a session that asks and waits holds back no line of an asker unread"
        );
    }
}
