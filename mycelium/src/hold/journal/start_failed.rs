//! A start of a held program that failed and left it parked, as its
//! holder says it in the journal.
//!
//! A holder whose start fails keeps what it tried beside its record
//! and tells its windows. A hold may have no window, and nothing
//! points a reader at the file: one whose folder was gone took wake
//! after wake, began no program at any of them, and the journal held
//! only its runs' ends, so why its session was down was read nowhere.
//! So the journal is told as well: the program it tried and never
//! the words, the folder it would have begun in, the system's own
//! error and which of the two that was laid to, and, where the
//! command its record held before was tried in its place and failed
//! too, that try beside the first. Its holder says it once for each
//! failure that reads otherwise (`holder/falls_back.rs`).

use super::{kept, one_line};
use crate::hold::outcome::unstarted::Failed;

/// The try at the command a hold's record held before, made where
/// the one named for it failed, which failed too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldBefore {
    /// The program it ran, as [`StartFailed::program`] is.
    pub program: String,
    /// The system's error of it.
    pub error: String,
}

/// A start of a held program that failed, leaving it parked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartFailed {
    /// The hold's id.
    pub id: String,
    /// The realm it is held in.
    pub realm: String,
    /// The folder the program would have begun in.
    pub folder: String,
    /// The program it ran: the first of the words it started, never
    /// the words, which hold whatever its session was asked.
    pub program: String,
    /// The system's error, in its own words.
    pub error: String,
    /// The system's number for that error, where it gave one.
    pub errno: Option<i32>,
    /// Whether the program or the folder failed.
    pub failed: Failed,
    /// The try at the command held before, where one was made.
    pub as_held: Option<HeldBefore>,
}

impl StartFailed {
    /// What it says, in a line: each word a session or an asker
    /// chose cut and its controls escaped ([`kept`]), so none ends
    /// the line. It names no process, time or count, so a failure
    /// that reads as the last did says the same line.
    #[must_use]
    pub fn line(&self) -> String {
        let (program, folder) = (kept(&self.program), kept(&self.folder));
        let entered = match self.failed {
            Failed::Program => "",
            Failed::Folder => ", which the account holding it can't enter",
        };
        let error = kept(&self.error);
        let tried = match &self.as_held {
            None => format!("{program} couldn't start in {folder}{entered}: {error}"),
            Some(held) => format!(
                "{program} couldn't start in {folder}{entered} as it was named: {error}; nor \
                 could {} as it was held before: {}",
                kept(&held.program),
                kept(&held.error)
            ),
        };
        format!(
            "held {} in {}: {tried}, so it is parked until a key or a message tries again",
            one_line(&self.id),
            one_line(&self.realm)
        )
    }

    /// Its entry in the journal's own form, erring, since its session
    /// is down until something about the start changes: marked as
    /// this park, with which of the two failed and the system's
    /// number in the journal's own field for one.
    #[must_use]
    pub fn entry(&self) -> String {
        let failed = match self.failed {
            Failed::Program => "program",
            Failed::Folder => "folder",
        };
        let mut fields = vec![
            ("MESSAGE", self.line()),
            ("PRIORITY", "3".to_owned()),
            ("SYSLOG_IDENTIFIER", "mycelium".to_owned()),
            ("MYCELIUM_HELD", one_line(&self.id)),
            ("MYCELIUM_REALM", one_line(&self.realm)),
            ("MYCELIUM_PROGRAM", kept(&self.program)),
            ("MYCELIUM_FOLDER", kept(&self.folder)),
            ("MYCELIUM_PARKED", "unstarted".to_owned()),
            ("MYCELIUM_FAILED", failed.to_owned()),
        ];
        if let Some(errno) = self.errno {
            fields.push(("ERRNO", errno.to_string()));
        }
        if let Some(held) = &self.as_held {
            fields.push(("MYCELIUM_AS_HELD", kept(&held.program)));
        }
        fields
            .iter()
            .flat_map(|(field, value)| [*field, "=", value.as_str(), "\n"])
            .collect()
    }
}
