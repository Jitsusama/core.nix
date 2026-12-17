//! What call-transcripts says to the journal when its own work fails: a
//! try at a call's summary that failed, a call given up on with its
//! transcript and no summary, and a summary its own guard on memory
//! still holds back hours on. Its lines on stderr say the same and
//! more, in words a person reads; an entry here carries two fields a
//! program can count, `OWN_PAIN` with what went wrong in a word and
//! `OWN_PAIN_WORDS` with one fixed sentence, so whatever follows the
//! account's journal for programs that say their own failures hears
//! this one without reading a message. Nothing here knows what follows
//! it.
//!
//! What is counted is a failure, never a call: a call given up on is
//! tried again a day on where its cause can pass, and again where Joel
//! asks, and says so each time it's given up on anew. A try that failed
//! is a warning, since the call is tried again, and a giving-up an
//! error.
//!
//! A wait is no pain: a summary that waits for memory, the charger, a
//! call that's on or the laptop to wake is the program doing as it was
//! written, and says nothing here. One wait is, once it has lasted: a
//! making begins only with a least memory free and where the idle
//! cache can be counted on to make its room (ask.rs), and a summary
//! those still turn back six hours after Joel was told it waits is the
//! sign their figures are wrong for the machine. It's said as
//! `refused`, the daemon's own guard having held its work, where the
//! others are `failed`. A call that waited on anything else, until
//! it's too old to be taken up, is said by no sentence.
//!
//! Each sentence is fixed and names no call: a call's title, its people
//! and its words are Joel's, and a count of failures needs none of
//! them. An entry is one datagram in the journal's own form, sent
//! without waiting; a journal that is gone or takes no more is left
//! unsaid, since stderr has said it already and no summary waits on it.
//!
//! A case that reaches a pain, as one that gives a call up does, says
//! it to no journal of the machine the cases run on: it's kept for the
//! case to read.

use std::os::unix::net::UnixDatagram;
use std::path::Path;

/// Where systemd's journal takes entries in its own form.
#[cfg(not(test))]
const SOCKET: &str = "/run/systemd/journal/socket";

/// A failure of the daemon's own work, each said in one fixed sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pain {
    /// A try at a call's summary failed: the model died, or what it
    /// answered couldn't be used. The call may be tried again.
    SummaryFailed,
    /// A call is given up on, left with its transcript and no summary.
    NotSummed,
    /// A call's summary is turned back for memory still, six hours
    /// after Joel was told it waits for it.
    StillWaits,
}

impl Pain {
    /// The one sentence said of it, the same each time.
    pub const fn words(self) -> &'static str {
        match self {
            Self::SummaryFailed => "The call summarizer failed",
            Self::NotSummed => "A call was written down with no summary",
            Self::StillWaits => "A call's summary still waits for memory six hours on",
        }
    }

    /// How much it matters, in the journal's own numbers: an error
    /// where the call has no summary, a warning where it's tried again.
    const fn weight(self) -> u8 {
        match self {
            Self::SummaryFailed | Self::StillWaits => 4,
            Self::NotSummed => 3,
        }
    }

    /// What went wrong in a word, as what follows the journal knows
    /// them: the daemon's work failed, or its own guard refused it.
    const fn kind(self) -> &'static str {
        match self {
            Self::SummaryFailed | Self::NotSummed => "failed",
            Self::StillWaits => "refused",
        }
    }
}

/// Says `pain` to the journal.
#[cfg(not(test))]
pub fn say(pain: Pain) {
    say_at(Path::new(SOCKET), pain);
}

/// Keeps `pain` for the case that reached it, in place of saying it.
#[cfg(test)]
pub fn say(pain: Pain) {
    SAID.with_borrow_mut(|said| said.push(pain));
}

#[cfg(test)]
thread_local! {
    /// What the case on this thread has said, in the order it did.
    static SAID: std::cell::RefCell<Vec<Pain>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What the case on this thread has said so far, in the order it did.
#[cfg(test)]
pub fn said() -> Vec<Pain> {
    SAID.with_borrow(Clone::clone)
}

/// Says `pain` to the journal that listens at `socket`.
fn say_at(socket: &Path, pain: Pain) {
    let Ok(from) = UnixDatagram::unbound() else {
        return;
    };
    if from.set_nonblocking(true).is_err() {
        return;
    }
    // Unsaid where the journal won't take it: stderr has said it.
    let _ = from.send_to(entry(pain).as_bytes(), socket);
}

/// The entry for `pain` in the journal's own form, a field a line.
fn entry(pain: Pain) -> String {
    format!(
        "MESSAGE=call-transcripts: {words}\nPRIORITY={weight}\n\
         SYSLOG_IDENTIFIER=call-transcripts\nOWN_PAIN={kind}\nOWN_PAIN_WORDS={words}\n",
        words = pain.words(),
        weight = pain.weight(),
        kind = pain.kind()
    )
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixDatagram;
    use std::sync::mpsc;
    use std::time::Duration;

    use super::{Pain, entry, say_at};

    #[test]
    fn a_try_that_failed_is_a_warning_under_the_daemons_name_with_its_sentence_in_a_field() {
        assert_eq!(
            entry(Pain::SummaryFailed),
            "MESSAGE=call-transcripts: The call summarizer failed\nPRIORITY=4\n\
             SYSLOG_IDENTIFIER=call-transcripts\nOWN_PAIN=failed\n\
             OWN_PAIN_WORDS=The call summarizer failed\n"
        );
    }

    #[test]
    fn a_call_given_up_on_is_an_error_under_the_daemons_name_with_its_sentence_in_a_field() {
        assert_eq!(
            entry(Pain::NotSummed),
            "MESSAGE=call-transcripts: A call was written down with no summary\nPRIORITY=3\n\
             SYSLOG_IDENTIFIER=call-transcripts\nOWN_PAIN=failed\n\
             OWN_PAIN_WORDS=A call was written down with no summary\n"
        );
    }

    #[test]
    fn a_summary_held_back_six_hours_is_a_warning_said_as_refused_by_the_daemons_own_guard() {
        assert_eq!(
            entry(Pain::StillWaits),
            "MESSAGE=call-transcripts: A call's summary still waits for memory six hours on\n\
             PRIORITY=4\nSYSLOG_IDENTIFIER=call-transcripts\nOWN_PAIN=refused\n\
             OWN_PAIN_WORDS=A call's summary still waits for memory six hours on\n"
        );
    }

    #[test]
    fn every_line_of_an_entry_is_a_field_so_the_journal_takes_it_whole() {
        for pain in [Pain::SummaryFailed, Pain::NotSummed, Pain::StillWaits] {
            let entry = entry(pain);
            assert!(
                entry.ends_with('\n') && entry.lines().all(|field| field.contains('=')),
                "a line of the entry is no field, which the journal refuses whole: {entry:?}"
            );
        }
    }

    #[test]
    fn a_pain_reaches_a_journal_that_listens() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("journal");
        let journal = UnixDatagram::bind(&socket).unwrap();
        journal
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        say_at(&socket, Pain::SummaryFailed);
        let mut taken = [0; 1024];
        let length = journal
            .recv(&mut taken)
            .expect("the journal was sent no entry for a try that failed");
        assert_eq!(
            String::from_utf8_lossy(&taken[..length]),
            entry(Pain::SummaryFailed)
        );
    }

    #[test]
    fn a_journal_that_isnt_there_stops_nothing() {
        let folder = tempfile::tempdir().unwrap();
        say_at(&folder.path().join("gone"), Pain::NotSummed);
    }

    #[test]
    fn a_journal_that_takes_no_more_holds_no_summary_up() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("journal");
        // Bound and never read, so its queue fills and a send that
        // waited would wait for good.
        let _journal = UnixDatagram::bind(&socket).unwrap();
        let (done, waited) = mpsc::channel();
        std::thread::spawn(move || {
            for _ in 0..4096 {
                say_at(&socket, Pain::SummaryFailed);
            }
            let _ = done.send(());
        });
        assert!(
            waited.recv_timeout(Duration::from_secs(20)).is_ok(),
            "a pain said to a journal that reads nothing waited on it, as a summary would"
        );
    }
}
