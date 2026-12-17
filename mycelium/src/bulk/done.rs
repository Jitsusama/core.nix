//! What a done file says of its session's parts. Both ends of a bulk
//! stream read one: the end that sends reads its own, for the parts
//! it is to send, and the end that lands reads the copy the share
//! laid, for the parts it may take. Neither writes it.

use std::io::Read as _;

use super::ground::Folder;
use crate::carry::through::DONE;

/// The folder of a quest's scratch its machines' handovers lie in,
/// one folder a machine.
pub(super) const HANDOVER: &str = "handover";

/// The most of a done file that is read.
const DONE_MOST: u64 = 4 * 1024 * 1024;

/// What the done file of `session` in the folder `handover` holds,
/// read as a plain file through no link; none where no such file is
/// held or it is longer than [`DONE_MOST`] bytes.
pub(super) fn read(handover: &Folder, session: &str) -> Option<Vec<u8>> {
    let file = handover.file(&format!("{session}{DONE}")).ok()?;
    let mut said = Vec::new();
    file.take(DONE_MOST + 1).read_to_end(&mut said).ok()?;
    (u64::try_from(said.len()).ok()? <= DONE_MOST).then_some(said)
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
    let handover = quest.within(HANDOVER).ok()?.within(machine).ok()?;
    let said = read(&handover, session)?;
    let done: serde_json::Value = serde_json::from_slice(&said).ok()?;
    if done.get("session")?.as_str()? != session {
        return None;
    }
    let parts = done.get("scratch")?.get("parts")?.as_array()?;
    parts
        .iter()
        .map(|one| {
            Some(Named {
                file: one.get("file")?.as_str()?.to_owned(),
                bytes: one.get("bytes")?.as_u64()?,
                sha256: one.get("sha256")?.as_str()?.to_owned(),
            })
        })
        .collect()
}
