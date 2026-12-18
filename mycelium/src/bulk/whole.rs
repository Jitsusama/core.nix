//! Whether every part of a session's scratch has landed: what the
//! landing end reads as each part lands, to tell its machine's node
//! of the last, and what that node reads again for itself before it
//! asks the session's lay. Neither believes the other: both read the
//! done file this machine holds and the folder its parts lie in.

use std::path::Path;

use sha2::Digest as _;

use super::done::{Named, parts_said};
use super::ground::Folder;
use super::landing::BULK;
use super::lines::{hex, is_name};

/// A session's scratch, every part of it landed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whole {
    /// How many parts it crossed in.
    pub parts: u64,
    /// How many bytes they hold together.
    pub bytes: u64,
    /// What tells this done file's parts from any other's: the
    /// SHA-256, in lower-case hex, of each part's file, bytes and
    /// sum as the done file names them, in its order.
    pub named: String,
}

/// The parts the done file of `session` names and the folder they
/// land in under `scratch`, the folder that holds each hypha's: the
/// done file read in the handover of `from` under `quest`, and
/// `bulk/<from>` there, each piece of both paths opened through no
/// link. None where a name is no plain name, or no such done file
/// or folder is held.
fn said(scratch: &Path, quest: &str, from: &str, session: &str) -> Option<(Vec<Named>, Folder)> {
    if ![quest, from, session].into_iter().all(is_name) {
        return None;
    }
    let quest = Folder::at(scratch).ok()?.within(quest).ok()?;
    let said = parts_said(&quest, from, session)?;
    let parts = quest.within(BULK).ok()?.within(from).ok()?;
    Some((said, parts))
}

/// The scratch of `session` where every part its done file names
/// lies whole under `scratch` ([`said`]): each a plain file of the
/// bytes it is named with. A part is held to its length and not
/// hashed again: the landing end hashed it from the disk before it
/// gave it its name. None where a name is no plain name, no such
/// done file is held, it names no part, or a part is missing or of
/// another length.
#[must_use]
pub fn landed(scratch: &Path, quest: &str, from: &str, session: &str) -> Option<Whole> {
    let (said, parts) = said(scratch, quest, from, session)?;
    let (mut bytes, mut named) = (0u64, sha2::Sha256::new());
    // The last a done file names is the last a send sends, so a
    // scratch still crossing is told at its first look.
    for one in said.iter().rev() {
        if !is_name(&one.file) {
            return None;
        }
        let held = parts.file(&one.file).ok()?.metadata().ok()?.len();
        if held != one.bytes {
            return None;
        }
        bytes = bytes.checked_add(one.bytes)?;
    }
    for one in &said {
        named.update(format!("{} {} {}\n", one.file, one.bytes, one.sha256));
    }
    Some(Whole {
        parts: u64::try_from(said.len()).ok().filter(|parts| *parts > 0)?,
        bytes,
        named: hex(&named.finalize()),
    })
}

/// How many of the parts the done file of `session` names still lie
/// where they landed under `scratch` ([`said`]), whatever each
/// holds: what a lay that ended left unlaid, since it takes each
/// part away as it lays it. No part where no such done file is
/// held any more.
#[must_use]
pub fn left(scratch: &Path, quest: &str, from: &str, session: &str) -> u64 {
    let Some((said, parts)) = said(scratch, quest, from, session) else {
        return 0;
    };
    let lies = |one: &&Named| is_name(&one.file) && parts.file(&one.file).is_ok();
    u64::try_from(said.iter().filter(lies).count()).unwrap_or(u64::MAX)
}
