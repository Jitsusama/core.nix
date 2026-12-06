//! The folders of a quest's scratch that mycelium shares between
//! machines, as its ledger names them.
//!
//! A quest at work on one machine is idle on every other sharing it, and a
//! shared folder there keeps the times its files were written where they
//! were made. On 6 December a laptop's guard, critically full, took three
//! such folders 12 hours unwritten; the share then took them from the
//! machine the quest worked on too, 2,560 files of a rehearsal's evidence
//! that nothing could rebuild. What a quest shares is the share's to keep
//! or take away, as it does once the quest has ended at both ends, so the
//! guard offers none of it.
//!
//! Each realm a machine joins has a node of its own, keeping its ledgers
//! in its own folder, and a quest any of them shares is shared. Mycelium
//! shares only a folder right in the scratch, never `tmp/`, build output
//! or a hidden one, so a ledger names each by its bare name, and a quest's
//! ledger and scratch are named by the same id. It writes a ledger beside
//! and renames it into place, so one is never read half written.

use serde::Deserialize;
use serde::de::IgnoredAny;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// What one quest's ledgers say it shares of its scratch.
#[derive(Debug, PartialEq, Eq)]
pub enum Shared {
    /// No ledger names the quest, or none names a folder.
    Nothing,
    /// These folders beside its `tmp/`, by name.
    These(BTreeSet<String>),
    /// A ledger is there but can't be read, so any folder may be shared.
    Unknown(Unread),
}

/// A ledger that can't be read, and why, for the guard to say: a quest it
/// keeps whole stays until it can be read, which nothing else would show.
#[derive(Debug, PartialEq, Eq)]
pub struct Unread {
    /// The ledger, in its realm's folder of them.
    pub ledger: PathBuf,
    /// Why it can't be read, as said after its path.
    pub why: String,
    /// The line and column the reader stopped at, where it read the
    /// text: kept apart from `why`, since a ledger rewritten at a new
    /// length moves it while what's wrong stays the same.
    pub at: Option<Place>,
}

/// A line in a ledger's text, counted from 1, and a column in it as
/// `serde_json` counts one: the bytes from the line's start to where its
/// reader stopped, so 0 where the text ends just after a line break, and
/// on a ledger of one line what `head -c` takes, not an editor's column
/// where a name has accents.
pub type Place = (usize, usize);

/// The part of a ledger the guard reads. Every ledger mycelium writes has
/// its `files`, each shared file's version, though they're skipped
/// unread: an object without them is not a ledger the guard knows, which
/// a ledger whose shape changed under a new mycelium would read as. An
/// empty `scratch` mycelium leaves out, and what else it keeps there, its
/// own reckoning of each share, is no part of this.
#[derive(Deserialize)]
struct Ledger {
    #[serde(rename = "files")]
    _files: IgnoredAny,
    #[serde(default)]
    scratch: BTreeSet<String>,
}

/// Where a quest's ledgers are, in each realm's folder of them, to be
/// asked again just before what the quest left goes: a pass can come
/// hours after its survey, and a folder shared meanwhile is the share's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledgers {
    /// Each realm's folder of ledgers.
    pub folders: Vec<PathBuf>,
    /// The quest, as its ledger and its workspace are named.
    pub quest: String,
}

impl Ledgers {
    /// What the quest shares now.
    #[must_use]
    pub fn read(&self) -> Shared {
        self.read_seeing(|_, _| {})
    }

    /// What the quest shares now, as `read` says, showing `seen` each
    /// realm's folder and what its ledger says as it's read. The survey and
    /// the pass both read through it, so what one offers the other judges
    /// by the same fold.
    #[must_use]
    pub fn read_seeing(&self, mut seen: impl FnMut(&Path, &Shared)) -> Shared {
        self.folders
            .iter()
            .map(|folder| {
                let one = Shared::read(folder, &self.quest);
                seen(folder, &one);
                one
            })
            .fold(Shared::Nothing, Shared::and)
    }
}

impl Shared {
    /// What the ledger for `quest` in `ledgers` names, each one a JSON file
    /// named for its quest. A ledger missing means nothing is shared, as on
    /// a machine the share never ran on; one there but unreadable, not a
    /// ledger at all, or naming a folder other than by its bare name means
    /// anything may be, since a folder kept costs only disk and one taken
    /// costs every machine's copy.
    #[must_use]
    pub fn read(ledgers: &Path, quest: &str) -> Self {
        let ledger = Shared::ledger(ledgers, quest);
        // A ledger not there is a quest the share never took up on this
        // machine, which shares nothing; any other failure keeps it all.
        let (why, at) = match fs::read(&ledger) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Shared::Nothing,
            Err(error) => (error.to_string(), None),
            Ok(text) => match parsed(&text) {
                Ok(scratch) => match scratch.iter().find(|name| !bare(name.as_str())) {
                    None => return Shared::named(scratch),
                    Some(name) => (format!("it names {name:?}, not a folder's bare name"), None),
                },
                Err(torn) => torn,
            },
        };
        Shared::Unknown(Unread {
            ledger,
            why: cut(why),
            at,
        })
    }

    /// The ledger for `quest` in the folder `ledgers`.
    #[must_use]
    pub fn ledger(ledgers: &Path, quest: &str) -> PathBuf {
        ledgers.join(format!("{quest}.json"))
    }

    /// What a ledger naming the folders `scratch`, each by its bare name,
    /// shares.
    fn named(scratch: BTreeSet<String>) -> Shared {
        if scratch.is_empty() {
            Shared::Nothing
        } else {
            Shared::These(scratch)
        }
    }

    /// What this and `other` share between them: a folder either names is
    /// shared, and anything is once one can't be read.
    fn and(self, other: Shared) -> Shared {
        match (self, other) {
            (Shared::Unknown(unread), _) | (_, Shared::Unknown(unread)) => Shared::Unknown(unread),
            (Shared::Nothing, shared) | (shared, Shared::Nothing) => shared,
            (Shared::These(mut names), Shared::These(more)) => {
                names.extend(more);
                Shared::These(names)
            }
        }
    }

    /// Whether the folder `name`, beside the quest's `tmp/`, is shared.
    #[must_use]
    pub fn holds(&self, name: &OsStr) -> bool {
        match self {
            Shared::Nothing => false,
            Shared::These(names) => name.to_str().is_some_and(|name| names.contains(name)),
            Shared::Unknown(_) => true,
        }
    }

    /// Whether anything of the quest's scratch may be shared.
    #[must_use]
    pub fn any(&self) -> bool {
        *self != Shared::Nothing
    }

    /// The ledger that couldn't be read, if one couldn't.
    #[must_use]
    pub fn unread(&self) -> Option<&Unread> {
        match self {
            Shared::Unknown(unread) => Some(unread),
            Shared::Nothing | Shared::These(_) => None,
        }
    }
}

/// The folders a ledger's `text` names, or why it isn't a ledger. Only an
/// object is one: a derived reader takes a list as well, its fields by
/// place, so `[{}]` would read as a ledger naming nothing, and its quest's
/// folders would go by age. The text goes to the derived reader whole,
/// rather than through a map first, since it alone refuses a key met twice
/// (a map keeps the last, so a second, empty `scratch` would share
/// nothing) and skips `files` unread, where a map would build every
/// file's version.
fn parsed(text: &[u8]) -> Result<BTreeSet<String>, (String, Option<Place>)> {
    let first = text.iter().find(|byte| !byte.is_ascii_whitespace());
    if first != Some(&b'{') {
        return Err(("it isn't a JSON object".to_owned(), None));
    }
    serde_json::from_slice::<Ledger>(text)
        .map(|ledger| ledger.scratch)
        .map_err(|error| place_apart(&error))
}

/// What `error` says is wrong, and apart from it where in the text: a
/// ledger another machine rewrites at a new length would put a missing
/// `files` at a new column each time, and each would read as a new reason
/// to say again, while in a ledger of megabytes on one line the place is
/// what finds a syntax fault. Words that don't end in the place are kept
/// whole, with no place apart.
fn place_apart(error: &serde_json::Error) -> (String, Option<Place>) {
    let said = error.to_string();
    let (line, column) = (error.line(), error.column());
    match said.strip_suffix(&format!(" at line {line} column {column}")) {
        Some(what) => (what.to_owned(), Some((line, column))),
        None => (said, None),
    }
}

/// The most of a reason said from each end, in characters. A ledger comes
/// from another machine, and one name or wrongly typed value in it could
/// otherwise put megabytes into one line of the guard's log, which on a
/// Mac is a file on the disk it watches.
const WHY_EACH_END: usize = 100;

/// What stands in a reason for its middle cut out.
const CUT: &str = "...";

/// `why`, its middle cut where that shortens it past both ends, and
/// marked as cut: a reason names the value from another machine first and
/// what's wrong with it last, so both ends are kept. One no longer than
/// both ends and the mark is said whole, since cutting it would hide
/// what's between them for no line any shorter.
fn cut(why: String) -> String {
    let length = why.chars().count();
    if length <= 2 * WHY_EACH_END + CUT.len() {
        return why;
    }
    let at = |nth: usize| why.char_indices().nth(nth).map_or(why.len(), |(at, _)| at);
    let (head, tail) = (at(WHY_EACH_END), at(length - WHY_EACH_END));
    format!("{}{CUT}{}", &why[..head], &why[tail..])
}

/// Whether `name` is a folder's bare name, as mycelium names what it
/// shares: one plain part, with no slash, `.` or `..` about it.
fn bare(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(part)), None) => part == OsStr::new(name),
        _ => false,
    }
}
