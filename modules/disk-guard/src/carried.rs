//! The quests a carry took a session of to another machine, by the
//! marks the carry left in each one's scratch.

use std::ffi::OsStr;
use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// The endings of the files a carry leaves in `handover/MACHINE/` of a
/// quest's scratch, after the name of the session carried, or of the
/// quest where no session ran: the mark the node leaves as it takes a
/// session to a machine, and the done file the session writes as it
/// hands over, before it ends. They are `GOING` and `DONE` of
/// `mycelium/src/carry/through.rs`, and the session's own `DONE` of
/// `harness/lib/internal/carry/handover.ts`, held to them by the
/// check `disk-guard-reads-the-marks-a-carry-writes`, which reads
/// this line. An ending renamed stays here beside the new one for as
/// long as marks of it may stand on a disk.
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
    marks(workspace, here).hold()
}

/// Whether a carry's mark holds the quest's `workspace` at a pass, by
/// the names its survey read, `here`, or by this machine's as they
/// read now where those differ: a name may be recorded between the two,
/// and a mark in a folder either names is this machine's.
#[must_use]
pub fn holds_now(workspace: &Path, here: &Here) -> bool {
    holds(workspace, here) || here.anew().is_some_and(|now| holds(workspace, &now))
}

/// The most of a done file that's read, in bytes.
const DONE: u64 = 1 << 20;

/// Whether a carry that left this machine has trees standing here
/// still, as the done file its session wrote in the quest's
/// `workspace` names them, in a folder of handovers that is this
/// machine's as `here` names it: what holds the workspace of a quest
/// that's over. The node reads that file to take those trees away, a
/// day and more after the carry arrived, so with the workspace taken
/// whole first they stood for good, a carry's to nothing. The hold
/// ends as the trees go, by the node or by any hand, since nothing
/// takes a mark away. A tree inside the workspace is none: it goes
/// with the workspace, which prunes it. A `.going` alone holds nothing
/// of a quest that's over, as it names no tree. What
/// can't be read holds, as for [`holds`], and so does a done file that
/// won't read as one: over a mebibyte, no JSON object, its `trees` no
/// list, a tree's `path` no text or relative, one under `~` where no
/// home is known, or a tree that can't be looked at.
#[must_use]
pub fn leaves_trees(workspace: &Path, here: &Here) -> bool {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    leaves_trees_from(workspace, here, home.as_deref())
}

/// As [`leaves_trees`], with a tree's path under `~` read under `home`.
#[must_use]
pub fn leaves_trees_from(workspace: &Path, here: &Here, home: Option<&Path>) -> bool {
    let found = marks(workspace, here);
    let done = |mark: &Path| {
        mark.as_os_str()
            .as_encoded_bytes()
            .ends_with(MARKS[1].as_bytes())
    };
    let left = |mark: &Path| done(mark) && stands(mark, workspace, home).unwrap_or(true);
    !found.untold.is_empty() || found.stand.iter().any(|(mark, _)| left(mark))
}

/// As [`leaves_trees`] at a pass, by the names its survey read, `here`,
/// or by this machine's as they read now where those differ.
#[must_use]
pub fn leaves_trees_now(workspace: &Path, here: &Here) -> bool {
    leaves_trees(workspace, here) || here.anew().is_some_and(|now| leaves_trees(workspace, &now))
}

/// Whether a tree the done file `mark` names stands as a folder outside
/// `workspace`, or none where the file won't read as a done file.
fn stands(mark: &Path, workspace: &Path, home: Option<&Path>) -> Option<bool> {
    let text = crate::parks::small(mark, DONE).ok()?;
    let said: serde_json::Value = serde_json::from_slice(&text).ok()?;
    let trees = match said.as_object()?.get("trees") {
        None | Some(serde_json::Value::Null) => return Some(false),
        Some(trees) => trees.as_array()?,
    };
    let mut any = false;
    for tree in trees {
        let named = tree.get("path")?.as_str()?;
        let path = match named.strip_prefix("~/") {
            Some(rest) => home?.join(rest),
            None => PathBuf::from(named),
        };
        if !path.is_absolute() {
            return None;
        }
        if path.starts_with(workspace) {
            continue;
        }
        any |= match fs::symlink_metadata(&path) {
            Ok(meta) => meta.is_dir(),
            Err(error) if absent(&error) => false,
            Err(_) => return None,
        };
    }
    Some(any)
}

/// How old a mark is before a survey names it, in seconds: fourteen
/// days. A mark holds however old it is, and one this old is a carry
/// that came back or ended with nobody taking its mark away, or one
/// forgotten, for whoever carried it to see.
pub const OLD: f64 = 14.0 * 86400.0;

/// The marks of a carry in one quest's workspace, in the folders of
/// handovers that are this machine's.
#[derive(Debug, Default, PartialEq)]
pub struct Marks {
    /// Each mark that stands, with when it was last written, in wall
    /// seconds, where its file says.
    stand: Vec<(PathBuf, Option<f64>)>,
    /// What couldn't be read, and so holds as a mark does.
    untold: Vec<PathBuf>,
}

impl Marks {
    /// Whether they hold their quest: a mark stands, or something that
    /// may hold one can't be read.
    #[must_use]
    pub fn hold(&self) -> bool {
        !self.stand.is_empty() || !self.untold.is_empty()
    }
}

/// The marks of a carry in the quest's `workspace`, as [`holds`] reads
/// them, each with when it was written, and what couldn't be read, each
/// in the order of their paths, so the first few a line names are the
/// same few at each survey.
#[must_use]
pub fn marks(workspace: &Path, here: &Here) -> Marks {
    let mut found = Marks::default();
    let handover = workspace.join("handover");
    let (machines, unread) = entries(&handover);
    found.untold.extend(unread.then_some(handover));
    for machine in machines.into_iter().filter(|machine| here.owns(machine)) {
        let (files, unread) = entries(&machine);
        found.untold.extend(unread.then_some(machine));
        for file in files.into_iter().filter(|file| named(file)) {
            match fs::symlink_metadata(&file) {
                Ok(meta) if meta.is_file() => found.stand.push((file, written(&meta))),
                // One gone since it was listed is none, as is a link
                // or a folder by a mark's name.
                Ok(_) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(_) => found.untold.push(file),
            }
        }
    }
    found.stand.sort_by(|one, other| one.0.cmp(&other.0));
    found.untold.sort();
    found
}

/// When the file `meta` is of was last written, in wall seconds.
fn written(meta: &fs::Metadata) -> Option<f64> {
    let since = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(since.as_secs_f64())
}

/// The entries of `folder`, none where it isn't there or is no folder,
/// a link to one among them; and whether it couldn't be looked at or
/// listed whole, with what was listed before it wouldn't.
fn entries(folder: &Path) -> (Vec<PathBuf>, bool) {
    match fs::symlink_metadata(folder) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return (Vec::new(), false),
        Err(error) => return (Vec::new(), !absent(&error)),
    }
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(error) => return (Vec::new(), !absent(&error)),
    };
    let mut listed = Vec::new();
    for entry in listing {
        match entry {
            Ok(entry) => listed.push(entry.path()),
            Err(_) => return (listed, true),
        }
    }
    (listed, false)
}

/// Whether `path` is named as a carry's mark is: by one of their
/// endings after a name.
fn named(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        let name = name.as_encoded_bytes();
        let ends = |mark: &&str| name.len() > mark.len() && name.ends_with(mark.as_bytes());
        MARKS.iter().any(ends)
    })
}

/// What a survey counted of the quests a carry's mark holds, for the
/// journal: scratch held for quests worked on another machine is then
/// a class to read from rows, not space with no name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    /// How many quests a mark holds.
    pub quests: usize,
    /// What they hold beside their `tmp/`, in bytes, so far as it's
    /// known.
    pub bytes: u64,
    /// How many entries beside a `tmp/` no survey has sized as they
    /// stand, and this one left unwalked.
    pub unknown: usize,
    /// When the oldest mark that stands was written, in wall seconds,
    /// where any says.
    pub oldest: Option<f64>,
    /// The marks written more than [`OLD`] before the survey.
    pub old: Vec<PathBuf>,
    /// What couldn't be read, and so holds as a mark does.
    pub untold: Vec<PathBuf>,
    /// Whether a source's machine couldn't be named, so a mark in any
    /// machine's folder held.
    pub any_folder: bool,
}

impl Held {
    /// Counts a quest that `marks` hold, read as `here` names this
    /// machine, with the `bytes` it holds beside its `tmp/` and how
    /// many entries there are of `unknown` size, at a survey made at
    /// `now`.
    pub fn count(&mut self, marks: Marks, here: &Here, (bytes, unknown): (u64, usize), now: f64) {
        self.quests += 1;
        self.bytes += bytes;
        self.unknown += unknown;
        self.any_folder |= here.names.is_none();
        for (mark, written) in marks.stand {
            let Some(written) = written else { continue };
            self.oldest = Some(self.oldest.map_or(written, |oldest| oldest.min(written)));
            if now - written > OLD {
                self.old.push(mark);
            }
        }
        self.untold.extend(marks.untold);
    }

    /// Adds what the survey of another source counted.
    pub fn add(&mut self, more: Held) {
        self.quests += more.quests;
        self.bytes += more.bytes;
        self.unknown += more.unknown;
        self.oldest = match (self.oldest, more.oldest) {
            (Some(one), Some(other)) => Some(one.min(other)),
            (one, other) => one.or(other),
        };
        self.old.extend(more.old);
        self.untold.extend(more.untold);
        self.any_folder |= more.any_folder;
    }

    /// Whether a survey's line has anything of them to name: a mark
    /// grown old, or something that couldn't be read.
    #[must_use]
    pub fn named(&self) -> bool {
        !self.old.is_empty() || !self.untold.is_empty()
    }
}
