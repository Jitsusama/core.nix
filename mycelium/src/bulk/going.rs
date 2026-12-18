//! Where a carry says a session goes: the mark its share step lays
//! beside the session's done file before it shares the quest
//! ([`crate::carry::Hands::going`]).
//!
//! A handover keeps every carry made through it, and the share sends
//! a worker a carry's files only where that mark, or a start's, names
//! the worker for the done file as it stands. A session's parts are
//! sent on the same word and no wider one: a node asked to send them
//! to a machine sends none unless the carry under way goes there, so
//! whatever asks at its socket sends a scratch nowhere its done file
//! was not already bound.

use std::io::Read as _;

use super::done::{self, DONE_FILE, HANDOVER, Naming};
use super::ground::Folder;
use crate::carry::through::GOING;
use crate::share::tree::content;

/// The most of a mark that is read: three short lines.
const MARK_MOST: u64 = 1024;

/// Whether the carry of `session`, as its done file stands in the
/// handover of `machine` under the scratch `quest`, is marked as
/// going to `to`: the mark beside the done file names, a line each,
/// the session, `to` and the hash of the done file as it stands, so
/// a mark an earlier carry left for a done file written since says
/// nothing, be it written the same byte for byte: a mark older than
/// its done file is of a carry before that writing, as the share
/// reads one. Each is read as a plain file through no link.
#[must_use]
pub fn goes_to(quest: &Folder, machine: &str, session: &str, to: &str) -> bool {
    marked(quest, machine, session, to, (DONE_FILE, GOING)).unwrap_or(false)
}

/// Whether the mark of `session` whose name ends as `ending` does,
/// in the handover of `machine` under the scratch `quest`, names
/// `to` for the session's file `naming` as it stands: a line each,
/// the session, `to` and the hash of that file, the mark no older
/// than the file, and each read as a plain file through no link.
/// None where either can't be read so or the mark is longer than
/// three short lines.
pub(super) fn marked(
    quest: &Folder,
    machine: &str,
    session: &str,
    to: &str,
    (naming, ending): (Naming, &str),
) -> Option<bool> {
    let handover = quest.within(HANDOVER).ok()?.within(machine).ok()?;
    let done = done::read(&handover, session, naming)?;
    let mark = format!("{session}{ending}");
    let named = format!("{session}{}", naming.ending);
    if handover.written(&mark)? < handover.written(&named)? {
        return Some(false);
    }
    let mark = handover.file(&mark).ok()?;
    let mut said = String::new();
    mark.take(MARK_MOST + 1).read_to_string(&mut said).ok()?;
    if u64::try_from(said.len()).ok()? > MARK_MOST {
        return None;
    }
    let mut lines = said.lines();
    let named = (lines.next()?, lines.next()?, lines.next()?);
    Some(named == (session, to, content(&done).hash.as_str()))
}
