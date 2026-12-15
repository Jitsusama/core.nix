//! Asking a sender's daemon whether a channel's notice that names no one
//! was one of the channel's posts, as slack-unreads answers `posted`
//! (modules/slack's posted.rs). It's asked once, on a thread of its own.
//! From a channel Joel reads every message of, an answer that doesn't
//! come in time, or isn't a post's, leaves the notice a reply in a thread
//! he follows, kept for him with no sound: losing a reply he'd want
//! among the many costs more than a post lying for him as one (Joel,
//! 2026-11-12: "i get major FOMO if I don't know"). From any other
//! channel only a post's answer moves it, to one that's to him
//! (addressed.rs).

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

use crate::addressed::Asked;

/// How long the daemon has to answer: Slack answers a channel's newest
/// messages in well under a second, and a knock later than this would
/// come too long after Slack's own.
pub const PATIENCE: Duration = Duration::from_secs(3);

/// The socket `posted` names, under the runtime folder where it isn't
/// absolute.
#[must_use]
pub fn socket(posted: &str, runtime: &Path) -> PathBuf {
    let named = Path::new(posted);
    if named.is_absolute() {
        named.to_path_buf()
    } else {
        runtime.join(named)
    }
}

/// What came of asking a daemon whether a notice was a post.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It said which: a post, or not.
    Post(bool),
    /// It answered that it couldn't say, as of a channel it hasn't named
    /// yet, or with nobody signed in.
    Unsaid,
    /// It couldn't be asked, or said nothing in time.
    Silent,
}

impl Answer {
    /// Whether it was a post, where the daemon said.
    #[must_use]
    pub fn post(self) -> Option<bool> {
        match self {
            Answer::Post(post) => Some(post),
            Answer::Unsaid | Answer::Silent => None,
        }
    }
}

/// The daemons that last went unheard, so the journal says when one
/// stops answering and when it's heard again, and nothing at each notice
/// between: an ask nobody answers leaves a post Joel was named in lying
/// with no sound, and nothing else would say why.
#[derive(Debug, Default)]
pub struct Silences(Mutex<BTreeSet<PathBuf>>);

impl Silences {
    /// None silent yet.
    #[must_use]
    pub const fn new() -> Silences {
        Silences(Mutex::new(BTreeSet::new()))
    }

    /// What the journal says of the daemon at `socket` now it answered
    /// so: a line as it falls silent, one as it's heard again, and none
    /// while it goes on as it was. One that answers it couldn't say is
    /// heard.
    pub fn line(&self, socket: &Path, answer: Answer) -> Option<String> {
        let mut silent = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let named = socket.display();
        if answer == Answer::Silent {
            silent.insert(socket.to_path_buf()).then(|| {
                format!(
                    "{named} isn't answering whether a channel's notice was a post; until it \
                     does, none is told from a reply in a thread Joel follows"
                )
            })
        } else {
            silent
                .remove(socket)
                .then(|| format!("{named} answers again whether a channel's notice was a post"))
        }
    }
}

/// What the daemon at `socket` says of the notice that came `at`, in
/// milliseconds since the epoch: whether it was a post, that it couldn't
/// say, or nothing, when it can't be asked or says nothing in `patience`.
#[must_use]
pub fn post(socket: &Path, asked: &Asked, at: i64, patience: Duration) -> Answer {
    let Some(said) = answered(socket, asked, at, patience) else {
        return Answer::Silent;
    };
    match said.get("post").and_then(Value::as_bool) {
        Some(post) => Answer::Post(post),
        None => Answer::Unsaid,
    }
}

/// The daemon's answer to the ask, or none where no line of JSON came.
fn answered(socket: &Path, asked: &Asked, at: i64, patience: Duration) -> Option<Value> {
    let mut stream = UnixStream::connect(socket).ok()?;
    stream.set_read_timeout(Some(patience)).ok()?;
    stream.set_write_timeout(Some(patience)).ok()?;
    let ask = json!({
        "id": 1, "ask": "posted", "channel": asked.channel, "words": asked.words, "at": at,
    });
    writeln!(stream, "{ask}").ok()?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).ok()?;
    serde_json::from_str(&line).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::thread::JoinHandle;

    fn asked() -> Asked {
        Asked {
            socket: "chat.sock".into(),
            channel: "busy".into(),
            words: "on it".into(),
        }
    }

    /// A daemon on a socket of the test's own answering the one ask with
    /// `answer`, or never once `answer` is none, and the ask it was sent.
    fn daemon(name: &str, answer: Option<&'static str>) -> (PathBuf, JoinHandle<String>) {
        let named = format!("notices-posted-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        let path = folder.join("chat.sock");
        let listener = UnixListener::bind(&path).expect("it listens");
        let heard = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("it's asked");
            let mut line = String::new();
            BufReader::new(stream.try_clone().expect("a clone"))
                .read_line(&mut line)
                .expect("the ask is read");
            match answer {
                Some(answer) => writeln!(stream, "{answer}").expect("it answers"),
                None => std::thread::sleep(Duration::from_millis(400)),
            }
            line
        });
        (path, heard)
    }

    #[test]
    fn a_post_and_a_reply_are_said_as_the_daemon_answers() {
        let (path, heard) = daemon("post", Some(r#"{"id": 1, "post": true}"#));
        let said = post(&path, &asked(), 10, PATIENCE);
        assert_eq!(said, Answer::Post(true), "a post");
        let ask: Value = serde_json::from_str(&heard.join().expect("it ran")).expect("JSON");
        let wanted = json!({"id": 1, "ask": "posted", "channel": "busy", "words": "on it",
            "at": 10});
        assert_eq!(ask, wanted, "the ask wasn't the daemon's");
        let (path, _) = daemon("reply", Some(r#"{"id": 1, "post": false}"#));
        let said = post(&path, &asked(), 10, PATIENCE);
        assert_eq!(said, Answer::Post(false), "a reply");
        assert_eq!(said.post(), Some(false), "a reply's word");
    }

    #[test]
    fn an_error_is_unsaid_and_silence_or_no_daemon_is_silent() {
        let error = r#"{"id": 1, "error": {"code": "unknown"}}"#;
        let (path, _) = daemon("error", Some(error));
        let said = post(&path, &asked(), 10, PATIENCE);
        assert_eq!(said, Answer::Unsaid, "an error");
        let (path, _) = daemon("silent", None);
        let quick = Duration::from_millis(100);
        let said = post(&path, &asked(), 10, quick);
        assert_eq!(said, Answer::Silent, "silence");
        let nowhere = std::env::temp_dir().join("notices-posted-nowhere.sock");
        let said = post(&nowhere, &asked(), 10, PATIENCE);
        assert_eq!(said, Answer::Silent, "no daemon");
        let none = [Answer::Unsaid.post(), Answer::Silent.post()];
        assert_eq!(none, [None, None], "neither says which");
    }

    #[test]
    fn the_journal_hears_a_daemon_fall_silent_once_and_once_that_it_answers_again() {
        let silences = Silences::new();
        let chat = Path::new("/run/user/7/daemons/chat.sock");
        let said = |answer| silences.line(chat, answer).unwrap_or_default();
        // One that answers, even that it can't say, is heard.
        let heard = [said(Answer::Post(true)), said(Answer::Unsaid)];
        assert_eq!(heard, ["", ""], "one heard was told of");
        let fell = said(Answer::Silent);
        let names = fell.contains("chat.sock") && fell.contains("isn't answering");
        assert!(names, "its falling silent wasn't said: {fell:?}");
        assert_eq!(said(Answer::Silent), "", "said at each notice");
        // Another's silence is its own.
        let other = silences.line(Path::new("/run/other.sock"), Answer::Silent);
        assert!(other.is_some(), "one daemon's silence hid another's");
        let back = said(Answer::Unsaid);
        assert!(back.contains("answers again"), "not said back: {back:?}");
        assert_eq!(said(Answer::Post(false)), "", "said back twice");
    }

    #[test]
    fn a_socket_not_absolute_is_the_runtime_folders() {
        let runtime = Path::new("/run/user/7");
        let under = socket("daemons/chat.sock", runtime);
        let wanted = Path::new("/run/user/7/daemons/chat.sock");
        assert_eq!(under, wanted, "under it");
        let absolute = socket("/tmp/chat.sock", runtime);
        assert_eq!(absolute, Path::new("/tmp/chat.sock"), "moved");
    }
}
