//! Asking `pi-carry` to settle a carry: the program run in the node's
//! own environment and its realm, what it says beside its lines sent
//! to the node's log, and how it ended, read apart from what a
//! settling makes of that.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::{Outcome, Settler, judged, said_beside};
use crate::carry::PI_CARRY;
use crate::carry::kept::Kept;

pub(crate) mod left_unwhole;
mod recorded;

/// How asking `pi-carry` to settle a carry ended.
pub(super) enum Ran {
    /// It was asked nothing, since what the carry names can't be
    /// said to it, which no later ask mends: why.
    Unnamed(String),
    /// It didn't run, saying why.
    NotRun(io::Error),
    /// A signal ended it part way.
    Signalled,
    /// It ended with this code, having written this.
    Ended(i32, Vec<u8>),
}

impl Settler {
    /// The program asked, `pi-carry` as this node names it, for
    /// whatever else of the node's asks it a word.
    #[must_use]
    pub fn program(&self) -> &Path {
        &self.settles.program
    }

    /// How long one settling may take before the log says it is
    /// waited on, by which the node bounds an ask of the program
    /// that changes nothing.
    #[must_use]
    pub fn answers_within(&self) -> Duration {
        self.settles.answers_within
    }

    /// Asks `pi-carry` to settle `carry`, in the node's own environment
    /// and its realm,
    /// saying in the node's log when it takes longer than it may and
    /// waiting on, never ending it part way, since a settling cut short
    /// could leave some trees gone and others kept. None where what it
    /// came to can't be told, as when a signal ended it.
    pub(super) fn ask(&self, carry: &Kept) -> Option<Outcome> {
        let address = carry.said("address");
        match self.run(carry, None) {
            Ran::Unnamed(why) => Some(Outcome::Kept(why)),
            // What asked nothing keeps no line, so a node started afresh
            // asks again once pi-carry runs and settles.
            Ran::NotRun(error) => {
                said!(
                    "{PI_CARRY} didn't run to settle {address}'s carry: {error}; it is asked \
                     again once the node starts afresh"
                );
                None
            }
            Ran::Signalled => {
                said!(
                    "{PI_CARRY} settle of {address}'s carry was ended by a signal; it is asked \
                     again once the node starts afresh"
                );
                None
            }
            // A pi-carry that refuses the form as asked wrongly asked
            // nothing: one from before settling exits 2, and once pi-carry
            // keeps core.nix's exit table it gives 64 for that refusal.
            Ran::Ended(code @ (2 | 64), _) => {
                said!(
                    "{PI_CARRY} here can't settle {address}'s carry: it exited {code}, and is \
                     asked again once the node starts afresh"
                );
                None
            }
            Ran::Ended(code, output) => Some(judged(code, &output)),
        }
    }

    /// Runs `pi-carry settle` for `carry`, of its one tree `tree` where
    /// that is named, to its end, and says how it ended. It says in
    /// the node's log when the program takes longer than it may and
    /// waits on, never ending it part way. What it said of how the
    /// session left is kept as it ends ([`recorded`]), where it was
    /// asked of the whole carry and didn't refuse the ask as put.
    pub(super) fn run(&self, carry: &Kept, tree: Option<&str>) -> Ran {
        for field in ["quest", "session"] {
            let value = carry.said(field);
            if value.is_empty() {
                return Ran::Unnamed(format!("it names no {field}"));
            }
            if value.starts_with('-') {
                return Ran::Unnamed(format!("its {field} {value} would be read as a flag"));
            }
        }
        let asked = Command::new(&self.settles.program)
            .args([
                "settle",
                carry.said("quest"),
                "--session",
                carry.said("session"),
            ])
            .args(tree.iter().flat_map(|tree| ["--tree", *tree]))
            .env("MYCELIUM_REALM", &self.settles.realm)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            // What it says beside its lines goes to the node's own log,
            // through its writer, which escapes what it quotes.
            .stderr(Stdio::piped())
            .spawn();
        let mut asked = match asked {
            Ok(asked) => asked,
            Err(error) => return Ran::NotRun(error),
        };
        if let Some(beside) = asked.stderr.take() {
            // Settles run at once, so each line names its session.
            let session = carry.said("session").to_owned();
            // Read to its end on a thread of its own, so a full pipe
            // never stops pi-carry, and nothing waits on it.
            thread::spawn(move || {
                let said = said_beside(beside, |line| {
                    said!("{PI_CARRY} settle of {session} says: {line}");
                });
                if let Err(error) = said {
                    said!(
                        "{PI_CARRY} settle of {session}: what it says beside couldn't be read \
                         on, so the rest goes unsaid: {error}"
                    );
                }
            });
        }
        let out = asked.stdout.take();
        let (told, said) = mpsc::channel();
        thread::spawn(move || {
            let mut output = Vec::new();
            if let Some(mut out) = out {
                // A pipe that fails says nothing more, as one that ends.
                let _ = out.read_to_end(&mut output);
            }
            // Nobody hears it once the settling has been given up on.
            let _ = told.send(output);
        });
        let within = self.settles.answers_within;
        let output = said.recv_timeout(within).unwrap_or_else(|_| {
            said!(
                "{PI_CARRY} settle hasn't answered for {}'s carry within {within:?}; waiting on it",
                carry.said("address")
            );
            // The reader sends once its pipe ends, which a lost one does too.
            said.recv().unwrap_or_default()
        });
        match asked.wait().ok().and_then(|ended| ended.code()) {
            Some(code) => {
                if tree.is_none() && !matches!(code, 2 | 64) {
                    self.keep_recorded(carry, &output);
                }
                Ran::Ended(code, output)
            }
            None => Ran::Signalled,
        }
    }
}
