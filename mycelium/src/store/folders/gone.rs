//! The sessions another machine ran whose presence was let go here,
//! kept a week beside the claims so a session that ended there is
//! still known by who ran it.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::{fs, io};

use serde_json::Value;

use super::{Folders, GONE, GONE_KEPT, GONE_TOLD, Gone, gone_told, now, read, safe, write_whole};
use crate::store::{LetGo, Presence};

#[cfg(test)]
thread_local! {
    /// How many files of sessions gone this thread opened to read.
    static OPENED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

impl Folders {
    /// Each session kept among those gone and let go in the last
    /// [`GONE_KEPT`], with the time its file keeps of that, by the file
    /// of each machine that ran one. A file that can't be read, or whose
    /// entries aren't as [`Self::keep_gone`] writes them, says none.
    pub(super) fn let_go(&self) -> Vec<LetGo> {
        let Ok(entries) = fs::read_dir(&*self.claims) else {
            return Vec::new();
        };
        let since = now() - GONE_KEPT;
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let machine = entry.file_name().to_str()?.strip_suffix(GONE)?.to_owned();
                #[cfg(test)]
                OPENED.set(OPENED.get() + 1);
                Some((machine, read::<BTreeMap<String, Gone>>(&entry.path())?))
            })
            .flat_map(|(machine, gone)| {
                gone.into_iter().filter(move |(_, one)| one.at > since).map(
                    move |(session, one)| LetGo {
                        presence: Presence {
                            session,
                            body: Arc::new(one.presence),
                            elsewhere: Some(machine.clone()),
                            lives: false,
                            unreachable_since: None,
                        },
                        at: one.at,
                    },
                )
            })
            .collect()
    }

    /// Keeps `body`, the presence of `session` that `machine` ran, among
    /// those gone, letting go of any kept past [`GONE_KEPT`]. Written
    /// whole: a machine ending a few hundred sessions a week keeps the
    /// file to a few hundred presences. Written so to the folder the
    /// claims name too ([`gone_told`]); one that can't be is said, and
    /// in the way of nothing.
    pub(super) fn keep_gone(&self, session: &str, machine: &str, body: Value) -> io::Result<()> {
        let file = format!("{}{GONE}", safe(machine)?);
        let at = now();
        let mut gone: BTreeMap<String, Gone> = read(&self.claims.join(&file)).unwrap_or_default();
        gone.retain(|_, one| one.at > at - GONE_KEPT);
        gone.insert(session.to_owned(), Gone { at, presence: body });
        let body = serde_json::to_value(gone).map_err(io::Error::other)?;
        write_whole(&self.claims, &file, &body)?;
        if let Err(error) = gone_told(&self.claims, &file) {
            said!(
                "couldn't write sessions gone to the folder {GONE_TOLD} names beside the \
                 claims as well: {error}"
            );
        }
        Ok(())
    }
}

#[cfg(test)]
impl Folders {
    /// How often this store opened a file of sessions gone to read it.
    fn gone_opened(&self) -> u64 {
        let _ = self;
        OPENED.get()
    }
}

#[cfg(test)]
mod tests {
    mod kept;
}
