//! Asking a sender's daemon whether a channel's notice that names no one
//! was one of the channel's posts, as slack-unreads answers `posted`
//! (modules/slack's posted.rs). It's asked on a thread of its own, and
//! once more where the daemon doesn't know the channel yet and a post's
//! answer is all that would move the notice. From a channel Joel reads
//! every message of, an answer that doesn't come in time, or isn't a
//! post's, leaves the notice a reply in a thread he follows, kept for
//! him with no sound: losing a reply he'd want among the many costs
//! more than a post lying for him as one (Joel, 2026-11-12: "i get
//! major FOMO if I don't know"). From any other channel only a post's
//! answer moves it, to one that's to him (addressed.rs).
//!
//! The same daemon is asked what Joel set in its program, `addressed`
//! (modules/slack's settings.rs): his names there and the channels he
//! set to tell him every message, so nobody types either into a list.
//! It's asked as the notices daemon starts and every few minutes after,
//! sooner while it's still learning his bots, and what it last said
//! stands while it can't say, and through a restart (store.rs).

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

use crate::addressed::{Asked, Set};

/// How long the daemon has to answer: Slack answers a channel's newest
/// messages in well under a second, and a knock later than this would
/// come too long after Slack's own. For a thread's reply the daemon
/// asks Slack a few times more, and starts none of those once half of
/// this has gone (modules/slack's replied.rs).
pub const PATIENCE: Duration = Duration::from_secs(3);

/// How long after a daemon said it doesn't know a channel yet it's asked
/// once more: slack-unreads names its channels a few each round, half a
/// minute apart, so the next round may have named it, and the notice is
/// still near enough its post for the daemon to match them. A knock
/// this late is worth more than none for a post that names him; one
/// later still is worth little, so a channel many rounds from its name
/// is let lie.
pub const AGAIN: Duration = Duration::from_secs(35);

/// How long the daemon has to say what Joel set: it asks Slack for his
/// settings, his names and, the first time, each channel's name and
/// his groups, a dozen asks or more where a notice's is one, each with
/// ten seconds to answer, and nothing waits on it. A first read that
/// runs past this is said as one that failed and mends at the next,
/// the daemon having kept each name it was given.
pub const SETTING: Duration = Duration::from_secs(60);

/// How long what a daemon said he set stands before it's asked again:
/// a channel he sets to every message in Slack is of the many within
/// minutes, at three asks of Slack each time.
pub const STANDS: Duration = Duration::from_secs(600);

/// How long after a daemon couldn't say what he set it's asked again:
/// one not yet started, or signed out, answers soon after it can.
pub const RETRY: Duration = Duration::from_secs(60);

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
    /// It said one that names Joel in the program's own markup, as by
    /// a group he's in, which the notice's words may not show: a post,
    /// or not, a reply it found in its thread.
    Named(bool),
    /// It answered that it doesn't know the channel by that name yet: it
    /// names each as its rounds reach it, so it may know it a round on.
    Unknown,
    /// It answered that it can't say, as with nobody signed in or its
    /// program out of reach.
    Refused,
    /// It couldn't be asked, or said nothing in time.
    Silent,
}

impl Answer {
    /// Whether it was a post, where the daemon said.
    #[must_use]
    pub fn post(self) -> Option<bool> {
        match self {
            Answer::Post(post) | Answer::Named(post) => Some(post),
            Answer::Unknown | Answer::Refused | Answer::Silent => None,
        }
    }
}

/// The daemons that last didn't say, so the journal says when one stops
/// saying and when it says again, and nothing at each notice between:
/// an ask nobody answers leaves a post Joel was named in lying with no
/// sound, and nothing else would say why.
#[derive(Debug, Default)]
pub struct Silences(Mutex<BTreeSet<PathBuf>>);

impl Silences {
    /// None silent yet.
    #[must_use]
    pub const fn new() -> Silences {
        Silences(Mutex::new(BTreeSet::new()))
    }

    /// What the journal says of the daemon at `socket` now it answered
    /// so: a line as it stops saying, which tells one that isn't
    /// answering from one that answers it can't say, one as it says
    /// again, and none while it goes on as it was. One that doesn't
    /// know a channel yet says: it reached the daemon and its sign-in.
    pub fn line(&self, socket: &Path, answer: Answer) -> Option<String> {
        let mut silent = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let named = socket.display();
        let how = match answer {
            Answer::Silent => "isn't answering",
            Answer::Refused => "can't say",
            Answer::Post(_) | Answer::Named(_) | Answer::Unknown => {
                return silent
                    .remove(socket)
                    .then(|| format!("{named} says again whether a channel's notice was a post"));
            }
        };
        silent.insert(socket.to_path_buf()).then(|| {
            format!(
                "{named} {how} whether a channel's notice was a post; until it does, none \
                 is told from a reply in a thread Joel follows"
            )
        })
    }
}

/// What the daemon at `socket` says of the notice that came `at`, in
/// milliseconds since the epoch: whether it was a post, that it doesn't
/// know the channel yet, that it can't say, or nothing, when it can't be
/// asked or says nothing in `patience`.
#[must_use]
pub fn post(socket: &Path, asked: &Asked, at: i64, patience: Duration) -> Answer {
    let ask = json!({
        "id": 1, "ask": "posted", "channel": asked.channel, "words": asked.words, "at": at,
    });
    let Some(said) = answered(socket, &ask, patience) else {
        return Answer::Silent;
    };
    let flag = |name: &str| said.get(name).and_then(Value::as_bool);
    if let Some(post) = flag("post") {
        return if flag("named") == Some(true) {
            Answer::Named(post)
        } else {
            Answer::Post(post)
        };
    }
    match said.pointer("/error/code").and_then(Value::as_str) {
        Some("unknown") => Answer::Unknown,
        _ => Answer::Refused,
    }
}

/// Asks with `say`, tells the notice the answer with `told`, which says
/// whether that moved it, and gives the last answer and whether the
/// notice moved. A daemon that doesn't know the channel yet is no
/// answer: told at once, that raises a reply in a channel Joel reads
/// every message of with no wait. Where it moved nothing, as in any
/// other channel, where only a post's answer does, the daemon is asked
/// once more after `wait`, and never again, whatever it says.
pub fn settled(
    mut say: impl FnMut() -> Answer,
    mut told: impl FnMut(Answer) -> bool,
    wait: impl FnOnce(),
) -> (Answer, bool) {
    let first = say();
    let moved = told(first);
    if first != Answer::Unknown || moved {
        return (first, moved);
    }
    wait();
    let again = say();
    (again, told(again))
}

/// What the daemon at `socket` says Joel set in its program, or none
/// where it can't be asked, says nothing in `patience` or answers that
/// it can't say: an answer with none of his names in it is no reading
/// of his settings, and is never taken as his having set nothing.
#[must_use]
pub fn set(socket: &Path, patience: Duration) -> Option<Set> {
    let said = answered(socket, &json!({"id": 1, "ask": "addressed"}), patience)?;
    let names = said.get("names")?.as_array()?;
    if names.is_empty() {
        return None;
    }
    serde_json::from_value(said).ok()
}

/// Whether a daemon last said what Joel set in its program, so the
/// journal says when it first does or can't, and each time that turns,
/// with nothing between: until it first can, a channel he set to every
/// message in Slack knocks at each post, and
/// nothing else would say why. It says how many of each it read, never
/// which: the journal holds no word of a sender's. It says so again
/// as the bots the daemon knows grow, since it learns them over its
/// first minutes and the first count would else stand for the day.
/// Where it can't say and nothing it said before stands, the line says
/// that each of its notices is then taken as to him, since it's the
/// one clue to why the program went loud.
#[derive(Debug, Default)]
pub struct Reads {
    /// Whether anything was said yet.
    said: bool,
    /// How many bots the daemon knew when it last said, and whether it
    /// said it was still learning them: none where it couldn't say.
    bots: Option<(usize, bool)>,
    /// Whether a reading stands: one made since this began, or one
    /// kept from before it.
    stands: bool,
    /// Whether the daemon just said another number of bots than the
    /// time before, so it's likely still learning them.
    learning: bool,
}

impl Reads {
    /// One for a daemon of which a reading kept from before `stands`,
    /// or none does.
    #[must_use]
    pub fn after(stands: bool) -> Reads {
        Reads {
            stands,
            ..Reads::default()
        }
    }

    /// How long until the daemon is asked again, where what it said
    /// would stand for `stands`: no longer than after a failed read
    /// while its bots still change in number. It learns them a few a
    /// round after a boot, and each it has learned and this hasn't
    /// heard of knocks as a person does.
    #[must_use]
    pub fn again(&self, stands: Duration) -> Duration {
        if self.learning {
            stands.min(RETRY)
        } else {
            stands
        }
    }

    /// What the journal says of the daemon at `socket` now it said
    /// `set`, or couldn't.
    pub fn line(&mut self, socket: &Path, set: Option<&Set>) -> Option<String> {
        let read = set.map(|set| (set.bots.len(), set.learning));
        let counted = |read: Option<(usize, bool)>| read.map(|(bots, _)| bots);
        self.learning = read.is_some() && counted(self.bots) != counted(read);
        if self.said && self.bots == read {
            return None;
        }
        let stood = self.stands;
        (self.said, self.bots, self.stands) = (true, read, stood || read.is_some());
        let named = socket.display();
        let (bots, still) = read.unwrap_or_default();
        let more = if still {
            ", and is still learning them, so each it said before stands"
        } else {
            ""
        };
        Some(match set {
            Some(set) if set.every_unset => format!(
                "{named} says what Joel set in it: {} of his names, and every channel \
                 tells him every message but {}; it knows {bots} bots that write to \
                 him{more}",
                set.names.len(),
                set.not_every.len()
            ),
            Some(set) => format!(
                "{named} says what Joel set in it: {} of his names and {} channels that \
                 tell him every message; it knows {bots} bots that write to him{more}",
                set.names.len(),
                set.every_message.len()
            ),
            None if stood => format!(
                "{named} can't say what Joel set in it; until it does, what it last said \
                 stands"
            ),
            None => format!(
                "{named} can't say what Joel set in it, and nothing it said before is \
                 kept; until it does, each of its notices of a known shape is taken as \
                 to him"
            ),
        })
    }
}

/// The daemon's answer to `ask`, or none where no line of JSON came.
fn answered(socket: &Path, ask: &Value, patience: Duration) -> Option<Value> {
    let mut stream = UnixStream::connect(socket).ok()?;
    stream.set_read_timeout(Some(patience)).ok()?;
    stream.set_write_timeout(Some(patience)).ok()?;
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
        // One said to name him is that, and still the post or the reply
        // it was said to be.
        let named = r#"{"id": 1, "post": true, "named": true}"#;
        let (path, _) = daemon("named", Some(named));
        let said = post(&path, &asked(), 10, PATIENCE);
        let wanted = (Answer::Named(true), Some(true));
        assert_eq!((said, said.post()), wanted, "named");
        let unnamed = r#"{"id": 1, "post": true, "named": false}"#;
        let (path, _) = daemon("unnamed", Some(unnamed));
        let said = post(&path, &asked(), 10, PATIENCE);
        assert_eq!(said, Answer::Post(true), "a post naming no one");
        let reply = r#"{"id": 1, "post": false, "named": true}"#;
        let (path, _) = daemon("named-reply", Some(reply));
        let said = post(&path, &asked(), 10, PATIENCE);
        let wanted = (Answer::Named(false), Some(false));
        assert_eq!((said, said.post()), wanted, "a reply said named");
    }

    #[test]
    fn an_error_is_told_by_its_code_and_silence_or_no_daemon_is_silent() {
        let error = r#"{"id": 1, "error": {"code": "unknown"}}"#;
        let (path, _) = daemon("error", Some(error));
        let said = post(&path, &asked(), 10, PATIENCE);
        assert_eq!(said, Answer::Unknown, "a channel not named yet");
        for code in ["signed-out", "refused"] {
            let error = format!(r#"{{"id": 1, "error": {{"code": "{code}"}}}}"#);
            let error: &'static str = error.leak();
            let (path, _) = daemon(code, Some(error));
            let said = post(&path, &asked(), 10, PATIENCE);
            assert_eq!(said, Answer::Refused, "{code}");
        }
        let (path, _) = daemon("silent", None);
        let quick = Duration::from_millis(100);
        let said = post(&path, &asked(), 10, quick);
        assert_eq!(said, Answer::Silent, "silence");
        let nowhere = std::env::temp_dir().join("notices-posted-nowhere.sock");
        let said = post(&nowhere, &asked(), 10, PATIENCE);
        assert_eq!(said, Answer::Silent, "no daemon");
        let none = [Answer::Unknown, Answer::Refused, Answer::Silent].map(Answer::post);
        assert_eq!(none, [None, None, None], "none says which");
    }

    /// What `settled` came to where the daemon says each of `answers` in
    /// turn and an answer moves the notice where `taken` says so: the
    /// last answer, whether it moved, what the notice was told and how
    /// often it waited.
    fn settling(
        answers: &[Answer],
        taken: impl Fn(Option<bool>) -> bool,
    ) -> (Answer, bool, Vec<Option<bool>>, u32) {
        let mut answers = answers.iter().copied();
        let (mut heard, mut waits) = (Vec::new(), 0);
        let (last, moved) = settled(
            || answers.next().expect("asked more often than it should be"),
            |answer| {
                heard.push(answer.post());
                taken(answer.post())
            },
            || waits += 1,
        );
        (last, moved, heard, waits)
    }

    #[test]
    fn a_channel_not_yet_named_is_asked_of_once_more_only_where_a_post_alone_moves_it() {
        use Answer::{Post, Refused, Silent, Unknown};
        let a_post = |post: Option<bool>| post == Some(true);
        // A quiet channel's: nothing moves it but a post, a round on.
        let late = settling(&[Unknown, Post(true)], a_post);
        assert_eq!(late, (Post(true), true, vec![None, Some(true)], 1), "late");
        // Still unknown then, it's let lie: a third ask would panic.
        let never = settling(&[Unknown, Unknown], a_post);
        assert_eq!(never, (Unknown, false, vec![None, None], 1), "never named");
        // A busy channel's is raised as a reply at once, with no wait.
        let busy = settling(&[Unknown], |post| post != Some(true));
        assert_eq!(busy, (Unknown, true, vec![None], 0), "a busy channel's");
        // And any other answer is the answer.
        for said in [Post(true), Post(false), Refused, Silent] {
            let (last, _, heard, waits) = settling(&[said], a_post);
            assert_eq!(
                (last, heard, waits),
                (said, vec![said.post()], 0),
                "{said:?}"
            );
        }
    }

    #[test]
    fn the_journal_hears_a_daemon_fall_silent_once_and_once_that_it_answers_again() {
        let silences = Silences::new();
        let chat = Path::new("/run/user/7/daemons/chat.sock");
        let said = |answer| silences.line(chat, answer).unwrap_or_default();
        // One that answers, even that it doesn't know the channel yet, is
        // heard.
        let heard = [said(Answer::Post(true)), said(Answer::Unknown)];
        assert_eq!(heard, ["", ""], "one heard was told of");
        let fell = said(Answer::Silent);
        let names = fell.contains("chat.sock") && fell.contains("isn't answering");
        assert!(names, "its falling silent wasn't said: {fell:?}");
        assert_eq!(said(Answer::Silent), "", "said at each notice");
        // Another's silence is its own.
        let other = silences.line(Path::new("/run/other.sock"), Answer::Silent);
        assert!(other.is_some(), "one daemon's silence hid another's");
        // One that can't say, then says nothing, is one outage, said once.
        let outage = [said(Answer::Refused), said(Answer::Silent)];
        assert_eq!(outage, ["", ""], "an outage said again as it went on");
        let back = said(Answer::Unknown);
        assert!(back.contains("says again"), "not said back: {back:?}");
        assert_eq!(said(Answer::Post(false)), "", "said back twice");
        let cant = said(Answer::Refused);
        assert!(
            cant.contains("can't say"),
            "its refusing wasn't said: {cant:?}"
        );
        assert_eq!(said(Answer::Refused), "", "said at each notice");
    }

    #[test]
    fn what_he_set_is_read_as_the_daemon_answers_and_a_refusal_is_no_reading() {
        let said = r#"{"id": 1, "names": ["ada"], "everyMessage": ["busy"],
            "everyUnset": false, "notEvery": []}"#;
        let (path, heard) = daemon("set", Some(said.replace('\n', " ").leak()));
        let read = set(&path, PATIENCE).expect("it reads");
        assert_eq!(read.names, ["ada"], "his names");
        assert_eq!(read.every_message, ["busy"], "his channels");
        assert!(!read.every_unset && read.not_every.is_empty(), "{read:?}");
        assert_eq!(read.bots, Vec::<String>::new(), "bots it never said");
        let ask: Value = serde_json::from_str(&heard.join().expect("it ran")).expect("JSON");
        assert_eq!(ask, json!({"id": 1, "ask": "addressed"}), "the ask");
        // A refusal, an answer with no names and silence are none, never
        // his having set nothing.
        let refused = r#"{"id": 1, "error": {"code": "signed-out"}}"#;
        let nameless = r#"{"id": 1, "names": [], "everyMessage": ["busy"]}"#;
        let none = [
            ("set-refused", refused),
            ("set-empty", r#"{"id": 1}"#),
            ("set-nameless", nameless),
        ];
        for (name, answer) in none {
            let (path, _) = daemon(name, Some(answer));
            assert_eq!(set(&path, PATIENCE), None, "{name}");
        }
        let (path, _) = daemon("set-silent", None);
        assert_eq!(set(&path, Duration::from_millis(100)), None, "silence");
    }

    #[test]
    fn the_journal_hears_what_was_read_by_its_counts_once_and_each_time_it_turns() {
        let chat = Path::new("/run/user/7/daemons/chat.sock");
        let read: Set = serde_json::from_value(json!({
            "names": ["ada", "Ada L"], "everyMessage": ["secret-plans"],
            "bots": ["Secret Bot", "Deploys", "Pager"],
        }))
        .expect("it reads");
        let mut reads = Reads::default();
        let first = reads.line(chat, Some(&read)).unwrap_or_default();
        let counts = first.contains("2 of his names") && first.contains("1 channels");
        assert!(counts, "not said by its counts: {first:?}");
        assert!(
            first.contains("3 bots"),
            "its bots weren't counted: {first:?}"
        );
        assert!(
            !first.contains("secret-plans") && !first.contains("Secret Bot"),
            "a channel or a bot was named: {first}"
        );
        // The first count may be of a daemon still learning, so it's
        // asked again within a failed read's wait; the same count twice
        // stands its whole while.
        assert_eq!(reads.again(STANDS), RETRY, "a first count stood");
        assert_eq!(reads.line(chat, Some(&read)), None, "said at each read");
        assert_eq!(reads.again(STANDS), STANDS, "one settled asked soon");
        // The daemon learns its bots over its first minutes, so one
        // more known is said, and the same read again isn't.
        let mut more = read.clone();
        more.bots.push("Standup".into());
        let grown = reads.line(chat, Some(&more)).unwrap_or_default();
        assert!(
            grown.contains("4 bots"),
            "a bot more went unsaid: {grown:?}"
        );
        assert_eq!(reads.again(STANDS), RETRY, "one learning stood");
        assert_eq!(reads.line(chat, Some(&more)), None, "said at each read");
        let fell = reads.line(chat, None).unwrap_or_default();
        assert!(
            fell.contains("can't say") && fell.contains("what it last said stands"),
            "its failing wasn't said as what it is: {fell:?}"
        );
        assert_eq!(reads.line(chat, None), None, "said at each try");
        assert!(reads.line(chat, Some(&read)).is_some(), "not said back");
        // One that can't say from the first has said nothing that
        // stands, and the journal says what that makes of its notices.
        let never = Reads::default().line(chat, None).unwrap_or_default();
        assert!(
            never.contains("nothing it said before is kept") && never.contains("to him"),
            "one never read wasn't said as that: {never:?}"
        );
        // A daemon still learning his bots is said so, since those it
        // said before stand meanwhile, and once more as it's done.
        let mut reads = Reads::default();
        let filling = Set {
            learning: true,
            ..read.clone()
        };
        let still = reads.line(chat, Some(&filling)).unwrap_or_default();
        assert!(
            still.contains("still learning them"),
            "one still learning wasn't said so: {still:?}"
        );
        assert_eq!(reads.line(chat, Some(&filling)), None, "said at each read");
        let done = reads.line(chat, Some(&read)).unwrap_or_default();
        assert!(
            done.contains("3 bots") && !done.contains("still learning"),
            "its being done wasn't said: {done:?}"
        );
        // Where a reading was kept from before, that one stands.
        let kept = Reads::after(true).line(chat, None).unwrap_or_default();
        assert!(
            kept.contains("what it last said stands"),
            "one kept wasn't said to stand: {kept:?}"
        );
        let all = Set {
            every_unset: true,
            not_every: vec!["quiet".into()],
            ..read
        };
        let said = Reads::default().line(chat, Some(&all)).unwrap_or_default();
        assert!(
            said.contains("every channel") && said.contains("but 1"),
            "{said:?}"
        );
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
