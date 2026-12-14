//! A session's talk read on a thread of its own, so a window never
//! waits on a log: it is told the talk's newest stretch, then what
//! the talk gains, and the talk before it only as it asks, each as
//! data in the order it happened. Whoever draws a session reads it
//! through this and never opens a log.
//!
//! Every ask is answered once, by the stretch asked for or by why
//! there is none. A newest stretch said again takes the place of
//! all that was said before it: he went back in the talk, or its
//! log was written anew. Dropped, the read stops.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use super::here::{Gained, Here};
use super::{Entry, Stretch};

/// How long the read waits on an ask before it looks at what the
/// talk gained: no longer than he'd notice a reply come late.
const BEAT: Duration = Duration::from_millis(250);

/// How long it waits before it looks again for a log it couldn't
/// read: a session's log is first written at its first message.
const AGAIN: Duration = Duration::from_secs(1);

/// One thing a talk's read says.
#[derive(Debug, PartialEq)]
pub enum Said {
    /// The talk's newest stretch: said first, and again where all
    /// that was said is to be put down for it.
    Newest(Stretch),
    /// The stretch before the oldest said, as was asked for.
    Earlier(Stretch),
    /// Entries that carry on from the newest said.
    Gained(Vec<Entry>),
    /// The talk can't be read, or the stretch asked for can't. It
    /// is said once for each ask, and once when the talk stops
    /// being read, which is tried again until it is.
    Failed(Why),
}

/// Why a talk couldn't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The session has no log here: nothing was said in it yet, it
    /// is another machine's, or its log was swept from under a
    /// talk being read.
    Absent,
    /// Its log couldn't be read, in the system's words.
    Unread(String),
}

impl From<io::Error> for Why {
    fn from(why: io::Error) -> Self {
        match why.kind() {
            io::ErrorKind::NotFound => Self::Absent,
            _ => Self::Unread(why.to_string()),
        }
    }
}

/// One session's talk as it is being read. Dropped, its read
/// stops.
pub struct Talk(Sender<()>);

impl Talk {
    /// Starts reading the talk of `session` from its log under
    /// `folder`, pi's sessions folder on this machine, and says
    /// each thing read to `heard`.
    pub fn here(folder: PathBuf, session: String, heard: impl Fn(Said) + Send + 'static) -> Self {
        Self::paced(folder, session, heard, BEAT, AGAIN)
    }

    /// As `here`, looking at what the talk gained each `beat` and
    /// for a log it couldn't read each `again`.
    fn paced(
        folder: PathBuf,
        session: String,
        heard: impl Fn(Said) + Send + 'static,
        beat: Duration,
        again: Duration,
    ) -> Self {
        let (asks, asked) = mpsc::channel();
        thread::spawn(move || read(&folder, &session, &asked, &heard, beat, again));
        Self(asks)
    }

    /// Asks for the stretch before the oldest said.
    pub fn earlier(&self) {
        // A read still held has ended only where `heard` panicked,
        // and an ask of one that has is no ask.
        let _ = self.0.send(());
    }
}

/// Reads the talk of `session` under `folder` until `asked` is
/// dropped, saying each thing read to `heard`.
fn read(
    folder: &Path,
    session: &str,
    asked: &Receiver<()>,
    heard: &impl Fn(Said),
    beat: Duration,
    again: Duration,
) {
    // The talk as it is read, or why it isn't.
    let mut talk: Result<Here, Option<Why>> = Err(None);
    loop {
        if let Err(said) = &talk {
            match Here::of(folder, session) {
                Ok((here, newest)) => {
                    talk = Ok(here);
                    heard(Said::Newest(newest));
                }
                Err(why) => {
                    let why = Why::from(why);
                    if said.as_ref() != Some(&why) {
                        heard(Said::Failed(why.clone()));
                    }
                    talk = Err(Some(why));
                }
            }
        }
        let wait = if talk.is_ok() { beat } else { again };
        match (asked.recv_timeout(wait), &mut talk) {
            (Err(RecvTimeoutError::Disconnected), _) => return,
            (Ok(()), Ok(here)) => match here.earlier() {
                Ok(stretch) => heard(Said::Earlier(stretch)),
                Err(why) => heard(Said::Failed(why.into())),
            },
            (Ok(()), Err(why)) => heard(Said::Failed(why.clone().unwrap_or(Why::Absent))),
            (Err(RecvTimeoutError::Timeout), Ok(here)) => match here.gained() {
                Ok(Gained::Entries(entries)) if entries.is_empty() => {}
                Ok(Gained::Entries(entries)) => heard(Said::Gained(entries)),
                Ok(Gained::Anew(newest)) => heard(Said::Newest(newest)),
                // A log cut short was written anew, and is read so.
                Err(_) => talk = Err(None),
            },
            (Err(RecvTimeoutError::Timeout), Err(_)) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::mpsc::RecvTimeoutError;

    use serde_json::json;

    use super::*;
    use crate::record::talk::Before;
    use crate::wrote::{Folder, add, typed};

    const LOG: &str = "--src--/2026-12-09T10-00-00-000Z_s1.jsonl";

    /// How long a case waits on a thing that is to be said.
    const SOON: Duration = Duration::from_secs(10);
    /// A beat of a case's read, and one that never comes in it.
    const QUICK: Duration = Duration::from_millis(5);
    const NEVER: Duration = Duration::from_secs(600);

    /// The entry `id`, said after the entry `follows`.
    fn after(follows: &str, id: &str) -> serde_json::Value {
        let mut entry = typed(id, &format!("Said {id}"));
        entry["parentId"] = json!(follows);
        entry
    }

    /// The talk of `s1` under `folder` being read at `beat`, and
    /// what it says.
    fn read(folder: &Folder, beat: Duration) -> (Talk, Receiver<Said>) {
        let (says, said) = mpsc::channel();
        let heard = move |said| says.send(said).expect("the case hears its talk");
        let talk = Talk::paced(folder.0.clone(), "s1".to_owned(), heard, beat, QUICK);
        (talk, said)
    }

    /// The next thing said, as its kind and the ids it holds.
    fn next(said: &Receiver<Said>) -> (&'static str, String, Option<Before>) {
        let ids = |entries: &[Entry]| {
            let ids: Vec<&str> = entries.iter().map(|entry| &*entry.id).collect();
            ids.join(" ")
        };
        match said.recv_timeout(SOON).expect("the talk says a thing") {
            Said::Newest(held) => ("newest", ids(&held.entries), Some(held.before)),
            Said::Earlier(held) => ("earlier", ids(&held.entries), Some(held.before)),
            Said::Gained(entries) => ("gained", ids(&entries), None),
            Said::Failed(why) => ("failed", format!("{why:?}"), None),
        }
    }

    #[test]
    fn a_talk_is_said_its_newest_then_what_it_gains_and_what_is_before_as_asked() {
        let folder = Folder::of("talk-read");
        let long = "a line of his ".repeat(400_000);
        let wrote = [typed("e1", &long), after("e1", "e2")];
        let path = folder.log(LOG, None, &wrote);
        let (talk, said) = read(&folder, QUICK);
        assert_eq!(next(&said), ("newest", "e2".to_owned(), Some(Before::More)));
        // Looked at each beat, a talk that gains nothing says none.
        let quiet = said.recv_timeout(QUICK * 40);
        assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "nothing gained");
        add(&path, &[after("e2", "e3")]);
        assert_eq!(
            next(&said),
            ("gained", "e3".to_owned(), None),
            "as it grows"
        );
        talk.earlier();
        let first = ("earlier", "e1".to_owned(), Some(Before::Nothing));
        assert_eq!(next(&said), first, "what is before, once asked for");
        // He goes back to its first entry and carries on from there.
        add(&path, &[after("e1", "e4")]);
        let anew = ("newest", "e4".to_owned(), Some(Before::More));
        assert_eq!(next(&said), anew, "the talk he went back in, anew");
        // Its log written anew is read anew.
        folder.log(LOG, None, &[typed("e9", "New")]);
        let anew = ("newest", "e9".to_owned(), Some(Before::Nothing));
        assert_eq!(next(&said), anew, "a log written anew");
        drop(talk);
        let ended = said.recv_timeout(SOON);
        assert_eq!(
            ended,
            Err(RecvTimeoutError::Disconnected),
            "dropped, it stops"
        );
    }

    #[test]
    fn a_talk_that_cannot_be_read_says_why_once_and_is_read_when_it_can_be() {
        let folder = Folder::of("talk-read-absent");
        fs::create_dir_all(&folder.0).expect("the sessions folder");
        // A log that isn't there is looked for at a pace of its own.
        let (talk, said) = read(&folder, NEVER);
        assert_eq!(next(&said), ("failed", "Absent".to_owned(), None), "no log");
        // Looked for again and again, it is said the once.
        let quiet = said.recv_timeout(QUICK * 40);
        assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "said again");
        talk.earlier();
        assert_eq!(next(&said), ("failed", "Absent".to_owned(), None), "an ask");
        folder.log(LOG, None, &[typed("e1", "One")]);
        let newest = ("newest", "e1".to_owned(), Some(Before::Nothing));
        assert_eq!(next(&said), newest, "its first message");
    }

    #[test]
    fn a_stretch_that_cannot_be_read_is_said_to_whoever_asked_for_it() {
        let folder = Folder::of("talk-read-unread");
        let long = "a line of his ".repeat(400_000);
        let path = folder.log(LOG, None, &[typed("e1", &long), after("e1", "e2")]);
        let (talk, said) = read(&folder, NEVER);
        assert_eq!(next(&said), ("newest", "e2".to_owned(), Some(Before::More)));
        fs::remove_file(path).expect("the log is swept");
        talk.earlier();
        assert_eq!(
            next(&said),
            ("failed", "Absent".to_owned(), None),
            "its log gone"
        );
    }
}
