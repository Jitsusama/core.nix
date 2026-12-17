//! A look's or a take's failure said with what it failed at. The
//! system's own error names no file, so a line of the log that says
//! one alone tells nobody which quest or file to look at.

use std::io;

use super::{Exchange, Say};

/// `failed` with `doing` said before it and its kind as it was, so
/// whatever asks its kind is answered as before.
pub(super) fn said_doing(doing: &str, failed: &io::Error) -> io::Error {
    io::Error::new(failed.kind(), format!("{doing}: {failed}"))
}

/// The failure to take file `key` of quest `id`: the system's own
/// error said with the file and the quest ([`said_doing`]), and any
/// other as it is, since it says its own.
pub(super) fn taking(id: &str, key: &str, failed: io::Error) -> io::Error {
    if failed.raw_os_error().is_none() {
        return failed;
    }
    said_doing(&format!("taking {key} of {id}"), &failed)
}

impl Exchange {
    /// What an act that `did` so says where there is `more` to say
    /// whatever became of it: both where it stood. Where it failed
    /// it answers the failure only with nothing more to say, and
    /// else what more there is, the failure said to the log, so a
    /// failure loses none of it.
    pub(super) fn with_more(
        &self,
        did: io::Result<Vec<Say>>,
        more: Vec<Say>,
    ) -> io::Result<Vec<Say>> {
        match did {
            Ok(mut says) => {
                says.extend(more);
                Ok(says)
            }
            Err(error) if more.is_empty() => Err(error),
            Err(error) => {
                said!("sharing quests with {}: {error}", self.other);
                Ok(more)
            }
        }
    }
}
