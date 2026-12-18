//! What a done file says of its session's parts. Both ends of a bulk
//! stream read one: the end that sends reads its own, for the parts
//! it is to send, and the end that lands reads the copy the share
//! laid, for the parts it may take. Neither writes it. The file a
//! session's pass ahead is named in is read the same way, by the one
//! reader ([`said_in`], [`super::ahead`]).

use std::io::Read as _;

use super::ground::Folder;
use crate::carry::through::DONE;

/// The folder of a quest's scratch its machines' handovers lie in,
/// one folder a machine.
pub(super) const HANDOVER: &str = "handover";

/// The most of a done file that is read.
const DONE_MOST: u64 = 4 * 1024 * 1024;

/// A file of a handover that names a session's parts: what follows
/// the session's id in its name, and the most of it that is read.
#[derive(Debug, Clone, Copy)]
pub(super) struct Naming {
    /// What follows the session's id in the file's name.
    pub(super) ending: &'static str,
    /// The most bytes of it that are read.
    pub(super) most: u64,
}

/// A session's done file, which names the parts of its carry.
pub(super) const DONE_FILE: Naming = Naming {
    ending: DONE,
    most: DONE_MOST,
};

/// What the file `naming` of `session` in the folder `handover`
/// holds, read as a plain file through no link; none where no such
/// file is held or it is longer than `naming` reads.
pub(super) fn read(handover: &Folder, session: &str, naming: Naming) -> Option<Vec<u8>> {
    let file = handover.file(&format!("{session}{}", naming.ending)).ok()?;
    let mut said = Vec::new();
    file.take(naming.most + 1).read_to_end(&mut said).ok()?;
    (u64::try_from(said.len()).ok()? <= naming.most).then_some(said)
}

/// One part as a done file names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The part's file, a bare name.
    pub file: String,
    /// How many bytes it holds.
    pub bytes: u64,
    /// The SHA-256 of those bytes, in lower-case hex.
    pub sha256: String,
}

/// The parts the done file of `session` names, in the handover of
/// `machine` under the scratch `quest`, in its order: read as a plain
/// file through no link, [`DONE_MOST`] bytes of it at the most. None
/// where no such file is held, it is its session's own no longer, or
/// it names no parts as a done file does.
pub fn parts_said(quest: &Folder, machine: &str, session: &str) -> Option<Vec<Named>> {
    said_in(quest, machine, session, DONE_FILE).map(|(_, parts)| parts)
}

/// What the file `naming` of `session` says, in the handover of
/// `machine` under the scratch `quest`, and the parts it names in
/// its order: read as a plain file through no link, no more of it
/// than `naming` reads. None where no such file is held, it is its
/// session's own no longer, or it names no parts as a done file
/// does.
pub(super) fn said_in(
    quest: &Folder,
    machine: &str,
    session: &str,
    naming: Naming,
) -> Option<(serde_json::Value, Vec<Named>)> {
    let handover = quest.within(HANDOVER).ok()?.within(machine).ok()?;
    let said = read(&handover, session, naming)?;
    let whole: serde_json::Value = serde_json::from_slice(&said).ok()?;
    if whole.get("session")?.as_str()? != session {
        return None;
    }
    let parts = whole.get("scratch")?.get("parts")?.as_array()?;
    let parts = parts
        .iter()
        .map(|one| {
            Some(Named {
                file: one.get("file")?.as_str()?.to_owned(),
                bytes: one.get("bytes")?.as_u64()?,
                sha256: one.get("sha256")?.as_str()?.to_owned(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((whole, parts))
}
