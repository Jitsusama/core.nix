//! What the journal is told of a show: who asked it, by the kernel's
//! word, and how it was answered, for whoever reads back how a window
//! came to move.
//!
//! What the ask or a window said is written between quotes, each letter
//! that isn't plain as its escape and a quote in it escaped, so nothing
//! said breaks a line or reads as the journal's own words. The window
//! a show came up in is its taker's word, so beside it the line says
//! the process the daemon asked, which the kernel named. A show that
//! was passed on is a line each time; refusals are paced by their code
//! (journal.rs), since a command of a session's can ask as often as it
//! likes, and an asker that couldn't be read apart from those, since
//! it is seldom there to read its answer. A session's command that
//! asks and ends is unread too, so that kind is within its reach: what
//! is kept apart is the session that asks and waits, as most do.
//!
//! A window that took a show and then ended is a line of its own, each
//! time, with how its end was read: the show's own line names only the
//! window that answered, and that one took it first is what whoever
//! finds two windows moved for one press has to go on.
//!
//! And of its own start, once, where the daemon itself reads as a
//! session's: every show it passes on is then refused by its window,
//! and nothing else would say why.

use serde_json::Value;
// What was said written so it breaks no line, as a program's path is.
use who_asked::written;

use crate::caller::{Asker, Caller, NOT_THE_PERSONS, Refused};
use crate::journal::Journal;
use crate::show::Ended;

/// The journal's priority for what went as it should, as syslog
/// numbers it.
const INFO: u8 = 6;

/// Tells `journal` of one show `asked` by `by`, answered as `said` by
/// the window of the process `of`, where one was asked.
pub fn tell(journal: &Journal, by: &Asker, asked: &Value, said: &Value, of: Option<u32>) {
    let why = by.refused.as_ref();
    let line = journalled(by.caller.as_ref(), asked, said, why, of);
    match paced_as(said, why, of) {
        Some(kind) => journal.say(INFO, kind, line),
        None => journal.tell(INFO, &line),
    }
}

/// Tells `journal` that the window of `process` took the show `asked`
/// and has ended, read as `how`, so the show goes on to the next.
pub fn over(journal: &Journal, asked: &Value, process: u32, how: Ended) {
    journal.tell(INFO, &passed_over(asked, process, how));
}

/// What the journal is told of the window of `process`, which took the
/// show `asked` and has ended, read as `how`.
#[must_use]
pub fn passed_over(asked: &Value, process: u32, how: Ended) -> String {
    let cell = cell_of(asked);
    let how = match how {
        Ended::Refused => "its socket refusing the connection a hello is asked on",
        Ended::Anothers => "its socket another process's by then",
        Ended::HungUp => "a hello to it hung up on",
    };
    format!(
        "a show of {cell} was taken by the window of process {process}, which hung up on it \
         and has ended, {how}: it goes to the next window"
    )
}

/// The cell `asked` names, as the journal is told it.
fn cell_of(asked: &Value) -> String {
    match asked["address"].as_str() {
        Some(address) if !address.is_empty() => quoted(written(address.as_bytes(), WORD)),
        _ => "no cell".to_owned(),
    }
}

/// How much of a word an ask or a window said the journal is told, in
/// bytes.
const WORD: usize = 64;

/// The kind of line the journal is told of a show answered as `said`,
/// which the line is paced by, or none where each is said; `why` is
/// why it was refused for who asked, where it was, and `of` the
/// process of the window it was asked of, where one was.
#[must_use]
pub fn paced_as(said: &Value, why: Option<&Refused>, of: Option<u32>) -> Option<&'static str> {
    // A window that was asked and didn't answer, in time or at all,
    // may yet show the cell, so its line is said as one that did.
    let may_yet_show = of.is_some() && said["error"]["code"] == "too-slow";
    if said.get("shown").is_some() || may_yet_show {
        return None;
    }
    if let Some(Refused::Unread(_) | Refused::Unnamed) = why {
        return Some("a show refused of an asker unread");
    }
    // A window refuses in a code of its own, which is any words it
    // likes: the codes the page names are each a kind, and all others
    // are one.
    Some(match said["error"]["code"].as_str() {
        Some(NOT_THE_PERSONS) => "a show refused as not-the-persons",
        Some("no-window") => "a show refused as no-window",
        Some("bad-address") => "a show refused as bad-address",
        Some("no-cell") => "a show refused as no-cell",
        Some("node-silent") => "a show refused as node-silent",
        Some("too-slow") => "a show refused as too-slow",
        Some("no-answer") => "a show refused as no-answer",
        Some("busy") => "a show refused as busy",
        _ => "a show refused otherwise",
    })
}

/// What the journal is told of one show: the cell `asked` names, who
/// asked it, how it was answered, as `said` says, `why` where it was
/// refused for who asked, and the process of the window it was asked
/// `of`, where one was.
#[must_use]
pub fn journalled(
    caller: Option<&Caller>,
    asked: &Value,
    said: &Value,
    why: Option<&Refused>,
    of: Option<u32>,
) -> String {
    // What was said is between quotes, and what wasn't is the journal's
    // own words for it.
    let word = |said: &Value| match said.as_str() {
        Some(said) if !said.is_empty() => quoted(written(said.as_bytes(), WORD)),
        _ => "no word".to_owned(),
    };
    let cell = cell_of(asked);
    let by = match caller {
        None => "no process the kernel names".to_owned(),
        Some(Caller { process, program }) => {
            let program = program.as_deref().map(quoted);
            let program = program.unwrap_or_else(|| "a program that can't be read".to_owned());
            format!("process {process}, {program},")
        }
    };
    let how = if let Some(shown) = said.get("shown") {
        format!("{} in {}", word(&shown["state"]), word(&shown["window"]))
    } else if let Some(error) = said.get("error") {
        format!("refused as {}", word(&error["code"]))
    } else {
        "answered neither shown nor refused".to_owned()
    };
    // Who asked is said already where the kernel named nobody.
    let since = match why {
        None | Some(Refused::Unnamed) => String::new(),
        Some(why) => format!(": {}", why.journalled()),
    };
    let of = of.map_or_else(String::new, |of| format!(", asked of process {of}"));
    format!("a show of {cell} asked by {by} was {how}{of}{since}")
}

/// What the journal is told as the daemon starts, where `own` says
/// its own process reads as a pi session's: a window reads who
/// passed it a show, which is the daemon, and refuses each one. None
/// where it reads as the person's, or can't be read at all.
///
/// The ways it comes about are said apart, since what ends each
/// differs, and `by_its_unit` says whether its unit started it. One
/// started by hand took the socket's name as it began (../daemon-serve)
/// and answers there until it ends, whatever its unit does meanwhile:
/// so it is told to end, and how its unit lays the name again. One its
/// unit started carries what its service manager hands it, which its
/// unit started again hands it again: so the line gives the command
/// that takes the name out. And a window reads the daemon's starters
/// as they are at each show, so where one of those carries the name
/// the refusals last only as long as it runs.
#[must_use]
pub fn started(own: Option<&Refused>, by_its_unit: bool) -> Option<String> {
    let Some(Refused::ASessionS {
        asked,
        carrier,
        mark,
    }) = own
    else {
        return None;
    };
    let why = own?.journalled();
    let said = if !by_its_unit {
        format!(
            "this daemon was started by hand as a pi session's command is, so each window \
             will refuse the shows it passes on as not the person's: {why}; it holds the one \
             address until it ends, so end it, process {asked}, then `systemctl --user stop \
             ostioles.service ostioles.socket` and `systemctl --user start ostioles.socket`"
        )
    } else if carrier == asked {
        format!(
            "this daemon was started by its unit as a pi session's command is, so each \
             window will refuse the shows it passes on as not the person's: {why}; where \
             `systemctl --user show-environment` lists that name, `systemctl --user \
             unset-environment {mark}` takes it out, then start it anew, as `systemctl \
             --user restart ostioles` does"
        )
    } else {
        format!(
            "this daemon was started as a pi session's command is, so each window will \
             refuse the shows it passes on as not the person's: {why}, and they are \
             refused for as long as that process runs; start it by its unit, as \
             `systemctl --user restart ostioles` does"
        )
    };
    Some(said)
}

/// What was `written` between quotes: a quote in it is written as its
/// escape already, so where it ends is the journal's to say.
fn quoted(written: impl AsRef<str>) -> String {
    format!("\"{}\"", written.as_ref())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::caller::refusal;

    #[test]
    fn a_start_is_said_only_where_the_daemon_reads_as_a_sessions() {
        let (mark, own) = ("SUBAGENT_RUN_ID", 4312);
        let its_starters = Refused::ASessionS {
            asked: own,
            mark,
            carrier: 900,
        };

        let its_own = Refused::ASessionS {
            asked: own,
            mark,
            carrier: own,
        };

        let said = started(Some(&its_starters), true).unwrap_or_default();
        let of_its_own = started(Some(&its_own), true).unwrap_or_default();
        let by_hand = started(Some(&its_own), false).unwrap_or_default();
        let by_a_starters_hand = started(Some(&its_starters), false).unwrap_or_default();

        assert!(
            said.contains("process 900, which started it, carries SUBAGENT_RUN_ID"),
            "what carries the name is said: {said}"
        );
        // A window reads the daemon's starters as they are at each
        // show, so one that ends takes the refusals with it.
        assert!(
            said.contains("for as long as that process runs"),
            "a starter's name is said to last no longer than it does: {said}"
        );
        assert!(
            said.ends_with("`systemctl --user restart ostioles` does"),
            "and it ends on the way to take: {said}"
        );
        // Started by its unit it carries what its service manager
        // does, so the unit started again carries the same.
        assert!(
            of_its_own.contains("it carries SUBAGENT_RUN_ID"),
            "what carries the name is said: {of_its_own}"
        );
        assert!(
            of_its_own.contains("`systemctl --user show-environment`")
                && of_its_own.contains("`systemctl --user unset-environment SUBAGENT_RUN_ID`")
                && of_its_own.ends_with("`systemctl --user restart ostioles` does"),
            "the command that takes the name out is said ahead of the way to take: {of_its_own}"
        );
        // Started by hand it holds the socket's name, whoever carries
        // the session's: its unit started again answers nobody.
        for (line, why) in [
            (&by_hand, "it carries SUBAGENT_RUN_ID"),
            (
                &by_a_starters_hand,
                "process 900, which started it, carries SUBAGENT_RUN_ID",
            ),
        ] {
            assert!(line.contains(why), "what carries the name is said: {line}");
            assert!(
                line.contains("so end it, process 4312, then")
                    && line.ends_with("`systemctl --user start ostioles.socket`"),
                "one started by hand is told to end and how the name is laid again: {line}"
            );
            assert!(
                !line.contains("restart ostioles"),
                "one that holds the name is told to restart a unit that can't take it: {line}"
            );
        }
        for line in [&said, &of_its_own, &by_hand, &by_a_starters_hand] {
            assert!(
                line.chars().count() < 380,
                "a start's line runs to {} letters: {line}",
                line.chars().count()
            );
        }
        for by_its_unit in [true, false] {
            assert_eq!(
                started(None, by_its_unit),
                None,
                "one that reads as the person's"
            );
            assert_eq!(
                started(Some(&Refused::Unread(own)), by_its_unit),
                None,
                "one that can't be read isn't said to be a session's"
            );
        }
    }

    #[test]
    fn a_window_that_took_a_show_and_ended_is_said_with_how_its_end_was_read() {
        let asked = json!({"ask": "show", "address": "K7QF2M"});

        for (how, read) in [
            (Ended::Refused, "its socket refusing the connection"),
            (Ended::Anothers, "another process's by then"),
            (Ended::HungUp, "a hello to it hung up on"),
        ] {
            let line = passed_over(&asked, 4312, how);

            assert!(
                line.starts_with("a show of \"K7QF2M\" was taken by the window of process 4312"),
                "the cell and the window that took it are said: {line}"
            );
            assert!(line.contains(read), "how its end was read is said: {line}");
            assert!(
                line.ends_with("it goes to the next window"),
                "and what comes of the show: {line}"
            );
        }
    }

    #[test]
    fn a_show_refused_is_paced_by_its_code_and_one_shown_is_said_each_time() {
        let refused_as = |code: &str| json!({"error": {"code": code, "message": "words"}});

        assert_eq!(
            paced_as(&json!({"shown": {"state": "shown"}}), None, Some(77)),
            None
        );
        for code in [
            "not-the-persons",
            "no-window",
            "bad-address",
            "no-cell",
            "node-silent",
            "too-slow",
            "no-answer",
            "busy",
        ] {
            assert_eq!(
                paced_as(&refused_as(code), None, None),
                Some(format!("a show refused as {code}").as_str())
            );
        }
        assert_eq!(
            paced_as(
                &refused_as("a code of a window's own making"),
                None,
                Some(77)
            ),
            Some("a show refused otherwise"),
            "a code any window can say is a kind of its own"
        );
        assert_eq!(
            paced_as(&json!({"neither": true}), None, Some(77)),
            Some("a show refused otherwise")
        );
    }

    #[test]
    fn a_show_a_window_took_and_may_yet_show_is_said_each_time() {
        let slow = json!({"error": {"code": "too-slow", "message": "words"}});

        assert_eq!(
            paced_as(&slow, None, Some(77)),
            None,
            "a window that was asked may yet move, and its line was paced"
        );
        assert_eq!(
            paced_as(&slow, None, None),
            Some("a show refused as too-slow"),
            "no window was asked, so none moves"
        );
    }

    #[test]
    fn an_asker_that_cant_be_read_is_paced_apart_from_a_sessions() {
        let a_sessions = Refused::ASessionS {
            asked: 4312,
            mark: "PI_BASH_CALL",
            carrier: 4312,
        };

        for unread in [Refused::Unread(4312), Refused::Unnamed] {
            assert_eq!(
                paced_as(&refusal(&unread), Some(&unread), None),
                Some("a show refused of an asker unread"),
                "a session's command, which asks as often as it likes, holds it back"
            );
        }
        assert_eq!(
            paced_as(&refusal(&a_sessions), Some(&a_sessions), None),
            Some("a show refused as not-the-persons")
        );
    }

    #[test]
    fn the_journal_is_told_who_asked_each_show_and_how_it_was_answered() {
        let caller = Caller {
            process: 4312,
            program: Some("/nix/store/abc-quickshell/bin/quickshell".to_owned()),
        };
        let asked = json!({"ask": "show", "address": "K7QF2M"});
        let shown = json!({"shown": {"window": "window:77", "terminal": 9, "state": "shown"}});
        let started = Refused::ASessionS {
            asked: 4312,
            mark: "PI_BASH_CALL",
            carrier: 900,
        };
        let itself = Refused::ASessionS {
            asked: 4312,
            mark: "SUBAGENT_RUN_ID",
            carrier: 4312,
        };
        let by = "asked by process 4312, \"/nix/store/abc-quickshell/bin/quickshell\",";

        assert_eq!(
            journalled(Some(&caller), &asked, &shown, None, Some(77)),
            format!(
                "a show of \"K7QF2M\" {by} was \"shown\" in \"window:77\", asked of process 77"
            )
        );
        assert_eq!(
            journalled(Some(&caller), &asked, &shown, None, Some(78)),
            format!(
                "a show of \"K7QF2M\" {by} was \"shown\" in \"window:77\", asked of process 78"
            ),
            "the window its taker names is the taker's word, and the process asked is not"
        );
        let slow = json!({"error": {"code": "too-slow", "message": "words"}});
        assert_eq!(
            journalled(Some(&caller), &asked, &slow, None, Some(77)),
            format!("a show of \"K7QF2M\" {by} was refused as \"too-slow\", asked of process 77")
        );
        assert_eq!(
            journalled(
                Some(&caller),
                &asked,
                &refusal(&started),
                Some(&started),
                None
            ),
            format!(
                "a show of \"K7QF2M\" {by} was refused as \"not-the-persons\": process 900, \
                 which started it, carries PI_BASH_CALL"
            )
        );
        assert_eq!(
            journalled(
                Some(&caller),
                &asked,
                &refusal(&itself),
                Some(&itself),
                None
            ),
            format!(
                "a show of \"K7QF2M\" {by} was refused as \"not-the-persons\": it carries \
                 SUBAGENT_RUN_ID"
            )
        );
        let unread = Refused::Unread(4312);
        assert_eq!(
            journalled(
                Some(&caller),
                &asked,
                &refusal(&unread),
                Some(&unread),
                None
            ),
            format!(
                "a show of \"K7QF2M\" {by} was refused as \"not-the-persons\": it ended or \
                 can't be read"
            )
        );
        let unnamed = Refused::Unnamed;
        assert_eq!(
            journalled(None, &asked, &refusal(&unnamed), Some(&unnamed), None),
            "a show of \"K7QF2M\" asked by no process the kernel names was refused as \
             \"not-the-persons\""
        );
    }

    #[test]
    fn what_was_said_is_told_apart_from_the_journals_own_words() {
        let caller = Caller {
            process: 4312,
            program: Some("/bin/sh".to_owned()),
        };
        let posing = "K7QF2M\" asked by process 1, \"/sbin/init\", was \"shown";
        let asked = json!({"ask": "show", "address": posing});
        let said = json!({"error": {"code": "no-window", "message": "words"}});

        let line = journalled(Some(&caller), &asked, &said, None, None);

        assert_eq!(
            line,
            "a show of \"K7QF2M\\\" asked by process 1, \\\"/sbin/init\\\", was \\\"shown\" \
             asked by process 4312, \"/bin/sh\", was refused as \"no-window\"",
            "an address that reads as the line's own words ends its quote"
        );
    }

    #[test]
    fn what_an_ask_or_a_window_said_breaks_no_line_of_the_journal() {
        let caller = Caller {
            process: 4312,
            program: None,
        };
        let asked = json!({"ask": "show", "address": format!("K7\n<3>forged {}", "x".repeat(900))});
        let said = json!({"shown": {"window": "window:77\nforged", "state": "sho\twn"}});

        let line = journalled(Some(&caller), &asked, &said, None, None);

        assert!(
            !line.contains('\n') && !line.contains('\t'),
            "a line broken by what was said: {line:?}"
        );
        assert!(
            line.starts_with("a show of \"K7\\n<3>forged xxx") && line.chars().count() < 400,
            "{line}"
        );
        assert!(
            line.contains("asked by process 4312, a program that can't be read, was"),
            "{line}"
        );
    }
}
