//! Whether this machine's disk has space for a pass ahead asked
//! laid here, read before its `pi-carry` runs.
//!
//! The bulk road counts a pass before its first part lands: the
//! disk's use, the pass's parts and its largest part once more
//! against [`WHOLE_PAST`] hundredths ([`crate::bulk::landing`]). So
//! the parts that lie here are counted already, and what laying them
//! adds is one part: a part is a plain archive, taken away as soon
//! as it is laid, so the files of one stand beside it for as long
//! as it is read. But the parts may lie a while before their lay is
//! asked, and a disk fills meanwhile. The node reads it once more
//! as the lay is asked, and lays nothing where the largest part of
//! that session's passes lying here would take it past the same
//! line: the disk's keeper holds a machine under it, and a second
//! copy of a scratch is the last thing to pass it for.
//!
//! Where no part of the session's passes lies here the lay adds
//! nothing, as one asked again of a pass that stands, and the disk
//! refuses none. A drop only takes away, and is never weighed.

use std::io;
use std::path::{Path, PathBuf};

use super::super::Shared;
use crate::bulk::WHOLE_PAST;
use crate::bulk::ground::{Disk, Folder, Ground as _, Machine};
use crate::bulk::landing::BULK;
use crate::bulk::lines::is_name;
use crate::store::Store;
use crate::wire::LayAheadAsked;

/// What stands between its session's id and its pass in the file of
/// a part sent ahead of any carry: `<session>.ahead.<pass>.<n>.tar`.
const AHEAD: &str = ".ahead.";

/// Whether `numbers` is what follows [`AHEAD`] in the file of a
/// pass's part less its `.tar`: `<pass>.<n>`, each in digits.
fn numbers_a_part(numbers: &str) -> bool {
    let digits = |word: &str| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit());
    numbers
        .split_once('.')
        .is_some_and(|(pass, n)| digits(pass) && digits(n))
}

/// The bytes of the largest part of the passes `asked` names that
/// lies under `scratch`, in the folder the machine `from` sends that
/// hypha's parts to, each piece of the way opened by its bare name
/// through no link; none where no such part lies there, as under a
/// name no one folder is named by.
fn largest_lying(scratch: &Path, asked: &LayAheadAsked, from: &str) -> u64 {
    let Ok(mut folder) = Folder::at(scratch) else {
        return 0;
    };
    for piece in [asked.quest.as_str(), BULK, from] {
        if !is_name(piece) {
            return 0;
        }
        let Ok(within) = folder.within(piece) else {
            return 0;
        };
        folder = within;
    }
    let of_its_passes = format!("{}{AHEAD}", asked.session);
    let is_one = |name: &&String| {
        name.strip_prefix(&of_its_passes)
            .and_then(|rest| rest.strip_suffix(".tar"))
            .is_some_and(numbers_a_part)
    };
    let names = folder.names().unwrap_or_default();
    let bytes = |name: &String| Some(folder.file(name).ok()?.metadata().ok()?.len());
    names
        .iter()
        .filter(is_one)
        .filter_map(bytes)
        .max()
        .unwrap_or(0)
}

/// Whether `part` bytes more would take `disk` past [`WHOLE_PAST`]
/// hundredths of its size, a byte past counting as past.
fn past(disk: Disk, part: u64) -> bool {
    let within = u128::from(disk.size) * u128::from(WHOLE_PAST) / 100;
    u128::from(disk.used) + u128::from(part) > within
}

/// How full the disk under `scratch` is, as a case says it in the
/// file `disk-said` beside that folder, or as `unread` there says it
/// couldn't be read; none where the case says nothing.
#[cfg(test)]
fn said_by_a_case(scratch: &Path) -> Option<io::Result<Disk>> {
    let said = std::fs::read(scratch.with_file_name("disk-said")).ok()?;
    let said: serde_json::Value = serde_json::from_slice(&said).ok()?;
    if let Some(why) = said["unread"].as_str() {
        return Some(Err(io::Error::other(why.to_owned())));
    }
    Some(Ok(Disk {
        used: said["used"].as_u64()?,
        size: said["size"].as_u64()?,
    }))
}

/// How full the disk under `scratch`, on the machine `here`, is.
fn disk_under(here: &str, scratch: &Path) -> io::Result<Disk> {
    #[cfg(test)]
    if let Some(said) = said_by_a_case(scratch) {
        return said;
    }
    let machine = Machine {
        here: here.to_owned(),
        scratch: scratch.to_owned(),
        state: PathBuf::new(),
    };
    machine.disk()
}

/// What the asker is told where how full `here`'s disk is couldn't
/// be read, for `why`.
fn unread(here: &str, why: &dyn std::fmt::Display) -> String {
    format!(
        "{here} lays no pass ahead, since how full its disk is couldn't be read; ask for it \
         again, or carry the session with no pass: {why}"
    )
}

/// Why `here` lays no pass ahead of those `asked` names, sent by
/// `from`, into `scratch` for its disk, or nothing where it may.
fn refused_by_the_disk(
    here: &str,
    scratch: &Path,
    asked: &LayAheadAsked,
    from: &str,
) -> Result<(), String> {
    let part = largest_lying(scratch, asked, from);
    if part == 0 {
        return Ok(());
    }
    let disk = disk_under(here, scratch).map_err(|error| unread(here, &error))?;
    if !past(disk, part) {
        return Ok(());
    }
    let percent = u128::from(disk.used) * 100 / u128::from(disk.size.max(1));
    Err(format!(
        "{here}'s disk is {percent}% used, and the {part} bytes one part of a pass ahead \
         adds would take it past {WHOLE_PAST}%; drop that pass ahead and send it to another \
         machine, or carry the session with no pass"
    ))
}

impl<S: Store> Shared<S> {
    /// Why the pass ahead `asked` names, sent by `from`, isn't laid
    /// here for this machine's disk, or nothing where it may be:
    /// read apart from the node's one thread, since it lists a
    /// folder. A machine that keeps no scratch of its own weighs
    /// none, and a reading that stopped refuses the lay.
    pub(super) async fn weighed_to_lay(
        &self,
        asked: &LayAheadAsked,
        from: &str,
    ) -> Result<(), String> {
        let Some(scratch) = self.scratch.clone() else {
            return Ok(());
        };
        let (here, asked, from) = (self.machine.clone(), asked.clone(), from.to_owned());
        let read = tokio::task::spawn_blocking(move || {
            refused_by_the_disk(&here, &scratch, &asked, &from)
        });
        read.await
            .unwrap_or_else(|stopped| Err(unread(&self.machine, &stopped)))
    }
}
