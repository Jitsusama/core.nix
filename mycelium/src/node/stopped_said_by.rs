//! Whose word stopped a machine's starts by name, and whose kept a
//! stop's record on one: the person's or an agent's, kept so that an
//! agent lifts no stop the person laid.
//!
//! An agent shown unfenced has a machine's starts stopped and a
//! stop's record kept there as the person does
//! ([`super::super::unfenced_asking`]). What it undoes is what an
//! agent's word did: it resumes by name the starts an agent stopped
//! by name, never while the person's stop said here stands, and it
//! drops a record an agent kept. It keeps no copy over a record the
//! person's word kept, since a copy can say the stop resumed.
//!
//! So this node keeps whose word each was, a line each in a file
//! beside the record of the machines its stop reached: `person` or
//! `agent`, then `starts MACHINE` or `stop MACHINE ID`. The person's
//! word stands over an agent's, and a word undone takes its line
//! away. Starts no line names are taken as the person's to resume,
//! and so is a record no line names to drop.
//!
//! Known wrong: a record the person's word kept through a node from
//! before this file, or by a command run on the machine itself, has
//! no line, so an agent that names its id keeps a copy over it.

use std::fmt::Write as _;
use std::io;
use std::path::PathBuf;

use super::{Machines, named_plainly};
use crate::node::Shared;
use crate::node::unfenced_asking::Asks;
use crate::stop_kept::is_an_id;
use crate::store::Store;

/// The most lines kept. Past it an agent's oldest line goes first,
/// which leaves that word the person's to undo.
const MOST: usize = 4096;

/// What a word was said of.
#[derive(Debug, Clone, Copy)]
pub(in crate::node) enum Of<'a> {
    /// A machine's starts, stopped by name.
    Starts(&'a str),
    /// A stop's record kept on a machine, by its id.
    Record(&'a str, &'a str),
}

impl Of<'_> {
    /// Its line past whose word it was, or none where a name in it
    /// could end a line or part one: such a name is kept by nothing.
    fn line(self) -> Option<String> {
        match self {
            Self::Starts(machine) if named_plainly(machine) => Some(format!("starts {machine}")),
            Self::Record(machine, id) if named_plainly(machine) && is_an_id(id) => {
                Some(format!("stop {machine} {id}"))
            }
            _ => None,
        }
    }
}

impl<S: Store> Shared<S> {
    /// Says where whose word was said `of` couldn't be written down.
    pub(in crate::node) fn word_written(&self, of: Of<'_>, written: io::Result<()>) {
        let Err(error) = written else {
            return;
        };
        let of = match of {
            Of::Starts(machine) => format!("{machine}'s starts by name"),
            Of::Record(machine, id) => format!("the record {id} on {machine}"),
        };
        said!(
            "{} couldn't write down whose word was said of {of}, so what it keeps of that is \
             as it was: {error}",
            self.machine
        );
    }
}

impl Machines {
    /// Where whose word each was is kept.
    fn said_by(&self) -> PathBuf {
        self.file.with_file_name("stopped-by-name.whose")
    }

    /// The lines kept, oldest first: whose word, and of what.
    fn words(&self) -> Vec<(Asks, String)> {
        // A file that can't be read names no agent's word, so every
        // stop is the person's to lift until it can be.
        let lines = std::fs::read_to_string(self.said_by()).unwrap_or_default();
        let word = |line: &str| {
            let (who, of) = line.split_once(' ')?;
            let who = match who {
                "person" => Asks::Person,
                "agent" => Asks::Unfenced,
                _ => return None,
            };
            Some((who, of.to_owned()))
        };
        lines.lines().filter_map(word).collect()
    }

    /// Writes `words` whole, beside the file and then over it, or
    /// takes the file away where none is left.
    fn words_written(&self, words: &[(Asks, String)]) -> io::Result<()> {
        let file = self.said_by();
        if words.is_empty() {
            return match std::fs::remove_file(file) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        let mut lines = String::new();
        for (who, of) in words {
            let who = match who {
                Asks::Person => "person",
                Asks::Unfenced => "agent",
            };
            let _ = writeln!(lines, "{who} {of}");
        }
        let beside = file.with_extension("new");
        std::fs::write(&beside, lines)?;
        std::fs::rename(&beside, file)
    }

    /// Whose word `of` is kept as, where one is.
    fn whose(&self, of: Of<'_>) -> Option<Asks> {
        let line = of.line()?;
        let _kept = self.lock();
        let words = self.words();
        words
            .iter()
            .find(|(_, one)| *one == line)
            .map(|(who, _)| *who)
    }

    /// Keeps that `who` said the word that stopped or kept `of`: the
    /// person's stands over an agent's, and an agent's over none.
    ///
    /// # Errors
    ///
    /// Where the file couldn't be written, which leaves an agent's
    /// word unkept and so the person's to undo, or a line of an
    /// agent's standing for a word the person has said since.
    pub(in crate::node) fn word_kept(&self, of: Of<'_>, who: Asks) -> io::Result<()> {
        let Some(line) = of.line() else {
            return Ok(());
        };
        let _kept = self.lock();
        let mut words = self.words();
        match words.iter_mut().find(|(_, one)| *one == line) {
            Some((whose, _)) if *whose == Asks::Person || who == Asks::Unfenced => return Ok(()),
            Some((whose, _)) => *whose = who,
            None => {
                if words.len() >= MOST {
                    let oldest = (words.iter()).position(|(whose, _)| *whose == Asks::Unfenced);
                    words.remove(oldest.unwrap_or(0));
                }
                words.push((who, line));
            }
        }
        self.words_written(&words)
    }

    /// Takes away whose word `of` was: it is undone.
    ///
    /// # Errors
    ///
    /// Where the file couldn't be written, which leaves the line
    /// standing for a word no machine holds any more.
    pub(in crate::node) fn word_undone(&self, of: Of<'_>) -> io::Result<()> {
        let Some(line) = of.line() else {
            return Ok(());
        };
        let _kept = self.lock();
        let mut words = self.words();
        let before = words.len();
        words.retain(|(_, one)| *one != line);
        if words.len() == before {
            return Ok(());
        }
        self.words_written(&words)
    }

    /// Why an agent's resume of `machine`'s starts by name, asked at
    /// `here`, is not taken, or none where it is: the person's stop
    /// said here stands, or no agent's word is kept as what stopped
    /// them by name.
    pub(in crate::node) fn agent_resumes_none(&self, here: &str, machine: &str) -> Option<String> {
        if self.reaching() {
            return Some(format!(
                "{here}'s stop of agents' starts, which the person said, stands and reaches \
                 {machine}, and an agent lifts no stop the person laid; ask again once it is \
                 resumed"
            ));
        }
        (self.whose(Of::Starts(machine)) != Some(Asks::Unfenced)).then(|| {
            format!(
                "{here} keeps no agent's word as what stopped {machine}'s starts by name, so \
                 the stop is held as the person's, which no agent lifts; list them to see \
                 how they stand"
            )
        })
    }

    /// Why an agent's keep of the record `id` on `machine`, asked at
    /// `here`, is not taken, or none where it is: the person's word
    /// is kept as what kept one of that id there. It names no id:
    /// the asker said it, and one may be long.
    pub(in crate::node) fn agent_keeps_none(
        &self,
        here: &str,
        machine: &str,
        id: &str,
    ) -> Option<String> {
        (self.whose(Of::Record(machine, id)) == Some(Asks::Person)).then(|| {
            format!(
                "{here} keeps the person's word as what kept that record on {machine}, and \
                 an agent writes over no stop the person laid; keep it under another id"
            )
        })
    }

    /// Why an agent's drop of the record `id` on `machine`, asked at
    /// `here`, is not taken, or none where it is: no agent's word is
    /// kept as what kept it there. It names no id, as above.
    pub(in crate::node) fn agent_drops_none(
        &self,
        here: &str,
        machine: &str,
        id: &str,
    ) -> Option<String> {
        (self.whose(Of::Record(machine, id)) != Some(Asks::Unfenced)).then(|| {
            format!(
                "{here} keeps no agent's word as what kept that record on {machine}, so it \
                 is held as the person's, which no agent lifts; keep what you need under \
                 another id"
            )
        })
    }
}
