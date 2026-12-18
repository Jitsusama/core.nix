//! An act whose row says the most runs one line of the person's
//! lets its asker (`most_a_line`, [`acts::most_a_line`]), counted
//! where it is declared: this node counts the runs it began for the
//! newest line it saw the person write to the session that asks,
//! and refuses the ask past the row's number until they write to
//! that session again.
//!
//! The count is one session's against its own line, kept beside
//! that line's time ([`super::super::marks`]) and so in memory
//! alone: the person's next line to a session begins its count
//! again, a session that spent its line keeps no other from the
//! act, and a node that started again holds neither line nor count.
//! It is judged twice, each in one step under the marks' lock and
//! across no wait, once everything else of the row has let the ask
//! ([`Shared::begins_one`]). First before the act is held as running,
//! where a line spent refuses and counts nothing, so an ask refused
//! holds no other session's ask apart. Then as the act begins, once
//! nothing else can refuse it, where the run is counted: an ask
//! refused for its word, its file or the seconds its act's runs are
//! held apart began nothing and spends nothing of the line. Two
//! asks of one session that both passed the first may meet at the
//! second, and then the later is refused there.
//!
//! The person asking at this node's own socket is no session and is
//! held to no line, so nothing is counted of what they ask.

use std::num::NonZeroU32;

use serde_json::Value;

use super::super::{Shared, refused};
use crate::acts;
use crate::store::Store;

/// The line a run of an act is counted against, and the most runs
/// its row lets that line.
pub(super) struct Counted {
    /// The act's name.
    name: String,
    /// The most runs its row lets one line.
    most: NonZeroU32,
    /// The seconds its row lets that line be old by.
    within: NonZeroU32,
    /// The address of the session that asks.
    address: String,
    /// The machines that session is held to have asked from or on.
    on: Vec<String>,
}

impl Counted {
    /// What a run of the act `name` is counted against where its
    /// row says the `most` runs a line lets, and the seconds
    /// `within` which that line was written, as every row that says
    /// the first says: the line its node saw the person write to
    /// the session at `cell`, by its address and by the machine its
    /// record `started` says it asked from or on, together, as the
    /// line that lets it run is found ([`Shared::lets_its_line`]).
    /// None where the row names no such number, and for the person
    /// at that node's own socket, who alone is let run with no
    /// session's address.
    pub(super) fn of(
        (most, within): (Option<NonZeroU32>, Option<NonZeroU32>),
        name: &str,
        cell: Option<&str>,
        started: &Value,
    ) -> Option<Self> {
        let (most, within) = (most?, within?);
        let on = [&started["from"], &started["asked_on"]].map(Value::as_str);
        Some(Self {
            name: name.to_owned(),
            most,
            within,
            address: cell?.to_owned(),
            on: on.into_iter().flatten().map(str::to_owned).collect(),
        })
    }
}

impl<S: Store> Shared<S> {
    /// Holds the act `name` as running for `asker`, its runs held
    /// `apart` as its row says ([`acts::Going::begin`]), where the
    /// `line` its runs are counted against lets one more, and counts
    /// this one against that line once it is held.
    ///
    /// # Errors
    ///
    /// Where that line is spent ([`Self::lets_one_more`]), asked
    /// before the act is held and again as it is counted, and where
    /// the act is running or held apart, as [`acts::Going::begin`]
    /// says. Each is said to the node's log as a run refused, once.
    pub(super) fn begins_one(
        &self,
        line: Option<&Counted>,
        name: &str,
        asker: &str,
        apart: Option<NonZeroU32>,
    ) -> Result<acts::Held, String> {
        self.lets_one_more(line)?;
        let held = (self.acts)
            .begin(name, asker, &self.machine, apart)
            .inspect_err(|why| refused(why))?;
        self.counts_its_run(line)?;
        Ok(held)
    }

    /// Lets the act `line` is of run once more for its line, asked
    /// before the act is held as running, and counts nothing. An act
    /// counted against no line is let.
    ///
    /// # Errors
    ///
    /// Where this node began as many runs for that line as its row
    /// lets one, in the words [`acts::typed_within::spent`] says,
    /// and where it holds the line no longer, as one it saw no line
    /// to is refused. Each is said to the node's log as a run
    /// refused, once, here.
    fn lets_one_more(&self, line: Option<&Counted>) -> Result<(), String> {
        let Some(line) = line else {
            return Ok(());
        };
        let on: Vec<&str> = line.on.iter().map(String::as_str).collect();
        let begun = self.marks.begun_for(&line.name, &line.address, &on);
        let more = begun.map(|begun| begun < line.most.get());
        self.line_lets(line, more).inspect_err(|why| refused(why))
    }

    /// Counts the run of the act `line` is of against its line, as
    /// the act begins. An act counted against no line counts
    /// nothing.
    ///
    /// # Errors
    ///
    /// As [`Self::lets_one_more`], where another ask of that session
    /// took the line's last run since this one was let.
    fn counts_its_run(&self, line: Option<&Counted>) -> Result<(), String> {
        let Some(line) = line else {
            return Ok(());
        };
        let on: Vec<&str> = line.on.iter().map(String::as_str).collect();
        let most = (line.name.as_str(), line.most);
        let more = self.marks.begins_for(most, &line.address, &on);
        self.line_lets(line, more).inspect_err(|why| refused(why))
    }

    /// What `more` means for a run counted against `line`: whether
    /// its line lets one more, and none where the node holds the
    /// line no longer.
    fn line_lets(&self, line: &Counted, more: Option<bool>) -> Result<(), String> {
        let act = (self.machine.as_str(), line.name.as_str());
        match more {
            Some(true) => Ok(()),
            Some(false) => Err(acts::typed_within::spent(act, line.most, &line.address)),
            None => {
                let clock = (self.marks.written_since(), jiff::Timestamp::now());
                acts::typed_within::held(act, line.within, &line.address, None, clock)
            }
        }
    }
}
