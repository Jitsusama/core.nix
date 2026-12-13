//! What each answered ask says to the journal, so the machine's health
//! can count how often Joel is asked and how he answers: fields alone, as
//! journald's native protocol carries them, never the value, the command
//! or the why.
//!
//! Asks are only worth their interruption while they stay rare and are
//! read, so four readings come of these lines: how many he's shown in a
//! day, yeses given faster than a line can be read, the same command
//! asked again, and asks a minted token would have spared him.

use std::path::Path;

use serde_json::json;
use sha2::{Digest, Sha256};

use crate::ask::Ask;
use crate::told;

/// Where journald takes native lines.
pub const JOURNAL: &str = "/run/systemd/journal/socket";

/// How an ask ended, as its line says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Joel said yes, and the value went to the command.
    Released,
    /// A grant from Joel's yes to the same ask released it, with no row,
    /// so the gain from grants is counted as the asks he wasn't shown.
    Granted,
    /// Joel said no.
    Refused,
    /// The line changed after it was drawn, so it was drawn again.
    Changed,
    /// A yes came while the screen was locked.
    Locked,
    /// Its time ran out unanswered.
    Expired,
    /// A yes came to an ask that may no longer be served, which ended
    /// there with nothing released: shown to Joel, as an unseen one
    /// never was.
    Withheld,
    /// Refused before it was drawn, for an item or a command the daemon
    /// doesn't serve, so Joel never saw it.
    Unseen,
}

impl Outcome {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Released => "released",
            Outcome::Granted => "granted",
            Outcome::Refused => "refused",
            Outcome::Changed => "changed",
            Outcome::Locked => "locked",
            Outcome::Expired => "expired",
            Outcome::Withheld => "withheld",
            Outcome::Unseen => "unseen",
        }
    }
}

/// SHA-256 hex of some text, so two asks for the same item or command
/// can be told apart from others without either being written.
fn hashed(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold(String::new(), |mut hex, byte| {
            use std::fmt::Write;
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// A quest's id as a field may carry it: an agent writes the ask, so
/// anything but a plain id is said as unknown rather than let in, where
/// a line break would start a field of its own.
fn plain(id: Option<&str>) -> &str {
    id.filter(|id| {
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    })
    .unwrap_or("unknown")
}

/// The line for one answered ask, in journald's native form: one
/// `FIELD=value` a line, every value of a single line.
///
/// `shown_ms` is how long the line had been on screen when Joel
/// answered, as the launcher says, where it said.
#[must_use]
pub fn line(ask: &Ask, outcome: Outcome, shown_ms: Option<i64>) -> String {
    let argv = json!(ask.argv).to_string();
    let quest = plain(ask.quest.as_ref().map(|(id, _)| id.as_str()));
    let id = plain(Some(&ask.id));
    let mut fields = vec![
        ("SYSLOG_IDENTIFIER", "secret-asks".to_owned()),
        ("PRIORITY", "6".to_owned()),
        ("MESSAGE", format!("{id} {}", outcome.name())),
        ("ASK_ID", id.to_owned()),
        ("ASK_OUTCOME", outcome.name().to_owned()),
        ("ASK_ITEM_HASH", hashed(&ask.item)),
        ("ASK_ARGV_HASH", hashed(&argv)),
        ("ASK_QUEST", quest.to_owned()),
        // Whether a minted token could have served instead is the asking
        // tool's to say; the experiment's checker can't tell.
        ("ASK_AVOIDABLE", "unknown".to_owned()),
    ];
    if let Some(shown) = shown_ms {
        fields.push(("ASK_SHOWN_MS", shown.to_string()));
    }
    // The machine it was asked on, where that isn't this one, so asks
    // other machines send can be counted apart. An ask is read only
    // with a name that's a host's label, so it's a single plain word.
    if let Some(machine) = &ask.from {
        fields.push(("ASK_FROM", machine.clone()));
    }
    fields
        .iter()
        .fold(String::new(), |mut said, (field, value)| {
            use std::fmt::Write;
            let _ = writeln!(said, "{field}={value}");
            said
        })
}

/// Sends a line to journald at `journal`, saying on stderr where it can't,
/// so a reading lost is seen rather than silent. It waits on nothing: a
/// reading is sent with the asks held, and a journal that takes no
/// more would hold them all.
pub fn send(journal: &Path, line: &str) {
    if let Err(why) = told::send(journal, line) {
        eprintln!("{}", lost(line, &why.to_string()));
    }
}

/// What standard error is told of `line`, which the journal didn't
/// take for `why`: a warning with the line's own message, which for
/// a reading is its ask and how it ended. A reading isn't sent again
/// and health counts asks from readings alone, so said without them
/// a day's count ran short with nothing to make it up from (a
/// council, 2026-12-13). The fields beside the message stay unsaid:
/// they are hashes and counts, of use only where they can be asked
/// for by field.
#[must_use]
pub fn lost(line: &str, why: &str) -> String {
    let message = line
        .lines()
        .find_map(|field| field.strip_prefix("MESSAGE="))
        .unwrap_or("a line with no message");
    told::line(4, &format!("can't tell the journal of {message}: {why}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(quest: Option<&str>) -> Ask {
        Ask {
            id: "3f0c9e2a7b5d41e8a6c2f9d01b7e4a35".to_owned(),
            asked_ms: 1,
            session: "s".to_owned(),
            quest: quest.map(|id| (id.to_owned(), "Title".to_owned())),
            item: "op://Private/Release Test/password".to_owned(),
            why: "a why that must not be written".to_owned(),
            argv: vec!["secret-asks".to_owned(), "received".to_owned()],
            tree: "/tree".to_owned(),
            given: "TOKEN".to_owned(),
            minutes: 1,
            from: None,
        }
    }

    #[test]
    fn says_fields_alone() {
        let said = line(&ask(Some("QEST-1")), Outcome::Released, Some(812));
        assert!(
            said.contains("ASK_OUTCOME=released\n"),
            "the outcome is said: {said}"
        );
        assert!(
            said.contains("ASK_SHOWN_MS=812\n"),
            "how long it showed is said: {said}"
        );
        assert!(
            said.contains("ASK_QUEST=QEST-1\n"),
            "the quest is said: {said}"
        );
        assert!(
            said.contains(&format!(
                "ASK_ITEM_HASH={}\n",
                hashed("op://Private/Release Test/password")
            )),
            "the item is said by its hash: {said}"
        );
        for kept in [
            "op://",
            "Release Test",
            "received",
            "a why",
            "/tree",
            "TOKEN",
        ] {
            assert!(!said.contains(kept), "{kept} stays out of the line: {said}");
        }
    }

    #[test]
    fn says_the_machine_an_ask_came_from_only_where_it_came_from_one() {
        let here = line(&ask(None), Outcome::Released, None);
        let elsewhere = Ask {
            from: Some("room-8".to_owned()),
            ..ask(None)
        };
        let there = line(&elsewhere, Outcome::Released, None);
        assert!(
            !here.contains("ASK_FROM"),
            "an ask from here names a machine: {here}"
        );
        assert!(
            there.contains("ASK_FROM=room-8\n"),
            "the machine isn't said: {there}"
        );
    }

    #[test]
    fn what_is_said_of_a_line_the_journal_didnt_take_holds_its_message_on_one_line() {
        let reading = line(&ask(None), Outcome::Expired, None);
        assert_eq!(
            lost(&reading, "no room"),
            "<4>secret-asks: can't tell the journal of 3f0c9e2a7b5d41e8a6c2f9d01b7e4a35 \
             expired: no room",
            "what is said of a reading the journal didn't take"
        );
        assert_eq!(
            lost("PRIORITY=6\n", "no room\n<3>secret-asks: forged"),
            "<4>secret-asks: can't tell the journal of a line with no message: no room \
             <3>secret-asks: forged",
            "what is said of a line with no message, for a reason with a line break in it"
        );
    }

    #[test]
    fn a_journal_that_takes_no_more_holds_no_line_up_and_refuses_it() {
        // A reading is sent with the asks held. Sent as any datagram
        // is, one to a journal whose socket was full waited there
        // until the journal read, and every ask with it. Sent without
        // waiting it is refused, which is what has it said elsewhere:
        // a full journal that refused nothing would lose it unsaid (a
        // council, 2026-12-13).
        let folder = std::env::temp_dir().join(format!("secret-asks-full-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let path = folder.join("journal.sock");
        let unread =
            std::os::unix::net::UnixDatagram::bind(&path).expect("the journal stand-in binds");
        let (done, ended) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // Far more than a socket nobody reads holds.
            let refused = (0..1024)
                .filter(|_| {
                    told::send(&path, "MESSAGE=one more\n")
                        .is_err_and(|why| why.kind() == std::io::ErrorKind::WouldBlock)
                })
                .count();
            // Each door a line goes by, once the journal is full: a
            // reading's, and the engine's own lines'.
            send(&path, "MESSAGE=a reading\n");
            told::say(&path, 6, "a line of the engine's own");
            let _ = done.send(refused);
        });
        // A minute's bound only so sending that waits fails the case
        // rather than never ending it: it takes no part in a pass.
        let sent = ended.recv_timeout(std::time::Duration::from_secs(60));
        drop(unread);
        let _ = std::fs::remove_dir_all(&folder);
        let refused = sent.expect("a line sent to a journal that takes no more waited on it");
        assert!(
            refused > 0,
            "a journal that takes no more refused none of the 1024 lines sent it"
        );
    }

    #[test]
    fn keeps_a_planted_field_out() {
        let said = line(
            &ask(Some("QEST-1\nASK_OUTCOME=refused")),
            Outcome::Released,
            None,
        );
        assert!(
            said.contains("ASK_QUEST=unknown\n"),
            "a quest with a line break is unknown: {said}"
        );
        assert_eq!(
            said.matches("ASK_OUTCOME=").count(),
            1,
            "no second outcome is planted: {said}"
        );
        assert!(
            !said.contains("ASK_SHOWN_MS"),
            "no time shown is said where none came: {said}"
        );
    }
}
