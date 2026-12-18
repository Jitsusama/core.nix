//! How the hold a session ended in ended, kept with its end and told
//! with it: what the holder kept of that hold's end
//! ([`crate::hold::outcome`]), in one word, with the code or the
//! signal its program left and the way the node knew which hold it
//! was. An end says it once. One noted with none, as by a node from
//! before this or one that knew no hold of its session then, is
//! given it at a later look, and what an end once says is never
//! changed after. It is looked for only as long as a hold's outcome
//! is kept.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Ends;
use crate::hold::outcome::{self, Outcome};

/// The hold was the session's place, as the node keeps places where its
/// sessions run as another account than its own.
pub const SEAT: &str = "seat";

/// The hold was the one this node last saw the session running in,
/// as its own, where sessions have no places.
pub const SEEN: &str = "seen";

/// The node knew no hold of the session, and the hold is the newest
/// begun before the end was noted whose command takes the session
/// up: the weakest of the three, since a command is what its starter
/// typed.
pub const COMMAND: &str = "command";

/// How a hold ended, as an end says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ending {
    /// `asked`, where the hold was ended as asked; `exited`, where
    /// its program did by itself; `killed`, where a signal ended
    /// it; `unstarted`, where it ended before its program started.
    pub how: String,
    /// The code its program exited with, of one that `exited`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    /// The signal that ended its program, of one `killed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// The way the node knew the hold: [`SEAT`], [`SEEN`] or
    /// [`COMMAND`].
    pub how_from: String,
    /// Who asked the end, of one `asked` whose asker the node kept
    /// as it passed the end on ([`outcome::asked_by`]): a cell's
    /// address, `person` or `itself`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_by: Option<String>,
}

impl Ending {
    /// What `outcome` says of how its hold ended, the hold known by
    /// `from`: as [`Outcome::how`] reads it, an end asked for saying
    /// neither code nor signal, since a program ended so leaves
    /// whichever its park makes it.
    #[must_use]
    pub fn of(outcome: &Outcome, from: &str) -> Self {
        let (how, code, signal) = match (outcome.asked, outcome.code, outcome.signal) {
            (true, _, _) => ("asked", None, None),
            (false, Some(code), _) => ("exited", Some(code), None),
            (false, None, Some(signal)) => ("killed", None, Some(signal)),
            (false, None, None) => ("unstarted", None, None),
        };
        Self {
            how: how.to_owned(),
            code,
            signal,
            how_from: from.to_owned(),
            asked_by: None,
        }
    }

    /// This, saying who asked the end `outcome` tells of, as kept
    /// in `held`, the folder that outcome is kept in.
    #[must_use]
    pub fn asked_by(mut self, held: &Path, outcome: &Outcome) -> Self {
        self.asked_by = outcome::asked_by::of(held, outcome);
        self
    }
}

/// The one of `its` whose hold ended last, by the time each says it
/// ended at; one whose time won't read is behind every one that
/// reads.
pub fn newest<'a>(its: impl Iterator<Item = &'a Outcome>) -> Option<&'a Outcome> {
    its.max_by_key(|outcome| outcome.at.parse::<jiff::Timestamp>().ok())
}

/// Lays on `fields`, an end's as it is told, what `how` says, each
/// under its own word; nothing where there is none.
pub(super) fn told(how: Option<&Ending>, fields: &mut Value) {
    let said = how.and_then(|how| serde_json::to_value(how).ok());
    if let (Some(fields), Some(Value::Object(said))) = (fields.as_object_mut(), said) {
        fields.extend(said);
    }
}

impl Ends {
    /// How the hold `session` ended in ended, where its end is kept
    /// and says.
    #[must_use]
    pub fn how_of(&self, session: &str) -> Option<Ending> {
        (self.lock().lines.get(session)).and_then(|line| line.how.clone())
    }

    /// Gives each session kept as ended with no how, and noted no
    /// longer before `now` than a hold's outcome is kept
    /// ([`outcome::KEPT_FOR`]), what `how` says of it and of when
    /// its end was noted, where it says anything. `how` is asked
    /// with nothing held. One given a how keeps it: none that says
    /// one is asked of again. Answers whether any was given one,
    /// and how the write of the file went, as [`Self::look`] writes
    /// it: what was given is kept for this node's life whatever
    /// that says, and written at the next look.
    pub fn take_hows(
        &self,
        now: jiff::Timestamp,
        how: &dyn Fn(&str, jiff::Timestamp) -> Option<Ending>,
    ) -> (bool, std::io::Result<()>) {
        let sought: Vec<(String, jiff::Timestamp)> = {
            let kept = self.lock();
            let within = |since: jiff::Timestamp| {
                now.duration_since(since).unsigned_abs() <= outcome::KEPT_FOR
            };
            (kept.lines.values())
                .filter(|line| line.why.is_some() && line.how.is_none() && within(line.since))
                .map(|line| (line.session.clone(), line.since))
                .collect()
        };
        let found: Vec<(String, jiff::Timestamp, Ending)> = (sought.into_iter())
            .filter_map(|(session, since)| {
                let how = how(&session, since)?;
                Some((session, since, how))
            })
            .collect();
        let given = {
            let mut kept = self.lock();
            let mut given = false;
            for (session, since, how) in found {
                // The end asked of, still: one noted again since is
                // another end, asked of at the next look.
                let line = (kept.lines.get_mut(&session))
                    .filter(|line| line.why.is_some() && line.how.is_none())
                    .filter(|line| line.since == since);
                if let Some(line) = line {
                    line.how = Some(how);
                    given = true;
                }
            }
            kept.unwritten |= given;
            given
        };
        (given, self.write())
    }
}
