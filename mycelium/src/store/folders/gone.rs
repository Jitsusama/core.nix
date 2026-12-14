//! The sessions another machine ran whose presence was let go here,
//! kept a week beside the claims so a session that ended there is
//! still known by who ran it.

use std::collections::BTreeMap;
use std::io;

use serde_json::Value;

use super::{Folders, GONE, GONE_KEPT, GONE_TOLD, Gone, gone_told, now, read, safe, write_whole};

impl Folders {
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
