//! The quests a carry took a session of to another machine, by the
//! marks the carry left in each one's scratch.

use std::ffi::OsStr;
use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

/// The endings of the files a carry leaves in `handover/MACHINE/` of a
/// quest's scratch, after the name of the session carried, or of the
/// quest where no session ran: the mark the node leaves as it takes a
/// session to a machine, and the done file the session writes as it
/// hands over, before it ends. They are `GOING` and `DONE` of
/// `mycelium/src/carry/through.rs`, held to them by the check
/// `disk-guard-reads-the-marks-a-carry-writes`, which reads this line.
const MARKS: [&str; 2] = [".going", ".done.json"];

/// The most a record of a machine's name holds, in bytes: the longest
/// name a folder goes by, and its line's end.
const RECORD: u64 = 256;

/// The names this machine's folders of handovers go by, or none where
/// any machine's folder is read as its own. A quest's handover is shared
/// between the machines that hold the quest, so the marks of a carry
/// that left one of them stand on each: read in any folder, a mark held
/// the quest on the machine its session went to, and on every other,
/// once no session worked it there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Here {
    /// Where the node records the machine's name, to read it anew.
    record: Option<PathBuf>,
    names: Option<Vec<String>>,
}

impl Here {
    /// This machine's names, with its hostname as the kernel says it.
    #[must_use]
    pub fn read(record: Option<&Path>) -> Self {
        Self::named(
            record,
            &rustix::system::uname().nodename().to_string_lossy(),
        )
    }

    /// This machine's names where its hostname is `system`: the one its
    /// mycelium node recorded in `record`, by which a session names the
    /// folder it hands over in, and its hostname, by which the node
    /// names the one it marks. Each goes by its first label, in either
    /// case, since a Mac's hostname ends `.local` and its folder doesn't.
    /// With no record yet the hostname is the one name, as it is to both
    /// writers. Where the names can't be told any folder is this
    /// machine's, which keeps more and never less: no `record` is named,
    /// it's there and can't be read as a small file, as a parked
    /// session's marker is (`parks::small`), or it or the hostname
    /// names no machine.
    #[must_use]
    pub fn named(record: Option<&Path>, system: &str) -> Self {
        let Some(record) = record else {
            return Self::default();
        };
        let told = |names| Self {
            record: Some(record.to_owned()),
            names,
        };
        let recorded = match crate::parks::small(record, RECORD) {
            Ok(name) => Some(String::from_utf8_lossy(&name).into_owned()),
            Err(error) if absent(&error) => None,
            Err(_) => return told(None),
        };
        let names = recorded.as_deref().into_iter().chain([system]);
        told(names.map(label).collect())
    }

    /// This machine's names read again, where they aren't these: a
    /// node records a name at each start, its first or one under a new
    /// name, and a session then hands over in a folder these don't name.
    fn anew(&self) -> Option<Self> {
        let now = Self::read(self.record.as_deref());
        (now != *self).then_some(now)
    }

    /// Whether `folder`, a machine's under a quest's handovers, is this
    /// machine's by its name.
    fn owns(&self, folder: &Path) -> bool {
        let Some(names) = &self.names else {
            return true;
        };
        let name = folder.file_name().and_then(OsStr::to_str).and_then(label);
        name.is_some_and(|name| names.contains(&name))
    }
}

/// The first label of the machine `name` names, in lower case, or none
/// where it can't name one: the letters, digits and dashes a hostname's
/// label holds.
fn label(name: &str) -> Option<String> {
    let whole = name.trim();
    let first = whole.split('.').next().unwrap_or(whole);
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    (!first.is_empty() && first.bytes().all(plain)).then(|| first.to_ascii_lowercase())
}

/// Whether `error` says a file or folder isn't there, and no more.
fn absent(error: &Error) -> bool {
    let kind = error.kind();
    matches!(kind, ErrorKind::NotFound | ErrorKind::NotADirectory)
}

/// Whether a carry's mark stands in the quest's `workspace`, in a
/// folder of handovers that is this machine's as `here` names it, so a
/// session of the quest was carried from this machine to another and
/// the quest is worked there: one that keeps here what it left beside
/// its `tmp/`. On 15 December a laptop's guard took six entries a quest
/// had left there, three minutes after its session was carried to
/// another machine: a carried session leaves no process, record or
/// roster behind, so its quest read as nobody's. A mark holds for as
/// long as it stands, whatever its age and through any boot, since a
/// carry outlives both and only whoever carried the session knows it
/// came back or ended; it's the name that marks, read for nothing it
/// holds. A link by a mark's name is no mark, and none is looked for
/// through a link where the folder of handovers or a machine's goes:
/// a link leads where a session pointed it, to marks of another quest
/// or a tree to list with no end. What can't be read holds: the folder
/// of handovers or this machine's in it that can't be looked at or
/// won't list, or lists part way, and a mark listed that can't be
/// looked at.
#[must_use]
pub fn holds(workspace: &Path, here: &Here) -> bool {
    let marked = |machine: &Path| here.owns(machine) && any(machine, stands).unwrap_or(true);
    any(&workspace.join("handover"), marked).unwrap_or(true)
}

/// Whether a carry's mark holds the quest's `workspace` at a pass, by
/// the names its survey read, `here`, or by this machine's as they
/// read now where those differ: a name may be recorded between the two,
/// and a mark in a folder either names is this machine's.
#[must_use]
pub fn holds_now(workspace: &Path, here: &Here) -> bool {
    holds(workspace, here) || here.anew().is_some_and(|now| holds(workspace, &now))
}

/// Whether any entry of `folder` `holds`: none where it isn't there or
/// is no folder, a link to one among them, and nothing where it can't
/// be looked at or listed whole before one holds.
fn any(folder: &Path, holds: impl Fn(&Path) -> bool) -> Option<bool> {
    match fs::symlink_metadata(folder) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Some(false),
        Err(error) if absent(&error) => return Some(false),
        Err(_) => return None,
    }
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if absent(&error) => return Some(false),
        Err(_) => return None,
    };
    for entry in entries {
        if holds(&entry.ok()?.path()) {
            return Some(true);
        }
    }
    Some(false)
}

/// Whether `path` is a carry's mark: a file named by one of their
/// endings after a name, or one so named that can't be looked at. One
/// gone since it was listed is none.
fn stands(path: &Path) -> bool {
    let named = path.file_name().is_some_and(|name| {
        let name = name.as_encoded_bytes();
        let ends = |mark: &&str| name.len() > mark.len() && name.ends_with(mark.as_bytes());
        MARKS.iter().any(ends)
    });
    named
        && match fs::symlink_metadata(path) {
            Ok(meta) => meta.is_file(),
            Err(error) => error.kind() != ErrorKind::NotFound,
        }
}
