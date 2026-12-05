//! Asking GitHub inside the time the reader gives the program.
//!
//! sense-reader stops a program a minute after starting it and then
//! takes nothing it said, and the broker and GitHub may each take most
//! of a minute to say they can't answer (repos' broker.rs and
//! github.rs). So the program keeps a time of its own, well inside the
//! reader's: an asking that hasn't answered by then is left, and none is
//! begun with too little of it to go, so the reading ends itself with
//! what GitHub did answer said and the rest refused.
//!
//! What is said of an asking that failed is repos' own words for it,
//! never the message GitHub sent with its refusal: the journal keeps
//! this program's errors.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use repos::github::{GRAPHQL, Token};
use repos::{broker, github};
use serde_json::Value;

/// How long a reading may spend asking: the reader's minute, less the
/// time to say what was read and keep what was open.
pub const TIME: Duration = Duration::from_secs(45);

/// The least time an asking is begun with: under it GitHub wouldn't
/// have answered a query of ten units anyway.
pub const LEAST: Duration = Duration::from_secs(5);

/// Why a query went unasked once the reading's time had run short.
pub const OUT_OF_TIME: &str = "the reading's time ran out before GitHub was asked";

/// Why a query that was asked has no answer.
pub const NO_ANSWER_IN_TIME: &str = "GitHub didn't answer in the reading's time";

/// Asks GitHub through the machine's broker, for as long as a reading
/// has.
pub struct Asker {
    socket: PathBuf,
    /// The broker's token, once an asking has needed one.
    token: Option<Arc<Token>>,
    began: Instant,
    time: Duration,
    least: Duration,
}

impl Asker {
    /// One reading's asking through the broker at `socket`, with `time`
    /// from now to ask in, and no asking begun with under `least` of it
    /// to go.
    pub fn new(socket: PathBuf, time: Duration, least: Duration) -> Self {
        Self {
            socket,
            token: None,
            began: Instant::now(),
            time,
            least,
        }
    }

    /// GitHub's answer to `query`, or why there is none. The broker is
    /// asked for a token only once a query needs one.
    pub fn ask(&mut self, query: &str) -> Result<Value, String> {
        let left = self
            .time
            .checked_sub(self.began.elapsed())
            .filter(|left| *left >= self.least)
            .ok_or(OUT_OF_TIME)?;
        let (socket, held, query) = (self.socket.clone(), self.token.clone(), query.to_owned());
        let answered = within(left, move || {
            let token = match held {
                Some(token) => token,
                None => Arc::new(broker::token(&socket)?),
            };
            let answer =
                github::post(GRAPHQL, &token, &query).map_err(|failed| failed.plainly().to_owned());
            Ok::<_, String>((token, answer))
        });
        let (token, answer) = answered.ok_or(NO_ANSWER_IN_TIME)??;
        self.token = Some(token);
        answer
    }
}

/// What `ask` answers, where it does `within` that time. One that
/// doesn't is left asking on a thread of its own, which ends with the
/// program.
fn within<T: Send + 'static>(
    within: Duration,
    ask: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (answers, answered) = mpsc::channel();
    thread::spawn(move || {
        // Nobody is listening once its time has run out.
        let _ = answers.send(ask());
    });
    answered.recv_timeout(within).ok()
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::os::unix::net::UnixListener;

    use super::*;

    /// A stand-in broker at a socket of its own, which takes its one
    /// caller's asking and never answers it.
    fn silent_broker() -> (tempfile::TempDir, PathBuf) {
        let folder = tempfile::tempdir().expect("a folder");
        let socket = folder.path().join("github-broker.sock");
        let listener = UnixListener::bind(&socket).expect("the stand-in listens");
        thread::spawn(move || {
            let (mut caller, _) = listener.accept().expect("a caller");
            let mut asked = Vec::new();
            // It reads until its caller hangs up, which is past the test.
            let _ = caller.read_to_end(&mut asked);
        });
        (folder, socket)
    }

    #[test]
    fn an_asking_that_answers_in_time_is_taken_and_one_that_doesn_t_is_left() {
        assert_eq!(within(Duration::from_secs(600), || 4), Some(4));
        // An asking that waits for a word the test never sends.
        let (word, waited) = mpsc::channel::<()>();
        let left = within(Duration::from_millis(50), move || waited.recv());
        assert_eq!(left, None, "it was waited out");
        drop(word);
    }

    #[test]
    fn a_broker_slower_than_the_reading_s_time_is_left_and_nothing_more_is_asked() {
        // repos gives the broker forty seconds, most of the reader's
        // minute; the reading here has three, and wants one to ask in.
        let (_folder, socket) = silent_broker();
        let mut asker = Asker::new(socket, Duration::from_secs(3), Duration::from_secs(1));

        assert_eq!(
            asker.ask("query { viewer { login } }"),
            Err(NO_ANSWER_IN_TIME.to_owned()),
            "the broker's own forty seconds were waited out"
        );
        assert_eq!(
            asker.ask("query { viewer { login } }"),
            Err(OUT_OF_TIME.to_owned()),
            "an asking was begun with no time to go"
        );
    }

    #[test]
    fn a_broker_s_refusal_is_said_as_repos_says_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let mut asker = Asker::new(folder.path().join("github-broker.sock"), TIME, LEAST);

        let why = asker
            .ask("query { viewer { login } }")
            .expect_err("no broker listens there");

        assert!(why.starts_with("no GitHub broker answers at "), "{why}");
    }
}
