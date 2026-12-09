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
//! never the message GitHub sent with its refusal, nor the reason the
//! broker gave for its own, which is GitHub's sentence where GitHub
//! refused the broker: the journal keeps this program's errors.

use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use repos::broker::{self, NoToken};
use repos::github::{self, Failed, GRAPHQL, Token};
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

/// Why a query has no answer where the broker hadn't yet given the
/// token to ask it with.
pub const NO_TOKEN_IN_TIME: &str = "the GitHub broker gave no token in the reading's time";

/// Why a query has no answer where gh hadn't yet given its token.
pub const NO_GH_TOKEN_IN_TIME: &str = "gh gave no token in the reading's time";

/// What gives a token, as the machine's broker does.
type Mint = Arc<dyn Fn() -> Result<Token, NoToken> + Send + Sync>;

/// What asks GitHub a query with a token.
type Post = Arc<dyn Fn(&Token, &str) -> Result<Value, Failed> + Send + Sync>;

/// Asks GitHub through the machine's broker, for as long as a reading
/// has.
pub struct Asker {
    mint: Mint,
    post: Post,
    /// The broker's token, from when the broker gives it: an asking
    /// left at its time may have had it and been waiting on GitHub.
    token: Arc<OnceLock<Arc<Token>>>,
    began: Instant,
    time: Duration,
    least: Duration,
    /// Why a query has no answer where no token was given in time.
    untokened: &'static str,
}

impl Asker {
    /// One reading's asking through the broker at `socket`, with `time`
    /// from now to ask in, and no asking begun with under `least` of it
    /// to go.
    pub fn new(socket: PathBuf, time: Duration, least: Duration) -> Self {
        Self::through(
            move || broker::minted(&socket),
            |token, query| github::post(GRAPHQL, token, query),
            time,
            least,
        )
    }

    /// One reading's asking as [`Asker::new`] makes it, with what gives
    /// a token and what asks with one named, so each can be stood in
    /// for.
    pub fn through(
        mint: impl Fn() -> Result<Token, NoToken> + Send + Sync + 'static,
        post: impl Fn(&Token, &str) -> Result<Value, Failed> + Send + Sync + 'static,
        time: Duration,
        least: Duration,
    ) -> Self {
        Self {
            mint: Arc::new(mint),
            post: Arc::new(post),
            token: Arc::default(),
            began: Instant::now(),
            time,
            least,
            untokened: NO_TOKEN_IN_TIME,
        }
    }

    /// This asking, saying `why` where what gives its token gave none in
    /// time, as where it isn't the broker.
    #[must_use]
    pub fn untokened(mut self, why: &'static str) -> Self {
        self.untokened = why;
        self
    }

    /// Whether the broker has given a token, so what failed since is
    /// GitHub's and not the broker's.
    pub fn reached(&self) -> bool {
        self.token.get().is_some()
    }

    /// GitHub's answer to `query`, or why there is none. The broker is
    /// asked for a token only once a query needs one, and once a
    /// reading.
    pub fn ask(&mut self, query: &str) -> Result<Value, String> {
        let left = self
            .time
            .checked_sub(self.began.elapsed())
            .filter(|left| *left >= self.least)
            .ok_or(OUT_OF_TIME)?;
        let (mint, post) = (Arc::clone(&self.mint), Arc::clone(&self.post));
        let (held, query) = (Arc::clone(&self.token), query.to_owned());
        let answered = within(left, move || {
            let token = if let Some(token) = held.get() {
                Arc::clone(token)
            } else {
                let minted = mint().map_err(|none| none.plainly().to_owned())?;
                Arc::clone(held.get_or_init(|| Arc::new(minted)))
            };
            post(&token, &query).map_err(|failed| failed.plainly().to_owned())
        });
        // What wasn't answered in time is the broker's to say where it
        // hadn't given its token, and GitHub's where it had.
        let slow = || {
            if self.reached() {
                NO_ANSWER_IN_TIME
            } else {
                self.untokened
            }
        };
        answered.ok_or_else(slow)?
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
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::json;

    use super::*;

    /// A stand-in broker at a socket of its own, which gives each caller
    /// a token, and how many callers it has had.
    fn giving_broker() -> (tempfile::TempDir, PathBuf, Arc<AtomicUsize>) {
        let folder = tempfile::tempdir().expect("a folder");
        let socket = folder.path().join("github-broker.sock");
        let listener = UnixListener::bind(&socket).expect("the stand-in listens");
        let callers = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&callers);
        thread::spawn(move || {
            for caller in listener.incoming() {
                let mut caller = caller.expect("a caller");
                counted.fetch_add(1, Ordering::SeqCst);
                let mut asked = [0; 6];
                caller.read_exact(&mut asked).expect("the caller asks");
                caller
                    .write_all(b"ok ghs_stand-in 2026-11-15T16:00:00Z\n")
                    .expect("it answers");
            }
        });
        (folder, socket, callers)
    }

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
            Err(NO_TOKEN_IN_TIME.to_owned()),
            "the broker's own forty seconds were waited out"
        );
        assert!(!asker.reached(), "the broker gave no token");
        assert_eq!(
            asker.ask("query { viewer { login } }"),
            Err(OUT_OF_TIME.to_owned()),
            "an asking was begun with no time to go"
        );
    }

    #[test]
    fn a_github_slower_than_the_reading_s_time_is_left_and_the_broker_not_blamed() {
        let (_folder, socket, _) = giving_broker();
        let mint = move || broker::minted(&socket);
        // A GitHub that takes the query and never answers it.
        let silent = |_: &Token, _: &str| loop {
            thread::park();
        };
        // Five seconds, so a broker on a loaded machine has given its
        // token well before they are up.
        let mut asker =
            Asker::through(mint, silent, Duration::from_secs(5), Duration::from_secs(1));

        assert_eq!(
            asker.ask("query { viewer { login } }"),
            Err(NO_ANSWER_IN_TIME.to_owned())
        );
        assert!(asker.reached(), "the broker did give its token");
    }

    #[test]
    fn a_token_slow_from_elsewhere_is_said_in_its_own_words() {
        // What gives the token waits for a word the test never sends.
        let (word, waited) = mpsc::channel::<()>();
        let waited = std::sync::Mutex::new(waited);
        let mint = move || {
            let _ = waited.lock().expect("one asking").recv();
            Err(NoToken::elsewhere("no word".to_owned()))
        };
        let mut asker = Asker::through(
            mint,
            |_, _| Ok(json!({})),
            Duration::from_secs(2),
            LEAST / 5,
        )
        .untokened(NO_GH_TOKEN_IN_TIME);

        assert_eq!(
            asker.ask("query { viewer { login } }"),
            Err(NO_GH_TOKEN_IN_TIME.to_owned())
        );
        drop(word);
    }

    #[test]
    fn no_broker_at_the_socket_is_said_as_repos_says_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let mut asker = Asker::new(folder.path().join("github-broker.sock"), TIME, LEAST);

        let why = asker
            .ask("query { viewer { login } }")
            .expect_err("no broker listens there");

        assert!(why.starts_with("no GitHub broker answers at "), "{why}");
        assert!(!asker.reached(), "no broker gave a token");
    }

    #[test]
    fn no_asking_is_begun_with_less_time_to_go_than_the_least() {
        // With time to go, the socket nobody listens at would be said.
        let folder = tempfile::tempdir().expect("a folder");
        let socket = folder.path().join("github-broker.sock");
        let mut asker = Asker::new(socket, Duration::from_secs(3), Duration::from_secs(5));

        assert_eq!(
            asker.ask("query { viewer { login } }"),
            Err(OUT_OF_TIME.to_owned())
        );
    }

    #[test]
    fn the_broker_s_reason_and_github_s_message_are_never_said() {
        let refusing = || {
            Err(NoToken::refused(
                "GitHub refused a token (401): Bad credentials",
            ))
        };
        let mut asker = Asker::through(refusing, |_, _| Ok(json!({})), TIME, LEAST);
        assert_eq!(
            asker.ask("query { viewer { login } }"),
            Err("the GitHub broker gave no token".to_owned())
        );

        let refused = |_: &Token, _: &str| {
            let failed = Failed::from("GitHub refused the sign-in (403 Forbidden)".to_owned());
            Err(failed.saying(Some("API rate limit exceeded for installation 1234")))
        };
        let (_folder, socket, _) = giving_broker();
        let mint = move || broker::minted(&socket);
        let mut asker = Asker::through(mint, refused, TIME, LEAST);
        assert_eq!(
            asker.ask("query { viewer { login } }"),
            Err("GitHub refused the sign-in (403 Forbidden)".to_owned())
        );
        assert!(asker.reached(), "the broker did give its token");
    }

    #[test]
    fn the_broker_is_asked_for_one_token_a_reading() {
        let (_folder, socket, callers) = giving_broker();
        let mint = move || broker::minted(&socket);
        let post = |token: &Token, query: &str| Ok(json!({"by": token.header(), "asked": query}));
        let mut asker = Asker::through(mint, post, TIME, LEAST);

        for query in ["query { a }", "query { b }"] {
            assert_eq!(
                asker.ask(query),
                Ok(json!({"by": "bearer ghs_stand-in", "asked": query}))
            );
        }

        assert_eq!(callers.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_reading_s_time_ends_well_inside_the_reader_s() {
        // What is left is for saying what was read and keeping what was
        // open, and for a machine under load to do both late.
        let reader = sense_reader::round::Patience::default().reading;
        assert!(
            TIME + Duration::from_secs(10) <= reader,
            "the reader stops a program at {reader:?}, and it asks for {TIME:?}"
        );
    }
}
