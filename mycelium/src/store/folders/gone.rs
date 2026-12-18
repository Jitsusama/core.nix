//! The sessions another machine ran whose presence was let go here,
//! kept a week beside the claims so a session that ended there is
//! still known by who ran it.
//!
//! A link asks for them at each word a machine tells of a session on
//! another machine once presence has moved, and the node at each
//! listing of its sessions. Each ask listed the claims folder and
//! parsed every machine's file afresh: where 35 machines linked and
//! 153 files held 7.2 MB, a node at rest read 821 MB a minute so,
//! over a third of a core. So they are kept between asks as the
//! machine rows are ([`super::rows`]): the names by the folder's
//! stamp and each file by its own, read again only where that moved
//! or where it was read too soon after its last change to be sure
//! of. A file that says no sessions is kept as none, by its stamp;
//! one that can't be opened or read is not kept, and is tried at
//! each ask. The week is cut off at each ask, of what is kept, and
//! each presence is handed out as it is kept, never copied. A node
//! so holds in memory every session each such file said within its
//! week as the file was read, one that has passed its week since
//! among them until the file next moves.
//!
//! A session let go is laid at the end of its machine's file, and
//! the file is written whole only now and then ([`written`]): so a
//! file may say a session twice, hold one past its week, and be
//! found torn, and its reader there takes the later word, passes
//! over what is past its week and keeps each session whole before a
//! tear.

use std::collections::BTreeMap;
use std::io;
use std::sync::Arc;

use serde::Deserialize;
use serde_json::Value;

use super::rows::Rows;
use super::{Folders, GONE, GONE_KEPT, GONE_TOLD, gone_told, now, safe};
use crate::store::{LetGo, Presence};

mod written;

/// A session another machine ran, as kept once let go here.
#[derive(Debug, Deserialize, serde::Serialize)]
pub(super) struct Gone {
    /// When it was let go, in milliseconds since the epoch.
    at: i64,
    /// Its presence, as its machine last wrote it: read as any word
    /// another program said is, and shared by every ask it answers.
    #[serde(deserialize_with = "heard")]
    presence: Arc<Value>,
}

/// A presence as a file of sessions gone holds it, read by the
/// crate's one reader of a heard word ([`crate::heard::word`]).
fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Arc<Value>, D::Error> {
    crate::heard::word(said).map(Arc::new)
}

/// The sessions one machine's file says, by their ids.
pub(super) type Said = BTreeMap<String, Gone>;

/// The sessions gone of a claims folder, kept between asks.
pub(super) type Kept = Rows<Said>;

impl Folders {
    /// Each session kept among those gone and let go in the last
    /// [`GONE_KEPT`], with the time its file keeps of that, by the file
    /// of each machine that ran one, in the order of the files' names.
    /// A file that can't be read, or that opens no object, says none;
    /// one cut short, ending in no words or holding an entry that
    /// isn't as [`Self::keep_gone`] writes them says each session
    /// whole before that; a presence in one that can't be read is
    /// answered as null, and costs its file no other session. Each
    /// file is opened only where it moved since it was last read
    /// ([`Kept`]).
    pub(super) fn let_go(&self) -> Vec<LetGo> {
        let since = now() - GONE_KEPT;
        let mut gone = Vec::new();
        let parse = |bytes: &[u8]| written::said(bytes, since);
        self.gone.each((&self.claims, GONE), parse, |name, said| {
            let machine = name.strip_suffix(GONE).unwrap_or(name);
            let lately = said.iter().filter(|(_, one)| one.at > since);
            gone.extend(lately.map(|(session, one)| LetGo {
                presence: Presence {
                    session: session.clone(),
                    body: Arc::clone(&one.presence),
                    elsewhere: Some(machine.to_owned()),
                    lives: false,
                    unreachable_since: None,
                },
                at: one.at,
            }));
        });
        gone
    }

    /// Keeps `body`, the presence of `session` that `machine` ran, among
    /// those gone: laid at the end of the machine's file, or the file
    /// written whole without any kept past [`GONE_KEPT`]
    /// ([`written`] says which, and why), so what it writes is the
    /// session's own words however many the file keeps. Written to
    /// the folder the claims name too ([`gone_told`]), the same way:
    /// the copies behind are mended before the session is laid, which
    /// proves that folder this account's alone and leaves this
    /// machine's copy level, so it takes the same words at its end;
    /// one that can't is written whole, and one that can't be written
    /// is said, and in the way of nothing. It reads the file itself
    /// and holds nothing kept between asks, so no ask waits on its
    /// write. The writers of one machine's file, in this process or
    /// another, take turns on it.
    pub(super) fn keep_gone(&self, session: &str, machine: &str, body: Value) -> io::Result<()> {
        let file = format!("{}{GONE}", safe(machine)?);
        let level = gone_told(&self.claims, "").is_ok();
        let (at, presence) = (now(), Arc::new(body));
        let laid = written::keep(&self.claims, &file, session, Gone { at, presence })?;
        let told = match laid {
            Some(end) if level => end
                .copied(&self.claims, &file)
                .or_else(|_| gone_told(&self.claims, &file)),
            _ => gone_told(&self.claims, &file),
        };
        if let Err(error) = told {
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
    /// How often this store, or any clone of it, opened a file of
    /// sessions gone to read it.
    fn gone_opened(&self) -> u64 {
        self.gone.opened()
    }
}

#[cfg(test)]
mod tests {
    mod kept;
    mod stands;
    mod written;
}
