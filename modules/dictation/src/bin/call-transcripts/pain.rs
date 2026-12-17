//! What call-transcripts says to the journal when its own work fails: a
//! try at a call's summary that failed, and a call left written down
//! with no summary. Its lines on stderr say the same and more, in words
//! a person reads; an entry here carries two fields a program can
//! count, `OWN_PAIN` with what went wrong in a word and
//! `OWN_PAIN_WORDS` with one fixed sentence, so whatever follows the
//! account's journal for programs that say their own failures hears
//! this one without reading a message. Nothing here knows what follows
//! it.
//!
//! A wait is no pain: a summary that waits for memory, the charger, a
//! call that's on or the laptop to wake is the program doing as it was
//! written, and says nothing here.
//!
//! Each sentence is fixed and names no call: a call's title, its people
//! and its words are Joel's, and a count of failures needs none of
//! them. An entry is one datagram in the journal's own form, sent
//! without waiting; a journal that is gone or full is left unsaid,
//! since stderr has said it already and no summary waits on it.

use std::os::unix::net::UnixDatagram;
use std::path::Path;

/// Where systemd's journal takes entries in its own form.
const SOCKET: &str = "/run/systemd/journal/socket";

/// A failure of the daemon's own work, each said in one fixed sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pain {
    /// A try at a call's summary failed: the model died, or what it
    /// answered couldn't be used. The call may be tried again.
    SummaryFailed,
    /// A call is left with its transcript and no summary, given up on.
    NotSummed,
}

impl Pain {
    /// The one sentence said of it, the same each time.
    pub const fn words(self) -> &'static str {
        match self {
            Self::SummaryFailed => "The call summarizer failed",
            Self::NotSummed => "A call was written down with no summary",
        }
    }
}

/// Says `pain` to the journal.
pub fn say(pain: Pain) {
    say_at(Path::new(SOCKET), pain);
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
        "MESSAGE=call-transcripts: {words}\nPRIORITY=3\nSYSLOG_IDENTIFIER=call-transcripts\n\
         OWN_PAIN=failed\nOWN_PAIN_WORDS={words}\n",
        words = pain.words()
    )
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixDatagram;
    use std::time::Duration;

    use super::{Pain, entry, say_at};

    #[test]
    fn a_pain_s_entry_carries_the_mark_and_its_fixed_sentence_a_field_a_line() {
        let entry = entry(Pain::NotSummed);
        let fields: Vec<&str> = entry.lines().collect();
        assert!(
            fields.contains(&"OWN_PAIN=failed"),
            "the entry doesn't say a failure in the field a count reads: {entry:?}"
        );
        assert!(
            fields.contains(&"OWN_PAIN_WORDS=A call was written down with no summary"),
            "the entry doesn't carry its sentence in a field of its own: {entry:?}"
        );
        assert!(
            fields.contains(&"SYSLOG_IDENTIFIER=call-transcripts"),
            "the entry isn't under the daemon's own name: {entry:?}"
        );
        assert!(
            entry.ends_with('\n') && fields.iter().all(|field| field.contains('=')),
            "a line of the entry is no field, which the journal refuses whole: {entry:?}"
        );
    }

    #[test]
    fn a_try_that_failed_and_a_call_given_up_on_are_said_apart_each_in_one_line() {
        let (failed, unsummed) = (Pain::SummaryFailed.words(), Pain::NotSummed.words());
        assert_ne!(failed, unsummed);
        assert!(
            !failed.contains('\n') && !unsummed.contains('\n'),
            "a sentence that runs over a line would end its field and start another"
        );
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
}
