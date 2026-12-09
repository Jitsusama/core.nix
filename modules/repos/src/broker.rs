//! A token from the machine's GitHub broker, which holds the GitHub App's
//! key and mints its tokens. One can open and comment on pull requests
//! and issues as well as read (github-broker's mint.rs), so what keeps
//! repos to reading is `reads_only` in github.rs, not the token. The
//! broker's socket takes `token` and a newline and answers one line, `ok
//! <token> <when it lapses>` or `no <why>` (github-broker's wire.rs).
//! repos asks it alone, rather than taking the broker's crate and the
//! signing it carries. An answer in neither shape is never said on: it
//! may hold a token, and what repos says of a failure is kept, as in a
//! journal. The broker's why is GitHub's own sentence where GitHub
//! refused it a token, so a caller that keeps what it's told says the
//! refusal plainly ([`NoToken::plainly`]).

use std::fmt;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use crate::github::Token;

/// How long the broker has to answer: minting asks GitHub, which can take
/// a few seconds, and a refresh on a timer can wait for it.
const PATIENCE: Duration = Duration::from_secs(40);

/// Why the broker gave no token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoToken {
    why: String,
    /// How much of `why` is repos' own words; the broker's reason
    /// follows.
    own: usize,
}

impl NoToken {
    /// A failure said in repos' own words alone.
    fn own(why: String) -> Self {
        Self {
            own: why.len(),
            why,
        }
    }

    /// A failure in its caller's own words alone, as where a token was
    /// asked of something other than the broker.
    #[must_use]
    pub fn elsewhere(why: String) -> Self {
        Self::own(why)
    }

    /// The broker's refusal, for the `reason` it gave.
    #[must_use]
    pub fn refused(reason: &str) -> Self {
        let own = "the GitHub broker gave no token";
        Self {
            own: own.len(),
            why: format!("{own}: {reason}"),
        }
    }

    /// Why in repos' own words alone, without the broker's reason: for a
    /// place that keeps what it's told, as a journal, where a stranger's
    /// sentence has no business. The broker's own journal has the rest.
    #[must_use]
    pub fn plainly(&self) -> &str {
        self.why.get(..self.own).unwrap_or(&self.why)
    }
}

impl fmt::Display for NoToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}

/// A token from the broker at `socket`, or why there's none, the
/// broker's reason and all.
pub fn token(socket: &Path) -> Result<Token, String> {
    minted(socket).map_err(|none| none.to_string())
}

/// A token from the broker at `socket`, or why there's none, which can
/// be said with the broker's reason or without it.
pub fn minted(socket: &Path) -> Result<Token, NoToken> {
    let own = |why: String| NoToken::own(why);
    let caller = UnixStream::connect(socket).map_err(|why| {
        own(format!(
            "no GitHub broker answers at {}: {why}",
            socket.display()
        ))
    })?;
    caller
        .set_read_timeout(Some(PATIENCE))
        .map_err(|why| own(why.to_string()))?;
    (&caller)
        .write_all(b"token\n")
        .map_err(|why| own(format!("the GitHub broker hung up: {why}")))?;
    let mut said = String::new();
    BufReader::new(&caller)
        .read_line(&mut said)
        .map_err(|why| own(format!("the GitHub broker didn't answer: {why}")))?;
    let said = said.trim_end();
    match said.split_once(' ') {
        Some(("ok", rest)) => match rest.split_once(' ') {
            Some((token, _lapses)) if !token.is_empty() => Ok(Token::new(token.to_owned())),
            _ => Err(own("the GitHub broker answered half a token".to_owned())),
        },
        Some(("no", why)) => Err(NoToken::refused(why)),
        _ => Err(own(
            "the GitHub broker answered something that is no answer of its own".to_owned(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::thread;

    use super::*;

    /// A stand-in broker answering one caller with `answer`, at a socket of
    /// the test's own, and what the caller asked.
    fn broker(name: &str, answer: &'static str) -> (PathBuf, thread::JoinHandle<String>) {
        let socket = std::env::temp_dir().join(format!("repos-{}-{name}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("the stand-in listens");
        let asked = thread::spawn(move || {
            let (mut caller, _) = listener.accept().expect("a caller");
            let mut asked = [0; 6];
            caller.read_exact(&mut asked).expect("the caller asks");
            caller.write_all(answer.as_bytes()).expect("it answers");
            String::from_utf8_lossy(&asked).into_owned()
        });
        (socket, asked)
    }

    #[test]
    fn the_broker_s_token_is_taken_without_when_it_lapses() {
        let (socket, asked) = broker("ok", "ok ghs_stand-in 2026-11-15T16:00:00Z\n");
        assert_eq!(
            token(&socket).map(|token| token.header()),
            Ok("bearer ghs_stand-in".to_owned())
        );
        assert_eq!(asked.join().expect("the stand-in ends"), "token\n");
    }

    #[test]
    fn a_broker_refusing_says_why() {
        let (socket, _) = broker("no", "no the App isn't installed\n");
        assert_eq!(
            token(&socket).err(),
            Some("the GitHub broker gave no token: the App isn't installed".to_owned())
        );
    }

    #[test]
    fn a_refusal_said_plainly_leaves_the_broker_s_reason_out() {
        let (socket, _) = broker(
            "plain",
            "no GitHub refused a token (403): Bad credentials\n",
        );
        let none = minted(&socket).expect_err("the broker refused");
        assert_eq!(none.plainly(), "the GitHub broker gave no token");
        assert_eq!(
            none.to_string(),
            "the GitHub broker gave no token: GitHub refused a token (403): Bad credentials"
        );
        let nowhere = std::env::temp_dir().join(format!("repos-{}-gone.sock", std::process::id()));
        let _ = std::fs::remove_file(&nowhere);
        let none = minted(&nowhere).expect_err("nothing answers");
        assert_eq!(
            none.plainly(),
            none.to_string(),
            "repos' own words are whole"
        );
    }

    #[test]
    fn an_answer_out_of_shape_is_never_said_on() {
        for (name, answer) in [
            ("half", "ok ghs_stand-in\n"),
            ("else", "ghs_stand-in 2026-11-15T16:00:00Z\n"),
            ("bare", "ghs_stand-in\n"),
        ] {
            let (socket, _) = broker(name, answer);
            let why = token(&socket).expect_err("it is no token");
            assert!(
                !why.contains("ghs_stand-in"),
                "what the broker answered was said on: {why}"
            );
        }
    }

    #[test]
    fn no_broker_at_the_socket_says_where_it_looked() {
        let socket = std::env::temp_dir().join(format!("repos-{}-none.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let why = token(&socket).expect_err("nothing answers");
        assert!(
            why.starts_with(&format!("no GitHub broker answers at {}", socket.display())),
            "the failure didn't name the socket: {why}"
        );
    }
}
