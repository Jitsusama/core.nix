//! The work named for a session: a piece asked for that lands as many
//! changes in a row with nothing new for Joel to see, as a rename across
//! a crate does. The count of landings in a row can't tell such a piece
//! from churn: it reads only what each landing gave him, so it asked the
//! orchestrator, hour after hour, to steer a session doing what was
//! asked of it. A session named here, with the words for its work, is
//! left out of that count, and its run is said on a line of its own
//! with the work's name, never judged, asking nobody. Every session
//! named is said each hour, with a run or with none, so a name left in
//! after its work ended is read on the card and isn't out of sight.
//!
//! The account's config names each (`namedWork`, a session's address
//! and the orchestrator's words for its work) and hands the hour's unit
//! a file of them. A line is taken out when its work ends, and its
//! session is counted with the others from that hour. An hour run by
//! hand is handed no file, and a file may not read: such an hour names
//! none and says so, and one that sends leaves his rule's line
//! unjudged, as `measures` says. A line of the file that names no
//! session's address, or whose words no card's line can hold, names
//! nothing, which the journal says.
//!
//! A landing is a named session's by whom its note names, as every
//! landing is (`landings`): the session a merger's own words say it
//! was, else the merger. So the address to name is the one `cadence
//! landed` lists the run under, and a note worded as a named session's
//! lays its landing here, where it is seen on this line and asks
//! nobody.

use std::collections::BTreeMap;

use super::{ITS_CHANGES, Landing, Run, runs};
use crate::hour::measures::{Class, Measure, count};
use crate::hour::owing::address;

/// The key of the longest run of landings by a session on named work.
pub const KEY: &str = "landings-named-work";

/// What the hour's unit calls the file of named work, in its
/// environment.
pub(super) const FILE: &str = "CADENCE_NAMED_WORK";

/// Why an hour handed no file says nothing of named work.
pub(super) const UNTOLD: &str = "this hour was handed no named work";

/// Why an hour whose file is no path, or doesn't read, says nothing of
/// named work; the journal says the path and what went wrong.
pub(super) const UNREAD: &str = "this hour's file of named work couldn't be read";

/// Whether a line that `says` so is one of an hour that read no named
/// work, handed none or one unread.
pub(super) fn unread(says: &str) -> bool {
    says.contains(UNTOLD) || says.contains(UNREAD)
}

/// Each session with work named for it, by its address, and the words
/// that name the work.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Named(BTreeMap<String, String>);

impl Named {
    /// The work named in the file at `path`: a JSON object of each
    /// session's address and the words for its work.
    ///
    /// # Errors
    ///
    /// Why none was read, for the journal: `path` is empty, or its file
    /// can't be read or holds anything else. A file that names nothing
    /// reads, as the timer's hour's does where the account names none.
    pub fn read(path: &str) -> Result<Self, String> {
        if path.is_empty() {
            return Err(format!("{FILE} is set and names no file"));
        }
        std::fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|text| Self::said(&text))
            .map_err(|why| format!("the named work at {path} is unread: {why}"))
    }

    /// The work `text` names, each piece's words without the blanks
    /// round them. A line names nothing whose name is no session's
    /// address, since the card says every name, or whose words are
    /// blank or hold a line's end or another mark no card's line can
    /// hold; the journal says each such line by its name.
    fn said(text: &str) -> Result<Self, String> {
        let named: BTreeMap<String, String> =
            serde_json::from_str(text).map_err(|error| error.to_string())?;
        let kept = named.into_iter().filter_map(|(session, work)| {
            let work = work.trim();
            let why = if !address(&session) {
                "its name is no session's address"
            } else if work.is_empty() || work.chars().any(char::is_control) {
                "its words are blank or hold a mark no line can"
            } else {
                return Some((session, work.to_owned()));
            };
            eprintln!("cadence: the named work's line {session:?} names nothing: {why}");
            None
        });
        Ok(Self(kept.collect()))
    }

    /// `landings` by a session with work named, and the rest, each in
    /// the order given.
    #[must_use]
    pub fn split(&self, landings: &[Landing]) -> (Vec<Landing>, Vec<Landing>) {
        landings
            .iter()
            .cloned()
            .partition(|landing| self.0.contains_key(&landing.by))
    }

    /// A run as its line names it: its length, whose it is, the work
    /// named for that session, and its changes.
    fn line(&self, run: &Run) -> Option<String> {
        let work = self.0.get(&run.by)?;
        Some(format!(
            "{}, on {work}{ITS_CHANGES}{}",
            run.whose(),
            run.named()
        ))
    }
}

/// The longest run of landings that gave him nothing among `landings`,
/// those of the sessions `named` names work for, never judged. Behind
/// it is every session named, with the work it is on: those with a run
/// first, the longest first, each with its changes, then those with
/// none, so the names that stand are read each hour.
#[must_use]
pub fn in_a_row(landings: &[Landing], owner: &str, named: &Named) -> Measure {
    let runs = runs(landings);
    let on_a_run = runs.iter().filter_map(|run| named.line(run));
    let on_none = named
        .0
        .iter()
        .filter(|(session, _)| runs.iter().all(|run| run.by != **session))
        .map(|(session, work)| format!("none in a row by {session}, on {work}"));
    Measure {
        now: count(runs.first().map_or(0, |run| run.changes.len())),
        behind: on_a_run.chain(on_none).collect(),
        ..Measure::unjudged(
            KEY,
            Class::Ship,
            "landings in a row that gave Joel nothing to see, the most by one session on \
             work named for it in the last day, left out of the count of landings in a row"
                .to_owned(),
            owner,
        )
    }
}

#[cfg(test)]
mod tests;
