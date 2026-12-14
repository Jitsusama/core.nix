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
//! hand is handed no file: it names none and says so, and one that
//! sends leaves his rule's line unjudged, as `told` says.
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

/// The key of the longest run of landings by a session on named work.
pub const KEY: &str = "landings-named-work";

/// What the hour's unit calls the file of named work, in its
/// environment.
pub(super) const FILE: &str = "CADENCE_NAMED_WORK";

/// Why an hour handed no file says nothing of named work.
pub(super) const UNTOLD: &str = "this hour was handed no named work";

/// Each session with work named for it, by its address, and the words
/// that name the work.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Named(BTreeMap<String, String>);

impl Named {
    /// The work named in the file at `path`: a JSON object of each
    /// session's address and the words for its work. An hour told of no
    /// file names none. Nor does a file that can't be read, or holds
    /// anything else, which the journal says: every session is then
    /// counted, where a torn file would otherwise count none of them.
    #[must_use]
    pub fn read(path: Option<&str>) -> Self {
        let Some(path) = path.filter(|path| !path.is_empty()) else {
            return Self::default();
        };
        let read = std::fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|text| Self::said(&text));
        read.unwrap_or_else(|why| {
            eprintln!("cadence: the named work at {path} is unread, so none is named: {why}");
            Self::default()
        })
    }

    /// The work `text` names, each piece's words without the blanks
    /// round them. Words that are blank, or hold a line's end or another
    /// mark no card's line can hold, name nothing.
    fn said(text: &str) -> Result<Self, String> {
        let named: BTreeMap<String, String> =
            serde_json::from_str(text).map_err(|error| error.to_string())?;
        Ok(Self(
            named
                .into_iter()
                .map(|(session, work)| (session, work.trim().to_owned()))
                .filter(|(_, work)| !work.is_empty() && !work.chars().any(char::is_control))
                .collect(),
        ))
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
