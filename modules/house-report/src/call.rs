//! Whether a call is on at this machine, for the shaped one, whose agents'
//! downloads share the line a call here does (modules/shaper/src/house.rs
//! holds their cap while one is said). a-call-is-on answers it, asked about
//! this machine alone (`--here`), since asking it of peers would have each
//! machine hold the other's word up. It's asked on a thread of its own every
//! `EVERY`, so one that hangs holds up no report, and is stopped once it
//! has taken `PATIENCE`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// How often a-call-is-on is asked.
const EVERY: Duration = Duration::from_secs(2);

/// How long an ask may take before it's stopped and counted as no answer.
const PATIENCE: Duration = Duration::from_secs(5);

/// How old an answer may be and still be said: past it the asks have
/// stopped answering, and a call said on would hold the cap for nothing.
const STALE: Duration = Duration::from_secs(8);

/// a-call-is-on's last answer, and when it came: whether a call is on, or
/// why it couldn't say.
type Answer = (Result<bool, String>, Instant);

/// a-call-is-on's answers, as its thread last heard them.
#[derive(Clone, Debug, Default)]
pub struct Heard(Arc<Mutex<Option<Answer>>>);

impl Heard {
    /// Asks `program --here` every `EVERY` on a thread of its own, for as
    /// long as the reporter runs.
    pub fn start(program: PathBuf) -> Self {
        let heard = Heard::default();
        let kept = heard.clone();
        thread::spawn(move || {
            loop {
                let answer = ask(&program);
                *kept.0.lock().unwrap_or_else(PoisonError::into_inner) =
                    Some((answer, Instant::now()));
                thread::sleep(EVERY);
            }
        });
        heard
    }

    /// Whether a call is on at `now`, by an answer within `STALE`, or why
    /// that can't be said.
    pub fn now(&self, now: Instant) -> Result<bool, String> {
        let last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match &*last {
            Some((answer, at)) if now.saturating_duration_since(*at) <= STALE => answer.clone(),
            Some(_) => Err("a-call-is-on hasn't answered lately".to_owned()),
            None => Err("a-call-is-on hasn't answered yet".to_owned()),
        }
    }
}

/// What the shaped machine is told of a call, as house.rs reads it.
pub fn text(on: bool) -> &'static str {
    if on { "call on" } else { "call off" }
}

/// Asks `program --here` whether a call is on, stopping it past
/// `PATIENCE`.
fn ask(program: &Path) -> Result<bool, String> {
    let mut child = Command::new(program)
        .arg("--here")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("{} can't be run: {error}", program.display()))?;
    let deadline = Instant::now() + PATIENCE;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return answer(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(50)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{} didn't answer within 5 s", program.display()));
            }
            Err(error) => return Err(format!("{} can't be waited on: {error}", program.display())),
        }
    }
}

/// What a-call-is-on's exit says, as the terminal kit's questions answer:
/// 0 a call is on, 1 none is, 69 it can't tell.
fn answer(status: ExitStatus) -> Result<bool, String> {
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        Some(69) => Err("a-call-is-on can't tell".to_owned()),
        Some(code) => Err(format!("a-call-is-on exited {code}")),
        None => Err("a-call-is-on was stopped by a signal".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_is_on_s_exit_says_whether_a_call_is_on() {
        // `true` and `false` stand in for a-call-is-on: each ignores
        // `--here` and exits 0 or 1, as a-call-is-on does while a call is
        // on or none is.
        assert_eq!(ask(Path::new("true")), Ok(true), "exit 0 wasn't a call");
        assert_eq!(ask(Path::new("false")), Ok(false), "exit 1 was a call");
        assert!(
            ask(Path::new("/no/such/a-call-is-on")).is_err(),
            "a program that can't be run said whether a call is on"
        );
    }

    #[test]
    fn an_answer_is_said_only_while_it_s_fresh() {
        let heard = Heard::default();
        let at = Instant::now();
        assert!(heard.now(at).is_err(), "no answer yet said one");
        *heard.0.lock().expect("unpoisoned") = Some((Ok(true), at));
        assert_eq!(
            heard.now(at + STALE),
            Ok(true),
            "a fresh answer went unsaid"
        );
        assert!(
            heard.now(at + STALE + Duration::from_millis(1)).is_err(),
            "a stale answer was said"
        );
        assert_eq!(
            (text(true), text(false)),
            ("call on", "call off"),
            "a call isn't told as house.rs reads it"
        );
    }
}
